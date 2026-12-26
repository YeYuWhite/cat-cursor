//! Software rasterizer. Projects a continuously articulated rig; no sprite atlas, no GPU context.
use crate::rig::*;
use std::f32::consts::TAU;
pub struct Canvas {
    pub n: usize,
    pub px: Vec<u32>,
    d: Vec<f32>,
    z: Vec<f32>,
    part: Vec<u8>,
    near_part: Vec<u8>,
    near_z: Vec<f32>,
    head_dist: Vec<f32>,
    ear_dist: Vec<f32>,
    body_dist: Vec<f32>,
    limb_dist: Vec<f32>,
    tail_dist: Vec<f32>,
    soft: bool,
    s: f32,
    cx: f32,
    cy: f32,
}
// World-space material bases are fixed for the duration of a frame.
struct MaterialFrame {
    fwd: V,
    side: V,
    up: V,
    head: [V; 3],
    segments: [(V, f32); 12],
    mid_depth: f32,
}
impl MaterialFrame {
    fn new(r: &Rig) -> Self {
        let fwd = (r.chest - r.pelvis).norm();
        Self {
            fwd: fwd * (1. / 26.),
            side: V(fwd.2, 0., -fwd.0).norm() * (1. / 18.),
            up: (V(0., 1., 0.) - fwd * fwd.1).norm() * (1. / 18.),
            head: std::array::from_fn(|j| {
                r.ax[j] * (1. / (r.ax[j].dot(r.ax[j]).max(0.001) * [26., 20., 21.5][j]))
            }),
            segments: std::array::from_fn(|j| {
                let v = r.tail[j + 1] - r.tail[j];
                (v, 1. / v.dot(v).max(0.001))
            }),
            mid_depth: project(r.mid).2,
        }
    }
}
fn rgba(c: u32, a: f32) -> u32 {
    let a = a.clamp(0., 1.);
    let f = |i: u32| ((((c >> i) & 255) as f32 * a + 0.5) as u32) << i;
    ((255. * a + 0.5) as u32) << 24 | f(16) | f(8) | f(0)
}
fn over(src: u32, dst: u32) -> u32 {
    let inv = 255 - (src >> 24);
    let f = |i: u32| ((((src >> i) & 255) + (((dst >> i) & 255) * inv + 127) / 255).min(255)) << i;
    f(24) | f(16) | f(8) | f(0)
}
impl Canvas {
    pub fn new(n: usize) -> Self {
        Self {
            n,
            px: vec![0; n * n],
            d: vec![10.; n * n],
            z: vec![-1000.; n * n],
            part: vec![0; n * n],
            near_part: vec![255; n * n],
            near_z: vec![0.; n * n],
            head_dist: vec![999.; n * n],
            ear_dist: vec![999.; n * n],
            body_dist: vec![999.; n * n],
            limb_dist: vec![999.; n * n],
            tail_dist: vec![999.; n * n],
            soft: true,
            s: 1.,
            cx: 0.,
            cy: 0.,
        }
    }
    fn scr(&self, v: V) -> V {
        let v = project(v);
        V(self.cx + v.0 * self.s, self.cy + v.1 * self.s, v.2 * self.s)
    }
    fn rect(&self, x1: f32, y1: f32, x2: f32, y2: f32) -> (usize, usize, usize, usize) {
        let f = |v: f32| v.clamp(0., self.n as f32) as usize;
        (
            f(x1.floor()),
            f(y1.floor()),
            f(x2.ceil() + 1.),
            f(y2.ceil() + 1.),
        )
    }
    fn blob(&mut self, c: V, axes: [V; 3], id: u8) {
        let c = self.scr(c);
        let a = axes.map(|v| project(v) * self.s);
        let cov = |f: fn(V) -> f32, g: fn(V) -> f32| a.iter().map(|&v| f(v) * g(v)).sum::<f32>();
        let x = |v: V| v.0;
        let y = |v: V| v.1;
        let z = |v: V| v.2;
        let (xx, xy, yy, xz, yz, zz) = (
            cov(x, x),
            cov(x, y),
            cov(y, y),
            cov(x, z),
            cov(y, z),
            cov(z, z),
        );
        let det = (xx * yy - xy * xy).max(0.0001);
        let (m, k, l) = (yy / det, -xy / det, xx / det);
        let (bx, by) = (m * xz + k * yz, k * xz + l * yz);
        let zd = (zz - xz * bx - yz * by).max(0.).sqrt();
        let rx = xx.sqrt();
        let ry = yy.sqrt();
        let pad = 4. * self.s + 1.;
        let (x0, y0, x1, y1) = self.rect(
            c.0 - rx - pad,
            c.1 - ry - pad,
            c.0 + rx + pad,
            c.1 + ry + pad,
        );
        let rr = rx.min(ry).max(0.25);
        let group = match id {
            0 => &mut self.body_dist,
            1..=4 => &mut self.limb_dist,
            5 => &mut self.tail_dist,
            6 => &mut self.head_dist,
            _ => &mut self.ear_dist,
        };
        for j in y0..y1 {
            let v = j as f32 + 0.5 - c.1;
            for i in x0..x1 {
                let u = i as f32 + 0.5 - c.0;
                let q = (u * u * m + 2. * u * v * k + v * v * l).max(0.);
                let d = (q.sqrt() - 1.) * rr;
                let n = j * self.n + i;
                group[n] = group[n].min(d);
                if d < self.d[n] {
                    self.d[n] = d;
                    // The smooth union can fill pixels just outside all original ellipsoids.
                    // Give those pixels the actual closest curved surface material rather
                    // than the torso's fallback (which produced white specks on dark ears/tails).
                    if q > 1. && self.part[n] == 255 {
                        self.near_part[n] = id;
                        let inv = q.sqrt().recip();
                        self.near_z[n] = c.2 + (bx * u + by * v) * inv;
                    }
                }
                if q <= 1. {
                    let dep = c.2 + bx * u + by * v + zd * (1. - q).sqrt();
                    if dep > self.z[n] {
                        self.z[n] = dep;
                        self.part[n] = id;
                    }
                }
            }
        }
    }
    fn ball(&mut self, v: V, r: f32, id: u8) {
        self.blob(v, [V(r, 0., 0.), V(0., r, 0.), V(0., 0., r)], id)
    }
    fn stroke(&mut self, a: V, b: V, r: f32, color: u32, opacity: f32, depth: bool) {
        let pad = r + 1.;
        let (x0, y0, x1, y1) = self.rect(
            a.0.min(b.0) - pad,
            a.1.min(b.1) - pad,
            a.0.max(b.0) + pad,
            a.1.max(b.1) + pad,
        );
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let inv = 1. / (dx * dx + dy * dy).max(0.001);
        for y in y0..y1 {
            for x in x0..x1 {
                let (u, v) = (x as f32 + 0.5 - a.0, y as f32 + 0.5 - a.1);
                let t = ((u * dx + v * dy) * inv).clamp(0., 1.);
                let n = y * self.n + x;
                if depth && (self.part[n] != 6 || self.z[n] > a.2 + (b.2 - a.2) * t + 2. * self.s) {
                    continue;
                }
                let d = (u - t * dx).hypot(v - t * dy);
                let al = (r + 0.5 - d).clamp(0., 1.) * opacity;
                if al > 0. {
                    self.px[n] = over(rgba(color, al), self.px[n])
                }
            }
        }
    }
    fn band(
        &mut self,
        center: V,
        tangent: V,
        up_hint: V,
        radius: f32,
        arc: f32,
        width: f32,
        color: u32,
        id: u8,
    ) {
        let t = tangent.norm();
        let up = (up_hint - t * up_hint.dot(t)).norm();
        let other = t.cross(up);
        if up.len() < 0.1 {
            return;
        }
        let mut last = None;
        for i in 0..=18 {
            let a = arc * (2. * i as f32 / 18. - 1.);
            let n = up * a.cos() + other * a.sin();
            if project(n).2 < 0.03 {
                last = None;
                continue;
            }
            let q = self.scr(center + n * radius);
            if let Some(l) = last {
                self.part_stroke(l, q, width * self.s, color, id, 4. * self.s)
            }
            last = Some(q);
        }
    }
    fn part_stroke(&mut self, a: V, b: V, r: f32, c: u32, id: u8, bias: f32) {
        let (x0, y0, x1, y1) = self.rect(
            a.0.min(b.0) - r - 1.,
            a.1.min(b.1) - r - 1.,
            a.0.max(b.0) + r + 1.,
            a.1.max(b.1) + r + 1.,
        );
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let den = (dx * dx + dy * dy).max(0.001);
        for y in y0..y1 {
            for x in x0..x1 {
                let i = y * self.n + x;
                if self.part[i] != id {
                    continue;
                }
                let (u, v) = (x as f32 + 0.5 - a.0, y as f32 + 0.5 - a.1);
                let t = ((u * dx + v * dy) / den).clamp(0., 1.);
                if self.z[i] > a.2 + (b.2 - a.2) * t + bias {
                    continue;
                }
                let d = (u - t * dx).hypot(v - t * dy);
                let al = (r + 0.5 - d).clamp(0., 1.);
                if al > 0. {
                    self.px[i] = over(rgba(c, al), self.px[i]);
                }
            }
        }
    }
    /// Small anti-aliased closed sticker shape, used by depth-aware comic effects.
    fn sticker(&mut self, pts: &[V], color: u32, opacity: f32, outline: f32, back: bool) {
        if pts.len() < 3 || opacity <= 0.01 {
            return;
        }
        let minx = pts.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
        let maxx = pts.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max);
        let miny = pts.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
        let maxy = pts.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
        let (x0, y0, x1, y1) = self.rect(
            minx - outline - 1.,
            miny - outline - 1.,
            maxx + outline + 1.,
            maxy + outline + 1.,
        );
        for y in y0..y1 {
            for x in x0..x1 {
                let i = y * self.n + x;
                if back && self.d[i] <= 3.2 * self.s {
                    continue;
                }
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let mut inside = false;
                let mut dist = f32::INFINITY;
                for j in 0..pts.len() {
                    let a = pts[j];
                    let b = pts[(j + 1) % pts.len()];
                    if (a.1 > py) != (b.1 > py) && px < (b.0 - a.0) * (py - a.1) / (b.1 - a.1) + a.0
                    {
                        inside = !inside
                    }
                    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                    let t = ((px - a.0) * dx + (py - a.1) * dy) / (dx * dx + dy * dy).max(0.001);
                    let t = t.clamp(0., 1.);
                    dist = dist.min((px - a.0 - t * dx).hypot(py - a.1 - t * dy));
                }
                let d = if inside { -dist } else { dist };
                let a = (outline + 0.5 - d).clamp(0., 1.) * opacity;
                if a > 0. {
                    self.px[i] = over(rgba(0xf6f6f3, a), self.px[i]);
                    let b = (0.5 - d).clamp(0., 1.) * opacity;
                    self.px[i] = over(rgba(color, b), self.px[i]);
                }
            }
        }
    }
    fn face_fill(&mut self, r: &Rig, az: f32, el: f32, coords: &[(f32, f32)], color: u32) {
        let n = V(az.sin() * el.cos(), el.sin(), az.cos() * el.cos());
        let map = |v: V| {
            v * (1. / ((v.0 / 26.).powi(2) + (v.1 / 20.).powi(2) + (v.2 / 21.5).powi(2)).sqrt())
        };
        let b = map(n);
        let normal = V(b.0 / 676., b.1 / 400., b.2 / 462.25).norm();
        let h = V(normal.2, 0., -normal.0).norm();
        let v = normal.cross(h);
        let mut pts = vec![];
        for &(x, y) in coords {
            let k = map(b + h * x + v * y);
            let nn = r.ax[0] * (k.0 / 676.) + r.ax[1] * (k.1 / 400.) + r.ax[2] * (k.2 / 462.25);
            if project(nn).2 > 0.001 {
                pts.push(self.scr(r.hp(k.0, k.1, k.2)));
            }
        }
        if pts.len() < 3 {
            return;
        }
        let (x0, y0, x1, y1) = self.rect(
            pts.iter().map(|p| p.0).fold(f32::INFINITY, f32::min) - 1.,
            pts.iter().map(|p| p.1).fold(f32::INFINITY, f32::min) - 1.,
            pts.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max) + 1.,
            pts.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max) + 1.,
        );
        for y in y0..y1 {
            for x in x0..x1 {
                let index = y * self.n + x;
                if self.part[index] != 6 {
                    continue;
                }
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let mut inside = false;
                let mut dist = f32::INFINITY;
                for i in 0..pts.len() {
                    let a = pts[i];
                    let b = pts[(i + 1) % pts.len()];
                    if (a.1 > py) != (b.1 > py) && px < (b.0 - a.0) * (py - a.1) / (b.1 - a.1) + a.0
                    {
                        inside = !inside;
                    }
                    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                    let t = ((px - a.0) * dx + (py - a.1) * dy) / (dx * dx + dy * dy).max(0.001);
                    let t = t.clamp(0., 1.);
                    dist = dist.min((px - a.0 - dx * t).hypot(py - a.1 - dy * t));
                }
                let a = (0.5 - if inside { -dist } else { dist }).clamp(0., 1.);
                if a > 0. {
                    self.px[index] = over(rgba(color, a), self.px[index]);
                }
            }
        }
    }
    fn decal(&mut self, r: &Rig, a: f32, e: f32, pts: &[(f32, f32)], w: f32, c: u32) {
        let n = V(a.sin() * e.cos(), e.sin(), a.cos() * e.cos());
        let map = |v: V| {
            let mult =
                1. / ((v.0 / 26.).powi(2) + (v.1 / 20.).powi(2) + (v.2 / 21.5).powi(2)).sqrt();
            v * mult
        };
        let b = map(n);
        let normal = V(b.0 / 676., b.1 / 400., b.2 / (21.5 * 21.5)).norm();
        let h = V(normal.2, 0., -normal.0).norm();
        let v = normal.cross(h);
        let mut prev = None;
        for &(i, j) in pts {
            let k = map(b + h * i + v * j);
            let nn =
                r.ax[0] * (k.0 / 676.) + r.ax[1] * (k.1 / 400.) + r.ax[2] * (k.2 / (21.5 * 21.5));
            if project(nn).2 <= 0.001 {
                prev = None;
                continue;
            }
            let p = self.scr(r.hp(k.0, k.1, k.2));
            if let Some(l) = prev {
                self.stroke(l, p, w * self.s, c, 1., true)
            }
            prev = Some(p)
        }
    }
    fn mix_color(a: u32, b: u32, t: f32) -> u32 {
        let t = t.clamp(0., 1.);
        let f = |i: u32| {
            let aa = ((a >> i) & 255) as f32;
            let bb = ((b >> i) & 255) as f32;
            ((aa + (bb - aa) * t + 0.5) as u32) << i
        };
        f(16) | f(8) | f(0)
    }
    fn patch(x: f32, y: f32, cx: f32, cy: f32, rx: f32, ry: f32) -> f32 {
        let u = (x - cx) / rx;
        let v = (y - cy) / ry;
        let d = u * u + v * v + 0.09 * (x * 9. + y * 4.).sin() + 0.065 * (y * 12. - x * 5.).sin();
        1. - smooth(0.73, 1.24, d)
    }
    fn soft_fur(&self, r: &Rig, m: &MaterialFrame, i: usize, coat: usize, id: u8) -> u32 {
        let n = self.n;
        let sx = (i % n) as f32 + 0.5;
        let sy = (i / n) as f32 + 0.5;
        let depth = if self.part[i] != 255 {
            self.z[i] / self.s
        } else if self.near_part[i] != 255 {
            self.near_z[i] / self.s
        } else {
            m.mid_depth
        };
        let (x, v) = ((sx - self.cx) / self.s, (sy - self.cy) / self.s);
        let w = V(
            x,
            depth * 0.3746066 - v * 0.9271839,
            depth * 0.9271839 + v * 0.3746066,
        );
        let local = w - r.mid;
        let head_part = matches!(id, 6..=8);
        let height = if head_part { 0. } else { local.dot(m.up) };
        let (head_x, head_y, head_z) = if head_part {
            let q = w - r.head;
            (q.dot(m.head[0]), q.dot(m.head[1]), q.dot(m.head[2]))
        } else {
            (0., 0., 0.)
        };
        let mut base = PALETTES[coat][0];
        if coat == 5 {
            let cream = 0xffefd8;
            let amber = 0xeaa06b;
            let cocoa = 0x594a47;
            if id >= 6 && id <= 8 {
                let orange = Self::patch(head_x, head_y, 0.62, 0.36, 0.88, 1.10)
                    .max(Self::patch(head_x, head_y, -0.65, 0.62, 0.57, 0.75))
                    * smooth(-0.88, -0.10, head_z);
                let dark = Self::patch(head_x, head_y, -0.62, 0.82, 0.42, 0.57).max(
                    Self::patch(head_z, head_y, -0.79, 0.44, 0.45, 0.62)
                        * smooth(0.1, 0.85, -head_x),
                );
                let (orange, dark) = if id == 7 {
                    (
                        orange.max(smooth(0.43, 1.15, head_y)),
                        dark.max(smooth(1.05, 1.68, head_y) * 0.82),
                    )
                } else if id == 8 {
                    (orange, dark.max(smooth(0.70, 1.48, head_y)))
                } else {
                    (orange, dark)
                };
                base = Self::mix_color(Self::mix_color(cream, amber, orange), cocoa, dark);
            } else if id == 5 {
                let mut best = f32::INFINITY;
                let mut pos = 0.;
                for j in 0..12 {
                    let (d, inv) = m.segments[j];
                    let off = w - r.tail[j];
                    let t = (off.dot(d) * inv).clamp(0., 1.);
                    let e = off - d * t;
                    let q = e.dot(e);
                    if q < best {
                        best = q;
                        pos = (j as f32 + t) / 12.;
                    }
                }
                base = Self::mix_color(
                    Self::mix_color(cream, amber, smooth(0.18, 0.38, pos)),
                    cocoa,
                    smooth(0.70, 0.88, pos),
                );
            } else {
                let (along, lateral) = (local.dot(m.fwd), local.dot(m.side));
                let noise = 0.08 * (along * 11. + lateral * 7. + height * 3.).sin();
                let blob = |u: f32,
                            v: f32,
                            h: f32,
                            cu: f32,
                            cv: f32,
                            ch: f32,
                            ru: f32,
                            rv: f32,
                            rh: f32| {
                    let q = ((u - cu) / ru).powi(2)
                        + ((v - cv) / rv).powi(2)
                        + ((h - ch) / rh).powi(2)
                        + noise;
                    1. - smooth(0.77, 1.23, q)
                };
                let orange = blob(along, lateral, height, 0.03, 0.72, 0.05, 0.56, 0.87, 0.93).max(
                    blob(along, lateral, height, 0.58, -0.63, 0.14, 0.55, 0.88, 0.94),
                );
                let saddle = blob(along, lateral, height, -0.42, 0.12, 0.67, 0.78, 1.02, 0.70);
                base = Self::mix_color(Self::mix_color(cream, amber, orange), cocoa, saddle);
                if matches!(id, 1..=4) {
                    base = Self::mix_color(base, cream, 1. - smooth(4., 14., w.1));
                }
            }
        }
        if coat == 7 {
            let point = 0x89736e;
            if id >= 6 && id <= 8 {
                let mask =
                    Self::patch(head_x, head_y, 0., 0.04, 0.83, 0.92) * smooth(0.06, 0.76, head_z);
                let dark = if id >= 7 {
                    mask.max(smooth(0.38, 1.28, head_y))
                } else {
                    mask
                };
                base = Self::mix_color(0xf4eadc, point, dark);
            } else if id == 5 {
                base = Self::mix_color(0xd2bfb1, 0x786362, smooth(-0.2, 0.7, height));
            } else if matches!(id, 1..=4) {
                base = Self::mix_color(0xf4eadc, point, 1. - smooth(3., 16., w.1));
            } else {
                base = Self::mix_color(0xf4eadc, 0xc6b5aa, 0.25 * smooth(-0.1, 0.8, height));
            }
        }
        if self.soft && coat >= 5 && matches!(id, 7 | 8) {
            let side = if id == 7 { 1. } else { -1. };
            let inner = Self::patch(head_x, head_y, side * 0.75, 1.32, 0.28, 0.51)
                * smooth(-0.25, 0.25, head_z);
            base = Self::mix_color(
                base,
                if coat == 6 { 0xa79cae } else { 0xd5a08a },
                inner * 0.62,
            );
        }
        if !self.soft {
            return base;
        }
        // One smooth, rig-attached warm diffuse gradient across fur, rather than a hard plastic specular.
        let high = if matches!(id, 6..=8) {
            (head_y + 1.) * 0.42
        } else {
            (height + 1.) * 0.38
        };
        let light = (0.45 + high * 0.46 - (local.0 / 70.) * 0.18
            + 0.08 * (depth / 50.).clamp(-1., 1.))
        .clamp(0., 1.);
        if coat == 0 {
            return Self::mix_color(0x080a0e, 0x2d2e35, light * 0.85);
        }
        let shadow = Self::mix_color(base, 0x76575a, 0.15 * (1. - light));
        Self::mix_color(shadow, 0xfff8ea, 0.14 * light)
    }
    pub fn draw(&mut self, p: &Pose, yaw: f32, coat: usize, bones: bool, scale: f32) {
        self.draw_style(p, yaw, coat, bones, scale, true)
    }
    pub fn draw_style(
        &mut self,
        p: &Pose,
        yaw: f32,
        coat: usize,
        bones: bool,
        scale: f32,
        soft: bool,
    ) {
        self.soft = soft;
        let coat = coat.min(COAT_COUNT - 1);
        let n = self.n;
        self.px.fill(0);
        self.d.fill(999.);
        self.z.fill(-1000.);
        self.part.fill(255);
        self.near_part.fill(255);
        self.head_dist.fill(999.);
        self.ear_dist.fill(999.);
        self.body_dist.fill(999.);
        self.limb_dist.fill(999.);
        self.tail_dist.fill(999.);
        self.s = scale;
        self.cx = n as f32 * 0.5;
        self.cy = n as f32 * 0.5 + 33.6 * scale;
        let mut r = Rig::solve(p, yaw);
        if coat == 6 || coat == 7 {
            let sx = if coat == 6 { 1.11 } else { 1.06 };
            let sy = if coat == 6 { 1.045 } else { 1.015 };
            let sz = if coat == 6 { 1.06 } else { 1.025 };
            let axes = r.ax.map(|v| v.norm());
            for ear in &mut r.ears {
                for q in ear.iter_mut() {
                    let v = *q - r.head;
                    *q = r.head
                        + axes[0] * (v.dot(axes[0]) * sx)
                        + axes[1] * (v.dot(axes[1]) * sy)
                        + axes[2] * (v.dot(axes[2]) * sz);
                }
                if coat == 6 {
                    ear[1] = ear[0].mix(ear[2], 0.5).mix(ear[1], 0.77);
                }
            }
            r.ax[0] = r.ax[0] * sx;
            r.ax[1] = r.ax[1] * sy;
            r.ax[2] = r.ax[2] * sz;
        }
        let slim = if self.soft { 0.89 } else { 1. };

        let pal = PALETTES[coat];
        let sh = self.scr(V(r.mid.0 + 3., 0., r.mid.2));
        let rx = 23. * scale * p[59].max(0.5);
        let ry = 6. * scale;
        let (x0, y0, x1, y1) = self.rect(sh.0 - rx, sh.1 - ry, sh.0 + rx, sh.1 + ry);
        for y in y0..y1 {
            for x in x0..x1 {
                let d = ((x as f32 - sh.0) / rx).powi(2) + ((y as f32 - sh.1) / ry).powi(2);
                self.px[y * n + x] = rgba(0x282522, 0.21 * p[58] * (1. - d).clamp(0., 1.).powi(2))
            }
        }
        for i in 0..=14 {
            let t = i as f32 / 14.;
            self.ball(
                V::quad(r.pelvis, r.mid, r.chest, t),
                (14.7 + r.up * (4. - 2. * t)) * slim,
                0,
            )
        }
        for i in 1..=8 {
            let t = i as f32 / 8.;
            self.ball(
                r.chest.mix(r.head, t),
                (14.6 - 4. * t) * if self.soft { 0.88 } else { 1. },
                0,
            )
        }
        for (i, l) in r.leg.iter().enumerate() {
            let ctrl = l[1] * 1.7 - (l[0] + l[2]) * 0.35;
            for j in 0..=10 {
                let t = j as f32 / 10.;
                let rr = if i < 2 { 7.4 } else { 8.6 + 3.4 * r.up };
                self.ball(
                    V::quad(l[0], ctrl, l[2], t),
                    (rr + (5.1 - rr) * t) * if self.soft { 0.93 } else { 1. },
                    i as u8 + 1,
                )
            }
            if self.soft {
                for j in 0..=4 {
                    let t = j as f32 / 4.;
                    self.ball(l[2].mix(l[3], t), 4.8 - 0.55 * t, i as u8 + 1);
                }
            } else {
                self.ball(l[3], 5.05, i as u8 + 1)
            }
        }
        for j in 0..=36 {
            let f = j as f32 / 3.;
            let k = (f.floor() as usize).min(11);
            self.ball(
                r.tail[k].mix(r.tail[k + 1], f - k as f32),
                (4.5 - 2.8 * f / 12.) * if coat == 7 { 1.18 } else { 1. },
                5,
            )
        }
        self.blob(r.head, [r.ax[0] * 26., r.ax[1] * 20., r.ax[2] * 21.5], 6);
        for (i, e) in r.ears.iter().enumerate() {
            for j in 0..=17 {
                let t = j as f32 / 17.;
                let v = e[0].mix(e[2], 0.5).mix(e[1], t);
                let w = (1. - t).powf(0.76);
                self.blob(
                    v,
                    [
                        r.ax[0] * (11.2 * w + 0.6),
                        r.ax[1] * (5.7 * w + 0.6),
                        r.ax[2] * (8.7 * w + 0.6),
                    ],
                    7 + i as u8,
                )
            }
        }
        let out = if self.soft { 2.8 * scale } else { 3.1 * scale };
        let union = |a: f32, b: f32, k: f32| {
            let q = (k - (a - b).abs()).max(0.);
            a.min(b) - q * q / (4. * k)
        };
        let mut edge = if self.soft {
            [
                0xd8d5d0, 0xc3a087, 0xd3c9c4, 0xc6b7b0, 0xb7bac0, 0xa77b6c, 0xa2aab8, 0xbcaaa3,
            ][coat]
        } else if coat == 5 {
            0xf6f6f3
        } else {
            pal[4]
        };
        let material = MaterialFrame::new(&r);
        let mut edge_row = usize::MAX;
        for i in 0..n * n {
            if self.d[i] > out + 3.5 * scale + 1. {
                continue;
            }
            let h = self.head_dist[i];
            let e = self.ear_dist[i];
            let d = if self.soft {
                let torso = union(
                    union(self.body_dist[i], self.limb_dist[i], 6.1 * scale),
                    self.tail_dist[i],
                    5.2 * scale,
                );
                let skull = union(h, e, 8.0 * scale);
                union(torso, skull, 6.1 * scale)
            } else {
                self.d[i].min(union(h, e, 5.8 * scale))
            };
            self.d[i] = d;
            if d > out + 1. {
                continue;
            }
            if self.soft && i / n != edge_row {
                edge_row = i / n;
                let t = (edge_row as f32 / n as f32).clamp(0., 1.);
                edge = Self::mix_color(
                    [
                        0xe5e2dc, 0xd4b499, 0xe0d5d1, 0xd7cac1, 0xc8ccd0, 0xb99180, 0xc3ccd7,
                        0xd3c4b8,
                    ][coat],
                    [
                        0xc1beb8, 0xa88165, 0xc1b3ac, 0xb4a29a, 0xa3a5ab, 0x926759, 0x919cac,
                        0xa08880,
                    ][coat],
                    t,
                );
            }
            let a = if self.soft {
                1. - smooth(-0.75, 0.75, d - out)
            } else {
                (out + 0.5 - d).clamp(0., 1.)
            };
            let mut px = over(rgba(edge, a), self.px[i]);
            let id = self.part[i];
            let fill_a = if self.soft {
                1. - smooth(-0.8, 0.8, d)
            } else {
                (0.5 - d).clamp(0., 1.)
            };
            if fill_a > 0. {
                let mut color = if self.soft || coat >= 5 {
                    let color_id = if id == 255 { self.near_part[i] } else { id };
                    self.soft_fur(&r, &material, i, coat, color_id)
                } else {
                    pal[0]
                };
                if self.soft && id != 255 {
                    let mut shadow = 0f32;
                    for j in [
                        i.checked_sub(1),
                        i.checked_sub(n),
                        i.checked_add(1).filter(|v| *v < n * n),
                        i.checked_add(n).filter(|v| *v < n * n),
                    ]
                    .into_iter()
                    .flatten()
                    {
                        let other = self.part[j];
                        if other != 255
                            && other != id
                            && !((6..=8).contains(&id) && (6..=8).contains(&other))
                        {
                            shadow =
                                shadow.max(smooth(1.5 * scale, 9. * scale, self.z[j] - self.z[i]));
                        }
                    }
                    if shadow > 0. {
                        color = Self::mix_color(
                            color,
                            if coat == 0 { 0x030405 } else { 0x58433c },
                            0.12 * shadow,
                        );
                    }
                }
                let rim = !self.soft
                    && id != 255
                    && i > n
                    && self.part[i - n] != id
                    && self.part[i - n] != 255
                    && !((6..=8).contains(&id) && (6..=8).contains(&self.part[i - n]))
                    && (self.z[i] - self.z[i - n]).abs() > 2. * scale;
                px = over(rgba(if rim { pal[1] } else { color }, fill_a), px);
            }
            self.px[i] = px;
        }
        if coat == 2 {
            // Accessory markings are clipped by the actual visible rig part, not by screen height.
            let mut patch = |v: V, rx: f32, ry: f32, id: u8| {
                let v = self.scr(v);
                let (rx, ry) = (rx * scale, ry * scale);
                let (x0, y0, x1, y1) =
                    self.rect(v.0 - rx - 1., v.1 - ry - 1., v.0 + rx + 1., v.1 + ry + 1.);
                for y in y0..y1 {
                    for x in x0..x1 {
                        let i = y * n + x;
                        if self.part[i] != id {
                            continue;
                        }
                        let q = ((x as f32 + 0.5 - v.0) / rx).hypot((y as f32 + 0.5 - v.1) / ry);
                        let a = ((1. - q) * rx.min(ry) + 0.5).clamp(0., 1.);
                        self.px[i] = over(rgba(pal[3], a), self.px[i]);
                    }
                }
            };
            let forward = project(r.ax[2].norm()).2;
            if forward > 0.05 {
                patch(
                    r.chest + r.ax[2].norm() * 8. + V(0., -3.5, 0.),
                    8.5 * (forward * 1.4).min(1.),
                    10.5,
                    0,
                )
            }
            for (i, l) in r.leg.iter().enumerate() {
                patch(l[3], 4.4, 3.6, i as u8 + 1)
            }
        }
        if coat == 1 || coat == 4 {
            let tangent = |a: V, b: V, c: V, t: f32| {
                V::quad(a, b, c, (t + 0.05).min(1.)) - V::quad(a, b, c, (t - 0.05).max(0.))
            };
            for (t, arc, width) in [
                (0., 1.5, 1.9),
                (0.24, 1.95, 2.1),
                (0.49, 1.5, 2.1),
                (0.74, 1.95, 2.1),
                (0.98, 1.45, 1.9),
            ] {
                let pos = V::quad(r.pelvis, r.mid, r.chest, t);
                let tan = tangent(r.pelvis, r.mid, r.chest, t);
                let up = V(0., 1., 0.);
                self.band(
                    pos,
                    tan,
                    up,
                    (14.7 + r.up * (4. - 2. * t)) * slim,
                    arc,
                    width,
                    pal[3],
                    0,
                );
            }
            for (i, l) in r.leg.iter().enumerate() {
                let ctrl = l[1] * 1.7 - (l[0] + l[2]) * 0.35;
                let outward = r.ax[0] * (if i % 2 == 0 { 1. } else { -1. }) + r.ax[2] * 0.35;
                let rr = if i < 2 { 7.4 } else { 8.6 + 3.4 * r.up };
                for t in [0.56, 0.86] {
                    self.band(
                        V::quad(l[0], ctrl, l[2], t),
                        tangent(l[0], ctrl, l[2], t),
                        outward,
                        rr + (5.1 - rr) * t,
                        1.35,
                        1.35,
                        pal[3],
                        i as u8 + 1,
                    );
                }
            }
            for t in [2.5f32, 4.7, 6.9, 9.1] {
                let k = t.floor() as usize;
                self.band(
                    r.tail[k].mix(r.tail[k + 1], t - k as f32),
                    r.tail[k + 1] - r.tail[k],
                    V(0., 0.3746, 0.9272),
                    4.5 - 2.8 * t / 12.,
                    1.75,
                    1.25,
                    pal[3],
                    5,
                );
            }
            for j in 11..=12 {
                let q = self.scr(r.tail[j]);
                self.part_stroke(q, q, 2.3 * scale, pal[3], 5, 5. * scale);
            }
            for side in [-1., 1.] {
                for (az, el, az2, el2, hw) in [
                    (side * 0.98, 0.02, side * 1.5, -0.25, 1.25),
                    (side * 0.94, -0.42, side * 1.42, -0.95, 1.2),
                    (side * 0.36, 1.85, side * 0.42, 2.75, 1.5),
                    (side * 0.27, 0.68, side * 0.3, 1.5, 1.5),
                ] {
                    let mut last = None;
                    for k in 0..=12 {
                        let u = k as f32 / 12.;
                        let a = az + (az2 - az) * u;
                        let e = el + (el2 - el) * u;
                        let v = V(
                            26. * a.sin(),
                            20. * a.cos() * e.sin(),
                            21.5 * a.cos() * e.cos(),
                        );
                        let nn = r.ax[0] * (v.0 / 676.)
                            + r.ax[1] * (v.1 / 400.)
                            + r.ax[2] * (v.2 / 462.25);
                        if project(nn).2 <= 0.001 {
                            last = None;
                            continue;
                        }
                        let q = self.scr(r.hp(v.0, v.1, v.2));
                        if let Some(l) = last {
                            self.part_stroke(l, q, hw * scale, pal[3], 6, 2. * scale)
                        }
                        last = Some(q);
                    }
                }
            }
            if p[56] < 0.7 {
                self.decal(&r, 0., 0.76, &[(0., -2.), (0., 4.)], 1.3, pal[3]);
            }
        }
        for side in [-1., 1.] {
            let open = p[49].clamp(0., 1.25);
            let happy = p[52].clamp(0., 1.);
            let dizzy = p[53].clamp(0., 1.);
            let lid = happy.max(1. - smooth(0.3, 0.55, open));
            let lids = [
                0xeab73c, 0x4a1f06, 0xeab73c, 0x3d3a35, 0x2a2d33, 0x513933, 0xd7a24f, 0x54516b,
            ];
            let pupils = [
                0, 0x1d0d04, 0, 0x162e47, 0x1b1e22, 0x382d2c, 0x322c36, 0x233d55,
            ];
            let az = side * 0.485 + p[50].clamp(-1., 1.) * 0.09;
            let el = 0.12 + p[51].clamp(-1., 1.) * 0.09;
            if dizzy > 0.5 {
                let pts: [(f32, f32); 31] = std::array::from_fn(|i| {
                    let u = i as f32 / 30.;
                    let a = u * TAU * 2.15 + p[54] * side;
                    let d = 6.1 * (0.06 + 0.94 * u);
                    (d * a.cos() * side, d * a.sin())
                });
                self.decal(&r, az, el, &pts, 0.88, lids[coat]);
                continue;
            }
            let v = open.min(1.);
            let mut top = if v > 0.12 {
                0.3 + 0.7 * (v - 0.12) / 0.88
            } else {
                -0.5 + 0.8 * v / 0.12
            };
            let mut bot = -0.5 - 0.5 * (v / 0.3).min(1.);
            if open > 1. {
                top = open;
                bot = -open;
            }
            top = top + (0.62 - top) * happy;
            bot = bot + (0.62 - bot) * happy;
            let yoff = (1.2 * (1. - v)) * (1. - happy) - 2. * happy;
            let rr = 5.6 * (1. - 0.5 * dizzy);
            let pts: [(f32, f32); 33] = std::array::from_fn(|i| {
                let a = TAU * i as f32 / 32.;
                (
                    a.cos() * rr * (1. + 0.04 * happy.max(1. - v)),
                    yoff + rr * (if a.sin() > 0. { top } else { -bot }) * a.sin(),
                )
            });
            if pupils[coat] != 0 && lid <= 0.5 {
                if self.soft && coat >= 5 {
                    self.face_fill(&r, az, el, &pts, pal[2]);
                    self.decal(&r, az, el, &[(0., -1.6), (0., 1.4)], 2.8, pupils[coat]);
                    self.decal(&r, az, el, &[(-0.9, 1.4), (-0.9, 1.4)], 0.72, 0xfffcf6);
                } else {
                    self.decal(&r, az, el, &[(0., -1.6), (0., 1.6)], 2., pupils[coat]);
                }
            }
            self.decal(
                &r,
                az,
                el,
                &pts,
                0.95 * (1. + 0.12 * happy),
                if lid > 0.5 { lids[coat] } else { pal[2] },
            );
        }
        // Original upstream mouth geometry: asymmetric cavity, tongue and two tiny fangs.
        let m = p[55].clamp(0., 1.15);
        if m > 0.03 {
            let b = 2.8 + 5.2 * m.min(1.).sqrt();
            let depth = 12.5 * m;
            let cavity: [(f32, f32); 30] = std::array::from_fn(|i| {
                let a = i as f32 * TAU / 30.;
                let (s, c) = a.sin_cos();
                (
                    c * b * if s < 0. { 1. - 0.1 * s * s } else { 1. },
                    3.2 - 1.6 * m + s * if s > 0. { 2.2 * m } else { depth },
                )
            });
            let tongue: [(f32, f32); 26] = std::array::from_fn(|i| {
                let a = i as f32 * TAU / 26.;
                let (s, c) = a.sin_cos();
                (
                    c * b * 0.62,
                    3.2 - 1.6 * m - depth * 0.72 + s * depth * if s > 0. { 0.26 } else { 0.2 },
                )
            });
            self.face_fill(&r, 0., -0.3, &cavity, pal[5]);
            self.face_fill(&r, 0., -0.3, &tongue, 0xec818b);
            if m > 0.17 {
                for side in [-1., 1.] {
                    self.face_fill(
                        &r,
                        0.,
                        -0.3,
                        &[
                            (side * b * 0.74, 3.2 - 0.5 * m),
                            (side * b * 0.34, 3.2 + 0.3 * m),
                            (side * b * 0.52, 3.2 - 4.2 * m),
                        ],
                        0xfff6e8,
                    );
                }
            }
        }
        let h = self.scr(r.head);
        let phase = p[69].rem_euclid(1.);
        if p[60] > 0.01 {
            for j in 0..3 {
                let u = (phase + j as f32 / 3.).fract();
                let a = smooth(0., 0.18, u) * (1. - smooth(0.72, 1., u)) * p[60];
                if a < 0.03 {
                    continue;
                }
                let sz = (2.4 + 3. * u) * scale;
                let q = h + V(
                    (17. + 17. * u + 2.2 * (u * 7.).sin()) * scale,
                    (-20. - 30. * u) * scale,
                    0.,
                );
                let pts = [(-0.8, -1.), (0.8, -1.), (-0.8, 1.), (0.8, 1.)];
                for pair in pts.windows(2) {
                    let at = |p: (f32, f32)| q + V(p.0, p.1, 0.) * sz;
                    self.stroke(at(pair[0]), at(pair[1]), 1.8 * scale, 0xf6f6f3, a, false);
                    self.stroke(at(pair[0]), at(pair[1]), 0.8 * scale, 0x3a3a3a, a, false);
                }
            }
        }
        if p[66] > 0.01 {
            let loud = p[67].clamp(0., 1.);
            let amp = p[66].clamp(0., 1.);
            let k = (0.72 + 0.28 * loud) * (0.35 + 0.65 * amp) * scale;
            let glyphs: [(f32, &[&[(f32, f32)]]); 5] = [
                (
                    10.6,
                    &[&[(0.2, 10.3), (0.9, 0.1), (4.7, 6.6), (8.5, -0.3), (9.5, 10.)]],
                ),
                (
                    6.6,
                    &[
                        &[(6.3, 0.2), (0.5, 0.), (0., 9.8), (6.6, 10.1)],
                        &[(-0.3, 5.1), (5.3, 4.6)],
                    ],
                ),
                (
                    9.4,
                    &[&[
                        (5.4, -0.2),
                        (1.5, 0.9),
                        (-0.1, 5.2),
                        (1.8, 9.4),
                        (5.2, 10.1),
                        (8.8, 8.),
                        (9.3, 4.),
                        (7.3, 0.6),
                        (4., 0.1),
                        (5.4, -0.2),
                    ]],
                ),
                (
                    12.,
                    &[&[(0., -0.2), (2.8, 10.1), (6., 2.6), (8.9, 9.8), (12.1, -0.6)]],
                ),
                (
                    1.2,
                    &[&[(0.9, -0.9), (0.4, 6.3)], &[(0.1, 9.7), (0.4, 10.)]],
                ),
            ];
            let chars = if loud > 0.5 { 5 } else { 4 };
            let width = glyphs[..chars].iter().map(|g| g.0 + 3.1).sum::<f32>() - 3.1;
            let rx = (width * 0.5 + 10.5) * k;
            let ry = 13.6 * k;
            let q = V(
                (h.0 + r.ax[2].0 / 0.8 * 1.5 * 24. * scale)
                    .clamp(rx + 4., (n as f32 - rx - 4.).max(rx + 4.)),
                (h.1 - (53.5 + 4. * loud) * scale)
                    .clamp(ry + 4.5, (n as f32 - ry - 4.).max(ry + 4.5)),
                0.,
            );
            let seed = p[68] * 31.;
            let shape: [V; 42] = std::array::from_fn(|i| {
                let a = i as f32 * TAU / 42.;
                let (s, c) = a.sin_cos();
                let w = 1.
                    + 0.045
                        * (0.5 * (2. * a + seed).sin()
                            + 0.35 * (3. * a + seed * 1.7).sin()
                            + 0.18 * (5. * a + seed * 2.3).sin());
                q + V(
                    c.signum() * c.abs().powf(0.86) * rx * w,
                    s.signum() * s.abs().powf(0.86) * ry * w,
                    0.,
                )
            });
            self.sticker(&shape, 0xffffff, amp, 0.8 * scale, false);
            for i in 0..shape.len() {
                self.stroke(
                    shape[i],
                    shape[(i + 1) % shape.len()],
                    1.05 * k,
                    0x302b2a,
                    amp,
                    false,
                );
            }
            // two small thought-bubble puffs lead toward the head.
            for j in 0..2 {
                let u = 0.36 + 0.25 * j as f32;
                let center = q.mix(h, u);
                let radius = (4.5 - 1.3 * j as f32) * k;
                self.stroke(center, center, radius + 0.7 * k, 0x302b2a, amp, false);
                self.stroke(center, center, radius, 0xffffff, amp, false);
            }
            let jitter = [(-7f32, 0.7), (4., -0.8), (-3., 0.5), (6., -0.3), (9., -0.9)];
            let mut x = q.0 - width * k / 2.;
            for i in 0..chars {
                let (gw, strokes) = glyphs[i];
                let (rot, jy) = jitter[i];
                let a = (rot + 1.6 * (seed + i as f32).sin()).to_radians();
                let (s, c) = a.sin_cos();
                let map = |v: (f32, f32)| {
                    let xx = v.0 - gw / 2.;
                    let yy = v.1 - 5.;
                    V(
                        x + gw * k / 2. + (xx * c - yy * s) * k,
                        q.1 + (jy + xx * s + yy * c) * k,
                        0.,
                    )
                };
                for stroke in strokes {
                    for pair in stroke.windows(2) {
                        self.stroke(map(pair[0]), map(pair[1]), 1.12 * k, 0x191818, amp, false);
                    }
                }
                x += (gw + 3.1) * k;
            }
        }
        if p[56] > 0.1 {
            for i in 0..8 {
                let a = i as f32 * TAU / 8. + p[57] * TAU;
                let a0 = V(
                    h.0 + a.cos() * 5. * scale,
                    h.1 - 8. * scale + a.sin() * 5. * scale,
                    0.,
                );
                let a1 = V(
                    h.0 + a.cos() * 9. * scale,
                    h.1 - 8. * scale + a.sin() * 9. * scale,
                    0.,
                );
                self.stroke(
                    a0,
                    a1,
                    0.9 * scale,
                    if i < 4 { 0xf6f6f3 } else { 0x666666 },
                    p[56],
                    false,
                )
            }
        }
        for (i, v) in [p[63], p[64]].iter().enumerate() {
            if *v < 0.1 {
                continue;
            }
            let paw = self.scr(r.leg[i][3]);
            for j in 0..6 {
                let a = j as f32 * TAU / 6.;
                self.stroke(
                    paw + V(a.cos(), a.sin(), 0.) * 7. * scale,
                    paw + V(a.cos(), a.sin(), 0.) * 13. * scale,
                    0.8 * scale,
                    0xeab73c,
                    *v,
                    false,
                )
            }
        }
        // Original design separates floating golden hearts (purr) from orbiting dizzy stars.
        if p[65] > 0.01 {
            let body = self.scr(r.chest.mix(r.head, 0.15));
            for side in [-1., 1.] {
                for j in 0..3 {
                    let u = (phase * 2. + j as f32 / 3.).fract();
                    let alpha = smooth(0., 0.25, u) * (1. - smooth(0.55, 1., u)) * p[65];
                    if alpha < 0.02 {
                        continue;
                    }
                    let radius = (29. + u * 11.) * scale;
                    let a0 = if side > 0. { 0. } else { std::f32::consts::PI };
                    for k in 0..8 {
                        let a = a0 - 0.3 + k as f32 * 0.075;
                        let b = a + 0.075;
                        let q =
                            |a: f32| body + V(a.cos() * radius, a.sin() * radius + 5. * scale, 0.);
                        self.stroke(q(a), q(b), 0.7 * scale, 0x777777, alpha, false);
                    }
                }
            }
        }
        if p[62] > 0.01 {
            let strength = p[62];
            let orbit = 24. * (0.7 + 0.3 * strength);
            let mut stars: [(V, bool, f32); 5] = std::array::from_fn(|i| {
                let a = (i as f32 / 5. + phase) * TAU;
                let center =
                    r.head + V(a.cos() * orbit, 40. + 1.5 * (2. * a).sin(), a.sin() * orbit);
                (
                    self.scr(center),
                    center.2 < r.head.2,
                    4.1 * (0.85 + 0.15 * a.sin()) * (0.4 + 0.6 * strength) * scale,
                )
            });
            stars.sort_by(|a, b| a.0 .2.total_cmp(&b.0 .2));
            for (q, back, sz) in stars {
                let pts: [V; 10] = std::array::from_fn(|i| {
                    let a = i as f32 * TAU / 10. - std::f32::consts::FRAC_PI_2;
                    let d = sz * if i % 2 == 0 { 1. } else { 0.52 };
                    q + V(a.cos() * d, a.sin() * d, 0.)
                });
                self.sticker(&pts, 0xeab73c, (strength * 1.5).min(1.), 1.3 * scale, back);
            }
        }
        if p[61] > 0.01 {
            for j in 0..3 {
                let u = (phase + j as f32 / 3.).fract();
                let a = smooth(0., 0.15, u) * (1. - smooth(0.7, 1., u)) * p[61];
                if a < 0.02 {
                    continue;
                }
                let side = if j == 1 { -1. } else { 1. };
                let q = h + V(
                    side * (22. + 9. * u + 2.5 * (u * 9. + j as f32).sin()),
                    -14. - 32. * u,
                    0.,
                ) * scale;
                let sz = (2.6 + 2.2 * smooth(0., 0.5, u)) * scale;
                let rot = 0.16 * (u * 8. + j as f32).sin();
                let (sin, cos) = rot.sin_cos();
                let pts: [V; 24] = std::array::from_fn(|i| {
                    let t = i as f32 * TAU / 24.;
                    let x = t.sin().powi(3);
                    let y = -(13. * t.cos()
                        - 5. * (2. * t).cos()
                        - 2. * (3. * t).cos()
                        - (4. * t).cos())
                        / 16.;
                    q + V(x * cos - y * sin, x * sin + y * cos, 0.) * sz
                });
                self.sticker(&pts, 0xeab73c, a, 1.3 * scale, false);
            }
        }
        if bones {
            let joint = |this: &mut Canvas, v: V, c: u32| {
                let q = this.scr(v);
                this.stroke(q, q, 1.0 * scale, c, 1., false);
                this.stroke(q, q, 0.45 * scale, 0xf9f9f8, 1., false);
            };
            for (l, c) in r.leg.iter().zip([0xfb688c, 0xf08b68, 0x5dd8f2, 0xa68af5]) {
                for w in l.windows(2) {
                    self.stroke(self.scr(w[0]), self.scr(w[1]), 0.65 * scale, c, 1., false)
                }
                for &q in l {
                    joint(self, q, c)
                }
            }
            for w in r.tail.windows(2) {
                self.stroke(
                    self.scr(w[0]),
                    self.scr(w[1]),
                    0.65 * scale,
                    0xc0a1f4,
                    1.,
                    false,
                )
            }
            for &q in &r.tail {
                joint(self, q, 0xc0a1f4);
            }
            for w in [r.pelvis, r.mid, r.chest, r.head].windows(2) {
                self.stroke(
                    self.scr(w[0]),
                    self.scr(w[1]),
                    0.72 * scale,
                    0xe2cd7a,
                    1.,
                    false,
                )
            }
            for q in [r.pelvis, r.mid, r.chest, r.head] {
                joint(self, q, 0xe2cd7a)
            }
            for e in &r.ears {
                for (i, j) in [(0, 1), (1, 2), (2, 0)] {
                    self.stroke(
                        self.scr(e[i]),
                        self.scr(e[j]),
                        0.55 * scale,
                        0x5add9f,
                        1.,
                        false,
                    );
                }
                for &q in e {
                    joint(self, q, 0x5add9f)
                }
                self.stroke(
                    self.scr(e[0].mix(e[2], 0.5)),
                    self.scr(r.head),
                    0.55 * scale,
                    0x5add9f,
                    1.,
                    false,
                );
            }
        }
    }
    pub fn ppm(&self, path: &std::path::Path) {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
        write!(f, "P6\n{} {}\n255\n", self.n, self.n).unwrap();
        for &v in &self.px {
            let w = over(v, 0xff607785);
            f.write_all(&[(w >> 16) as u8, (w >> 8) as u8, w as u8])
                .unwrap();
        }
    }
}
