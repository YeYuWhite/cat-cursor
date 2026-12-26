//! Software rasterizer. Projects a continuously articulated rig; no sprite atlas, no GPU context.
use crate::rig::*;
use std::f32::consts::TAU;
pub struct Canvas {
    pub n: usize,
    pub px: Vec<u32>,
    d: Vec<f32>,
    z: Vec<f32>,
    part: Vec<u8>,
    head_dist: Vec<f32>,
    ear_dist: Vec<f32>,
    s: f32,
    cx: f32,
    cy: f32,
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
            head_dist: vec![999.; n * n],
            ear_dist: vec![999.; n * n],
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
        for j in y0..y1 {
            let v = j as f32 + 0.5 - c.1;
            for i in x0..x1 {
                let u = i as f32 + 0.5 - c.0;
                let q = (u * u * m + 2. * u * v * k + v * v * l).max(0.);
                let d = (q.sqrt() - 1.) * rr;
                let n = j * self.n + i;
                if id == 6 {
                    self.head_dist[n] = self.head_dist[n].min(d)
                } else if id == 7 || id == 8 {
                    self.ear_dist[n] = self.ear_dist[n].min(d)
                }
                if d < self.d[n] {
                    self.d[n] = d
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
    fn text(&mut self, t: &str, x: f32, y: f32, s: f32, c: u32) {
        let mut xx = x;
        for ch in t.chars() {
            let rows: [u8; 5] = match ch {
                'M' => [17, 27, 21, 17, 17],
                'E' => [31, 16, 30, 16, 31],
                'O' => [14, 17, 17, 17, 14],
                'W' => [17, 17, 21, 27, 17],
                '!' => [4, 4, 4, 0, 4],
                _ => [31, 2, 4, 8, 31],
            };
            for (j, b) in rows.iter().enumerate() {
                for i in 0..5 {
                    if b & (16 >> i) != 0 {
                        let a = V(xx + i as f32 * s, y + j as f32 * s, 0.);
                        self.stroke(a, a, s * 0.66, c, 1., false)
                    }
                }
            }
            xx += s * 6.;
        }
    }
    pub fn draw(&mut self, p: &Pose, yaw: f32, coat: usize, bones: bool, scale: f32) {
        let n = self.n;
        self.px.fill(0);
        self.d.fill(999.);
        self.z.fill(-1000.);
        self.part.fill(255);
        self.head_dist.fill(999.);
        self.ear_dist.fill(999.);
        self.s = scale;
        self.cx = n as f32 * 0.5;
        self.cy = n as f32 * 0.5 + 33.6 * scale;
        let r = Rig::solve(p, yaw);
        let pal = PALETTES[coat % 5];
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
                14.7 + r.up * (4. - 2. * t),
                0,
            )
        }
        for i in 1..=8 {
            let t = i as f32 / 8.;
            self.ball(r.chest.mix(r.head, t), 14.6 - 4. * t, 0)
        }
        for (i, l) in r.leg.iter().enumerate() {
            let ctrl = l[1] * 1.7 - (l[0] + l[2]) * 0.35;
            for j in 0..=10 {
                let t = j as f32 / 10.;
                let rr = if i < 2 { 7.4 } else { 8.6 + 3.4 * r.up };
                self.ball(
                    V::quad(l[0], ctrl, l[2], t),
                    rr + (5.1 - rr) * t,
                    i as u8 + 1,
                )
            }
            self.ball(l[3], 5.05, i as u8 + 1)
        }
        for j in 0..=36 {
            let f = j as f32 / 3.;
            let k = (f.floor() as usize).min(11);
            self.ball(
                r.tail[k].mix(r.tail[k + 1], f - k as f32),
                4.5 - 2.8 * f / 12.,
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
        let out = 3.1 * scale;
        for i in 0..n * n {
            // Smooth only the head-to-ear union. Separate fields preserve the pointed tips
            // and keep the muzzle/body/feet outline and depth data unchanged.
            let (h, e) = (self.head_dist[i], self.ear_dist[i]);
            let k = 5.8 * scale;
            let smooth_distance = if h.min(e) < out + k && (h - e).abs() < k {
                let x = k - (h - e).abs();
                h.min(e) - x * x / (4. * k)
            } else {
                h.min(e)
            };
            let d = self.d[i].min(smooth_distance);
            if d > out + 0.6 {
                continue;
            }
            let mut b = over(rgba(pal[4], (out + 0.5 - d).clamp(0., 1.)), self.px[i]);
            let id = self.part[i];
            let color = pal[0];
            let rim = id != 255
                && i > n
                && self.part[i - n] != id
                && self.part[i - n] != 255
                && !((6..=8).contains(&id) && (6..=8).contains(&self.part[i - n]))
                && (self.z[i] - self.z[i - n]).abs() > 2. * scale;
            b = over(
                rgba(if rim { pal[1] } else { color }, (0.5 - d).clamp(0., 1.)),
                b,
            );
            self.px[i] = b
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
                    14.7 + r.up * (4. - 2. * t),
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
            let lids = [0xeab73c, 0x4a1f06, 0xeab73c, 0x3d3a35, 0x2a2d33];
            let pupils = [0, 0x1d0d04, 0, 0x162e47, 0x1b1e22];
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
                self.decal(&r, az, el, &[(0., -1.6), (0., 1.6)], 2., pupils[coat]);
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
        // Layered mouth cavity, tongue and tiny pale fangs instead of a flat red V.
        if p[55] > 0.03 {
            let m = p[55].clamp(0., 1.15);
            let w = 2.8 + 5.2 * m.min(1.).sqrt();
            let d = 6.25 * m;
            for k in -4..=4 {
                let t = k as f32 / 4.;
                let half = w * (1. - t * t).max(0.).sqrt();
                self.decal(
                    &r,
                    0.,
                    -0.30,
                    &[(-half, 1. + t * d), (half, 1. + t * d)],
                    0.82,
                    0x250f14,
                );
            }
            self.decal(
                &r,
                0.,
                -0.30,
                &[(-w * 0.45, 1. - d * 0.63), (w * 0.45, 1. - d * 0.63)],
                1.35,
                pal[5],
            );
            if m > 0.30 {
                for side in [-1., 1.] {
                    self.decal(
                        &r,
                        0.,
                        -0.30,
                        &[
                            (side * w * 0.62, 1. + d * 0.76),
                            (side * w * 0.54, 1. + d * 0.34),
                        ],
                        0.75,
                        0xf6f6f3,
                    );
                }
            }
        }
        let h = self.scr(r.head);
        let top = self.scr(r.ears[0][1]);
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
        if p[66] > 0.05 {
            let q = V(h.0, top.1 - 9. * scale, 0.);
            let mut pts: Vec<V> = (0..24)
                .map(|i| {
                    let a = i as f32 * TAU / 24.;
                    q + V(a.cos() * 18., a.sin() * 7., 0.) * scale
                })
                .collect();
            // Tiny downward speech pointer near the cat, rounded cream sticker backing.
            pts.insert(7, q + V(-4., 11., 0.) * scale);
            self.sticker(&pts, 0xf6f6f3, p[66], 1.3 * scale, false);
            self.text(
                "MEOW!",
                q.0 - 13.8 * scale,
                q.1 - 2.5 * scale,
                0.84 * scale,
                0x353533,
            );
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
