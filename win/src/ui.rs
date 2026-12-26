//! Native GDI custom controls using the upstream CatTheme neutral paper/amber palette.
use crate::{desktop::wide, render::Canvas, rig::pose};
use std::{
    collections::BTreeMap,
    mem::{size_of, zeroed},
    ptr::null_mut,
};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*};
pub const GROUND: u32 = 0xeaeaea;
pub const PAPER: u32 = 0xf6f6f3;
pub const DIM: u32 = 0xdcdcd9;
pub const LINE: u32 = 0xd4d4d1;
pub const INK: u32 = 0x050505;
pub const TEXT: u32 = 0x4c4c4a;
pub const AMBER: u32 = 0xe9b53a;
fn col(c: u32) -> u32 {
    ((c & 255) << 16) | (c & 0xff00) | ((c >> 16) & 255)
}
pub struct Paint {
    dest: HDC,
    dc: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
    w: i32,
    h: i32,
    bw: i32,
    bh: i32,
    fonts: BTreeMap<(i32, bool), HFONT>,
    old_font: HGDIOBJ,
}
impl Paint {
    pub unsafe fn new(dest: HDC, w: i32, h: i32, lw: i32, lh: i32) -> Option<Self> {
        if w <= 0 || h <= 0 {
            return None;
        }
        let dc = CreateCompatibleDC(dest);
        if dc.is_null() {
            return None;
        }
        // Supersampled native UI only. Desktop pet rendering remains single-pass.
        let mul = if lw <= 350 { 2.0 } else { 1.5 };
        let bw = (w as f32 * mul).round() as i32;
        let bh = (h as f32 * mul).round() as i32;
        let bmp = CreateCompatibleBitmap(dest, bw, bh);
        if bmp.is_null() {
            DeleteDC(dc);
            return None;
        }
        let old = SelectObject(dc, bmp);
        let old_font = GetCurrentObject(dc, OBJ_FONT as u32);
        SetMapMode(dc, MM_ANISOTROPIC);
        SetWindowExtEx(dc, lw, lh, null_mut());
        SetViewportExtEx(dc, bw, bh, null_mut());
        SetStretchBltMode(dc, HALFTONE);
        Some(Self {
            dest,
            dc,
            bmp,
            old,
            w,
            h,
            bw,
            bh,
            fonts: BTreeMap::new(),
            old_font,
        })
    }
    pub fn fill(&self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        unsafe {
            let b = CreateSolidBrush(col(c));
            let r = RECT {
                left: x,
                top: y,
                right: x + w,
                bottom: y + h,
            };
            FillRect(self.dc, &r, b);
            DeleteObject(b);
        }
    }
    pub fn round(&self, x: i32, y: i32, w: i32, h: i32, r: i32, fill: u32, border: Option<u32>) {
        unsafe {
            let b = CreateSolidBrush(col(fill));
            let pen = border.map(|p| CreatePen(PS_SOLID, 1, col(p)));
            let p = pen.unwrap_or_else(|| GetStockObject(NULL_PEN) as HPEN);
            let oldb = SelectObject(self.dc, b);
            let oldp = SelectObject(self.dc, p);
            RoundRect(self.dc, x, y, x + w, y + h, r * 2, r * 2);
            SelectObject(self.dc, oldb);
            SelectObject(self.dc, oldp);
            DeleteObject(b);
            if let Some(p) = pen {
                DeleteObject(p);
            }
        }
    }
    pub fn ellipse(&self, x: i32, y: i32, w: i32, h: i32, fill: u32, border: Option<u32>) {
        unsafe {
            let b = CreateSolidBrush(col(fill));
            let pen = border.map(|p| CreatePen(PS_SOLID, 1, col(p)));
            let old = SelectObject(self.dc, b);
            let op = SelectObject(
                self.dc,
                pen.unwrap_or_else(|| GetStockObject(NULL_PEN) as HPEN),
            );
            Ellipse(self.dc, x, y, x + w, y + h);
            SelectObject(self.dc, old);
            SelectObject(self.dc, op);
            DeleteObject(b);
            if let Some(p) = pen {
                DeleteObject(p);
            }
        }
    }
    pub fn line(&self, x: i32, y: i32, x2: i32, y2: i32, c: u32, width: i32) {
        unsafe {
            let p = CreatePen(PS_SOLID, width, col(c));
            let old = SelectObject(self.dc, p);
            MoveToEx(self.dc, x, y, null_mut());
            LineTo(self.dc, x2, y2);
            SelectObject(self.dc, old);
            DeleteObject(p);
        }
    }
    pub fn text(
        &mut self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        s: &str,
        size: i32,
        bold: bool,
        c: u32,
        center: bool,
    ) {
        unsafe {
            let f = *self.fonts.entry((size, bold)).or_insert_with(|| {
                CreateFontW(
                    -size,
                    0,
                    0,
                    0,
                    if bold { 600 } else { 400 },
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET as u32,
                    0,
                    0,
                    ANTIALIASED_QUALITY as u32,
                    0,
                    wide("Microsoft YaHei UI").as_ptr(),
                )
            });
            if !f.is_null() {
                SelectObject(self.dc, f);
            }
            SetTextColor(self.dc, col(c));
            SetBkMode(self.dc, TRANSPARENT as i32);
            let mut r = RECT {
                left: x,
                top: y,
                right: x + w,
                bottom: y + h,
            };
            let text = wide(s);
            DrawTextW(
                self.dc,
                text.as_ptr(),
                (text.len() - 1) as i32,
                &mut r,
                DT_SINGLELINE
                    | DT_VCENTER
                    | DT_END_ELLIPSIS
                    | if center { DT_CENTER } else { DT_LEFT },
            );
        }
    }
    pub fn pill(&mut self, x: i32, y: i32, w: i32, h: i32, s: &str, selected: bool) {
        self.round(
            x,
            y,
            w,
            h,
            h / 2,
            if selected { AMBER } else { PAPER },
            None,
        );
        self.text(x + 3, y, w - 6, h, s, 12, selected, INK, true);
    }
    pub fn control(&mut self, x: i32, y: i32, w: i32, h: i32, s: &str, on: bool) {
        self.round(x, y, w, h, 9, GROUND, None);
        self.text(x + 9, y, w - 25, h, s, 12, true, INK, false);
        self.ellipse(
            x + w - 16,
            y + h / 2 - 4,
            8,
            8,
            if on { AMBER } else { 0xb3b3b0 },
            None,
        );
    }
    pub fn slider(&self, x: i32, y: i32, w: i32, t: f32, dots: bool) {
        let k = (w as f32 * t.clamp(0., 1.)) as i32;
        self.round(x, y - 2, w, 5, 3, LINE, None);
        if k > 0 {
            self.round(x, y - 2, k, 5, 3, 0x939390, None);
        }
        self.round(x + k - 8, y - 7, 16, 15, 7, 0xffffff, Some(0xdcdcd9));
        if dots {
            for i in 0..=10 {
                self.ellipse(x + i * w / 10 - 1, y + 8, 2, 2, 0xb7b7b2, None);
            }
        }
    }
    pub fn image(&self, pixels: &[u32], n: usize, x: i32, y: i32, w: i32, h: i32, _bg: u32) {
        unsafe {
            let mut b: BITMAPINFO = zeroed();
            b.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            b.bmiHeader.biWidth = n as i32;
            b.bmiHeader.biHeight = -(n as i32);
            b.bmiHeader.biPlanes = 1;
            b.bmiHeader.biBitCount = 32;
            let mem = CreateCompatibleDC(self.dc);
            let mut ptr = std::ptr::null_mut();
            let bmp = CreateDIBSection(mem, &b, DIB_RGB_COLORS, &mut ptr, null_mut(), 0);
            if !bmp.is_null() && !ptr.is_null() {
                std::ptr::copy_nonoverlapping(pixels.as_ptr(), ptr.cast::<u32>(), pixels.len());
                let old = SelectObject(mem, bmp);
                GdiAlphaBlend(
                    self.dc,
                    x,
                    y,
                    w,
                    h,
                    mem,
                    0,
                    0,
                    n as i32,
                    n as i32,
                    BLENDFUNCTION {
                        BlendOp: AC_SRC_OVER as u8,
                        BlendFlags: 0,
                        SourceConstantAlpha: 255,
                        AlphaFormat: AC_SRC_ALPHA as u8,
                    },
                );
                SelectObject(mem, old);
                DeleteObject(bmp);
            }
            DeleteDC(mem);
        }
    }
    pub fn cat(
        &self,
        canvas: &mut Canvas,
        clip: usize,
        t: f32,
        yaw: f32,
        coat: usize,
        bones: bool,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        bg: u32,
    ) {
        canvas.draw(
            &pose(clip, t, yaw),
            yaw,
            coat,
            bones,
            canvas.n as f32 / 142.,
        );
        self.image(&canvas.px, canvas.n, x, y, w, h, bg);
    }
}
impl Drop for Paint {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old_font);
            for f in self.fonts.values() {
                if !f.is_null() {
                    DeleteObject(*f);
                }
            }
            SetMapMode(self.dc, MM_TEXT);
            SetStretchBltMode(self.dest, HALFTONE);
            StretchBlt(
                self.dest, 0, 0, self.w, self.h, self.dc, 0, 0, self.bw, self.bh, SRCCOPY,
            );
            SelectObject(self.dc, self.old);
            DeleteObject(self.bmp);
            DeleteDC(self.dc);
        }
    }
}
pub unsafe fn client(h: HWND) -> (i32, i32) {
    let mut r: RECT = zeroed();
    GetClientRect(h, &mut r);
    (r.right.max(1), r.bottom.max(1))
}
pub unsafe fn ui_point(h: HWND, l: LPARAM, lw: i32, lh: i32) -> (i32, i32) {
    let (w, h) = client(h);
    (
        (l as u16 as i16) as i32 * lw / w,
        ((l as u32 >> 16) as u16 as i16) as i32 * lh / h,
    )
}
pub fn hit(x: i32, y: i32, r: (i32, i32, i32, i32)) -> bool {
    x >= r.0 && x < r.0 + r.2 && y >= r.1 && y < r.1 + r.3
}
