//! CPU architecture and feature detection.
//!
//! The low-level detection lives in Assembly (`asm/cpu_x86_64.S` for x86_64,
//! `asm/cpu_aarch64.S` for aarch64). `build.rs` assembles the file for the
//! target architecture and links it in.
//!
//! Feature bits returned by `power_cpu_features`:
//!   bit 0: SIMD (SSE2 on x86_64, ASIMD on aarch64)
//!   bit 1: wide SIMD (AVX2 on x86_64, SVE on aarch64)
//!   bit 2: hardware crypto (AES-NI on x86_64, AES on aarch64)
//!   bit 3: virtualization (VMX on x86_64, EL2 present on aarch64)

pub const ARCH_UNKNOWN: u32 = 0;
pub const ARCH_X86_64: u32 = 1;
pub const ARCH_AARCH64: u32 = 2;

pub const FEAT_SIMD: u32 = 1 << 0;
pub const FEAT_WIDE_SIMD: u32 = 1 << 1;
pub const FEAT_CRYPTO: u32 = 1 << 2;
pub const FEAT_VIRT: u32 = 1 << 3;

extern "C" {
    /// Assembly: returns 1 for x86_64, 2 for aarch64.
    fn power_arch_id() -> u32;
    /// Assembly: returns the feature mask above.
    fn power_cpu_features() -> u32;
}

pub fn detect() -> (u32, u32) {
    // SAFETY: the Assembly routines read CPU registers (cpuid / ID_AA64*
    // system registers). They take no pointers and have no memory effects.
    unsafe { (power_arch_id(), power_cpu_features()) }
}

pub fn arch_name(arch: u32) -> &'static str {
    match arch {
        ARCH_X86_64 => "x86_64",
        ARCH_AARCH64 => "aarch64",
        ARCH_UNKNOWN => "unknown",
        _ => "unknown",
    }
}

pub fn report(arch: u32, features: u32) -> String {
    let mut out = format!("architecture: {}\nfeatures:", arch_name(arch));
    if features & FEAT_SIMD != 0 {
        out.push_str(" simd");
    }
    if features & FEAT_WIDE_SIMD != 0 {
        out.push_str(" wide-simd");
    }
    if features & FEAT_CRYPTO != 0 {
        out.push_str(" crypto");
    }
    if features & FEAT_VIRT != 0 {
        out.push_str(" virtualization");
    }
    out.push('\n');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_lists_requested_features() {
        assert_eq!(
            report(ARCH_X86_64, FEAT_SIMD | FEAT_CRYPTO),
            "architecture: x86_64\nfeatures: simd crypto\n"
        );
        assert_eq!(report(ARCH_AARCH64, 0), "architecture: aarch64\nfeatures:\n");
        assert_eq!(report(99, 0), "architecture: unknown\nfeatures:\n");
    }

    #[test]
    fn detect_matches_target_architecture() {
        let (arch, features) = detect();
        #[cfg(target_arch = "x86_64")]
        {
            assert_eq!(arch, ARCH_X86_64);
            assert!(features & FEAT_SIMD != 0, "x86_64 always has SSE2");
        }
        #[cfg(target_arch = "aarch64")]
        {
            assert_eq!(arch, ARCH_AARCH64);
            assert!(features & FEAT_SIMD != 0, "aarch64 always has ASIMD");
        }
    }
}
