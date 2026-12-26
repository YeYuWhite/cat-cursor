use crate::{
    brain::{Brain, Options},
    inspector::Inspector,
    render::Canvas,
    rig::*,
    sound::Sound,
};
use std::{
    cell::RefCell,
    mem::{size_of, zeroed},
    ptr::{null, null_mut},
    time::Instant,
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::{
        LibraryLoader::GetModuleHandleW,
        ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX},
        Threading::{CreateMutexW, GetCurrentProcess, GetProcessTimes},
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
// A 16 ms WM_TIMER request can quantize to two 15.625 ms Windows ticks.
// Do not request a system-wide timer-resolution change.
const ACTIVE_TICK_MS: u32 = 15;
const TRAY: u32 = WM_APP + 21;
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
    sound: Sound,
    oldclip: usize,
    last: Instant,
    vpoll: Instant,
    timer: u32,
    notify: NOTIFYICONDATAW,
    icon: HICON,
    taskbar: u32,
    pub inspect: Inspector,
    bench: String,
    start: Instant,
    secs: f32,
    report: String,
    frames: u64,
    ok_frames: u64,
    cpu0: u64,
    stats: Vec<(usize, usize)>,
    raw_ok: bool,
    pub testing: bool,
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
    unsafe fn cadence(&mut self, ms: u32) {
        if self.timer != ms {
            KillTimer(self.h, 1);
            self.timer = ms;
            if ms > 0 {
                SetTimer(self.h, 1, ms, None);
            }
        }
    }
    pub unsafe fn show(&mut self) {
        if self.o.enabled {
            ShowWindow(self.h, SW_SHOWNOACTIVATE);
            self.last = Instant::now();
            self.cadence(ACTIVE_TICK_MS)
        } else {
            self.sound.stop();
            ShowWindow(self.h, SW_HIDE);
            ShowWindow(self.dot, SW_HIDE);
            self.cadence(0)
        }
        self.dprev = (-99999, -99999, 255);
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
        if self.o.enabled {
            let mut p = pt();
            if self.bench == "idle" {
                p = POINT { x: 240, y: 240 }
            } else if self.bench == "active" {
                p = POINT {
                    x: 300 + (120. * (time * 3.).cos()) as i32,
                    y: 220 + (70. * (time * 2.).sin()) as i32,
                }
            }
            self.b.update(dt, p.x as f32, p.y as f32, self.o);
            if self.oldclip != self.b.clip && self.sound.looping {
                self.sound.stop()
            }
            self.oldclip = self.b.clip;
            if let Some(cue) = self.b.audio.take() {
                if self.o.sound {
                    self.sound.cue(cue, self.o);
                }
            }
            if self.o.vol_react && self.vpoll.elapsed().as_millis() > 500 {
                self.vpoll = now;
                if self.sound.poll() {
                    self.b.force(15)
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
            self.image
                .draw(&self.b.pose, self.b.yaw, self.o.coat, self.o.bones, s);
            let anchor = project(V(0., 0., 41.8).yaw(self.b.yaw));
            let x = (self.b.x - (n as f32 * 0.5 + anchor.0 * s)).round() as i32;
            let y = (self.b.y - (n as f32 * 0.5 + 33.6 * s + anchor.1 * s)).round() as i32;
            self.frames += 1;
            if self.surf.present(self.h, &self.image.px, x, y) {
                self.ok_frames += 1
            }
            if (p.x, p.y, self.o.dot) != self.dprev {
                self.dprev = (p.x, p.y, self.o.dot);
                if self.o.dot == 0 {
                    ShowWindow(self.dot, SW_HIDE);
                } else {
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
                }
            }
            self.cadence(if self.b.clip == 6 {
                90
            } else if self.b.clip == 3 {
                42
            } else {
                ACTIVE_TICK_MS
            });
        }
        if self.testing {
            self.stats.push(mem());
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
        if f.usButtonFlags & 1 != 0 {
            self.b.click(8, p.x as f32, p.y as f32)
        }
        if f.usButtonFlags & 4 != 0 {
            self.b.click(9, p.x as f32, p.y as f32)
        }
        if f.usButtonFlags & 16 != 0 {
            self.b.click(10, p.x as f32, p.y as f32)
        }
        if f.usButtonFlags & 42 != 0 {
            self.b.release()
        }
        if f.usButtonFlags & 1024 != 0 && self.o.scroll {
            self.b.wheel(f.usButtonData as i16)
        }
        if self.timer > ACTIVE_TICK_MS && (m.lLastX != 0 || m.lLastY != 0 || f.usButtonFlags != 0) {
            self.cadence(ACTIVE_TICK_MS)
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
            10..=14 => self.o.coat = (id - 10) as usize,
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
            100..=116 => {
                if self.o.enabled {
                    self.b.force((id - 100) as usize);
                    self.cadence(ACTIVE_TICK_MS)
                }
            }
            _ => return,
        };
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
            with(|a| {
                if a.h == h {
                    a.tick()
                }
            });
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
            if lp as u32 == WM_RBUTTONUP || lp as u32 == WM_LBUTTONUP {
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
    if !bench.is_empty() && !["idle", "active", "pause", "smoke"].contains(&bench.as_str()) {
        return Err("无效测试模式".into());
    }
    let testing = !bench.is_empty();
    let mutex = if !testing {
        let mutex = CreateMutexW(
            null(),
            0,
            wide("Local\\YeYuWhite.CatCursor.Windows.v1").as_ptr(),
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
    let p = pt();
    let mut o = if testing {
        Options::default()
    } else {
        Options::load()
    };
    if testing {
        o.sound = false;
        o.enabled = bench != "pause"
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
    let raw_ok = RegisterRawInputDevices(&ri, 1, size_of::<RAWINPUTDEVICE>() as u32) != 0;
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
        sound: Sound::new(),
        oldclip: 0,
        last: Instant::now(),
        vpoll: Instant::now(),
        timer: 0,
        notify,
        icon,
        taskbar: RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()),
        inspect: Inspector::new(),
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
        raw_ok,
        testing,
    };
    a.show();
    if a.bench == "pause" {
        a.cadence(1000)
    }
    if args.iter().any(|a| a == "--inspector") {
        a.inspect.open()
    }
    APP.with(|s| *s.borrow_mut() = Some(a));
    let mut msg: MSG = zeroed();
    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
    let a = APP.with(|s| s.borrow_mut().take()).unwrap();
    KillTimer(h, 1);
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
    RegisterRawInputDevices(&rm, 1, size_of::<RAWINPUTDEVICE>() as u32);
    DestroyIcon(a.icon);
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
