//! Input observer only: same Windows desktop and integrity restrictions, no interception/injection,
//! no keyboard hook, no persisted input or application data. High-rate movement is never queued.
use std::{
    mem::zeroed,
    ptr::null_mut,
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed},
        mpsc,
    },
    thread::{self, JoinHandle},
};
use windows_sys::Win32::{
    Foundation::*,
    System::{LibraryLoader::GetModuleHandleW, Threading::GetCurrentThreadId},
    UI::WindowsAndMessaging::*,
};
pub const EVENT: u32 = WM_APP + 22;
static DEST: AtomicUsize = AtomicUsize::new(0);
static ENABLED: AtomicBool = AtomicBool::new(true);
pub fn enable(v: bool) {
    ENABLED.store(v, Relaxed)
}
pub struct MouseHook {
    tid: u32,
    thread: Option<JoinHandle<()>>,
}
fn classify(w: u32) -> u32 {
    match w {
        WM_LBUTTONDOWN => 1,
        WM_LBUTTONUP => 2,
        WM_RBUTTONDOWN => 3,
        WM_RBUTTONUP => 4,
        WM_MBUTTONDOWN => 5,
        WM_MBUTTONUP => 6,
        WM_MOUSEWHEEL => 7,
        _ => 0,
    }
}
unsafe extern "system" fn observe(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code >= 0 && ENABLED.load(Relaxed) {
        let kind = classify(w as u32);
        if kind != 0 {
            let d = &*(l as *const MSLLHOOKSTRUCT);
            // All coordinates used only in the transient animation message. Explicitly ignore events
            // injected from a lower integrity process. Never observe text, keys, or window contents.
            if d.flags & LLMHF_LOWER_IL_INJECTED == 0 {
                let xy = (d.pt.x as u16 as u32) | ((d.pt.y as u16 as u32) << 16);
                let detail = if kind == 7 { d.mouseData >> 16 } else { 0 };
                let hwnd = DEST.load(Relaxed) as HWND;
                if !hwnd.is_null() {
                    PostMessageW(hwnd, EVENT, ((detail << 16) | kind) as usize, xy as isize);
                }
            }
        }
    }
    CallNextHookEx(null_mut(), code, w, l)
}
impl MouseHook {
    pub fn start(hwnd: HWND) -> Option<Self> {
        DEST.store(hwnd as usize, Relaxed);
        let (tx, rx) = mpsc::sync_channel(1);
        let th = thread::Builder::new()
            .name("cat-input".into())
            .stack_size(128 * 1024)
            .spawn(move || unsafe {
                let mut msg: MSG = zeroed();
                PeekMessageW(&mut msg, null_mut(), 0, 0, PM_NOREMOVE);
                let hook =
                    SetWindowsHookExW(WH_MOUSE_LL, Some(observe), GetModuleHandleW(null_mut()), 0);
                let tid = if hook.is_null() {
                    0
                } else {
                    GetCurrentThreadId()
                };
                let _ = tx.send(tid);
                if hook.is_null() {
                    return;
                }
                while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                UnhookWindowsHookEx(hook);
            })
            .ok()?;
        match rx.recv().ok()? {
            0 => {
                let _ = th.join();
                None
            }
            tid => Some(Self {
                tid,
                thread: Some(th),
            }),
        }
    }
}
impl Drop for MouseHook {
    fn drop(&mut self) {
        DEST.store(0, Relaxed);
        unsafe { PostThreadMessageW(self.tid, WM_QUIT, 0, 0) };
        if let Some(h) = self.thread.take() {
            let _ = h.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_click_edges_and_wheel_are_forwarded() {
        assert_eq!(
            [
                WM_LBUTTONDOWN,
                WM_LBUTTONUP,
                WM_RBUTTONDOWN,
                WM_RBUTTONUP,
                WM_MBUTTONDOWN,
                WM_MBUTTONUP,
                WM_MOUSEWHEEL
            ]
            .map(classify),
            [1, 2, 3, 4, 5, 6, 7]
        );
        assert_eq!(classify(WM_MOUSEMOVE), 0);
        assert_eq!(classify(WM_KEYDOWN), 0);
        assert_eq!(classify(WM_CHAR), 0);
    }
}
