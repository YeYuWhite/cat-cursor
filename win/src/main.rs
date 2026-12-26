#![cfg_attr(not(test), windows_subsystem = "windows")]
mod brain;
mod desktop;
mod inspector;
mod render;
mod rig;
mod sound;
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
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
    if args.first().map(String::as_str) == Some("--render-qa") {
        let dir = std::path::Path::new(args.get(1).map(String::as_str).unwrap_or("qa"));
        std::fs::create_dir_all(dir).unwrap();
        for i in 0..17 {
            for j in 0..5 {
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
