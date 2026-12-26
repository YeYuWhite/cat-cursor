//! Deterministic opt-in testing only, no physical pointer injection.
use crate::{
    brain::{Brain, Options},
    dock,
    render::Canvas,
    rig::{project, V},
};
use std::{io::Write, path::Path};
pub const CASES: [&str; 9] = [
    "companion-west",
    "companion-east",
    "companion-north",
    "companion-south",
    "companion-top-left",
    "companion-top-right",
    "companion-bottom-left",
    "companion-bottom-right",
    "companion-revisit",
];
pub fn is_case(s: &str) -> bool {
    CASES.contains(&s)
}
pub fn point(case: &str, t: f32, a: [f32; 4], unit: f32) -> (f32, f32) {
    let (cx, cy) = ((a[0] + a[2]) * 0.5, (a[1] + a[3]) * 0.5);
    let dx = ((a[2] - a[0]) * 0.34).min(260. * unit);
    let dy = ((a[3] - a[1]) * 0.35).min(235. * unit);
    let side = match case {
        "companion-west" | "companion-revisit" => (-dx, 0.),
        "companion-east" => (dx, 0.),
        "companion-north" => (0., -dy),
        "companion-south" => (0., dy),
        _ => (0., 0.),
    };
    let start = (cx + side.0, cy + side.1);
    let g = 5. * unit;
    let end = match case {
        "companion-top-left" => (a[0] + g, a[1] + g),
        "companion-top-right" => (a[2] - g, a[1] + g),
        "companion-bottom-left" => (a[0] + g, a[3] - g),
        "companion-bottom-right" => (a[2] - g, a[3] - g),
        _ => (cx, cy),
    };
    // A real continuous approach, then stop; tiny sub-pixel jitter, and one deliberate revisit.
    let len = if side.0 != 0. || side.1 != 0. {
        0.25
    } else {
        0.60
    };
    let k = ((t - 0.42) / len).clamp(0., 1.);
    let mut p = (
        start.0 + (end.0 - start.0) * k,
        start.1 + (end.1 - start.1) * k,
    );
    if t > 2.10 && t < 2.55 {
        let w = (t - 2.10) * 27.;
        let amp = 0.70 * unit;
        p.0 += w.sin() * amp;
        p.1 += w.cos() * amp * 0.7;
    }
    if case == "companion-revisit" && t > 2.80 {
        let q = ((t - 2.80) / 0.28).clamp(0., 1.);
        p = (end.0 + (start.0 - end.0) * q, end.1 + (start.1 - end.1) * q);
    }
    p
}
pub fn run(out: &Path) {
    std::fs::create_dir_all(out).unwrap();
    let area = [0., 0., 640., 420.];
    let dt = 1. / 165.;
    let mut report = std::io::BufWriter::new(std::fs::File::create(out.join("trace.csv")).unwrap());
    writeln!(
        report,
        "case,time,px,py,bodyx,bodyy,slot,clip,yaw,overflow,targeterr,frame,wx,wy,n"
    )
    .unwrap();
    for case in CASES {
        let p = point(case, 0., area, 1.);
        let mut b = Brain::new(p.0, p.1);
        let mut o = Options::default();
        o.companion = true;
        o.shake = false;
        o.nap = false;
        o.sound = false;
        b.set_companion_area(Some(area));
        let n = 144usize;
        let s = 46. / 60.;
        let mut c = Canvas::new(n);
        for j in 0..=(165 * 5) {
            let time = j as f32 * dt;
            let p = point(case, time, area, 1.);
            b.update(dt, p.0, p.1, o);
            if j % 20 != 0 && j < 165 * 5 {
                continue;
            }
            let d = b.companion_target().expect("target");
            let body = b.companion_body(o.size);
            let error = (body.0 - d.body.0).hypot(body.1 - d.body.1);
            let anchor = project(V(0., 0., 41.8).yaw(b.yaw));
            let (wx, wy) = (
                (b.x - (n as f32 * 0.5 + anchor.0 * s)).round() as i32,
                (b.y - (n as f32 * 0.5 + 33.6 * s + anchor.1 * s)).round() as i32,
            );
            let name = format!("{case}-{j:04}.bgra");
            c.draw_style(&b.pose, b.yaw, o.coat, false, s, true);
            let bytes: Vec<u8> = c.px.iter().flat_map(|x| x.to_le_bytes()).collect();
            std::fs::write(out.join(&name), bytes).unwrap();
            writeln!(report,"{case},{time:.4},{:.2},{:.2},{:.2},{:.2},{},{},{:.4},{:.2},{error:.2},{name},{wx},{wy},{n}",p.0,p.1,body.0,body.1,dock::NAMES[d.slot],b.clip,b.yaw,d.overflow).unwrap();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn go(case: &str, hz: f32) -> (usize, usize, usize, f32, usize) {
        let a = [0., 0., 640., 420.];
        let p = point(case, 0., a, 1.);
        let mut b = Brain::new(p.0, p.1);
        b.set_companion_area(Some(a));
        let mut o = Options::default();
        o.companion = true;
        o.nap = false;
        o.shake = false;
        let mut before = usize::MAX;
        let mut after = usize::MAX;
        for i in 0..=(5. * hz) as usize {
            let t = i as f32 / hz;
            let q = point(case, t, a, 1.);
            b.update(1. / hz, q.0, q.1, o);
            if (t - 2.).abs() < 1. / hz * 0.5 {
                before = b.companion_target().unwrap().slot;
            }
            if (t - 2.65).abs() < 1. / hz * 0.6 {
                after = b.companion_target().unwrap().slot;
            }
        }
        let d = b.companion_target().unwrap();
        let body = b.companion_body(o.size);
        let err = (body.0 - d.body.0).hypot(body.1 - d.body.1);
        (before, after, d.slot, err, b.clip)
    }
    #[test]
    fn stationary_jitter_and_distinct_approaches() {
        for hz in [60., 165., 300.] {
            let cases = &CASES[..4];
            let results: Vec<_> = cases.iter().map(|c| go(c, hz)).collect();
            eprintln!("{hz} approaches: {results:?}");
            for r in &results {
                assert_eq!(r.0, r.1, "subpixel jitter changed side");
                assert!(r.3 < 3. && r.4 == 3, "must settle at target");
            }
            // We want genuine variety, not a random side or a fixed right-hand seat.
            let slots: std::collections::BTreeSet<_> = results.iter().map(|r| r.2).collect();
            assert!(slots.len() >= 3, "{hz}: {results:?}");
            assert!(
                matches!(results[0].2, 3..=5),
                "{hz}: west approach {:?}",
                results[0]
            );
            assert!(
                matches!(results[1].2, 0 | 1 | 7),
                "{hz}: east approach {:?}",
                results[1]
            );
        }
    }
    #[test]
    fn finite_and_corner_safe() {
        for case in &CASES[4..8] {
            let r = go(case, 165.);
            eprintln!("{case}: {r:?}");
            assert!(r.3 < 3. && r.4 == 3);
            // Each chosen quadrant points into the screen, not towards its corner.
            let allowed = match *case {
                "companion-top-left" => [0, 1, 2],
                "companion-top-right" => [2, 3, 4],
                "companion-bottom-left" => [0, 6, 7],
                _ => [4, 5, 6],
            };
            assert!(allowed.contains(&r.2), "{case}: {r:?}");
        }
        let r = go("companion-revisit", 165.);
        assert_ne!(
            r.0, r.2,
            "new genuine movement should allow new seat: {r:?}"
        );
    }
}
