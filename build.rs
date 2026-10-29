use std::env;
use std::path::Path;
use std::process::Command;
fn main() {
    let out_dir = env::var("OUT_DIR").unwrap();
    let path_gcc;
    let path_ar;
    let os = env::var("CARGO_CFG_TARGET_OS").unwrap();
    if os == "windows" {
        path_gcc = "x86_64-w64-mingw32-gcc";
        path_ar = "x86_64-w64-mingw32-ar";
        // os_lib = "windows-bind";
    } else {
        path_gcc = "gcc";
        path_ar = "ar";
        // os_lib = "linux-bind";
    }
    build_lib(&out_dir, path_gcc, path_ar, "general");

    build_lib(&out_dir, path_gcc, path_ar, &format!("{}-bind", os));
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
