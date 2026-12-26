use crate::{
    audio_worker::Audio,
    brain::{Brain, Options},
    inspector::Inspector,
    mouse::{self, MouseHook},
    panel::Panel,
    render::Canvas,
    rig::*,
    timing::{refresh_at, Clock},
};
use std::{
    cell::RefCell,
    mem::{size_of, zeroed},
    ptr::{null, null_mut},
    time::{Duration, Instant},
};
fn companion_area(m: HMONITOR) -> Option<[f32; 4]> {
    unsafe {
        let mut info: MONITORINFO = zeroed();
        info.cbSize = size_of::<MONITORINFO>() as u32;
        if !m.is_null() && GetMonitorInfoW(m, &mut info) != 0 {
            let a = info.rcWork;
            Some([a.left as f32, a.top as f32, a.right as f32, a.bottom as f32])
        } else {
            None
        }
    }
}
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::{
        LibraryLoader::GetModuleHandleW,
        ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX},
        Threading::{CreateMutexW, GetCurrentProcess, GetProcessTimes, WaitForSingleObject},
    },
    UI::{
        HiDpi::*,
        Input::{KeyboardAndMouse::*, *},
        Shell::*,
        WindowsAndMessaging::*,
    },
};
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
pub unsafe fn error(s: &str) {
    MessageBoxW(
        null_mut(),
        wide(s).as_ptr(),
        wide("Cat Cursor").as_ptr(),
        MB_OK | MB_ICONWARNING,
    );
}
pub unsafe fn pt() -> POINT {
    let mut p = zeroed();
    GetCursorPos(&mut p);
    p
}
pub struct Surface {
    pub dc: HDC,
    bm: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u32,
    n: usize,
}
impl Surface {
    pub unsafe fn new(n: usize) -> Result<Self, String> {
        let dc = CreateCompatibleDC(null_mut());
        if dc.is_null() {
            return Err("CreateCompatibleDC failed".into());
        }
        let mut bi: BITMAPINFO = zeroed();
        bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        bi.bmiHeader.biWidth = n as i32;
        bi.bmiHeader.biHeight = -(n as i32);
        bi.bmiHeader.biPlanes = 1;
        bi.bmiHeader.biBitCount = 32;
        let mut bits = null_mut();
        let bm = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if bm.is_null() || bits.is_null() {
            DeleteDC(dc);
            return Err("CreateDIBSection failed".into());
        }
        let old = SelectObject(dc, bm);
        Ok(Self {
            dc,
            bm,
            old,
            bits: bits.cast(),
            n,
        })
    }
    pub unsafe fn present(&self, hw: HWND, px: &[u32], x: i32, y: i32) -> bool {
        assert_eq!(px.len(), self.n * self.n);
        std::ptr::copy_nonoverlapping(px.as_ptr(), self.bits, px.len());
        UpdateLayeredWindow(
            hw,
            null_mut(),
            &POINT { x, y },
            &SIZE {
                cx: self.n as i32,
                cy: self.n as i32,
            },
            self.dc,
            &POINT { x: 0, y: 0 },
            0,
            &BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            },
            ULW_ALPHA,
        ) != 0
    }
}
impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bm);
            DeleteDC(self.dc);
        }
    }
}
unsafe fn overlay(name: &str) -> HWND {
    CreateWindowExW(
        WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
        wide("CatCursorRust.Layer").as_ptr(),
        wide(name).as_ptr(),
        WS_POPUP,
        0,
        0,
        1,
        1,
        null_mut(),
        null_mut(),
        GetModuleHandleW(null()),
        null(),
    )
}
const TRAY: u32 = WM_APP + 21;
struct Demo {
    clip: usize,
    anchor: POINT,
    end: Instant,
}
struct Diagnostic {
    begin: Instant,
    buttons: [u64; 7],
    movement: u64,
    gesture: [u64; 3],
    manual: u64,
    frames: u64,
    meow: u64,
    previous: Option<(i32, i32)>,
    before_audio: [u64; 3],
    prev_clip: usize,
    prev_tease: bool,
}
pub struct App {
    pub h: HWND,
    pub dot: HWND,
    pub o: Options,
    pub b: Brain,
    image: Canvas,
    surf: Surface,
    ds: Surface,
    dp: Vec<u32>,
    dprev: (i32, i32, u8),
    sound: Audio,
    oldclip: usize,
    last: Instant,
    clock: Clock,
    monitor: HMONITOR,
    screen_hz: u32,
    refresh_poll: Instant,
    z_poll: Instant,
    last_fg: HWND,
    right_at: Option<Instant>,
    button_counts: [u64; 7],
    qa_actions: [u64; 4],
    qa_tease: bool,
    input_ready: bool,
    hook: Option<MouseHook>,
    last_memory: Instant,
    notify: NOTIFYICONDATAW,
    icon: HICON,
    taskbar: u32,
    pub inspect: Inspector,
    pub panel: Panel,
    sandbox_hidden: bool,
    demo: Option<Demo>,
    over_panel: bool,
    diagnostic: Option<Diagnostic>,
    diag_result: Option<String>,
    bench: String,
    start: Instant,
    secs: f32,
    report: String,
    frames: u64,
    ok_frames: u64,
    cpu0: u64,
    stats: Vec<(usize, usize)>,
    perf: crate::perf::Perf,
    raw_ok: bool,
    pub testing: bool,
    pub qa_instance: bool,
    qa_panel_hover: bool,
}
thread_local! {static APP:RefCell<Option<App>>=const{RefCell::new(None)};}
pub unsafe fn with<T>(f: impl FnOnce(&mut App) -> T) -> Option<T> {
    APP.with(|s| s.try_borrow_mut().ok()?.as_mut().map(f))
}
unsafe fn cpu() -> u64 {
    let mut t: [FILETIME; 4] = zeroed();
    if GetProcessTimes(
        GetCurrentProcess(),
        &mut t[0],
        &mut t[1],
        &mut t[2],
        &mut t[3],
    ) == 0
    {
        return 0;
    }
    let v = |p: FILETIME| ((p.dwHighDateTime as u64) << 32) + p.dwLowDateTime as u64;
    v(t[2]) + v(t[3])
}
unsafe fn mem() -> (usize, usize) {
    let mut m: PROCESS_MEMORY_COUNTERS_EX = zeroed();
    m.cb = size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
    GetProcessMemoryInfo(
        GetCurrentProcess(),
        (&mut m as *mut PROCESS_MEMORY_COUNTERS_EX).cast(),
        m.cb,
    );
    (m.WorkingSetSize, m.PrivateUsage)
}
unsafe fn make_icon(module: HINSTANCE) -> HICON {
    let mut c = Canvas::new(32);
    c.draw(&pose(3, 0.08, -0.36), -0.36, 0, false, 0.32);
    let and = [0u8; 128];
    CreateIcon(module, 32, 32, 1, 32, and.as_ptr(), c.px.as_ptr().cast())
}
impl App {
    fn active_hz(&self) -> u32 {
        if self.o.fps == 0 {
            self.screen_hz
        } else {
            self.o.fps
        }
        .clamp(30, 300)
    }
    fn pace(&mut self, now: Instant) {
        let t = if self.b.clip == 6 {
            Duration::from_millis(90)
        } else if self.b.clip == 3 {
            Duration::from_millis(42)
        } else {
            Duration::from_secs_f64(
                1. / if self.b.idle > 0.2 && self.b.clip == 0 {
                    self.active_hz().min(60)
                } else {
                    self.active_hz()
                } as f64,
            )
        };
        self.clock.schedule(t, now);
    }
    unsafe fn keep_above_menu(&mut self, now: Instant) {
        if !self.o.above_menus || now - self.z_poll < Duration::from_millis(100) {
            return;
        }
        self.z_poll = now;
        // Only re-assert normal topmost status during menu entry/right-click/bounded interval
        // or foreground transition. Never change focus, user windows, or security desktop.
        let fg = GetForegroundWindow();
        let changed = fg != self.last_fg;
        self.last_fg = fg;
        let mut info: GUITHREADINFO = zeroed();
        info.cbSize = size_of::<GUITHREADINFO>() as u32;
        let menu = GetGUIThreadInfo(0, &mut info) != 0
            && (info.flags & (GUI_INMENUMODE | GUI_POPUPMENUMODE | GUI_SYSTEMMENUMODE)) != 0;
        let right = self
            .right_at
            .is_some_and(|t| now - t < Duration::from_secs(2));
        if !(changed || menu || right) {
            return;
        }
        let mut other = GetWindow(self.h, GW_HWNDPREV);
        let mut obstruction = false;
        for _ in 0..24 {
            if other.is_null() {
                break;
            }
            if other != self.dot
                && IsWindowVisible(other) != 0
                && GetWindowLongPtrW(other, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST != 0
            {
                obstruction = true;
                break;
            }
            other = GetWindow(other, GW_HWNDPREV);
        }
        if obstruction {
            let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER;
            SetWindowPos(self.h, HWND_TOPMOST, 0, 0, 0, 0, flags);
            if self.o.dot != 0 {
                SetWindowPos(self.dot, HWND_TOPMOST, 0, 0, 0, 0, flags);
            }
        }
    }
    unsafe fn button(&mut self, kind: u32, p: POINT, wheel: i16) {
        if !self.o.enabled || self.testing && self.bench != "events" {
            return;
        }
        if !self.testing {
            let target = WindowFromPoint(p);
            if target == self.inspect.h || target == self.panel.h {
                return;
            }
        }
        if kind == 0 || kind > 7 {
            return;
        }
        let was_idle = matches!(self.b.clip, 3 | 5 | 6);
        if self.testing {
            self.button_counts[(kind - 1) as usize] += 1;
        }
        if let Some(q) = &mut self.diagnostic {
            q.buttons[(kind - 1) as usize] += 1;
        }
        match kind {
            1 => self.b.click(8, p.x as f32, p.y as f32),
            2 => self.b.release(),
            3 => {
                self.b.click(9, p.x as f32, p.y as f32);
                self.right_at = Some(Instant::now());
            }
            4 => self.right_at = Some(Instant::now()),
            5 => self.b.click(10, p.x as f32, p.y as f32),
            7 => {
                if self.o.scroll {
                    self.b.wheel(wheel)
                }
            }
            _ => (),
        }
        if was_idle {
            self.clock
                .schedule(Duration::from_millis(1), Instant::now());
        }
    }
    pub fn preview_sound(&mut self, c: &'static str, pitch: f32) {
        if self.o.sound && !self.qa_instance {
            self.sound.cue(c, self.o, pitch)
        }
    }
    pub fn demo_clip(&self) -> Option<usize> {
        self.demo.as_ref().map(|d| d.clip)
    }
    pub fn diag_label(&self) -> String {
        if let Some(d) = &self.diagnostic {
            format!(
                "诊断中 · 剩余{}秒",
                20u64.saturating_sub(d.begin.elapsed().as_secs())
            )
        } else if self.diag_result.is_some() {
            "诊断已完成 · 右键查看结果".into()
        } else {
            "诊断不记录位置或内容".into()
        }
    }
    unsafe fn start_diag(&mut self) {
        if self.diagnostic.is_some() {
            return;
        }
        if !self.o.enabled {
            error("请先继续桌宠，再开始诊断。");
            return;
        }
        let msg="接下来20秒，请在普通软件中左右键点击、轻揉/快甩鼠标并自行调整一次系统主音量。仅保存猫咪收到的事件数量、动作触发、音效播放成功数及时间；不记录坐标、应用名称、键盘、音量具体数或屏幕内容。诊断不改变任何系统设置。是否开始？";
        if MessageBoxW(
            self.panel.h,
            wide(msg).as_ptr(),
            wide("Cat Cursor · 本地短时诊断").as_ptr(),
            MB_YESNO | MB_ICONINFORMATION,
        ) != IDYES
        {
            return;
        }
        self.diag_result = None;
        self.diagnostic = Some(Diagnostic {
            begin: Instant::now(),
            buttons: [0; 7],
            movement: 0,
            gesture: [0; 3],
            manual: 0,
            frames: 0,
            meow: 0,
            previous: None,
            before_audio: self.sound.counts(),
            prev_clip: self.b.clip,
            prev_tease: self.b.is_fascinated(),
        });
        if self.panel.visible() {
            ShowWindow(self.panel.h, SW_HIDE);
        }
    }
    unsafe fn finish_diag(&mut self) {
        let Some(d) = self.diagnostic.take() else {
            return;
        };
        let a = self.sound.counts();
        let elapsed = d.begin.elapsed().as_secs_f32();
        let data=format!("{{\"seconds\":{elapsed:.1},\"button_edges\":{:?},\"moving_samples\":{},\"purr_spin_tease\":{:?},\"manual_previews\":{},\"volume_changes_seen\":{},\"meow_actions\":{},\"audio_attempts\":{},\"playback_api_ok\":{},\"frames_submitted\":{}}}",d.buttons,d.movement,d.gesture,d.manual,a[0].saturating_sub(d.before_audio[0]),d.meow,a[1].saturating_sub(d.before_audio[1]),a[2].saturating_sub(d.before_audio[2]),d.frames);
        if let Some(dir) = std::env::var_os("LOCALAPPDATA") {
            let path = std::path::PathBuf::from(dir).join("CatCursorRust");
            let _ = std::fs::create_dir_all(&path);
            let _ = std::fs::write(path.join("diagnostic.json"), &data);
        }
        self.diag_result = Some(data);
        if self.panel.visible() {
            InvalidateRect(self.panel.h, null(), 0);
        }
    }
    unsafe fn start_demo(&mut self, clip: usize) {
        if clip >= 17 {
            return;
        }
        let scale = self.o.size * GetDpiForWindow(self.h).max(96) as f32 / 96.;
        let anchor = self.panel.outside_anchor(scale).unwrap_or_else(|| pt());
        self.b = Brain::new(anchor.x as f32, anchor.y as f32);
        self.b.dpi_scale = GetDpiForWindow(self.h).max(96) as f32 / 96.;
        self.b.force(clip);
        self.demo = Some(Demo {
            clip,
            anchor,
            end: Instant::now() + Duration::from_secs_f32(DUR[clip] + 0.22),
        });
        if let Some(q) = &mut self.diagnostic {
            q.manual += 1;
        }
        self.sandbox_hidden = false;
        ShowWindow(self.h, SW_SHOWNOACTIVATE);
        self.dprev = (-99999, -99999, 255);
        self.last = Instant::now();
        self.clock.schedule(Duration::from_millis(1), self.last);
        if self.panel.visible() {
            InvalidateRect(self.panel.h, null(), 0);
        }
    }
    pub unsafe fn show(&mut self) {
        self.demo = None;
        if !self.o.enabled {
            self.finish_diag();
        }
        if self.o.enabled {
            ShowWindow(self.h, SW_SHOWNOACTIVATE);
            self.last = Instant::now();
            self.clock
                .schedule(Duration::from_millis(1), Instant::now())
        } else {
            self.sound.stop();
            ShowWindow(self.h, SW_HIDE);
            ShowWindow(self.dot, SW_HIDE);
            self.clock.cancel()
        }
        self.dprev = (-99999, -99999, 255);
        self.sound.watch(self.o.enabled && self.o.vol_react);
        mouse::enable(self.o.enabled && !self.testing && !self.qa_instance);
    }
    unsafe fn tick(&mut self) {
        let now = Instant::now();
        let dt = (now - self.last).as_secs_f32();
        self.last = now;
        let time = self.start.elapsed().as_secs_f32();
        if self.testing && time >= self.secs {
            self.finish();
            PostQuitMessage(0);
            return;
        }
        if self
            .diagnostic
            .as_ref()
            .is_some_and(|d| now - d.begin >= Duration::from_secs(20))
        {
            self.finish_diag();
        }
        if self.demo.as_ref().is_some_and(|d| now >= d.end) {
            self.demo = None;
            let real = pt();
            self.b.reset_motion_at(real.x as f32, real.y as f32);
            self.sound.stop();
            if self.panel.visible() {
                InvalidateRect(self.panel.h, null(), 0);
            }
            if !self.o.enabled {
                ShowWindow(self.h, SW_HIDE);
                ShowWindow(self.dot, SW_HIDE);
                self.clock.cancel();
                return;
            }
        }
        if self.o.enabled || self.demo.is_some() {
            let actual = if self.qa_panel_hover && self.panel.visible() {
                let mut r: RECT = zeroed();
                GetWindowRect(self.panel.h, &mut r);
                POINT {
                    x: (r.left + r.right) / 2,
                    y: (r.top + r.bottom) / 2,
                }
            } else {
                pt()
            };
            let mut p = actual;
            if matches!(self.bench.as_str(), "idle" | "events" | "sleep") {
                p = POINT { x: 240, y: 240 }
            } else if matches!(
                self.bench.as_str(),
                "purr-path" | "spin-path" | "tease-path"
            ) {
                let dpi = GetDpiForWindow(self.h).max(96) as f32 / 96.;
                let (amp, freq) = match self.bench.as_str() {
                    "purr-path" => (28., 7.),
                    "spin-path" => (100., 10.),
                    _ => (65., 2.8),
                };
                let t = time.min(1.0);
                p = POINT {
                    x: 320 + ((t * freq * std::f32::consts::TAU).sin() * amp * dpi) as i32,
                    y: 240,
                };
            } else if self.bench == "volume-path" {
                p = POINT { x: 320, y: 240 };
                if time > 0.3 && self.frames < 80 && self.b.clip != 15 {
                    self.b.volume(0.75, false);
                }
            } else if crate::dock_qa::is_case(&self.bench) {
                if let Some(a) = companion_area(self.monitor) {
                    let q = crate::dock_qa::point(&self.bench, time, a, 1.);
                    p = POINT {
                        x: q.0.round() as i32,
                        y: q.1.round() as i32,
                    };
                }
            } else if self.bench == "active" {
                p = POINT {
                    x: 300 + (120. * (time * 3.).cos()) as i32,
                    y: 220 + (70. * (time * 2.).sin()) as i32,
                }
            }
            if let Some(d) = &mut self.diagnostic {
                let pos = (actual.x, actual.y);
                if d.previous.replace(pos).is_some_and(|a| a != pos) {
                    d.movement += 1;
                }
            }
            let over = self.panel.visible() && WindowFromPoint(actual) == self.panel.h;
            let scale = self.o.size * GetDpiForWindow(self.h).max(96) as f32 / 96.;
            if let Some(d) = &self.demo {
                p = d.anchor;
            } else if over {
                if let Some(a) = self.panel.outside_anchor(scale) {
                    p = a;
                }
            }
            if over != self.over_panel && self.demo.is_none() {
                self.b.reset_motion_at(p.x as f32, p.y as f32);
            }
            self.over_panel = over;
            let monitor = MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST);
            if monitor != self.monitor || now - self.refresh_poll > Duration::from_secs(2) {
                (self.monitor, self.screen_hz) = refresh_at(p);
                self.b.set_companion_area(companion_area(self.monitor));
                self.refresh_poll = now;
            }
            // Recover from a missed up message without inventing extra clicks.
            if !self.testing && GetAsyncKeyState(VK_LBUTTON as i32) >= 0 && self.b.is_pressing() {
                self.b.release();
            }
            self.b.dpi_scale = GetDpiForWindow(self.h).max(96) as f32 / 96.;
            let mut o = self.o;
            if over || self.demo.is_some() {
                o.companion = false;
                o.shake = false;
            }
            self.b.update(dt, p.x as f32, p.y as f32, o);
            if self.testing {
                if self.b.clip != self.oldclip {
                    match self.b.clip {
                        13 => self.qa_actions[0] += 1,
                        12 => self.qa_actions[1] += 1,
                        15 => self.qa_actions[3] += 1,
                        _ => (),
                    }
                }
                let f = self.b.is_fascinated();
                if f && !self.qa_tease {
                    self.qa_actions[2] += 1;
                }
                self.qa_tease = f;
            }
            if let Some(q) = &mut self.diagnostic {
                let c = self.b.clip;
                let f = self.b.is_fascinated();
                if c != q.prev_clip {
                    if c == 13 {
                        q.gesture[0] += 1;
                    }
                    if c == 12 {
                        q.gesture[1] += 1;
                    }
                    if c == 15 {
                        q.meow += 1;
                    }
                }
                if f && !q.prev_tease {
                    q.gesture[2] += 1;
                }
                q.prev_clip = c;
                q.prev_tease = f;
            }
            // Only playground owns its own live cat. A simple settings hover must never hide the desktop cat.
            let in_sandbox = self.demo.is_none()
                && self.inspect.playground()
                && !self.inspect.h.is_null()
                && IsWindowVisible(self.inspect.h) != 0
                && WindowFromPoint(actual) == self.inspect.h;
            if in_sandbox {
                if !self.sandbox_hidden {
                    ShowWindow(self.h, SW_HIDE);
                    ShowWindow(self.dot, SW_HIDE);
                    self.sandbox_hidden = true;
                }
                self.clock
                    .schedule(Duration::from_millis(32), Instant::now());
                return;
            } else if self.sandbox_hidden {
                ShowWindow(self.h, SW_SHOWNOACTIVATE);
                self.dprev = (-99999, -99999, 255);
                self.sandbox_hidden = false;
            }
            self.keep_above_menu(now);
            if self.oldclip != self.b.clip && self.sound.looping {
                self.sound.stop()
            }
            self.oldclip = self.b.clip;
            if let Some(cue) = self.b.audio.take() {
                if self.o.sound && !self.qa_instance {
                    self.sound.cue(cue, self.o, self.b.audio_pitch);
                }
            }
            if self.o.vol_react {
                if let Some((v, m)) = self.sound.poll() {
                    if !self.testing && !self.qa_instance {
                        self.b.volume(v, m);
                    }
                }
            }
            let dpi = GetDpiForWindow(self.h).max(96) as f32 / 96.;
            let s = (46. / 60.) * self.o.size * dpi;
            let n = (174. * s).ceil().clamp(128., 540.) as usize;
            if self.image.n != n {
                if let Ok(sf) = Surface::new(n) {
                    self.surf = sf;
                    self.image = Canvas::new(n);
                }
            }
            let n = self.image.n;
            self.image.draw_style(
                &self.b.pose,
                self.b.yaw,
                self.o.coat,
                self.o.bones,
                s,
                self.o.soft,
            );
            let anchor = project(V(0., 0., 41.8).yaw(self.b.yaw));
            let x = (self.b.x - (n as f32 * 0.5 + anchor.0 * s)).round() as i32;
            let y = (self.b.y - (n as f32 * 0.5 + 33.6 * s + anchor.1 * s)).round() as i32;
            self.frames += 1;
            if self.surf.present(self.h, &self.image.px, x, y) {
                self.ok_frames += 1;
                if let Some(q) = &mut self.diagnostic {
                    q.frames += 1;
                }
            }
            if over || self.demo.is_some() {
                ShowWindow(self.dot, SW_HIDE);
                self.dprev = (-99999, -99999, 255);
            } else if (p.x, p.y, self.o.dot) != self.dprev {
                let old_style = self.dprev.2;
                self.dprev = (p.x, p.y, self.o.dot);
                if self.o.dot == 0 {
                    ShowWindow(self.dot, SW_HIDE);
                } else {
                    if old_style != self.o.dot {
                        let ds = 24usize;
                        for j in 0..ds {
                            for i in 0..ds {
                                let d = (i as f32 - 11.5).hypot(j as f32 - 11.5);
                                self.dp[j * ds + i] = if self.o.dot == 1 {
                                    if d < 1.6 {
                                        0xffeab73c
                                    } else if d < 2.6 {
                                        0xed262626
                                    } else {
                                        0
                                    }
                                } else if d < 2.5 {
                                    0xffff6e56
                                } else if d < 8. {
                                    let a = ((8. - d) * 12.) as u32;
                                    (a << 24) | (a << 16)
                                } else {
                                    0
                                }
                            }
                        }
                        self.ds.present(self.dot, &self.dp, p.x - 12, p.y - 12);
                        ShowWindow(self.dot, SW_SHOWNOACTIVATE);
                    } else {
                        SetWindowPos(
                            self.dot,
                            null_mut(),
                            p.x - 12,
                            p.y - 12,
                            0,
                            0,
                            SWP_NOZORDER | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
                        );
                    }
                }
            }
            if self.testing {
                self.perf.observe(now);
            }
            self.pace(Instant::now());
        }
        if self.testing && now - self.last_memory >= Duration::from_millis(100) {
            self.stats.push(mem());
            self.last_memory = now;
        }
        if self.testing && !self.o.enabled {
            self.clock
                .schedule(Duration::from_millis(500), Instant::now());
        }
    }
    unsafe fn finish(&mut self) {
        if self.report.is_empty() {
            return;
        }
        let t = self.start.elapsed().as_secs_f64();
        let used = (cpu() - self.cpu0) as f64 * 1e-7;
        let cores = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1);
        let (w, p) = self
            .stats
            .iter()
            .copied()
            .max_by_key(|s| s.0)
            .unwrap_or_else(|| mem());
        let clickthrough = GetWindowLongPtrW(self.h, GWL_EXSTYLE) as u32 & WS_EX_TRANSPARENT != 0;
        let r=format!("{{\"mode\":\"{}\",\"seconds\":{:.3},\"cpu_seconds\":{:.4},\"cpu_percent_one_core\":{:.3},\"logical_cpus\":{},\"cpu_percent_total\":{:.4},\"peak_sampled_ws_mib\":{:.3},\"private_mib_at_ws_peak\":{:.3},\"frames\":{},\"present_ok\":{},\"transparent_style\":{},\"raw_mouse_registered\":{}}}",self.bench,t,used,used/t*100.,cores,used/t*100./cores as f64,w as f64/1048576.,p as f64/1048576.,self.frames,self.ok_frames,clickthrough,self.raw_ok);
        let mut r = r;
        let mut rect = zeroed();
        let screen_test = if self.o.enabled && GetWindowRect(self.h, &mut rect) != 0 {
            self.image
                .px
                .iter()
                .enumerate()
                .find(|(_, p)| (**p >> 24) == 255)
                .is_some_and(|(i, _)| {
                    let p = POINT {
                        x: rect.left + (i % self.image.n) as i32,
                        y: rect.top + (i / self.image.n) as i32,
                    };
                    let target = WindowFromPoint(p);
                    let l = (((p.y as u32 & 0xffff) << 16) | (p.x as u32 & 0xffff)) as isize;
                    !target.is_null()
                        && target != self.h
                        && target != self.dot
                        && SendMessageW(self.h, WM_NCHITTEST, 0, l) == HTTRANSPARENT as isize
                })
        } else {
            false
        };
        r.pop();
        r.push_str(&self.perf.summary());
        r.push_str(&format!(",\"qa_actions\":{:?}", self.qa_actions));
        if crate::dock_qa::is_case(&self.bench) {
            if let Some(d) = self.b.companion_target() {
                let b = self.b.companion_body(self.o.size);
                let error = (b.0 - d.body.0).hypot(b.1 - d.body.1);
                r.push_str(&format!(",\"dock_slot\":\"{}\",\"dock_error\":{:.3},\"dock_overflow\":{:.3},\"dock_idle\":{:.3}",crate::dock::NAMES[d.slot],error,d.overflow,self.b.idle));
            }
        }
        r.push_str(&format!(",\"target_hz\":{},\"monitor_hz\":{},\"high_res_timer\":{},\"hook_ready\":{},\"input_ready\":{},\"button_counts\":{:?}",self.active_hz(),self.screen_hz,self.clock.high_res,self.hook.is_some(),self.input_ready,self.button_counts));
        r.push_str(&format!(
            ",\"opaque_pixel_click_through\":{},\"ending_action\":{}{}",
            screen_test, self.b.clip, "}"
        ));
        let _ = std::fs::write(&self.report, r);
    }
    unsafe fn input(&mut self, lp: LPARAM) {
        if !self.o.enabled || self.testing {
            return;
        }
        let mut raw: RAWINPUT = zeroed();
        let mut size = size_of::<RAWINPUT>() as u32;
        let got = GetRawInputData(
            lp as HRAWINPUT,
            RID_INPUT,
            (&mut raw as *mut RAWINPUT).cast(),
            &mut size,
            size_of::<RAWINPUTHEADER>() as u32,
        );
        if got != size_of::<RAWINPUT>() as u32 || raw.header.dwType != RIM_TYPEMOUSE {
            return;
        }
        let m = raw.data.mouse;
        let f = m.Anonymous.Anonymous;
        let p = pt();
        for (flag, kind) in [(1, 1), (2, 2), (4, 3), (8, 4), (16, 5), (32, 6), (1024, 7)] {
            if f.usButtonFlags & flag != 0 {
                self.button(kind, p, f.usButtonData as i16);
            }
        }
    }
    pub unsafe fn command(&mut self, id: u32) {
        match id {
            1 => {
                self.o.enabled = !self.o.enabled;
                self.show()
            }
            2 => self.inspect.open(),
            3 => {
                PostQuitMessage(0);
                return;
            }
            10..=17 => self.o.coat = (id - 10) as usize,
            20..=30 => self.o.size = 0.6 + (id - 20) as f32 / 10.,
            40 => self.o.companion = !self.o.companion,
            41..=43 => self.o.dot = (id - 41) as u8,
            50 => {
                self.o.sound = !self.o.sound;
                if !self.o.sound {
                    self.sound.stop()
                }
            }
            51 => self.o.vol_react = !self.o.vol_react,
            52 => self.o.scroll = !self.o.scroll,
            53 => self.o.shake = !self.o.shake,
            54 => self.o.nap = !self.o.nap,
            55 => self.o.bones = !self.o.bones,
            56 => {
                if self.o.hotkey {
                    UnregisterHotKey(self.h, 1);
                    self.o.hotkey = false
                } else if RegisterHotKey(self.h, 1, MOD_ALT | MOD_CONTROL | MOD_NOREPEAT, 0x50) != 0
                {
                    self.o.hotkey = true
                } else {
                    error("Ctrl+Alt+P 已被其他程序占用，未注册。")
                }
            }
            60..=65 => self.o.volume = ((id - 60) * 20) as u8,
            70 => self.o.fps = 0,
            71..=79 => self.o.fps = [30, 60, 90, 120, 144, 165, 200, 240, 300][(id - 71) as usize],
            80 => self.o.above_menus = !self.o.above_menus,
            81 => self.o.companion = false,
            82 => self.o.companion = true,
            83 => self.o.coat = (self.o.coat + 1) % COAT_COUNT,
            84 => self.o.restore_interactions(),
            86 => {
                self.start_diag();
                return;
            }
            87 => self.o.soft = true,
            88 => self.o.soft = false,
            89 => {
                if let Some(s) = &self.diag_result {
                    MessageBoxW(
                        self.panel.h,
                        wide(s).as_ptr(),
                        wide("Cat Cursor · 本地诊断结果（无坐标/内容）").as_ptr(),
                        MB_OK | MB_ICONINFORMATION,
                    );
                } else {
                    error("暂无本轮诊断，请先点击20秒诊断。");
                }
                return;
            }
            100..=116 => {
                self.start_demo((id - 100) as usize);
                return;
            }
            _ => return,
        };
        self.sound.watch(self.o.enabled && self.o.vol_react);
        if self.o.enabled && (70..=79).contains(&id) {
            self.clock
                .schedule(Duration::from_millis(1), Instant::now());
        }
        if !self.testing {
            self.o.save()
        }
    }
    unsafe fn menu(&mut self) {
        let m = CreatePopupMenu();
        let sub = |m: HMENU, s: &str| {
            let a = CreatePopupMenu();
            AppendMenuW(m, MF_POPUP, a as usize, wide(s).as_ptr());
            a
        };
        let row = |m: HMENU, i: u32, s: &str, on: bool| {
            AppendMenuW(
                m,
                MF_STRING | if on { MF_CHECKED } else { 0 },
                i as usize,
                wide(s).as_ptr(),
            );
        };
        row(
            m,
            1,
            if self.o.enabled {
                "暂停桌宠"
            } else {
                "继续桌宠"
            },
            false,
        );
        row(m, 2, "机构、动作图鉴与毛线球…", false);
        let coats = sub(m, "毛色");
        for (i, s) in COATS.iter().enumerate() {
            row(coats, 10 + i as u32, s, i == self.o.coat)
        }
        let fr = sub(m, "追随帧率");
        row(
            fr,
            70,
            &format!("自动（当前屏幕 {} Hz）", self.screen_hz),
            self.o.fps == 0,
        );
        for (i, hz) in [30, 60, 90, 120, 144, 165, 200, 240, 300]
            .iter()
            .enumerate()
        {
            row(fr, 71 + i as u32, &format!("{hz} FPS"), self.o.fps == *hz);
        }
        row(m, 80, "菜单上方显示（点击仍穿透）", self.o.above_menus);
        let style = sub(m, "外观风格");
        row(style, 87, "柔和立体", self.o.soft);
        row(style, 88, "经典贴纸", !self.o.soft);
        let size = sub(m, "大小");
        for i in 0..=10 {
            row(
                size,
                20 + i,
                &format!("{}%", 60 + i * 10),
                (self.o.size - (0.6 + i as f32 / 10.)).abs() < 0.03,
            )
        }
        row(m, 40, "伙伴偏移（关闭则前爪对准光标）", self.o.companion);
        let dots = sub(m, "指针标记");
        for (i, s) in ["关闭", "圆点", "红色激光"].iter().enumerate() {
            row(dots, 41 + i as u32, s, self.o.dot == i as u8)
        }
        let actions = sub(m, "播放动作");
        for (i, s) in NAMES.iter().enumerate() {
            row(actions, 100 + i as u32, s, false)
        }
        let opt = sub(m, "声音与行为");
        for (i, s, b) in [
            (50, "猫咪声音", self.o.sound),
            (51, "系统音量变化时喵叫", self.o.vol_react),
            (52, "滚轮翻滚", self.o.scroll),
            (53, "揉蹭与摇晃", self.o.shake),
            (54, "空闲打盹", self.o.nap),
            (55, "展示骨架", self.o.bones),
            (56, "启用 Ctrl+Alt+P", self.o.hotkey),
        ] {
            row(opt, i, s, b)
        }
        let vol = sub(opt, "猫咪音量");
        for i in 0..=5 {
            row(
                vol,
                60 + i,
                &format!("{}%", i * 20),
                self.o.volume as u32 == i * 20,
            )
        }
        row(m, 84, "恢复默认互动", false);
        row(m, 86, "开始20秒诊断（仅计数）", false);
        row(m, 89, "查看本次诊断结果", false);
        row(m, 3, "退出 Cat Cursor", false);
        let p = pt();
        SetForegroundWindow(self.h);
        let id = TrackPopupMenu(
            m,
            TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY,
            p.x,
            p.y,
            0,
            self.h,
            null(),
        );
        PostMessageW(self.h, WM_NULL, 0, 0);
        DestroyMenu(m);
        if id > 0 {
            self.command(id as u32)
        }
    }
}
unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_NCHITTEST => return HTTRANSPARENT as LRESULT,
        WM_MOUSEACTIVATE => return MA_NOACTIVATE as LRESULT,
        WM_TIMER => {
            // Only high-resolution private kernel wait drives the overlay.
            return 0;
        }
        // QA-only state inspection for the test process; returns only action and successful submissions.
        x if x == WM_APP + 61 => {
            return with(|a| {
                if a.qa_instance {
                    (((a.b.clip + 1) as u64) << 32 | (a.ok_frames & 0xffff_ffff)) as isize
                } else {
                    0
                }
            })
            .unwrap_or(0)
        }
        mouse::EVENT => {
            let kind = (wp as u32) & 0xffff;
            let wheel = (wp >> 16) as i16;
            let p = POINT {
                x: (lp as u16 as i16) as i32,
                y: ((lp as u32 >> 16) as u16 as i16) as i32,
            };
            with(|a| a.button(kind, p, wheel));
            return 0;
        }
        WM_INPUT => {
            with(|a| a.input(lp));
        }
        WM_HOTKEY => {
            with(|a| a.command(1));
            return 0;
        }
        TRAY => {
            if lp as u32 == WM_LBUTTONUP {
                with(|a| a.panel.toggle());
            } else if lp as u32 == WM_RBUTTONUP {
                with(|a| a.menu());
            }
            return 0;
        }
        WM_CLOSE => {
            PostQuitMessage(0);
            return 0;
        }
        _ => {
            with(|a| {
                if msg == a.taskbar && !a.testing {
                    Shell_NotifyIconW(NIM_ADD, &a.notify);
                }
            });
        }
    }
    DefWindowProcW(h, msg, wp, lp)
}
pub unsafe fn run(args: &[String]) -> Result<(), String> {
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    let arg = |k: &str| {
        args.windows(2)
            .find(|s| s[0] == k)
            .map(|s| s[1].clone())
            .unwrap_or_default()
    };
    let bench = arg("--bench-live");
    if !bench.is_empty()
        && ![
            "idle",
            "active",
            "pause",
            "smoke",
            "events",
            "sleep",
            "purr-path",
            "spin-path",
            "tease-path",
            "volume-path",
        ]
        .contains(&bench.as_str())
        && !crate::dock_qa::is_case(&bench)
    {
        return Err("无效测试模式".into());
    }
    let testing = !bench.is_empty();
    let mutex = if !testing {
        let mutex = CreateMutexW(
            null(),
            0,
            wide(if args.iter().any(|a| a == "--qa-instance") {
                "Local\\YeYuWhite.CatCursor.Windows.QA"
            } else {
                "Local\\YeYuWhite.CatCursor.Windows.v1"
            })
            .as_ptr(),
        );
        if mutex.is_null() {
            return Err("不能创建单实例锁".into());
        }
        if GetLastError() == ERROR_ALREADY_EXISTS {
            CloseHandle(mutex);
            return Ok(());
        }
        mutex
    } else {
        null_mut()
    };
    let module = GetModuleHandleW(null());
    let cls = wide("CatCursorRust.Layer");
    let wc = WNDCLASSW {
        lpfnWndProc: Some(proc),
        hInstance: module,
        lpszClassName: cls.as_ptr(),
        ..zeroed()
    };
    if RegisterClassW(&wc) == 0 {
        return Err("不能注册窗口类".into());
    }
    let h = overlay("Cat Cursor");
    let dot = overlay("Cat Cursor Marker");
    if h.is_null() || dot.is_null() {
        return Err("不能创建透明窗口".into());
    }
    let icon = make_icon(module);
    let mut notify: NOTIFYICONDATAW = zeroed();
    notify.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    notify.hWnd = h;
    notify.uID = 1;
    notify.uFlags = NIF_ICON | NIF_TIP | NIF_MESSAGE;
    notify.uCallbackMessage = TRAY;
    notify.hIcon = icon;
    let tip = wide("Cat Cursor · 单击设置");
    notify.szTip[..tip.len()].copy_from_slice(&tip);
    if !testing && Shell_NotifyIconW(NIM_ADD, &notify) == 0 {
        return Err("无法创建托盘图标，程序已退出。".into());
    }
    let test_area = if crate::dock_qa::is_case(&bench) {
        companion_area(MonitorFromPoint(
            POINT { x: 0, y: 0 },
            MONITOR_DEFAULTTOPRIMARY,
        ))
    } else {
        None
    };
    let p = if let Some(a) = test_area {
        let p = crate::dock_qa::point(&bench, 0., a, 1.);
        POINT {
            x: p.0.round() as i32,
            y: p.1.round() as i32,
        }
    } else if matches!(bench.as_str(), "idle" | "events" | "sleep") {
        POINT { x: 240, y: 240 }
    } else {
        pt()
    };
    let mut o = if testing {
        Options::default()
    } else {
        Options::load()
    };
    if testing {
        o.sound = false;
        o.coat = arg("--coat")
            .parse::<usize>()
            .unwrap_or(0)
            .min(COAT_COUNT - 1);
        o.soft = arg("--style") != "classic";
        o.enabled = bench != "pause";
        if crate::dock_qa::is_case(&bench) {
            o.companion = true;
            o.nap = false;
            o.shake = false;
        }
        o.fps = arg("--fps")
            .parse::<u32>()
            .ok()
            .filter(|v| *v == 0 || (30..=300).contains(v))
            .unwrap_or(0);
    }
    if o.hotkey && RegisterHotKey(h, 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 0x50) == 0 {
        o.hotkey = false
    }
    let ri = RAWINPUTDEVICE {
        usUsagePage: 1,
        usUsage: 2,
        dwFlags: RIDEV_INPUTSINK,
        hwndTarget: h,
    };
    let hook = MouseHook::start(h);
    let raw_ok = if hook.is_none() {
        RegisterRawInputDevices(&ri, 1, size_of::<RAWINPUTDEVICE>() as u32) != 0
    } else {
        false
    };
    let (monitor, screen_hz) = refresh_at(p);
    let clock = Clock::new()?;
    let timer_handle = clock.handle;
    let input_ready = hook.is_some() || raw_ok;
    let mut a = App {
        h,
        dot,
        o,
        b: Brain::new(p.x as f32, p.y as f32),
        image: Canvas::new(144),
        surf: Surface::new(144)?,
        ds: Surface::new(24)?,
        dp: vec![0; 576],
        dprev: (0, 0, 255),
        sound: Audio::new(o.vol_react && o.enabled),
        oldclip: 0,
        last: Instant::now(),
        clock,
        monitor,
        screen_hz,
        refresh_poll: Instant::now(),
        z_poll: Instant::now(),
        last_fg: null_mut(),
        right_at: None,
        button_counts: [0; 7],
        qa_actions: [0; 4],
        qa_tease: false,
        input_ready,
        hook,
        last_memory: Instant::now(),
        notify,
        icon,
        taskbar: RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()),
        inspect: Inspector::new(),
        panel: Panel::new(),
        sandbox_hidden: false,
        demo: None,
        over_panel: false,
        diagnostic: None,
        diag_result: None,
        bench,
        start: Instant::now(),
        secs: arg("--seconds")
            .parse::<f32>()
            .unwrap_or(15.)
            .clamp(1., 120.),
        report: arg("--report"),
        frames: 0,
        ok_frames: 0,
        cpu0: cpu(),
        stats: vec![],
        perf: crate::perf::Perf::default(),
        raw_ok,
        testing,
        qa_instance: args.iter().any(|a| a == "--qa-instance"),
        qa_panel_hover: args.iter().any(|a| a == "--qa-instance")
            && args.iter().any(|a| a == "--qa-panel-hover"),
    };
    a.b.set_companion_area(companion_area(monitor));
    if a.bench == "sleep" {
        a.b.force(6);
        a.b.idle = 10.;
    }
    if a.testing {
        a.perf.start(a.start);
    }
    a.show();
    if a.bench == "pause" {
        a.clock.schedule(Duration::from_millis(500), Instant::now())
    }
    if args.iter().any(|a| a == "--inspector") {
        a.inspect.open()
    }
    APP.with(|s| *s.borrow_mut() = Some(a));
    if args.iter().any(|a| a == "--settings") {
        with(|a| a.panel.toggle());
    }
    let mut msg: MSG = zeroed();
    'run: loop {
        let result = MsgWaitForMultipleObjectsEx(
            1,
            &timer_handle,
            u32::MAX,
            QS_ALLINPUT,
            MWMO_INPUTAVAILABLE,
        );
        if result == WAIT_FAILED {
            break;
        }
        for _ in 0..128 {
            if PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) == 0 {
                break;
            }
            if msg.message == WM_QUIT {
                break 'run;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        if result == WAIT_OBJECT_0 || WaitForSingleObject(timer_handle, 0) == WAIT_OBJECT_0 {
            with(|a| {
                if a.clock.is_active() {
                    a.tick()
                }
            });
        }
    }
    let a = APP.with(|s| s.borrow_mut().take()).unwrap();
    // The Clock RAII owner cancels its own private kernel timer.
    if a.o.hotkey {
        UnregisterHotKey(h, 1);
    }
    if !testing {
        Shell_NotifyIconW(NIM_DELETE, &a.notify);
    }
    let rm = RAWINPUTDEVICE {
        usUsagePage: 1,
        usUsage: 2,
        dwFlags: RIDEV_REMOVE,
        hwndTarget: null_mut(),
    };
    if a.raw_ok {
        RegisterRawInputDevices(&rm, 1, size_of::<RAWINPUTDEVICE>() as u32);
    }
    DestroyIcon(a.icon);
    if !a.panel.h.is_null() {
        DestroyWindow(a.panel.h);
    }
    if !a.inspect.h.is_null() {
        DestroyWindow(a.inspect.h);
    }
    DestroyWindow(h);
    DestroyWindow(dot);
    drop(a);
    if !mutex.is_null() {
        CloseHandle(mutex);
    }
    Ok(())
}
