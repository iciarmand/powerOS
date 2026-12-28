/* powercpu CPU detection for aarch64 (GNU as). */

    .text

/* uint32_t power_arch_id(void) -> 2 for aarch64 */
    .globl power_arch_id
    .type power_arch_id, %function
power_arch_id:
    mov w0, #2
    ret
    .size power_arch_id, .-power_arch_id

/*
 * uint32_t power_cpu_features(void)
 * bit 0: ASIMD (baseline SIMD, mandatory on AArch64)
 * bit 1: SVE (wide SIMD)
 * bit 2: AES
 * bit 3: EL2 present (virtualization support)
 */
    .globl power_cpu_features
    .type power_cpu_features, %function
power_cpu_features:
    mov w0, #1                /* ASIMD is always available */
    mrs x1, id_aa64pfr0_el1
    ubfm x2, x1, #32, #35     /* SVE field [35:32] */
    cbz x2, .Lno_sve
    orr w0, w0, #2
.Lno_sve:
    ubfm x2, x1, #8, #11      /* EL2 field [11:8]; 0 means not implemented */
    cbz x2, .Lno_virt
    orr w0, w0, #8
.Lno_virt:
    mrs x1, id_aa64isar0_el1
    ubfm x2, x1, #4, #7       /* AES field [7:4] */
    cbz x2, .Ldone
    orr w0, w0, #4
.Ldone:
    ret
    .size power_cpu_features, .-power_cpu_features

    .section .note.GNU-stack,"",@progbits
