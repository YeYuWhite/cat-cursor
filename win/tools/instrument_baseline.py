"""Apply timing-only probes to a separate checkout of the v0.1.0 Windows source.
Run from project root, pointing at the baseline checkout's win directory.
This does not change the original timer, rendering, input or z-order logic.
"""
from pathlib import Path
import shutil,sys
def main():
    root=Path(sys.argv[1]).resolve(); assert (root/'Cargo.toml').is_file() and 'version = "0.1.0"' in (root/'Cargo.toml').read_text('utf8')
    shutil.copyfile(Path(__file__).resolve().parents[1]/'src/perf.rs',root/'src/perf.rs')
    m=root/'src/main.rs';s=m.read_text("utf8").replace("mod render;","mod render;\nmod perf;");m.write_text(s,"utf8")
    m=root/'Cargo.toml';s=m.read_text("utf8").replace('"Win32_Graphics_Gdi"','"Win32_Graphics_Gdi","Win32_Graphics_Dwm"');m.write_text(s,"utf8")
    m=root/'src/desktop.rs';s=m.read_text("utf8").replace('    stats: Vec<(usize, usize)>,','    stats: Vec<(usize, usize)>,\n    perf:crate::perf::Perf,\n    last_memory:Instant,').replace('        stats: vec![],','        stats: vec![],\n        perf:crate::perf::Perf::default(),\n        last_memory:Instant::now(),').replace("    a.show();","    if a.bench==\"sleep\"{a.b.force(6);a.b.idle=10.;}\n    if a.testing { a.perf.start(a.start); }\n    a.show();",1)
    s=s.replace("            self.cadence(if self.b.clip == 6 {","            if self.testing {self.perf.observe(now);}\n            self.cadence(if self.b.clip == 6 {",1)
    s=s.replace('        r.pop();','        r.pop();\n        r.push_str(&self.perf.summary());',1)
    s=s.replace('        if self.testing {\n            self.stats.push(mem());','        if self.testing && now-self.last_memory>=std::time::Duration::from_millis(100) {\n            self.stats.push(mem());\n            self.last_memory=now;',1)
    s=s.replace('            if self.bench == "idle" {','            if matches!(self.bench.as_str(),"idle"|"sleep") {',1).replace('"idle", "active", "pause", "smoke"','"idle", "active", "pause", "smoke", "sleep"').replace('    let p = pt();\n    let mut o = if testing','    let p = if matches!(bench.as_str(),"idle"|"sleep"){POINT{x:240,y:240}}else{pt()};\n    let mut o = if testing',1)
    m.write_text(s,"utf8")
if __name__=='__main__':main()
