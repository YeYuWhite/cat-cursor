use crate::{
    brain::{Brain, Options},
    desktop::{wide, with},
    render::Canvas,
    rig::*,
};
use std::{
    f32::consts::TAU,
    mem::{size_of, zeroed},
    ptr::{null, null_mut},
    time::Instant,
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::LibraryLoader::GetModuleHandleW,
    UI::{
        Input::KeyboardAndMouse::{ReleaseCapture, SetCapture},
        WindowsAndMessaging::*,
    },
};
pub struct Inspector {
    pub h: HWND,
    tab: usize,
    clip: usize,
    yaw: f32,
    phase: f32,
    playing: bool,
    speed: usize,
    bones: bool,
    detail: bool,
    held: u8,
    mx: f32,
    my: f32,
    bx: f32,
    by: f32,
    vx: f32,
    vy: f32,
    brain: Brain,
    last: Instant,
    cache: Vec<Vec<u32>>,
    cache_key: usize,
    level: f32,
}
impl Inspector {
    pub fn new() -> Self {
        Self {
            h: null_mut(),
            tab: 0,
            clip: 0,
            yaw: REST,
            phase: 0.,
            playing: true,
            speed: 2,
            bones: false,
            detail: false,
            held: 0,
            mx: 310.,
            my: 190.,
            bx: 360.,
            by: 200.,
            vx: 0.,
            vy: 0.,
            brain: Brain::new(280., 270.),
            last: Instant::now(),
            cache: vec![],
            cache_key: usize::MAX,
            level: 0.6,
        }
    }
    pub unsafe fn open(&mut self) {
        if !self.h.is_null() {
            SetTimer(self.h, 5, 50, None);
            ShowWindow(self.h, SW_SHOW);
            SetForegroundWindow(self.h);
            return;
        }
        let c = wide("CatCursorRust.Inspector");
        let m = GetModuleHandleW(null());
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wnd),
            hInstance: m,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            lpszClassName: c.as_ptr(),
            ..zeroed()
        };
        RegisterClassW(&wc);
        self.h = CreateWindowExW(
            0,
            c.as_ptr(),
            wide("Cat Cursor · 机构与动作").as_ptr(),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            680,
            555,
            null_mut(),
            null_mut(),
            m,
            null(),
        );
        if !self.h.is_null() {
            SetTimer(self.h, 5, 50, None);
            ShowWindow(self.h, SW_SHOWNORMAL);
        }
    }
    fn tick(&mut self, o: Options) {
        let dt = self.last.elapsed().as_secs_f32().min(0.1);
        self.last = Instant::now();
        if self.tab == 0 && self.playing {
            self.phase = (self.phase + dt * [0.25, 0.5, 1.][self.speed] / DUR[self.clip]).fract()
        }
        if self.tab == 2 {
            if self.held != 2 {
                self.vy += 740. * dt;
                self.bx += self.vx * dt;
                self.by += self.vy * dt;
                if self.by > 345. {
                    self.by = 345.;
                    self.vy = -self.vy * 0.52;
                    self.vx *= 0.96;
                }
                if self.bx < 18. || self.bx > 536. {
                    self.vx *= -0.75;
                    self.bx = self.bx.clamp(18., 536.);
                }
                self.by = self.by.clamp(58., 345.)
            }
            let (t, u) = if self.held == 2 || self.vx.abs() > 10. {
                (self.bx, self.by)
            } else {
                (self.mx, self.my)
            };
            self.brain
                .update(dt, t.clamp(30., 540.), u.clamp(100., 342.), o)
        }
    }
    unsafe fn paint(&mut self, dc: HDC, w: i32, h: i32, o: Options) {
        if w <= 0 || h <= 0 {
            return;
        }
        let mem = CreateCompatibleDC(dc);
        let bmp = CreateCompatibleBitmap(dc, w, h);
        let old = SelectObject(mem, bmp);
        SetMapMode(mem, MM_ANISOTROPIC);
        SetWindowExtEx(mem, 620, 450, null_mut());
        SetViewportExtEx(mem, w, h, null_mut());
        let font = CreateFontW(
            -14,
            0,
            0,
            0,
            FW_NORMAL as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET as u32,
            0,
            0,
            CLEARTYPE_QUALITY as u32,
            0,
            wide("Microsoft YaHei UI").as_ptr(),
        );
        let old_font = if font.is_null() {
            null_mut()
        } else {
            SelectObject(mem, font)
        };
        let bg = 0x291e1a;
        rect(mem, 0, 0, 620, 450, bg);
        let fg = 0xe6e9ed;
        let muted = 0xb3a99a;
        for (i, name) in ["骨架机构", "动作图鉴", "毛线球乐园"].iter().enumerate() {
            button(mem, 16 + i as i32 * 197, 12, 190, name, self.tab == i)
        }
        match self.tab {
            0 => {
                label(mem, 18, 55, "MECHANISM  /  360°", muted);
                let mut c = Canvas::new(244);
                c.draw(
                    &pose(self.clip, self.phase, self.yaw),
                    self.yaw,
                    o.coat,
                    self.bones,
                    2.,
                );
                image(mem, &c.px, 244, 187, 69, 238, 238, bg);
                label(mem, 16, 85, "拖动模型旋转", fg);
                label(mem, 16, 110, "点击下方横条逐帧查看", muted);
                for i in 0..8 {
                    button(
                        mem,
                        17 + i * 73,
                        281,
                        68,
                        &format!("{}°", i * 45),
                        (self.yaw / (TAU / 8.) - i as f32)
                            .rem_euclid(8.)
                            .min((i as f32 - self.yaw / (TAU / 8.)).rem_euclid(8.))
                            < 0.08,
                    )
                }
                button(mem, 15, 327, 68, "◀ 前项", false);
                button(mem, 535, 327, 68, "后项 ▶", false);
                label(
                    mem,
                    104,
                    332,
                    &format!(
                        "{} / {}     {}   {}",
                        self.clip + 1,
                        17,
                        NAMES[self.clip],
                        CLIPS[self.clip]
                    ),
                    fg,
                );
                rect(mem, 25, 377, 594, 383, 0x6a5a4d);
                let x = 25 + (568. * self.phase) as i32;
                rect(mem, x - 3, 371, x + 3, 390, 0x50c5f5);
                button(
                    mem,
                    16,
                    402,
                    122,
                    if self.playing {
                        "暂停播放"
                    } else {
                        "继续播放"
                    },
                    self.playing,
                );
                button(
                    mem,
                    148,
                    402,
                    154,
                    &format!("速度 ×{}", [0.25, 0.5, 1.][self.speed]),
                    false,
                );
                button(mem, 315, 402, 156, "显示关节骨架", self.bones);
                label(
                    mem,
                    491,
                    410,
                    &format!(
                        "帧 {} / {}",
                        1 + (self.phase * (FRAMES[self.clip] - 1) as f32) as usize,
                        FRAMES[self.clip]
                    ),
                    muted,
                );
            }
            1 => {
                let count = if self.detail { FRAMES[self.clip] } else { 17 };
                label(
                    mem,
                    16,
                    56,
                    if self.detail {
                        "← 动作总览   /   点击某一帧进入机构"
                    } else {
                        "SPRITE SHEET  /  选择动作查看每一帧"
                    },
                    fg,
                );
                let key = o.coat * 100 + if self.detail { self.clip + 1 } else { 0 };
                if key != self.cache_key {
                    self.cache_key = key;
                    self.cache.clear();
                    for i in 0..count {
                        let c = if self.detail { self.clip } else { i };
                        let t = if self.detail {
                            i as f32 / (count - 1) as f32
                        } else {
                            0.38
                        };
                        let mut im = Canvas::new(62);
                        im.draw(&pose(c, t, REST), REST, o.coat, false, 0.53);
                        self.cache.push(im.px);
                    }
                }
                let (cols, rh) = if self.detail { (8, 54) } else { (5, 89) };
                for i in 0..count {
                    let cw = 595 / cols;
                    let x = 12 + (i as i32 % cols) * cw;
                    let y = 79 + (i as i32 / cols) * rh;
                    rect(mem, x + 2, y, x + cw - 4, y + rh - 4, 0x342723);
                    let s = rh - 20;
                    image(mem, &self.cache[i], 62, x + (cw - s) / 2, y, s, s, 0x342723);
                    label(
                        mem,
                        x + 6,
                        y + s,
                        &if self.detail {
                            format!("#{}", i + 1)
                        } else {
                            NAMES[i].to_owned()
                        },
                        fg,
                    );
                }
            }
            _ => {
                label(
                    mem,
                    16,
                    56,
                    "PLAYGROUND  /  拖拽毛线球、滚动鼠标或调整右侧音量",
                    fg,
                );
                rect(mem, 14, 353, 558, 356, 0x68544d);
                let mut c = Canvas::new(116);
                c.draw(&self.brain.pose, self.brain.yaw, o.coat, false, 0.8);
                image(
                    mem,
                    &c.px,
                    c.n,
                    self.brain.x as i32 - 58,
                    self.brain.y as i32 - 85,
                    116,
                    116,
                    bg,
                );
                let x = self.bx as i32;
                let y = self.by as i32;
                let b = CreateSolidBrush(0x756add);
                let oldb = SelectObject(mem, b);
                Ellipse(mem, x - 14, y - 14, x + 14, y + 14);
                SelectObject(mem, oldb);
                DeleteObject(b);
                for i in -1..=1 {
                    MoveToEx(mem, x - 9, y + i * 4 - 4, null_mut());
                    LineTo(mem, x + 9, y + i * 4 + 4);
                }
                rect(mem, 571, 92, 592, 345, 0x6a5c50);
                rect(
                    mem,
                    571,
                    345 - (252. * self.level) as i32,
                    592,
                    345,
                    0x50c5f5,
                );
                label(
                    mem,
                    20,
                    390,
                    "点击猫咪拍爪；鼠标滚轮翻滚。音量条仅用于乐园，不改系统音量。",
                    muted,
                );
            }
        }
        SetMapMode(mem, MM_TEXT);
        BitBlt(dc, 0, 0, w, h, mem, 0, 0, SRCCOPY);
        if !font.is_null() {
            SelectObject(mem, old_font);
            DeleteObject(font);
        }
        SelectObject(mem, old);
        DeleteObject(bmp);
        DeleteDC(mem);
    }
    fn event(&mut self, msg: u32, x: f32, y: f32) {
        if msg == WM_LBUTTONDOWN {
            if y < 50. {
                self.tab = ((x - 16.) / 197.).floor().clamp(0., 2.) as usize;
                self.detail = false;
                self.cache_key = usize::MAX;
                return;
            }
            match self.tab {
                0 => {
                    if (281. ..315.).contains(&y) {
                        self.yaw = ((x - 17.) / 73.).floor().clamp(0., 7.) * TAU / 8.;
                    } else if (327. ..360.).contains(&y) {
                        if x < 90. {
                            self.clip = (self.clip + 16) % 17
                        } else if x > 530. {
                            self.clip = (self.clip + 1) % 17
                        }
                        self.phase = 0.;
                    } else if (365. ..397.).contains(&y) {
                        self.held = 3;
                        self.playing = false;
                        self.phase = ((x - 25.) / 568.).clamp(0., 0.99999);
                    } else if y >= 400. {
                        if x < 140. {
                            self.playing = !self.playing
                        } else if x < 307. {
                            self.speed = (self.speed + 1) % 3
                        } else if x < 475. {
                            self.bones = !self.bones
                        }
                    } else {
                        self.held = 1;
                    }
                }
                1 => {
                    if y < 79. {
                        self.detail = false;
                    } else {
                        let (cols, rh) = if self.detail { (8, 54.) } else { (5, 89.) };
                        let i = ((y - 79.) / rh) as usize * cols
                            + ((x - 12.).max(0.) / (595 / cols) as f32) as usize;
                        if self.detail {
                            if i < FRAMES[self.clip] {
                                self.phase = i as f32 / (FRAMES[self.clip] - 1) as f32;
                                self.playing = false;
                                self.tab = 0;
                            }
                        } else if i < 17 {
                            self.clip = i;
                            self.detail = true;
                        }
                    }
                }
                _ => {
                    if x > 560. {
                        self.held = 4;
                        self.level = ((345. - y) / 252.).clamp(0., 1.);
                        self.brain.force(15)
                    } else if (x - self.bx).hypot(y - self.by) < 32. {
                        self.held = 2;
                        self.bx = x;
                        self.by = y;
                        self.vx = 0.;
                        self.vy = 0.
                    } else {
                        self.brain.click(8, x, y)
                    }
                }
            }
        }
        if msg == WM_MOUSEMOVE {
            match self.held {
                1 => self.yaw += (x - self.mx) * 0.018,
                2 => {
                    self.vx = ((x - self.mx) * 15.).clamp(-570., 570.);
                    self.vy = ((y - self.my) * 15.).clamp(-570., 570.);
                    self.bx = x.clamp(18., 536.);
                    self.by = y.clamp(58., 345.)
                }
                3 => self.phase = ((x - 25.) / 568.).clamp(0., 0.99999),
                4 => self.level = ((345. - y) / 252.).clamp(0., 1.),
                _ => (),
            }
        }
        self.mx = x;
        self.my = y;
        if msg == WM_LBUTTONUP {
            self.held = 0;
            self.brain.release()
        }
    }
}
unsafe fn rect(dc: HDC, l: i32, t: i32, r: i32, b: i32, col: u32) {
    let br = CreateSolidBrush(col);
    FillRect(
        dc,
        &RECT {
            left: l,
            top: t,
            right: r,
            bottom: b,
        },
        br,
    );
    DeleteObject(br);
}
unsafe fn label(dc: HDC, x: i32, y: i32, s: &str, c: u32) {
    SetTextColor(dc, c);
    SetBkMode(dc, TRANSPARENT as i32);
    let w = wide(s);
    TextOutW(dc, x, y, w.as_ptr(), w.len() as i32 - 1);
}
unsafe fn button(dc: HDC, x: i32, y: i32, w: i32, s: &str, b: bool) {
    rect(dc, x, y, x + w, y + 32, if b { 0x4f3c2d } else { 0x392d27 });
    label(dc, x + 8, y + 7, s, if b { 0x65c9f5 } else { 0xcad3dc });
}
unsafe fn image(dc: HDC, p: &[u32], n: usize, x: i32, y: i32, w: i32, h: i32, bg: u32) {
    let rgb = ((bg & 255) << 16) | (bg & 0xff00) | ((bg >> 16) & 255);
    let p: Vec<u32> = p
        .iter()
        .map(|&v| {
            let a = 255 - (v >> 24);
            let f =
                |i: u32| (((v >> i) & 255) + (((rgb >> i) & 255) * a + 127) / 255).min(255) << i;
            f(0) | f(8) | f(16)
        })
        .collect();
    let mut b: BITMAPINFO = zeroed();
    b.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    b.bmiHeader.biWidth = n as i32;
    b.bmiHeader.biHeight = -(n as i32);
    b.bmiHeader.biPlanes = 1;
    b.bmiHeader.biBitCount = 32;
    StretchDIBits(
        dc,
        x,
        y,
        w,
        h,
        0,
        0,
        n as i32,
        n as i32,
        p.as_ptr().cast(),
        &b,
        DIB_RGB_COLORS,
        SRCCOPY,
    );
}
unsafe extern "system" fn wnd(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_ERASEBKGND => return 1,
        WM_CLOSE => {
            KillTimer(h, 5);
            ShowWindow(h, SW_HIDE);
            return 0;
        }
        WM_TIMER => {
            if IsWindowVisible(h) != 0 && !IsIconic(h).eq(&1) {
                with(|a| {
                    a.inspect.tick(a.o);
                    if a.inspect.tab != 1 {
                        InvalidateRect(h, null(), 0);
                    }
                });
            }
            return 0;
        }
        WM_PRINTCLIENT => {
            let dc = w as HDC;
            if dc.is_null() {
                return 0;
            }
            let mut r = zeroed();
            GetClientRect(h, &mut r);
            with(|a| a.inspect.paint(dc, r.right, r.bottom, a.o));
            return 0;
        }
        WM_PAINT => {
            let mut p: PAINTSTRUCT = zeroed();
            let dc = BeginPaint(h, &mut p);
            let mut r = zeroed();
            GetClientRect(h, &mut r);
            let old = SelectObject(dc, GetStockObject(DEFAULT_GUI_FONT));
            with(|a| a.inspect.paint(dc, r.right, r.bottom, a.o));
            SelectObject(dc, old);
            EndPaint(h, &p);
            return 0;
        }
        WM_LBUTTONDOWN | WM_LBUTTONUP | WM_MOUSEMOVE => {
            let mut r = zeroed();
            GetClientRect(h, &mut r);
            let x = ((l as u32 & 0xffff) as i16) as f32 * 620. / r.right.max(1) as f32;
            let y = (((l as u32) >> 16) as i16) as f32 * 450. / r.bottom.max(1) as f32;
            if m == WM_LBUTTONDOWN {
                SetCapture(h);
            }
            if m == WM_LBUTTONUP {
                ReleaseCapture();
            }
            with(|a| a.inspect.event(m, x, y));
            InvalidateRect(h, null(), 0);
            return 0;
        }
        WM_MOUSEWHEEL => {
            with(|a| {
                if a.inspect.tab == 2 {
                    a.inspect.brain.wheel((w >> 16) as i16)
                }
            });
            return 0;
        }
        _ => (),
    }
    DefWindowProcW(h, m, w, l)
}
