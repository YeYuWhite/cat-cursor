//! Native settings popover: explicit switches and a dedicated, visible desktop preview.
use crate::{
    brain::Options,
    desktop::{pt, wide, with},
    render::Canvas,
    rig::{COAT_COUNT, NAMES, REST},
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
const WW: i32 = 360;
const HH: i32 = 814;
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
    style: bool,
}
impl Panel {
    pub fn new() -> Self {
        Self {
            h: null_mut(),
            held: 0,
            preview: Canvas::new(96),
            coats: vec![],
            style: true,
        }
    }
    pub unsafe fn visible(&self) -> bool {
        !self.h.is_null() && IsWindowVisible(self.h) != 0
    }
    pub unsafe fn outside_anchor(&self, s: f32) -> Option<POINT> {
        if !self.visible() {
            return None;
        }
        let mut r: RECT = zeroed();
        if GetWindowRect(self.h, &mut r) == 0 {
            return None;
        }
        let mon = MonitorFromWindow(self.h, MONITOR_DEFAULTTONEAREST);
        let mut m: MONITORINFO = zeroed();
        m.cbSize = size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(mon, &mut m) == 0 {
            return None;
        }
        let g = (120. * s).ceil() as i32;
        let left = r.left - m.rcWork.left;
        let right = m.rcWork.right - r.right;
        // Keep the entire animation window clear of the popover and within current work area.
        let x = if left >= g * 2 || left >= right {
            r.left - g
        } else {
            r.right + g / 2
        };
        let minx = m.rcWork.left + g / 2;
        let maxx = (m.rcWork.right - g).max(minx);
        let miny = m.rcWork.top + g;
        let maxy = (m.rcWork.bottom - g / 2).max(miny);
        Some(POINT {
            x: x.clamp(minx, maxx),
            y: (r.top + (r.bottom - r.top) / 3).clamp(miny, maxy),
        })
    }
    pub unsafe fn toggle(&mut self) {
        if self.visible() {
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
    unsafe fn paint(
        &mut self,
        dc: HDC,
        w: i32,
        h: i32,
        o: Options,
        demo: Option<usize>,
        diag: &str,
    ) {
        let Some(mut p) = Paint::new(dc, w, h, WW, HH) else {
            return;
        };
        p.fill(0, 0, WW, HH, GROUND);
        if self.coats.is_empty() || self.style != o.soft {
            self.style = o.soft;
            self.coats.clear();
            for k in 0..COAT_COUNT {
                self.preview.draw_style(
                    &crate::rig::pose(3, 0.12, REST),
                    REST,
                    k,
                    false,
                    0.84,
                    o.soft,
                );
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
            o.soft,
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
            258,
            17,
            88,
            29,
            15,
            if o.enabled { PAPER } else { AMBER },
            Some(LINE),
        );
        p.text(
            260,
            17,
            84,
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

        p.round(14, 63, 332, 184, 17, PAPER, None);
        p.text(26, 69, 150, 20, "毛色 · Coat", 11, true, TEXT, false);
        let labels = [
            "黑猫",
            "橘猫",
            "燕尾服",
            "雪猫",
            "虎斑",
            "三花",
            "英短",
            "布偶",
        ];
        p.text(256, 69, 78, 20, labels[o.coat], 12, true, INK, true);
        for k in 0..COAT_COUNT {
            let x = 31 + (k % 4) as i32 * 77;
            let y = 89 + (k / 4) as i32 * 57;
            let sel = k == o.coat;
            p.ellipse(
                x + 15,
                y,
                43,
                43,
                GROUND,
                Some(if sel { AMBER } else { LINE }),
            );
            p.image(&self.coats[k], 96, x + 17, y + 2, 39, 39, GROUND);
            p.text(x, y + 42, 75, 15, labels[k], 10, sel, INK, true);
        }
        p.text(25, 210, 70, 26, "外观", 11, true, TEXT, false);
        for (x, w, label, on) in [
            (97, 110, "柔和立体", o.soft),
            (214, 117, "经典贴纸", !o.soft),
        ] {
            p.round(x, 210, w, 27, 13, if on { AMBER } else { GROUND }, None);
            p.text(x, 210, w, 27, label, 12, true, INK, true)
        }

        p.round(14, 258, 332, 142, 17, PAPER, None);
        p.text(26, 267, 98, 22, "大小 · Size", 12, true, INK, false);
        p.text(
            258,
            267,
            71,
            22,
            &format!("{:.0}%", o.size * 100.),
            12,
            true,
            TEXT,
            true,
        );
        p.slider(27, 298, 305, o.size - 0.6, true);
        p.line(27, 316, 333, 316, LINE, 1);
        p.round(
            25,
            328,
            151,
            28,
            14,
            if !o.companion { AMBER } else { GROUND },
            None,
        );
        p.text(25, 328, 151, 28, "↖ 跟随指针", 12, true, INK, true);
        p.round(
            184,
            328,
            149,
            28,
            14,
            if o.companion { AMBER } else { GROUND },
            None,
        );
        p.text(184, 328, 149, 28, "↖ 伙伴模式", 12, true, INK, true);
        p.text(25, 367, 110, 21, "目标标记", 11, true, TEXT, false);
        for (i, s) in ["关闭", "圆点", "激光"].iter().enumerate() {
            let x = 143 + i as i32 * 63;
            p.round(
                x,
                366,
                57,
                24,
                12,
                if o.dot == i as u8 { INK } else { GROUND },
                None,
            );
            p.text(
                x,
                366,
                57,
                24,
                s,
                10,
                true,
                if o.dot == i as u8 { PAPER } else { TEXT },
                true,
            )
        }

        p.round(14, 411, 332, 157, 17, PAPER, None);
        p.control(
            25,
            420,
            145,
            30,
            if o.sound {
                "猫声：开"
            } else {
                "猫声：关"
            },
            o.sound,
        );
        p.slider(181, 435, 111, o.volume as f32 / 100., false);
        p.text(
            299,
            420,
            36,
            30,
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
                25 + (i % 2) as i32 * 158,
                458 + (i / 2) as i32 * 33,
                151,
                29,
                s,
                *on,
            )
        }
        let active = o.active_interactions();
        p.text(
            25,
            528,
            169,
            29,
            if active == 0 {
                "互动全部关闭"
            } else {
                "开启互动后才会响应"
            },
            11,
            active == 0,
            if active == 0 { 0xa54a37 } else { TEXT },
            false,
        );
        p.round(
            203,
            528,
            130,
            27,
            13,
            if active < 5 { AMBER } else { GROUND },
            None,
        );
        p.text(203, 528, 130, 27, "恢复默认互动", 11, true, INK, true);

        p.round(14, 579, 332, 106, 17, PAPER, None);
        let label = demo
            .map(|c| format!("正在浮窗旁播放 · {}", NAMES[c]))
            .unwrap_or_else(|| "点击在浮窗旁播放动作".to_string());
        p.text(25, 585, 303, 22, &label, 11, true, TEXT, false);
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
            let x = 25 + (i % 3) as i32 * 105;
            let y = 613 + (i / 3) as i32 * 32;
            let selected = demo == Some([15, 13, 12, 14, 16, 6][i]);
            p.round(
                x,
                y,
                99,
                27,
                13,
                if selected { AMBER } else { GROUND },
                None,
            );
            p.text(x, y, 99, 27, s, 12, true, INK, true);
        }

        p.round(14, 696, 332, 40, 13, PAPER, None);
        p.text(25, 698, 66, 34, "帧率", 11, true, TEXT, false);
        for (i, hz) in [0, 60, 165, 300].iter().enumerate() {
            let x = 85 + i as i32 * 62;
            let cap = if *hz == 0 {
                "自动".to_string()
            } else {
                hz.to_string()
            };
            p.round(
                x,
                704,
                57,
                24,
                12,
                if o.fps == *hz { AMBER } else { GROUND },
                None,
            );
            p.text(x, 704, 57, 24, &cap, 11, true, INK, true);
        }
        p.text(17, 740, 213, 27, diag, 10, false, TEXT, false);
        p.round(233, 740, 112, 25, 12, PAPER, Some(LINE));
        p.text(
            233,
            740,
            112,
            25,
            "20秒诊断（仅计数）",
            10,
            true,
            TEXT,
            true,
        );
        p.round(14, 777, 260, 29, 15, INK, None);
        p.text(14, 777, 260, 29, "✦  机构与动作图鉴", 12, true, PAPER, true);
        p.round(282, 777, 64, 29, 15, PAPER, Some(LINE));
        p.text(282, 777, 64, 29, "退出", 12, true, TEXT, true);
    }
    fn event(&mut self, m: u32, x: i32, y: i32) -> Action {
        let size = || 0.6 + ((x - 27) as f32 / 305.).clamp(0., 1.);
        let vol = || (((x - 181) as f32 / 111.).clamp(0., 1.) * 100.).round() as u8;
        if m == WM_MOUSEMOVE {
            return match self.held {
                1 => Action::Size(size()),
                2 => Action::Volume(vol()),
                _ => Action::None,
            };
        }
        if m == WM_LBUTTONUP {
            return match std::mem::take(&mut self.held) {
                1 => Action::SizeDone(size()),
                2 => Action::VolumeDone(vol()),
                _ => Action::None,
            };
        }
        if m != WM_LBUTTONDOWN {
            return Action::None;
        }
        if hit(x, y, (258, 17, 88, 29)) {
            return Action::Command(1);
        }
        if hit(x, y, (31, 89, 308, 113)) {
            let i = ((y - 89) / 57 * 4 + (x - 31) / 77).clamp(0, 7);
            return Action::Command(10 + i as u32);
        }
        if hit(x, y, (97, 210, 234, 27)) {
            return Action::Command(if x < 211 { 87 } else { 88 });
        }
        if hit(x, y, (20, 288, 320, 25)) {
            self.held = 1;
            return Action::Size(size());
        }
        if hit(x, y, (25, 328, 308, 29)) {
            return Action::Command(if x < 180 { 81 } else { 82 });
        }
        if hit(x, y, (143, 366, 190, 25)) {
            return Action::Command(41 + ((x - 143) / 63).clamp(0, 2) as u32);
        }
        if hit(x, y, (25, 420, 145, 30)) {
            return Action::Command(50);
        }
        if hit(x, y, (176, 420, 121, 30)) {
            self.held = 2;
            return Action::Volume(vol());
        }
        if hit(x, y, (25, 458, 309, 62)) {
            let i = ((x - 25) / 158 + 2 * ((y - 458) / 33)).clamp(0, 3) as usize;
            return Action::Command([51, 53, 52, 54][i]);
        }
        if hit(x, y, (203, 528, 130, 27)) {
            return Action::Command(84);
        }
        if hit(x, y, (25, 613, 310, 59)) {
            let i = ((x - 25) / 105 + 3 * ((y - 613) / 32)).clamp(0, 5) as usize;
            return Action::Command([115, 113, 112, 114, 116, 106][i]);
        }
        if hit(x, y, (85, 704, 247, 24)) {
            return Action::Command([70, 72, 76, 79][((x - 85) / 62).clamp(0, 3) as usize]);
        }
        if hit(x, y, (233, 740, 112, 25)) {
            return Action::Command(86);
        }
        if hit(x, y, (14, 777, 260, 29)) {
            return Action::Command(2);
        }
        if hit(x, y, (282, 777, 64, 29)) {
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
            with(|a| {
                let demo = a.demo_clip();
                let diag = a.diag_label();
                a.panel.paint(dc, w, hg, a.o, demo, &diag)
            });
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
                let act = a.panel.event(m, x, y);
                match act {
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
                !matches!(act, Action::None)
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
