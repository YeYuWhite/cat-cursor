//! MIT wxwxOk CatStateMachine.swift adapted world-space foot pinning and alternating paw steps.
use crate::rig::{smooth, Pose};
#[derive(Clone, Copy)]
struct Step {
    u: f32,
    dur: f32,
    start: (f32, f32),
    target: Option<(f32, f32)>,
    lift: f32,
}
#[derive(Clone, Copy)]
struct Foot {
    x: f32,
    z: f32,
    rx: f32,
    rz: f32,
    h: f32,
    step: Option<Step>,
    down: bool,
    bx: f32,
    bz: f32,
    curl: f32,
}
#[derive(Clone, Default)]
pub struct Planner {
    feet: [Option<Foot>; 4],
    prev: Option<(f32, f32)>,
    speed: f32,
}
impl Planner {
    pub fn apply(
        &mut self,
        p: &mut Pose,
        dt: f32,
        ground: (f32, f32),
        yaw: f32,
        yaw_vel: f32,
        clip: usize,
        enabled: bool,
        chasing: bool,
    ) {
        let jq = 0.3746066_f32.powf(0.62);
        let last = self.prev.replace(ground).unwrap_or(ground);
        let delta = (ground.0 - last.0, ground.1 - last.1);
        if delta.0.hypot(delta.1) > 180. || !enabled {
            self.feet = [None; 4];
            self.speed = 0.;
            return;
        }
        let vel = (delta.0 / dt, delta.1 / dt);
        let (s, c) = (yaw + p[3]).sin_cos();
        let (kx, kz) = (ground.0 + p[0], ground.1 + p[2]);
        self.speed += (vel.0.hypot(vel.1 * jq) - self.speed) * (1. - (-dt / 0.045).exp());
        let airborne = p[1] > 1.2;
        let settling = self.speed < 14. && yaw_vel.abs() < 0.6 && !chasing;
        let duration =
            (0.17 - (vel.0.hypot(vel.1 * jq) + yaw_vel.abs() * 20.) * 0.0002).clamp(0.09, 0.17);
        let mut candidates = [(0f32, usize::MAX); 4];
        let mut count = 0;
        for i in 0..4 {
            let j = 26 + 4 * i;
            let (x, y, z, curl) = (p[j], p[j + 1], p[j + 2], p[j + 3]);
            let (bx, bz) = (kx + x * c + z * s, kz - x * s + z * c);
            let mut f = self.feet[i].unwrap_or(Foot {
                x: bx,
                z: bz,
                rx: 0.,
                rz: 0.,
                h: 0.,
                step: None,
                down: true,
                bx,
                bz,
                curl,
            });
            f.bx = bx;
            f.bz = bz;
            f.curl = curl;
            if airborne || y > 0.9 {
                f.step = None;
                f.down = false;
                let d = (-dt / if airborne { 0.05 } else { 0.04 }).exp();
                f.rx *= d;
                f.rz *= d;
                f.h *= d;
            } else if let Some(mut step) = f.step {
                step.u = (step.u + dt / step.dur).min(1.);
                let ease = smooth(0., 1., step.u);
                let lead = (
                    bx + (vel.0 * step.dur * 0.6).clamp(-14., 14.),
                    bz + (vel.1 * step.dur * 0.6).clamp(-14., 14.),
                );
                let weight = 1. - smooth(0.35, 0.70, step.u);
                let target = if let Some(t) = step.target {
                    (t.0 + (lead.0 - t.0) * weight, t.1 + (lead.1 - t.1) * weight)
                } else {
                    lead
                };
                step.target = Some(target);
                f.rx = step.start.0 + (target.0 - step.start.0) * ease - bx;
                f.rz = step.start.1 + (target.1 - step.start.1) * ease - bz;
                let arc = (std::f32::consts::PI * step.u).sin();
                f.h = step.lift * arc;
                f.curl = f.curl.max(0.5 * arc);
                if step.u >= 1. {
                    f.step = None;
                    f.down = true;
                    f.h = 0.;
                } else {
                    f.step = Some(step);
                }
            } else {
                if f.down {
                    f.rx = f.x - bx;
                    f.rz = f.z - bz;
                } else {
                    f.down = true;
                }
                f.h *= (-dt / 0.03).exp();
                candidates[count] = (f.rx.hypot(f.rz * jq), i);
                count += 1;
            }
            self.feet[i] = Some(f);
        }
        candidates[..count].sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut air = self
            .feet
            .iter()
            .filter(|v| v.is_some_and(|f| f.step.is_some()))
            .count();
        let thresh = if settling { 2.2 } else { 9. };
        let max = 17. * if clip == 2 { 1.4 } else { 1. };
        for &(error, i) in &candidates[..count] {
            let partner = self.feet[i ^ 1].is_some_and(|f| f.step.is_some());
            if error > max || (error > thresh && air < 2 && !partner) {
                if let Some(mut f) = self.feet[i] {
                    f.step = Some(Step {
                        u: 0.,
                        dur: duration * if error > max { 0.75 } else { 1. },
                        start: (f.x, f.z),
                        target: None,
                        lift: (3. + error * 0.35).clamp(3., 9.),
                    });
                    self.feet[i] = Some(f);
                    air += 1;
                }
            }
        }
        for i in 0..4 {
            if let Some(mut f) = self.feet[i] {
                // Clamp rare discontinuity from a desktop DPI/monitor change to normal IK reach.
                f.rx = f.rx.clamp(-28., 28.);
                f.rz = f.rz.clamp(-34., 34.);
                f.x = f.bx + f.rx;
                f.z = f.bz + f.rz;
                self.feet[i] = Some(f);
                let (vx, vz) = (f.x - kx, f.z - kz);
                let j = 26 + 4 * i;
                p[j] = vx * c - vz * s;
                p[j + 2] = vx * s + vz * c;
                p[j + 1] += f.h;
                p[j + 3] = f.curl;
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn feet_finite_across_pivots() {
        let mut f = Planner::default();
        for n in 0..600 {
            let a = n as f32 / 50.;
            let mut p = crate::rig::pose(1, (a * 2.).fract(), a);
            f.apply(&mut p, 0.01, (a * 15., a.sin() * 8.), a, 1., 1, true, true);
            assert!(p.iter().all(|v| v.is_finite()));
            crate::rig::Rig::solve(&p, a);
        }
    }
}
