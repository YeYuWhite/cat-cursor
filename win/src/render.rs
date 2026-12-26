//! Software rasterizer. Projects a continuously articulated rig; no sprite atlas, no GPU context.
use crate::rig::*;
use std::f32::consts::TAU;
pub struct Canvas {
    pub n: usize,
    pub px: Vec<u32>,
    d: Vec<f32>,
    z: Vec<f32>,
    part: Vec<u8>,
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
            let d = self.d[i];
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
            for side in [-1., 1.] {
                for j in 0..3 {
                    let az = side * (0.39 + j as f32 * 0.27);
                    self.decal(
                        &r,
                        az,
                        0.7,
                        &[(-0.5, 4.5), (0., 1.), (side * 1., -2.)],
                        1.05,
                        pal[3],
                    )
                }
            }
            for j in [3usize, 6, 9, 11] {
                let v = self.scr(r.tail[j]);
                for y in ((v.1 - 3. * scale).max(0.) as usize)
                    ..((v.1 + 3. * scale).min(n as f32) as usize)
                {
                    for x in ((v.0 - 2. * scale).max(0.) as usize)
                        ..((v.0 + 2. * scale).min(n as f32) as usize)
                    {
                        if self.part[y * n + x] == 5 {
                            self.px[y * n + x] = rgba(pal[3], 1.)
                        }
                    }
                }
            }
        }
        for side in [-1., 1.] {
            let points: [(f32, f32); 33] = std::array::from_fn(|i| {
                let a = TAU * i as f32 / 32.;
                (
                    a.cos() * 5.6,
                    a.sin() * 5.6 * p[49].clamp(0.03, 1.) + p[52] * 2. * a.cos().powi(2),
                )
            });
            self.decal(
                &r,
                side * 0.485 + p[50] * 0.09,
                0.12 + p[51] * 0.09,
                &points,
                0.95,
                pal[2],
            );
            if (coat == 1 || coat >= 3) && p[49] > 0.4 {
                self.decal(
                    &r,
                    side * 0.485,
                    0.12,
                    &[(0., -2.), (0., 2.)],
                    0.9,
                    0x243039,
                )
            }
        }
        if p[55] > 0.05 {
            self.decal(
                &r,
                0.,
                -0.28,
                &[(-2.2, 0.), (0., -2.5 * p[55]), (2.2, 0.)],
                1.35,
                pal[5],
            )
        }
        let h = self.scr(r.head);
        let top = self.scr(r.ears[0][1]);
        if p[60] > 0.15 {
            let k = ((p[69] * 1.8).fract() + 1.).fract();
            self.text(
                "Z",
                h.0 + 12. * scale,
                top.1 - 9. * scale - k * 7. * scale,
                scale,
                0x9ca9c4,
            )
        }
        if p[66] > 0.15 {
            self.text(
                "MEOW!",
                h.0 - 14. * scale,
                top.1 - 11. * scale,
                scale,
                0xeab73c,
            )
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
        if p[61] > 0.1 || p[62] > 0.1 {
            for j in 0..3 {
                let a = j as f32 * TAU / 3. + p[69] * TAU;
                let q = V(
                    h.0 + a.cos() * 20. * scale,
                    top.1 - 4. * scale + a.sin() * 5. * scale,
                    0.,
                );
                if p[61] > 0.1 {
                    let heart = |t: f32| {
                        V(
                            t.sin().powi(3),
                            -(13. * t.cos()
                                - 5. * (2. * t).cos()
                                - 2. * (3. * t).cos()
                                - (4. * t).cos())
                                / 16.,
                            0.,
                        ) * 4.
                            * scale
                    };
                    for k in 0..20 {
                        self.stroke(
                            q + heart(k as f32 * TAU / 20.),
                            q + heart((k + 1) as f32 * TAU / 20.),
                            0.65 * scale,
                            0xeab73c,
                            p[61],
                            false,
                        );
                    }
                    continue;
                }
                for k in 0..5 {
                    let b = k as f32 * TAU / 5. - 1.57;
                    let c = b + TAU * 2. / 5.;
                    let u = V(b.cos(), b.sin(), 0.) * 3. * scale;
                    let w = V(c.cos(), c.sin(), 0.) * 3. * scale;
                    self.stroke(
                        q + u,
                        q + w,
                        0.75 * scale,
                        if p[61] > 0.1 { 0xf09b87 } else { 0xeab73c },
                        p[61].max(p[62]),
                        false,
                    )
                }
            }
        }
        if bones {
            for (l, c) in r.leg.iter().zip([0xfd7d57, 0xffb25d, 0x56b6da, 0xc389dd]) {
                for w in l.windows(2) {
                    self.stroke(self.scr(w[0]), self.scr(w[1]), 1.2 * scale, c, 1., false)
                }
            }
            for w in r.tail.windows(2) {
                self.stroke(self.scr(w[0]), self.scr(w[1]), scale, 0x4ab39a, 1., false)
            }
            self.stroke(
                self.scr(r.pelvis),
                self.scr(r.chest),
                scale,
                0xe2cd7a,
                1.,
                false,
            );
            self.stroke(
                self.scr(r.chest),
                self.scr(r.head),
                scale,
                0xe2cd7a,
                1.,
                false,
            )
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
