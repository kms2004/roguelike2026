use std::env;
use std::path::Path;
use std::process::Command;

#[cfg(target_family = "unix")]
static WINDOWS: bool = false;
// #[cfg(target_family = "windows")]
// static WINDOWS: bool = true;

fn main() {
    let out_dir = env::var("OUT_DIR").unwrap();
    build_lib(&out_dir, "gcc", "ar", "general");
    if WINDOWS {
        build_lib(
            &out_dir,
            "x86_64-w64-mingw32-gcc",
            "x86_64-w64-mingw32-ar",
            "windows-bind",
        );
    } else {
        build_lib(&out_dir, "gcc", "ar", "linux-bind");
    }
    println!("cargo::rustc-link-search=native={}", out_dir);
    println!("cargo::rerun-if-changed=NULL");
}

pub fn build_lib(out_dir: &str, path_gcc: &str, path_ar: &str, source: &str) {
    let source_lib = format!("c/{}.c", source);
    let source_build = format!("{}.o", source);
    let source_archive = format!("lib{}.a", source);
    match Command::new(path_gcc)
        .args(&[&source_lib, "-c", "-fPIC", "-o"])
        .arg(&format!("{}/{}", out_dir, source_build))
        .status()
    {
        Ok(_) => (),
        Err(err) => eprintln!("({}) gcc error: {:?}", source, err),
    };

    match Command::new(path_ar)
        .args(&["crus", &source_archive, &source_build])
        .current_dir(&Path::new(&out_dir))
        .status()
    {
        Ok(_) => (),
        Err(err) => eprintln!("({}) ar error: {:?}", source, err),
    };
    println!("cargo::rustc-link-lib=static={}", source);
}
