//! Assemble the low-level CPU detection routines for the target architecture
//! and link them into powercpu as a static library.

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn run(cmd: &mut Command) {
    let status = cmd
        .status()
        .unwrap_or_else(|e| panic!("failed to start {:?}: {e}", cmd));
    assert!(status.success(), "command failed: {:?}", cmd);
}

fn tool(target_key: &str, generic: &str, default: &str) -> String {
    println!("cargo:rerun-if-env-changed={target_key}");
    println!("cargo:rerun-if-env-changed={generic}");
    for key in [target_key, generic] {
        if let Ok(value) = env::var(key) {
            if !value.is_empty() {
                return value;
            }
        }
    }
    default.to_string()
}

fn main() {
    let arch = env::var("CARGO_CFG_TARGET_ARCH").expect("CARGO_CFG_TARGET_ARCH is set by cargo");
    let source = match arch.as_str() {
        "x86_64" => "../asm/cpu_x86_64.S",
        "aarch64" => "../asm/cpu_aarch64.S",
        other => panic!("powercpu: unsupported target architecture: {other}"),
    };

    let target = env::var("TARGET").expect("TARGET is set by cargo");
    let suffix = target.replace('-', "_");
    let cc = tool(&format!("CC_{suffix}"), "CC", "cc");
    let ar = tool(&format!("AR_{suffix}"), "AR", "ar");

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let asm_path: PathBuf = manifest_dir.join(source);
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let obj = out_dir.join("cpu.o");
    let lib = out_dir.join("libpowercpu_asm.a");

    println!("cargo:rerun-if-changed={}", asm_path.display());

    run(Command::new(&cc).args([
        "-c",
        asm_path.to_str().unwrap(),
        "-o",
        obj.to_str().unwrap(),
    ]));
    run(Command::new(&ar).args([
        "crs",
        lib.to_str().unwrap(),
        obj.to_str().unwrap(),
    ]));

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=powercpu_asm");
}
