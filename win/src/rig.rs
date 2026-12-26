//! MIT wxwxOk: rest geometry, projection and rig constants are from CatSkeleton.swift.
//! Animation channels are generated from the upstream, not recordings or sprites.
use std::f32::consts::PI;
use std::ops::{Add, Mul, Sub};
pub const CLIPS: [&str; 17] = [
    "Idle",
    "Walk",
    "Run",
    "Sit",
    "Loading",
    "Lie down",
    "Sleep",
    "Wake up",
    "Left paw",
    "Right paw",
    "Both paws",
    "Drag",
    "Spin and fall",
    "Purr and turn",
    "Stretch",
    "Meow",
    "Roll",
];
pub const NAMES: [&str; 17] = [
    "待机",
    "走路",
    "奔跑",
    "坐下",
    "加载",
    "趴下",
    "睡觉",
    "醒来",
    "左爪",
    "右爪",
    "双爪",
    "拖动",
    "转晕跌倒",
    "咕噜转身",
    "伸懒腰",
    "喵叫",
    "翻滚",
];
pub const DUR: [f32; 17] = [
    4., 0.72, 0.44, 4., 3.2, 2.1, 3.6, 2.8, 0.42, 0.42, 0.52, 0.72, 3.6, 2.6, 2.8, 1.1, 0.64,
];
pub const FRAMES: [usize; 17] = [
    32, 16, 12, 32, 32, 32, 32, 42, 16, 16, 20, 16, 48, 40, 24, 28, 24,
];
pub const COAT_COUNT: usize = 8;
pub const PALETTES: [[u32; 6]; COAT_COUNT] = [
    [0x050505, 0x414141, 0xeab73c, 0x050505, 0xf6f6f3, 0xa32a38],
    [0xee8e35, 0xb4520f, 0xfff3d6, 0xc55f14, 0xf6f6f3, 0x6b1420],
    [0x101116, 0x4d505c, 0xeab73c, 0xf7f4ed, 0xf6f6f3, 0xa32a38],
    [0xf7f5f0, 0xcbc7be, 0x285b8e, 0xf7f5f0, 0xdcdad4, 0xb84a5a],
    [0x888d96, 0x5e636c, 0xfaf6e6, 0x4e535e, 0xf6f6f3, 0x8f2d3a],
    [0xffefd7, 0xba927c, 0xfff8e6, 0xc96b36, 0xc4a08b, 0xb85d64],
    [0x8996a9, 0x646e81, 0xf0bc66, 0x68788b, 0xd1d2d3, 0xa05e6d],
    [0xf3e9de, 0x9a8b86, 0x83c4e7, 0x87726e, 0xd7c8bd, 0xb56d79],
];
pub const COATS: [&str; COAT_COUNT] = [
    "黑猫 Black",
    "橘猫 Orange",
    "燕尾服 Tuxedo",
    "雪猫 Snow",
    "虎斑 Tabby",
    "三花 Calico",
    "英短 British Shorthair",
    "布偶 Ragdoll",
];
pub type Pose = [f32; 70];
const DATA: &[u8; 19 * 129 * 70 * 2] = include_bytes!("../assets/poses.bin");
fn sampled(c: usize, q: f32) -> Pose {
    let k = q.clamp(0., 1.) * 128.;
    let lo = k.floor() as usize;
    let hi = (lo + 1).min(128);
    let f = k - lo as f32;
    std::array::from_fn(|i| {
        let v = |p: usize| {
            let a = (c * 129 * 70 + p * 70 + i) * 2;
            i16::from_le_bytes([DATA[a], DATA[a + 1]]) as f32 * (1. / 128.)
        };
        v(lo) + (v(hi) - v(lo)) * f
    })
}
pub fn pose(c: usize, q: f32, yaw: f32) -> Pose {
    let a = sampled(c, q);
    if c != 8 && c != 9 {
        return a;
    }
    let b = sampled(if c == 8 { 17 } else { 18 }, q);
    let s = if c == 8 { 1. } else { -1. };
    let f = smooth(-0.6, 0.6, -s * yaw.sin()).max(smooth(-0.1, 0.6, -yaw.cos()));
    blend(&a, &b, f)
}
pub fn blend(a: &Pose, b: &Pose, t: f32) -> Pose {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
#[derive(Clone, Copy, Debug, Default)]
pub struct V(pub f32, pub f32, pub f32);
impl Add for V {
    type Output = Self;
    fn add(self, q: Self) -> Self {
        V(self.0 + q.0, self.1 + q.1, self.2 + q.2)
    }
}
impl Sub for V {
    type Output = Self;
    fn sub(self, q: Self) -> Self {
        V(self.0 - q.0, self.1 - q.1, self.2 - q.2)
    }
}
impl Mul<f32> for V {
    type Output = Self;
    fn mul(self, v: f32) -> Self {
        V(self.0 * v, self.1 * v, self.2 * v)
    }
}
impl V {
    pub fn dot(self, b: V) -> f32 {
        self.0 * b.0 + self.1 * b.1 + self.2 * b.2
    }
    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn norm(self) -> V {
        self * (1. / self.len().max(0.00001))
    }
    pub fn cross(self, b: V) -> V {
        V(
            self.1 * b.2 - self.2 * b.1,
            self.2 * b.0 - self.0 * b.2,
            self.0 * b.1 - self.1 * b.0,
        )
    }
    pub fn mix(self, b: V, t: f32) -> V {
        self + (b - self) * t
    }
    pub fn yaw(self, a: f32) -> V {
        let (s, c) = a.sin_cos();
        V(self.0 * c + self.2 * s, self.1, self.2 * c - self.0 * s)
    }
    pub fn pitch(self, a: f32) -> V {
        let (s, c) = a.sin_cos();
        V(self.0, self.1 * c - self.2 * s, self.1 * s + self.2 * c)
    }
    pub fn roll(self, a: f32) -> V {
        let (s, c) = a.sin_cos();
        V(self.0 * c - self.1 * s, self.0 * s + self.1 * c, self.2)
    }
    pub fn quad(a: V, b: V, c: V, t: f32) -> V {
        a.mix(b, t).mix(b.mix(c, t), t)
    }
}
pub fn project(p: V) -> V {
    V(
        p.0,
        p.2 * 0.3746066 - p.1 * 0.9271839,
        p.2 * 0.9271839 + p.1 * 0.3746066,
    )
}
pub fn ik(h: V, target: V, mut up: f32, mut down: f32, hint: V) -> (V, V) {
    let v = target - h;
    let mut d = v.len().max(0.01);
    let dir = v * (1. / d);
    let max = (up + down) * 0.985;
    let strch = (d / max).clamp(1., 1.7);
    up *= strch;
    down *= strch;
    d = d.min(max * 1.7).max((up - down).abs() + 0.5);
    let mut pole = hint - dir * hint.dot(dir);
    if pole.len() < 0.05 {
        pole = V(0., 1., 0.) - dir * dir.1
    }
    let along = ((up * up - down * down + d * d) / (2. * d)).clamp(-up, up);
    (
        h + dir * along + pole.norm() * (up * up - along * along).max(0.).sqrt(),
        h + dir * d,
    )
}
pub struct Rig {
    pub pelvis: V,
    pub chest: V,
    pub mid: V,
    pub head: V,
    pub ax: [V; 3],
    pub leg: [[V; 4]; 4],
    pub tail: [V; 13],
    pub ears: [[V; 3]; 2],
    pub up: f32,
}
impl Rig {
    pub fn hp(&self, x: f32, y: f32, z: f32) -> V {
        self.head + self.ax[0] * x + self.ax[1] * y + self.ax[2] * z
    }
    pub fn solve(p: &Pose, yaw: f32) -> Self {
        let v = |n: usize| V(p[n], p[n + 1], p[n + 2]);
        let pelvis = v(8);
        let chest = v(12);
        let sp = (chest - pelvis).norm();
        let up = smooth(0.05, 0.85, sp.1);
        let fwd = V(
            chest.0 - pelvis.0,
            0.,
            (chest.2 - pelvis.2).max(-6.) + 9. + 6. * up,
        )
        .norm();
        let side = V(fwd.2, 0., -fwd.0);
        let rawback = V(-fwd.0 * up, 1. - up, -fwd.2 * up);
        let back = (rawback - sp * rawback.dot(sp)).norm();
        let mid = pelvis.mix(chest, 0.5)
            + back * (1.5 + (28. - (chest - pelvis).len()) * 0.35).clamp(-2., 7.);
        let sq = p[7].clamp(0.4, 2.);
        let scl = |c: V| {
            V(c.0 / sq.sqrt(), c.1 * sq, c.2 / sq.sqrt())
                .roll(p[5])
                .pitch(p[4])
                .yaw(p[3])
        };
        let raw = |c: V| scl(c - V(0., p[6], 0.)) + V(p[0], p[6] + p[1], p[2]);
        let rise = (8. - (raw(chest).1.min(raw(pelvis).1) - p[1])).max(0.);
        let pt = |c: V| (raw(c) + V(0., rise, 0.)).yaw(yaw);
        let ha = |c: V| scl((c * 0.8).roll(p[21]).pitch(p[20]).yaw(p[19])).yaw(yaw);
        let ax = [ha(V(1., 0., 0.)), ha(V(0., 1., 0.)), ha(V(0., 0., 1.))];
        let mut head = pt(chest.mix(v(16), 0.85));
        let rad =
            ((ax[0].1 * 26.).powi(2) + (ax[1].1 * 20.).powi(2) + (ax[2].1 * 21.5).powi(2)).sqrt();
        head.1 = head.1.max(p[1] + rad);
        let leg = std::array::from_fn(|i| {
            let s = if i % 2 == 0 { 1. } else { -1. };
            let front = i < 2;
            let (org, w, drop, f, r) = if front {
                (chest, 8.6, 5. + up, 1. + 9.5 * up, p[15])
            } else {
                (pelvis, 9.2 + 2. * up, 5. - 4. * up, 2.5 * up, p[11])
            };
            let (cr, sr) = (r.cos(), r.sin());
            let hip =
                org + side * (s * w * cr + drop * sr) + V(0., s * w * sr - drop * cr, 0.) + fwd * f;
            let j = 26 + 4 * i;
            let tar = v(j) + V(0., 4.6, 0.);
            let ld = (tar - hip).norm();
            let sg = if front { -1. } else { 1. };
            let hint = ld.cross(side) * sg
                + (if front { V(0., 1., 0.) } else { fwd }) * (0.7 * sg * ld.dot(side).powi(2))
                + side * (0.28 * s);
            let (k, foot) = ik(
                hip,
                tar,
                if front { 10.5 } else { 11.5 },
                if front { 10.5 } else { 11. },
                hint,
            );
            let footdir = (V(0.1 * s, 0., 1.) + fwd * 0.6)
                .norm()
                .mix(
                    ((foot - k).norm() + fwd * if front { 0.9 } else { 0. }).norm(),
                    smooth(4., 16., p[j + 1]) * 0.85,
                )
                .mix(V(0., -1., -0.25), p[j + 3] * 0.8)
                .norm();
            [pt(hip), pt(k), pt(foot), pt(foot + footdir * 5.)]
        });
        let mut tail = [V::default(); 13];
        let rot = |c: V| scl(c).yaw(yaw).norm();
        let mut tan = rot(V(-fwd.0 * p[42].cos(), p[42].sin(), -fwd.2 * p[42].cos()).yaw(-p[43]));
        let mut tu = rot(V(fwd.0 * p[42].sin(), p[42].cos(), fwd.2 * p[42].sin()).yaw(-p[43]));
        tail[0] = pt(pelvis - sp * (9. + up) - fwd * (3. + 7. * up) + back * (3. * (1. - up)));
        let ground = p[48].clamp(0., 1.);
        let mut prev_wave = 0.;
        for i in 1..13 {
            let u = i as f32 / 12.;
            let w = p[46] * (p[47] - 3.6 * u).sin() * (0.15 + 0.85 * u);
            let da = p[45] / 12. + w - prev_wave;
            prev_wave = w;
            let du = p[44] / 12.;
            let x = (tan - tu.cross(tan) * da.clamp(-1.2, 1.2).tan()).norm();
            tan = (x * du.cos() + tu * du.sin()).norm();
            tu = (tu - x * (du.sin() / du.cos().max(0.2))).norm();
            tu = (tu - tan * tu.dot(tan)).norm();
            let mut next = tail[i - 1] + tan * (52. / 12.);
            let floor = p[1] + (4.5 - 2.8 * u);
            if next.1 < floor && ground > 0. {
                let dy = (next.1 + (floor - next.1) * ground - tail[i - 1].1)
                    .clamp(-52. / 12., 52. / 12.);
                let hz = V(tan.0, 0., tan.2).norm();
                next = tail[i - 1]
                    + V(0., dy, 0.)
                    + hz * ((52.0_f32 / 12.).powi(2) - dy * dy).max(0.).sqrt();
                tan = (next - tail[i - 1]).norm()
            }
            tail[i] = next;
        }
        let mut r = Self {
            pelvis: pt(pelvis),
            chest: pt(chest),
            mid: pt(mid),
            head,
            ax,
            leg,
            tail,
            ears: [[V::default(); 3]; 2],
            up,
        };
        for i in 0..2 {
            let s = if i == 0 { 1. } else { -1. };
            let pitch = p[22 + 2 * i];
            let splay = p[23 + 2 * i];
            let e = V(0.5, 28., -0.5).pitch(-pitch).roll(-splay) + V(15., 13., -2.);
            r.ears[i] = [
                r.hp(s * 6., 13., 0.),
                r.hp(s * e.0, e.1, e.2),
                r.hp(s * 25., 9., 0.),
            ]
        }
        r
    }
}
pub const REST: f32 = -PI / 4.;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn poses() {
        for c in 0..17 {
            for t in 0..65 {
                let p = pose(c, t as f32 / 64., REST);
                assert!(p.iter().all(|v| v.is_finite()));
                let r = Rig::solve(&p, REST);
                assert!(r.tail.iter().all(|p| p.len().is_finite()));
            }
        }
    }
    #[test]
    fn ik_target() {
        let (k, f) = ik(V(0., 20., 0.), V(0., 4., 4.), 10.5, 10.5, V(0., 0., -1.));
        assert!(((k - V(0., 20., 0.)).len() - 10.5).abs() < 0.01);
        assert!((f - V(0., 4., 4.)).len() < 0.01)
    }
}
