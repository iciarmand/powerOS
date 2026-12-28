//! powercpu: print the CPU architecture and features.
//!
//! Usage: powercpu [--short]

mod cpu;

use std::env;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let (arch, features) = cpu::detect();

    if args.first().map(String::as_str) == Some("--short") {
        println!("{}", cpu::arch_name(arch));
    } else {
        print!("{}", cpu::report(arch, features));
    }
}
