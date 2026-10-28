use std::env;
use std::path::Path;
use std::process::Command;

fn main() {
    let out_dir = env::var("OUT_DIR").unwrap();
    // #[cfg(target_family = "windows")]
    //build_windows(&out_dir);
    // #[cfg(target_family = "unix")]
    build_linux(&out_dir);
}

pub fn build_linux(out_dir: &str) {
    match Command::new("gcc")
        .args(&["c/termios-bind.c", "-c", "-fPIC", "-o"])
        .arg(&format!("{}/termios-bind.o", out_dir))
        .status()
    {
        Ok(_) => (),
        Err(err) => println!("gcc error: {:?}", err),
    };

    match Command::new("ar")
        .args(&["crus", "libtermios-bind.a", "termios-bind.o"])
        .current_dir(&Path::new(&out_dir))
        .status()
    {
        Ok(_) => (),
        Err(err) => println!("ar error: {:?}", err),
    };

    println!("cargo::rustc-link-search=native={}", out_dir);
    println!("cargo::rustc-link-lib=static=termios-bind");
    println!("cargo::rerun-if-changed=NULL");
}

pub fn build_windows(out_dir: &str) {
    Command::new("x86_64-w64-mingw32-gcc")
        .args(&["c/windows-bind.c", "-c", "-fPIC", "-o"])
        .arg(&format!("{}/windows-bind.o", out_dir))
        .status()
        .unwrap();

    Command::new("x86_64-w64-mingw32-ar")
        .args(&["crus", "libwindows-bind.a", "windows-bind.o"])
        .current_dir(&Path::new(&out_dir))
        .status()
        .unwrap();

    println!("cargo::rustc-link-search=native={}", out_dir);
    println!("cargo::rustc-link-lib=static=windows-bind");
    println!("cargo::rerun-if-changed=NULL");
}
