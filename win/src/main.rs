#![cfg_attr(not(test), windows_subsystem = "windows")]
mod audio_worker;
mod brain;
mod desktop;
mod dock;
mod dock_qa;
mod feet;
mod gesture;
mod inspector;
mod mouse;
mod panel;
mod perf;
mod render;
mod rig;
mod sound;
mod timing;
mod ui;
mod volume;
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--bench-head-qa") {
        let path = std::path::Path::new(&args[1]);
        let coat = args[2].parse::<usize>().unwrap().min(rig::COAT_COUNT - 1);
        let n = args[3].parse::<usize>().unwrap().clamp(128, 540);
        let scale = n as f32 / 174.;
        let mut rows = Vec::new();
        // Same renderer and pose, old exact geometry path vs selected new field.
        for clip in [3usize, 1, 7] {
            for profile in [render::HeadProfile::Legacy, render::HeadProfile::Rounded] {
                let mut c = render::Canvas::new(n);
                let mut vals = Vec::new();
                for j in 0..140 {
                    let t = (j % 120) as f32 / 120.;
                    let pose = rig::pose(clip, t, rig::REST);
                    let start = std::time::Instant::now();
                    c.draw_head_profile(&pose, rig::REST, coat, false, scale, true, profile);
                    let elapsed = start.elapsed().as_secs_f64() * 1000.;
                    std::hint::black_box(&c.px);
                    if j >= 20 {
                        vals.push(elapsed)
                    }
                }
                vals.sort_by(|a, b| a.total_cmp(b));
                rows.push(format!("{{\"clip\":{clip},\"profile\":\"{profile:?}\",\"n\":{n},\"coat\":{coat},\"samples\":{},\"p50_ms\":{:.4},\"p95_ms\":{:.4},\"p99_ms\":{:.4}}}",vals.len(),vals[59],vals[113],vals[118]));
            }
        }
        std::fs::write(path, format!("[{}]", rows.join(","))).unwrap();
        return;
    }
    if args.first().map(String::as_str) == Some("--companion-qa") {
        dock_qa::run(std::path::Path::new(&args[1]));
        return;
    }
    if args.first().map(String::as_str) == Some("--audio-probe") {
        let (n, c, r, ok) = volume::probe();
        std::fs::write(&args[1],format!("{{\"endpoints\":{},\"registered_callbacks\":{},\"readable\":{},\"synthetic_callback\":{}}}",n,c,r,ok)).unwrap();
        return;
    }
    if args.first().map(String::as_str) == Some("--export-rgba") {
        let mut c = render::Canvas::new(256);
        c.draw(&rig::pose(0, 0.06, rig::REST), rig::REST, 0, false, 2.38);
        let mut raw = Vec::with_capacity(256 * 256 * 4);
        for &v in &c.px {
            let [b, g, r, a] = v.to_le_bytes();
            let u = |k: u8| {
                if a == 0 {
                    0
                } else {
                    ((k as u32 * 255 / a as u32).min(255)) as u8
                }
            };
            raw.extend([u(r), u(g), u(b), a]);
        }
        std::fs::write(&args[1], raw).unwrap();
        return;
    }
    // Geometry-review path, exercises the exact runtime Canvas at a fixed real pose.
    // Arguments: output.ppm clip phase yaw coat profile soft [canvas-size].
    if args.first().map(String::as_str) == Some("--render-head-qa") {
        let path = std::path::Path::new(&args[1]);
        let clip = args[2].parse::<usize>().unwrap().min(16);
        let phase = args[3].parse::<f32>().unwrap().clamp(0., 1.);
        let yaw = args[4].parse::<f32>().unwrap();
        let coat = args[5].parse::<usize>().unwrap().min(rig::COAT_COUNT - 1);
        let profile = render::HeadProfile::from_index(args[6].parse().unwrap());
        let soft = args[7].parse::<u8>().unwrap() != 0;
        let n = args
            .get(8)
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(384)
            .clamp(192, 1024);
        let mut c = render::Canvas::new(n);
        c.draw_head_profile(
            &rig::pose(clip, phase, yaw),
            yaw,
            coat,
            false,
            n as f32 / 192. * 1.3,
            soft,
            profile,
        );
        c.ppm(path);
        return;
    }
    if args.first().map(String::as_str) == Some("--render-clip") {
        let dir = std::path::Path::new(&args[1]);
        let clip = args[2].parse::<usize>().unwrap().min(16);
        let count = args[3].parse::<usize>().unwrap().clamp(2, 180);
        let yaw = args
            .get(4)
            .and_then(|v| v.parse().ok())
            .unwrap_or(rig::REST);
        let coat = args
            .get(5)
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0)
            .min(rig::COAT_COUNT - 1);
        std::fs::create_dir_all(dir).unwrap();
        let mut c = render::Canvas::new(192);
        for i in 0..count {
            c.draw(
                &rig::pose(clip, i as f32 / (count - 1) as f32, yaw),
                yaw,
                coat,
                false,
                1.3,
            );
            c.ppm(&dir.join(format!("{i:03}.ppm")));
        }
        return;
    }
    if args.first().map(String::as_str) == Some("--render-qa") {
        let dir = std::path::Path::new(args.get(1).map(String::as_str).unwrap_or("qa"));
        std::fs::create_dir_all(dir).unwrap();
        for i in 0..17 {
            for j in 0..rig::COAT_COUNT {
                let mut c = render::Canvas::new(192);
                c.draw(&rig::pose(i, 0.38, rig::REST), rig::REST, j, false, 1.3);
                c.ppm(&dir.join(format!("{i:02}-{j}.ppm")));
            }
        }
        return;
    }
    if let Err(err) = unsafe { desktop::run(&args) } {
        unsafe { desktop::error(&err) }
    }
}
