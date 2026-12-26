//! Native Windows equivalent of upstream Mechanism & Sprites (light paper/amber layout).
use crate::{
    brain::{Brain, Options},
    desktop::{wide, with},
    render::Canvas,
    rig::*,
    ui::*,
};
use std::{
    f32::consts::{PI, TAU},
    mem::zeroed,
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
const WW: i32 = 740;
const HH: i32 = 695;
const DIR: [(i32, i32, &str, f32); 8] = [
    (0, 0, "NW", -3. * PI / 4.),
    (1, 0, "N", PI),
    (2, 0, "NE", 3. * PI / 4.),
    (0, 1, "W", -PI / 2.),
    (2, 1, "E", PI / 2.),
    (0, 2, "SW", -PI / 4.),
    (1, 2, "S", 0.),
    (2, 2, "SE", PI / 4.),
];
const CLIP_W: [[i32; 7]; 3] = [
    [47, 55, 48, 44, 74, 78, 59],
    [82, 86, 86, 90, 54, 0, 0],
    [106, 112, 64, 62, 54, 0, 0],
];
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
    page: usize,
    held: u8,
    mx: f32,
    my: f32,
    bx: f32,
    by: f32,
    vx: f32,
    vy: f32,
    brain: Brain,
    last: Instant,
    canvas: Canvas,
    cache: Vec<Vec<u32>>,
    cache_key: (usize, usize, usize),
    level: f32,
    backdrop: Option<Backdrop>,
    framebuffer: Option<Backdrop>,
    backdrop_key: [i32; 12],
}
impl Inspector {
    pub fn new() -> Self {
        Self {
            h: null_mut(),
            tab: 0,
            clip: 1,
            yaw: REST,
            phase: 0.,
            playing: true,
            speed: 2,
            bones: false,
            detail: false,
            page: 0,
            held: 0,
            mx: 340.,
            my: 315.,
            bx: 455.,
            by: 320.,
            vx: 0.,
            vy: 0.,
            brain: Brain::new(340., 315.),
            last: Instant::now(),
            canvas: Canvas::new(240),
            cache: vec![],
            cache_key: (usize::MAX, 0, 0),
            level: 0.65,
            backdrop: None,
            framebuffer: None,
            backdrop_key: [-1; 12],
        }
    }
    pub fn playground(&self) -> bool {
        self.tab == 2
    }
    pub unsafe fn open(&mut self) {
        if !self.h.is_null() {
            self.last = Instant::now();
            SetTimer(self.h, 5, 25, None);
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
            wide("Cat cursor · 机构与动态").as_ptr(),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            WW + 24,
            HH + 45,
            null_mut(),
            null_mut(),
            m,
            null(),
        );
        if !self.h.is_null() {
            let at = crate::desktop::pt();
            let mon = MonitorFromPoint(at, MONITOR_DEFAULTTONEAREST);
            let mut mi: MONITORINFO = zeroed();
            mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
            if GetMonitorInfoW(mon, &mut mi) != 0 {
                let dpi =
                    windows_sys::Win32::UI::HiDpi::GetDpiForWindow(self.h).max(96) as f32 / 96.;
                let workw = mi.rcWork.right - mi.rcWork.left;
                let workh = mi.rcWork.bottom - mi.rcWork.top;
                let scale = dpi
                    .min((workw - 30) as f32 / (WW + 24) as f32)
                    .min((workh - 35) as f32 / (HH + 45) as f32)
                    .max(0.55);
                let (w, h) = (
                    ((WW + 24) as f32 * scale) as i32,
                    ((HH + 45) as f32 * scale) as i32,
                );
                SetWindowPos(
                    self.h,
                    null_mut(),
                    mi.rcWork.left + (workw - w) / 2,
                    mi.rcWork.top + (workh - h) / 2,
                    w,
                    h,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
            SetTimer(self.h, 5, 25, None);
            ShowWindow(self.h, SW_SHOWNORMAL);
        }
    }
    fn tick(&mut self, o: Options) -> Option<(&'static str, f32)> {
        let dt = self.last.elapsed().as_secs_f32().min(0.10);
        self.last = Instant::now();
        if self.tab == 0 && self.playing {
            self.phase = (self.phase + dt * [0.25, 0.5, 1.][self.speed] / DUR[self.clip]).fract();
        }
        if self.tab == 2 {
            if self.held != 2 {
                self.bx += self.vx * dt;
                self.by += self.vy * dt;
                if self.bx < 112. || self.bx > 681. {
                    self.vx = -self.vx * 0.72;
                    self.bx = self.bx.clamp(112., 681.)
                }
                if self.by < 126. || self.by > 564. {
                    self.vy = -self.vy * 0.72;
                    self.by = self.by.clamp(126., 564.)
                }
                self.vx *= (-3.7 * dt).exp();
                self.vy *= (-3.7 * dt).exp();
            }
            let (x, y) = if self.held == 2 || self.vx.hypot(self.vy) > 12. {
                (self.bx, self.by)
            } else {
                (self.mx, self.my)
            };
            self.brain.set_companion_area(Some([96., 105., 709., 601.]));
            self.brain
                .update(dt, x.clamp(105., 680.), y.clamp(110., 570.), o);
            if let Some(c) = self.brain.audio.take() {
                return Some((c, self.brain.audio_pitch));
            }
        }
        None
    }
    fn clip_rows() -> Vec<(usize, i32, i32, i32)> {
        let mut v = vec![];
        let mut index = 0;
        for (row, widths) in CLIP_W.iter().enumerate() {
            let sum = widths.iter().filter(|&&w| w > 0).sum::<i32>()
                + (widths.iter().filter(|&&w| w > 0).count() as i32 - 1) * 7;
            let mut x = (WW - sum) / 2;
            for &w in widths.iter().filter(|&&w| w > 0) {
                v.push((index, x, 418 + row as i32 * 34, w));
                x += w + 7;
                index += 1
            }
        }
        v
    }
    fn header(&mut self, p: &mut Paint, o: Options) {
        p.fill(0, 0, WW, HH, GROUND);
        let mut ico = Canvas::new(60);
        p.cat(
            &mut ico, 3, 0.12, REST, o.coat, false, 18, 14, 39, 39, GROUND, o.soft,
        );
        p.text(56, 16, 130, 37, "Cat cursor", 17, true, INK, false);
        p.round(344, 20, 115, 28, 14, PAPER, Some(LINE));
        p.ellipse(355, 31, 7, 7, AMBER, None);
        p.text(
            368,
            20,
            87,
            28,
            [
                "Black cat",
                "Orange cat",
                "Tuxedo cat",
                "Snow cat",
                "Tabby cat",
                "Calico",
                "British blue",
                "Ragdoll",
            ][o.coat],
            11,
            true,
            INK,
            true,
        );
        p.round(468, 15, 254, 36, 18, DIM, None);
        for (i, s) in ["乐园", "动作图鉴", "骨架机构"].iter().enumerate() {
            let tab = 2 - i;
            let x = 471 + i as i32 * 83;
            if self.tab == tab {
                p.round(x, 18, 80, 30, 15, PAPER, None)
            }
            p.text(
                x,
                18,
                80,
                30,
                s,
                12,
                self.tab == tab,
                if self.tab == tab { INK } else { TEXT },
                true,
            );
        }
        p.line(0, 64, WW, 64, LINE, 1);
    }
    fn mechanism_static(&mut self, p: &mut Paint) {
        // The upstream light-gray 3/4 platform with eight direction markers.
        p.ellipse(268, 291, 204, 82, 0xdfdfdc, None);
        for i in 0..8 {
            let a = i as f32 * TAU / 8.;
            let (x, y) = (370 + (a.cos() * 91.) as i32, 332 + (a.sin() * 34.) as i32);
            let active = ((self.yaw - a + PI).rem_euclid(TAU) - PI).abs() < 0.45;
            p.ellipse(
                x - 4,
                y - 2,
                if active { 12 } else { 7 },
                if active { 5 } else { 3 },
                if active { AMBER } else { 0xbabab7 },
                None,
            );
        }
        for (i, x, y, w) in Self::clip_rows() {
            p.pill(x, y, w, 28, CLIPS[i], i == self.clip)
        }
        for (i, j, name, yaw) in DIR {
            let x = 84 + i * 42;
            let y = 548 + j * 38;
            let selected = ((self.yaw - yaw + PI).rem_euclid(TAU) - PI).abs() < 0.18;
            p.ellipse(x, y, 34, 32, if selected { AMBER } else { PAPER }, None);
            p.text(x, y, 34, 32, name, 10, true, INK, true);
        }
        p.ellipse(139, 599, 6, 6, 0x939390, None);
        for (i, s) in ["‹", if self.playing { "Ⅱ" } else { "▶" }, "›"]
            .iter()
            .enumerate()
        {
            p.ellipse(228 + i as i32 * 38, 549, 33, 33, PAPER, None);
            p.text(228 + i as i32 * 38, 549, 33, 33, s, 15, true, INK, true);
        }
        for (i, s) in ["0.25×", "0.5×", "1×"].iter().enumerate() {
            p.pill(228 + i as i32 * 72, 627, 64, 29, s, self.speed == i)
        }
        p.pill(
            557,
            627,
            140,
            29,
            if self.bones {
                "隐藏骨架"
            } else {
                "显示骨架"
            },
            self.bones,
        );
    }
    fn mechanism_dynamic(&mut self, p: &mut Paint, o: Options) {
        p.cat(
            &mut self.canvas,
            self.clip,
            self.phase,
            self.yaw,
            o.coat,
            self.bones,
            245,
            134,
            250,
            250,
            GROUND,
            o.soft,
        );
        let frame =
            ((self.phase * FRAMES[self.clip] as f32) as usize).min(FRAMES[self.clip] - 1) + 1;
        p.text(
            354,
            549,
            234,
            34,
            &format!("Frame {frame:02} / {}", FRAMES[self.clip]),
            13,
            true,
            TEXT,
            false,
        );
        p.slider(228, 603, 470, self.phase, false);
    }
    fn ensure_cache(&mut self, o: Options) {
        let key = (
            o.coat + if o.soft { 0 } else { crate::rig::COAT_COUNT },
            if self.detail { self.clip + 1 } else { 0 },
            self.page,
        );
        if self.cache_key == key {
            return;
        }
        self.cache_key = key;
        self.cache.clear();
        let mut c = Canvas::new(120);
        if self.detail {
            for i in self.page * 16..((self.page + 1) * 16).min(FRAMES[self.clip]) {
                c.draw_style(
                    &pose(self.clip, i as f32 / (FRAMES[self.clip] - 1) as f32, REST),
                    REST,
                    o.coat,
                    false,
                    0.84,
                    o.soft,
                );
                self.cache.push(c.px.clone());
            }
        } else {
            for i in self.page * 6..((self.page + 1) * 6).min(17) {
                for j in 0..4 {
                    c.draw_style(
                        &pose(i, j as f32 / 4., REST),
                        REST,
                        o.coat,
                        false,
                        0.76,
                        o.soft,
                    );
                    self.cache.push(c.px.clone());
                }
            }
        }
    }
    fn sprites(&mut self, p: &mut Paint, o: Options) {
        self.ensure_cache(o);
        if self.detail {
            p.text(
                24,
                78,
                360,
                37,
                &format!("{} · {}", CLIPS[self.clip], FRAMES[self.clip]),
                18,
                true,
                INK,
                false,
            );
            p.pill(552, 83, 158, 29, "全部动作", false);
            for (i, frame) in self.cache.iter().enumerate() {
                let x = 24 + (i % 4) as i32 * 176;
                let y = 130 + (i / 4) as i32 * 126;
                p.round(x, y, 162, 117, 14, PAPER, None);
                p.image(frame, 120, x + 28, y + 1, 106, 94, PAPER);
                p.text(
                    x,
                    y + 94,
                    162,
                    19,
                    &format!("#{:02}", self.page * 16 + i + 1),
                    11,
                    true,
                    TEXT,
                    true,
                );
            }
        } else {
            p.text(24, 78, 380, 37, "全部 17 段动画", 18, true, INK, false);
            p.text(
                445,
                80,
                270,
                33,
                "选择任意动作展开全部帧",
                11,
                false,
                TEXT,
                true,
            );
            for i in 0..self.cache.len() / 4 {
                let clip = self.page * 6 + i;
                let x = 24 + (i % 2) as i32 * 350;
                let y = 130 + (i / 2) as i32 * 165;
                p.round(x, y, 334, 152, 16, PAPER, None);
                p.text(x + 13, y + 8, 207, 24, CLIPS[clip], 14, true, INK, false);
                p.text(
                    x + 230,
                    y + 8,
                    90,
                    24,
                    &format!("{} frames", FRAMES[clip]),
                    11,
                    false,
                    TEXT,
                    true,
                );
                for j in 0..4 {
                    p.image(
                        &self.cache[i * 4 + j],
                        120,
                        x + 5 + j as i32 * 82,
                        y + 36,
                        80,
                        91,
                        PAPER,
                    );
                }
                p.text(
                    x + 13,
                    y + 123,
                    309,
                    20,
                    &format!("{} · 查看关键帧与完整动作", NAMES[clip]),
                    11,
                    false,
                    TEXT,
                    false,
                );
            }
        }
        let total = if self.detail {
            FRAMES[self.clip].div_ceil(16)
        } else {
            3
        };
        p.pill(24, 655, 76, 29, "‹ 上一页", false);
        p.text(
            112,
            655,
            510,
            29,
            &format!("{} / {}", self.page + 1, total),
            12,
            true,
            TEXT,
            true,
        );
        p.pill(636, 655, 76, 29, "下一页 ›", false);
    }
    fn playground_static(&mut self, p: &mut Paint) {
        p.round(22, 86, 696, 577, 20, PAPER, None);
        for y in (105..650).step_by(20) {
            for x in (43..708).step_by(20) {
                p.ellipse(x, y, 2, 2, 0xdfdfdc, None);
            }
        }
        p.round(38, 113, 48, 488, 24, GROUND, Some(LINE));
        p.round(57, 144, 8, 425, 4, DIM, None);
        p.text(40, 120, 44, 22, "♫", 16, true, INK, true);
        p.text(
            100,
            612,
            594,
            35,
            "移动光标、点击、拖毛线球、滚轮；左侧音量条仅模拟喵叫。",
            12,
            false,
            TEXT,
            true,
        );
    }
    fn playground_dynamic(&mut self, p: &mut Paint, o: Options) {
        let level = self.level;
        let knob = 567 - (level * 411.) as i32;
        p.round(57, 144, 8, 425, 4, DIM, None);
        p.round(57, knob, 8, (569 - knob).max(1), 4, AMBER, None);
        p.ellipse(47, knob - 10, 27, 25, PAPER, Some(LINE));
        p.text(40, 120, 44, 22, "♫", 16, true, INK, true);
        p.text(
            38,
            572,
            48,
            25,
            &format!("{}%", (level * 100.) as i32),
            10,
            true,
            TEXT,
            true,
        );
        let (x, y) = (self.bx as i32, self.by as i32);
        p.ellipse(x - 21, y + 15, 42, 11, 0xdedbd2, None);
        p.ellipse(x - 22, y - 22, 44, 44, AMBER, Some(0xc4932c));
        for k in -2..=2 {
            p.line(x - 16, y + k * 7, x + 15, y + 9 + k * 5, 0xc4932c, 1);
        }
        p.line(x + 20, y + 7, x + 35, y + 18, AMBER, 2);
        p.line(x + 35, y + 18, x + 50, y + 11, AMBER, 2);
        let anchor = project(V(0., 0., 41.8).yaw(self.brain.yaw));
        let scale = 0.78;
        let px = (self.brain.x - 75. - anchor.0 * scale) as i32;
        let py = (self.brain.y - 75. - (33.6 + anchor.1) * scale) as i32;
        self.canvas.draw_style(
            &self.brain.pose,
            self.brain.yaw,
            o.coat,
            false,
            self.canvas.n as f32 / 174. * scale,
            o.soft,
        );
        p.image(&self.canvas.px, self.canvas.n, px, py, 150, 150, PAPER);
        if self.held != 2 {
            p.ellipse(
                self.mx as i32 - 3,
                self.my as i32 - 3,
                6,
                6,
                INK,
                Some(PAPER),
            );
        }
    }
    fn clear_surfaces(&mut self) {
        self.backdrop = None;
        self.framebuffer = None;
        self.backdrop_key = [-1; 12];
    }
    unsafe fn paint(&mut self, dc: HDC, w: i32, h: i32, o: Options) {
        if w <= 0 || h <= 0 {
            return;
        }
        let dir = ((self.yaw / TAU * 8.).round() as i32).rem_euclid(8);
        let key = [
            w,
            h,
            self.tab as i32,
            self.clip as i32,
            o.coat as i32,
            o.soft as i32,
            self.bones as i32,
            self.playing as i32,
            self.speed as i32,
            self.detail as i32,
            self.page as i32,
            dir,
        ];
        let size_changed = self.backdrop.as_ref().is_none_or(|b| b.w != w || b.h != h);
        if size_changed {
            self.clear_surfaces();
            self.backdrop = Backdrop::new(dc, w, h);
            self.framebuffer = Backdrop::new(dc, w, h);
        }
        let Some(back) = self.backdrop.as_ref().map(|b| b.dc) else {
            return;
        };
        if key != self.backdrop_key {
            if let Some(mut p) = Paint::new(back, w, h, WW, HH) {
                self.header(&mut p, o);
                match self.tab {
                    0 => self.mechanism_static(&mut p),
                    1 => self.sprites(&mut p, o),
                    _ => self.playground_static(&mut p),
                }
                self.backdrop_key = key;
            } else {
                return;
            }
        }
        if self.tab == 1 {
            self.backdrop.as_ref().unwrap().blit(dc);
            return;
        }
        let Some(frame) = self.framebuffer.as_ref().map(|b| b.dc) else {
            return;
        };
        self.backdrop.as_ref().unwrap().blit(frame);
        if let Some(mut p) = Paint::borrowed(frame, w, h, WW, HH) {
            match self.tab {
                0 => self.mechanism_dynamic(&mut p, o),
                _ => self.playground_dynamic(&mut p, o),
            }
        }
        self.framebuffer.as_ref().unwrap().blit(dc);
    }
    fn turn_page(&mut self, delta: i32) {
        let max = if self.detail {
            FRAMES[self.clip].div_ceil(16)
        } else {
            3
        };
        self.page = (self.page as i32 + delta).clamp(0, max as i32 - 1) as usize
    }
    fn event(&mut self, m: u32, x: i32, y: i32) -> Option<u32> {
        let (xf, yf) = (x as f32, y as f32);
        if m == WM_LBUTTONDOWN {
            if hit(x, y, (344, 20, 115, 28)) {
                return Some(83);
            }
            if hit(x, y, (468, 15, 254, 36)) {
                self.tab = 2 - ((x - 468) / 83).clamp(0, 2) as usize;
                self.detail = false;
                self.page = 0;
                return None;
            }
            match self.tab {
                0 => {
                    for (i, x0, y0, w) in Self::clip_rows() {
                        if hit(x, y, (x0, y0, w, 28)) {
                            self.clip = i;
                            self.phase = 0.;
                            return None;
                        }
                    }
                    for (i, j, _, yaw) in DIR {
                        if hit(x, y, (84 + i * 42, 548 + j * 38, 34, 32)) {
                            self.yaw = yaw;
                            return None;
                        }
                    }
                    if hit(x, y, (228, 549, 33, 33)) {
                        self.phase = (self.phase - 1. / FRAMES[self.clip] as f32).rem_euclid(1.);
                        self.playing = false
                    } else if hit(x, y, (266, 549, 33, 33)) {
                        self.playing = !self.playing
                    } else if hit(x, y, (304, 549, 33, 33)) {
                        self.phase = (self.phase + 1. / FRAMES[self.clip] as f32).rem_euclid(1.);
                        self.playing = false
                    } else if hit(x, y, (226, 588, 474, 30)) {
                        self.held = 3;
                        self.playing = false;
                        self.phase = ((xf - 228.) / 470.).clamp(0., 0.99999)
                    } else if hit(x, y, (228, 627, 208, 29)) {
                        self.speed = ((x - 228) / 72).clamp(0, 2) as usize
                    } else if hit(x, y, (557, 627, 140, 29)) {
                        self.bones = !self.bones
                    } else if hit(x, y, (140, 82, 460, 310)) {
                        self.held = 1;
                    }
                }
                1 => {
                    if hit(x, y, (24, 655, 76, 29)) {
                        self.turn_page(-1)
                    } else if hit(x, y, (636, 655, 76, 29)) {
                        self.turn_page(1)
                    } else if self.detail {
                        if hit(x, y, (552, 83, 158, 29)) {
                            self.detail = false;
                            self.page = self.clip / 6
                        } else if hit(x, y, (24, 130, 700, 504)) {
                            let i = self.page * 16
                                + ((y - 130) / 126 * 4 + (x - 24) / 176).clamp(0, 15) as usize;
                            if i < FRAMES[self.clip] {
                                self.phase = i as f32 / FRAMES[self.clip] as f32;
                                self.playing = false;
                                self.tab = 0;
                            }
                        }
                    } else if hit(x, y, (24, 130, 700, 495)) {
                        let i = self.page * 6
                            + ((y - 130) / 165 * 2 + (x - 24) / 350).clamp(0, 5) as usize;
                        if i < 17 {
                            self.clip = i;
                            self.detail = true;
                            self.page = 0;
                        }
                    }
                }
                _ => {
                    if hit(x, y, (38, 113, 48, 488)) {
                        self.held = 4;
                        self.level = ((567. - yf) / 411.).clamp(0., 1.);
                        self.brain.volume(self.level, false);
                    } else if (xf - self.bx).hypot(yf - self.by) < 32. {
                        self.held = 2;
                        self.bx = xf;
                        self.by = yf;
                        self.vx = 0.;
                        self.vy = 0.;
                    } else {
                        self.brain.click(8, xf, yf);
                    }
                }
            }
        } else if m == WM_RBUTTONDOWN && self.tab == 2 {
            self.brain.click(9, xf, yf)
        } else if m == WM_MBUTTONDOWN && self.tab == 2 {
            self.brain.click(10, xf, yf)
        } else if m == WM_MOUSEMOVE {
            match self.held {
                1 => self.yaw += (xf - self.mx) * 0.018,
                2 => {
                    self.vx = (xf - self.bx) * 18.;
                    self.vy = (yf - self.by) * 18.;
                    self.bx = xf;
                    self.by = yf;
                }
                3 => self.phase = ((xf - 228.) / 470.).clamp(0., 0.99999),
                4 => {
                    self.level = ((567. - yf) / 411.).clamp(0., 1.);
                    self.brain.volume(self.level, false);
                }
                _ => (),
            }
        } else if m == WM_LBUTTONUP {
            self.held = 0;
            self.brain.release();
        }
        self.mx = xf;
        self.my = yf;
        None
    }
}
unsafe extern "system" fn wnd(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_ERASEBKGND => return 1,
        WM_DPICHANGED => {
            let r = &*(l as *const RECT);
            SetWindowPos(
                h,
                null_mut(),
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            return 0;
        }
        WM_CLOSE => {
            KillTimer(h, 5);
            with(|a| a.inspect.clear_surfaces());
            ShowWindow(h, SW_HIDE);
            return 0;
        }
        WM_TIMER => {
            if IsWindowVisible(h) != 0 && IsIconic(h) == 0 {
                with(|a| {
                    if let Some((c, p)) = a.inspect.tick(a.o) {
                        a.preview_sound(c, p);
                    }
                    if a.inspect.playground() || (a.inspect.tab == 0 && a.inspect.playing) {
                        InvalidateRect(h, null(), 0);
                    }
                });
            }
            return 0;
        }
        WM_PAINT | WM_PRINTCLIENT => {
            let mut p: PAINTSTRUCT = zeroed();
            let dc = if m == WM_PAINT {
                BeginPaint(h, &mut p)
            } else {
                w as HDC
            };
            let (w, hg) = client(h);
            with(|a| a.inspect.paint(dc, w, hg, a.o));
            if m == WM_PAINT {
                EndPaint(h, &p);
            }
            return 0;
        }
        WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_MOUSEMOVE => {
            let (x, y) = ui_point(h, l, WW, HH);
            if !with(|a| a.qa_instance).unwrap_or(true) {
                if m == WM_LBUTTONDOWN {
                    SetCapture(h);
                }
                if m == WM_LBUTTONUP {
                    ReleaseCapture();
                }
            }
            with(|a| {
                if let Some(id) = a.inspect.event(m, x, y) {
                    a.command(id);
                }
            });
            InvalidateRect(h, null(), 0);
            return 0;
        }
        WM_MOUSEWHEEL => {
            with(|a| {
                if a.inspect.tab == 2 {
                    a.inspect.brain.wheel((w >> 16) as i16)
                } else if a.inspect.tab == 1 {
                    a.inspect
                        .turn_page(if (w >> 16) as i16 > 0 { -1 } else { 1 })
                }
            });
            InvalidateRect(h, null(), 0);
            return 0;
        }
        WM_SETCURSOR => {
            if (l & 0xffff) == HTCLIENT as isize
                && with(|a| a.inspect.playground()).unwrap_or(false)
            {
                let q = crate::desktop::pt();
                let mut p = q;
                ScreenToClient(h, &mut p);
                let (w, hg) = client(h);
                let x = p.x * WW / w;
                let y = p.y * HH / hg;
                if hit(x, y, (95, 95, 608, 507)) {
                    SetCursor(null_mut());
                    return 1;
                }
            }
        }
        _ => (),
    }
    DefWindowProcW(h, m, w, l)
}
