//! Assemble the low-level CPU detection routines for the target architecture
//! and link them into powercpu as a static library.

use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

fn run(cmd: &mut Command) {
    let status = cmd
        .status()
        .unwrap_or_else(|e| panic!("failed to start {:?}: {e}", cmd));
    assert!(status.success(), "command failed: {:?}", cmd);
}

fn main() {
    let arch = env::var("CARGO_CFG_TARGET_ARCH").expect("CARGO_CFG_TARGET_ARCH is set by cargo");
    let source = match arch.as_str() {
        "x86_64" => "../asm/cpu_x86_64.S",
        "aarch64" => "../asm/cpu_aarch64.S",
        other => panic!("powercpu: unsupported target architecture: {other}"),
    };

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let asm_path: PathBuf = manifest_dir.join(source);
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let obj = out_dir.join("cpu.o");
    let lib = out_dir.join("libpowercpu_asm.a");

    println!("cargo:rerun-if-changed={}", asm_path.display());
    println!("cargo:rerun-if-env-changed=CC");

    let cc = env::var("CC").unwrap_or_else(|_| "cc".to_string());
    run(Command::new(&cc).args([
        "-c",
        asm_path.to_str().unwrap(),
        "-o",
        obj.to_str().unwrap(),
    ]));
    run(Command::new("ar").args([
        "crs",
        lib.to_str().unwrap(),
        obj.to_str().unwrap(),
    ]));

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=powercpu_asm");

    let _ = Path::new(&source);
}
