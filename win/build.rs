use std::{env, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=assets/cat.ico");
    println!("cargo:rerun-if-changed=assets/cat.rc");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows")
        || !std::path::Path::new("assets/cat.ico").is_file()
    {
        return;
    }
    let mut dst = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut cmd = if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        dst.push("cat.res");
        let mut c = Command::new("rc.exe");
        c.current_dir("assets")
            .args(["/nologo", "/fo"])
            .arg(&dst)
            .arg("cat.rc");
        c
    } else {
        dst.push("cat.o");
        let mut c = Command::new("windres");
        c.current_dir("assets")
            .args(["--input", "cat.rc", "--output-format", "coff", "--output"])
            .arg(&dst);
        c
    };
    if cmd.status().is_ok_and(|s| s.success()) {
        println!("cargo:rustc-link-arg-bins={}", dst.display());
    } else {
        println!("cargo:warning=Windows resource compiler unavailable; generic Explorer icon, runtime unaffected.");
    }
}
