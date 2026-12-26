//! Upstream-style native settings popover: five coat portraits and direct controls.
use crate::{
    brain::Options,
    desktop::{pt, wide, with},
    render::Canvas,
    rig::REST,
    ui::*,
};
use std::{
    mem::{size_of, zeroed},
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::{Dwm::*, Gdi::*},
    System::LibraryLoader::GetModuleHandleW,
    UI::{
        Input::KeyboardAndMouse::{ReleaseCapture, SetCapture},
        WindowsAndMessaging::*,
    },
};
const WW: i32 = 342;
const HH: i32 = 678;
#[derive(Clone, Copy)]
enum Action {
    Command(u32),
    Size(f32),
    Volume(u8),
    SizeDone(f32),
    VolumeDone(u8),
    None,
}
pub struct Panel {
    pub h: HWND,
    held: u8,
    preview: Canvas,
    coats: Vec<Vec<u32>>,
}
impl Panel {
    pub fn new() -> Self {
        Self {
            h: null_mut(),
            held: 0,
            preview: Canvas::new(96),
            coats: vec![],
        }
    }
    pub unsafe fn toggle(&mut self) {
        if !self.h.is_null() && IsWindowVisible(self.h) != 0 {
            ShowWindow(self.h, SW_HIDE);
            return;
        }
        if self.h.is_null() {
            let c = wide("CatCursorRust.Settings");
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
                WS_EX_TOOLWINDOW,
                c.as_ptr(),
                wide("Cat Cursor · 设置").as_ptr(),
                WS_POPUP | WS_BORDER,
                0,
                0,
                WW,
                HH,
                null_mut(),
                null_mut(),
                m,
                null(),
            );
            if self.h.is_null() {
                return;
            }
            let round = 2u32;
            DwmSetWindowAttribute(
                self.h,
                33,
                (&round as *const u32).cast(),
                size_of::<u32>() as u32,
            );
        }
        let p = pt();
        let mon = MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST);
        let mut mi: MONITORINFO = zeroed();
        mi.cbSize = size_of::<MONITORINFO>() as u32;
        GetMonitorInfoW(mon, &mut mi);
        let dpi = windows_sys::Win32::UI::HiDpi::GetDpiForWindow(self.h).max(96) as f32 / 96.;
        let scale = dpi.min(((mi.rcWork.bottom - mi.rcWork.top - 14) as f32 / HH as f32).max(0.55));
        let (w, h) = ((WW as f32 * scale) as i32, (HH as f32 * scale) as i32);
        let x = (p.x - w + 18).clamp(mi.rcWork.left, (mi.rcWork.right - w).max(mi.rcWork.left));
        let y = (p.y - h - 14).clamp(mi.rcWork.top, (mi.rcWork.bottom - h).max(mi.rcWork.top));
        SetWindowPos(self.h, HWND_TOPMOST, x, y, w, h, SWP_SHOWWINDOW);
        SetForegroundWindow(self.h);
        InvalidateRect(self.h, null(), 0);
    }
    unsafe fn paint(&mut self, dc: HDC, w: i32, h: i32, o: Options) {
        let Some(mut p) = Paint::new(dc, w, h, WW, HH) else {
            return;
        };
        p.fill(0, 0, WW, HH, GROUND);
        if self.coats.is_empty() {
            for k in 0..5 {
                self.preview
                    .draw(&crate::rig::pose(3, 0.12, REST), REST, k, false, 0.82);
                self.coats.push(self.preview.px.clone());
            }
        }
        p.ellipse(14, 13, 39, 39, PAPER, Some(LINE));
        p.cat(
            &mut self.preview,
            if o.enabled { 0 } else { 6 },
            0.15,
            REST,
            o.coat,
            false,
            15,
            14,
            37,
            37,
            PAPER,
        );
        p.text(61, 14, 170, 22, "Cat cursor", 17, true, INK, false);
        p.ellipse(62, 41, 6, 6, if o.enabled { AMBER } else { TEXT }, None);
        p.text(
            73,
            35,
            162,
            20,
            if o.enabled {
                "桌面运行中"
            } else {
                "已暂停桌宠"
            },
            11,
            false,
            TEXT,
            false,
        );
        p.round(
            244,
            17,
            84,
            29,
            15,
            if o.enabled { PAPER } else { AMBER },
            Some(LINE),
        );
        p.text(
            246,
            17,
            80,
            29,
            if o.enabled {
                "Ⅱ  暂停"
            } else {
                "▶ 继续"
            },
            12,
            true,
            INK,
            true,
        );

        p.round(14, 63, 314, 102, 17, PAPER, None);
        p.text(25, 70, 100, 20, "毛色 · Coat", 11, true, TEXT, false);
        p.text(
            236,
            70,
            78,
            20,
            ["Black", "Orange", "Tuxedo", "Snow", "Tabby"][o.coat],
            11,
            true,
            INK,
            true,
        );
        for k in 0..5 {
            let x = 25 + k as i32 * 59;
            let sel = k == o.coat;
            p.ellipse(
                x + 3,
                92,
                44,
                44,
                GROUND,
                Some(if sel { AMBER } else { LINE }),
            );
            p.image(&self.coats[k], 96, x + 6, 95, 38, 38, GROUND);
            p.text(
                x - 2,
                138,
                55,
                18,
                ["黑猫", "橘猫", "燕尾服", "雪猫", "虎斑"][k],
                10,
                sel,
                INK,
                true,
            );
        }

        p.round(14, 177, 314, 143, 17, PAPER, None);
        p.text(26, 186, 98, 22, "大小 · Size", 12, true, INK, false);
        p.text(
            243,
            186,
            71,
            22,
            &format!("{:.0}%", o.size * 100.),
            12,
            true,
            TEXT,
            true,
        );
        p.slider(27, 217, 287, o.size - 0.6, true);
        p.line(27, 235, 315, 235, LINE, 1);
        p.round(
            25,
            247,
            143,
            28,
            14,
            if !o.companion { AMBER } else { GROUND },
            None,
        );
        p.text(25, 247, 143, 28, "↖ 跟随指针", 12, true, INK, true);
        p.round(
            176,
            247,
            139,
            28,
            14,
            if o.companion { AMBER } else { GROUND },
            None,
        );
        p.text(176, 247, 139, 28, "↖ 伙伴模式", 12, true, INK, true);
        p.text(25, 287, 100, 21, "目标标记", 11, true, TEXT, false);
        for (i, s) in ["关闭", "圆点", "激光"].iter().enumerate() {
            let x = 133 + i as i32 * 61;
            p.round(
                x,
                286,
                55,
                24,
                12,
                if o.dot == i as u8 { INK } else { GROUND },
                None,
            );
            p.text(
                x,
                286,
                55,
                24,
                s,
                10,
                true,
                if o.dot == i as u8 { PAPER } else { TEXT },
                true,
            )
        }

        p.round(14, 332, 314, 134, 17, PAPER, None);
        p.ellipse(26, 343, 32, 32, if o.sound { AMBER } else { DIM }, None);
        p.text(
            26,
            343,
            32,
            32,
            if o.sound { "♫" } else { "×" },
            18,
            true,
            INK,
            true,
        );
        p.slider(68, 359, 206, o.volume as f32 / 100., false);
        p.text(
            278,
            343,
            38,
            31,
            &format!("{}%", o.volume),
            11,
            true,
            TEXT,
            true,
        );
        for (i, (s, on)) in [
            ("音量喵叫", o.vol_react),
            ("摇晃互动", o.shake),
            ("滚轮翻滚", o.scroll),
            ("闲置打盹", o.nap),
        ]
        .iter()
        .enumerate()
        {
            p.control(
                25 + (i % 2) as i32 * 148,
                386 + (i / 2) as i32 * 36,
                141,
                29,
                s,
                *on,
            )
        }
        p.round(14, 478, 314, 104, 17, PAPER, None);
        p.text(
            25,
            485,
            250,
            20,
            "试试它的性格 · Try personality",
            11,
            true,
            TEXT,
            false,
        );
        for (i, s) in [
            "♫  喵叫",
            "♥  呼噜",
            "✦  转晕",
            "↔  伸展",
            "⟳  翻滚",
            "☾  睡觉",
        ]
        .iter()
        .enumerate()
        {
            let x = 25 + (i % 3) as i32 * 98;
            let y = 512 + (i / 3) as i32 * 32;
            p.round(x, y, 92, 27, 13, GROUND, None);
            p.text(x, y, 92, 27, s, 12, true, INK, true);
        }

        p.round(14, 592, 314, 40, 13, PAPER, None);
        p.text(24, 594, 66, 34, "帧率", 11, true, TEXT, false);
        for (i, hz) in [0, 60, 165, 300].iter().enumerate() {
            let x = 83 + i as i32 * 59;
            let cap = if *hz == 0 {
                "自动".to_string()
            } else {
                hz.to_string()
            };
            p.round(
                x,
                600,
                54,
                24,
                12,
                if o.fps == *hz { AMBER } else { GROUND },
                None,
            );
            p.text(x, 600, 54, 24, &cap, 11, true, INK, true);
        }
        p.round(14, 642, 246, 29, 15, INK, None);
        p.text(14, 642, 246, 29, "✦  机构与动作图鉴", 12, true, PAPER, true);
        p.round(268, 642, 60, 29, 15, PAPER, Some(LINE));
        p.text(268, 642, 60, 29, "退出", 12, true, TEXT, true);
    }
    fn event(&mut self, m: u32, x: i32, y: i32) -> Action {
        if m == WM_MOUSEMOVE {
            return match self.held {
                1 => Action::Size(0.6 + ((x - 27) as f32 / 287.).clamp(0., 1.)),
                2 => Action::Volume((((x - 68) as f32 / 206.).clamp(0., 1.) * 100.).round() as u8),
                _ => Action::None,
            };
        }
        if m == WM_LBUTTONUP {
            let held = std::mem::take(&mut self.held);
            return match held {
                1 => Action::SizeDone(0.6 + ((x - 27) as f32 / 287.).clamp(0., 1.)),
                2 => {
                    Action::VolumeDone((((x - 68) as f32 / 206.).clamp(0., 1.) * 100.).round() as u8)
                }
                _ => Action::None,
            };
        }
        if m != WM_LBUTTONDOWN {
            return Action::None;
        }
        if hit(x, y, (244, 17, 84, 29)) {
            return Action::Command(1);
        }
        if (90..158).contains(&y) {
            let i = ((x - 25) / 59).clamp(0, 4);
            return Action::Command(10 + i as u32);
        }
        if hit(x, y, (20, 207, 301, 23)) {
            self.held = 1;
            return Action::Size(0.6 + ((x - 27) as f32 / 287.).clamp(0., 1.));
        }
        if hit(x, y, (25, 247, 290, 29)) {
            return Action::Command(if x < 172 { 81 } else { 82 });
        }
        if hit(x, y, (133, 286, 183, 25)) {
            return Action::Command(41 + ((x - 133) / 61).clamp(0, 2) as u32);
        }
        if hit(x, y, (26, 343, 32, 32)) {
            return Action::Command(50);
        }
        if hit(x, y, (61, 345, 219, 28)) {
            self.held = 2;
            return Action::Volume((((x - 68) as f32 / 206.).clamp(0., 1.) * 100.).round() as u8);
        }
        if hit(x, y, (25, 386, 290, 65)) {
            let i = ((x - 25) / 148 + 2 * ((y - 386) / 36)).clamp(0, 3) as usize;
            return Action::Command([51, 53, 52, 54][i]);
        }
        if hit(x, y, (25, 511, 292, 60)) {
            let i = ((x - 25) / 98 + 3 * ((y - 511) / 32)).clamp(0, 5) as usize;
            return Action::Command([115, 113, 112, 114, 116, 106][i]);
        }
        if hit(x, y, (83, 600, 239, 24)) {
            return Action::Command([70, 72, 76, 79][((x - 83) / 59).clamp(0, 3) as usize]);
        }
        if hit(x, y, (14, 642, 246, 29)) {
            return Action::Command(2);
        }
        if hit(x, y, (268, 642, 60, 29)) {
            return Action::Command(3);
        }
        Action::None
    }
}
unsafe extern "system" fn wnd(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_ERASEBKGND => return 1,
        WM_CLOSE => {
            ShowWindow(h, SW_HIDE);
            return 0;
        }
        WM_ACTIVATE => {
            if w & 0xffff == 0 {
                ShowWindow(h, SW_HIDE);
            }
            return 0;
        }
        WM_KEYDOWN => {
            if w == 27 {
                ShowWindow(h, SW_HIDE);
                return 0;
            }
        }
        WM_PAINT | WM_PRINTCLIENT => {
            let mut ps: PAINTSTRUCT = zeroed();
            let dc = if m == WM_PAINT {
                BeginPaint(h, &mut ps)
            } else {
                w as HDC
            };
            let (w, hg) = client(h);
            with(|a| a.panel.paint(dc, w, hg, a.o));
            if m == WM_PAINT {
                EndPaint(h, &ps);
            }
            return 0;
        }
        WM_LBUTTONDOWN | WM_LBUTTONUP | WM_MOUSEMOVE => {
            let (x, y) = ui_point(h, l, WW, HH);
            if !with(|a| a.qa_instance).unwrap_or(true) {
                if m == WM_LBUTTONDOWN {
                    SetCapture(h);
                }
                if m == WM_LBUTTONUP {
                    ReleaseCapture();
                }
            }
            let changed = with(|a| {
                let action = a.panel.event(m, x, y);
                match action {
                    Action::Command(id) => {
                        a.command(id);
                        if id == 2 {
                            ShowWindow(h, SW_HIDE);
                        }
                    }
                    Action::Size(v) => a.o.size = v,
                    Action::Volume(v) => a.o.volume = v,
                    Action::SizeDone(v) => {
                        a.o.size = v;
                        if !a.testing {
                            a.o.save()
                        }
                    }
                    Action::VolumeDone(v) => {
                        a.o.volume = v;
                        if !a.testing {
                            a.o.save()
                        }
                    }
                    Action::None => (),
                }
                !matches!(action, Action::None)
            })
            .unwrap_or(false);
            if changed {
                InvalidateRect(h, null(), 0);
            }
            return 0;
        }
        _ => (),
    }
    DefWindowProcW(h, m, w, l)
}
