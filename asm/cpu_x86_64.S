/* powercpu CPU detection for x86_64 (GNU as, AT&T syntax). */

    .text

/* uint32_t power_arch_id(void) -> 1 for x86_64 */
    .globl power_arch_id
    .type power_arch_id, @function
power_arch_id:
    movl $1, %eax
    ret
    .size power_arch_id, .-power_arch_id

/*
 * uint32_t power_cpu_features(void)
 * bit 0: SSE2 (baseline SIMD)
 * bit 1: AVX2 (wide SIMD)
 * bit 2: AES-NI (hardware crypto)
 * bit 3: VMX (Intel virtualization)
 */
    .globl power_cpu_features
    .type power_cpu_features, @function
power_cpu_features:
    pushq %rbx                /* cpuid clobbers rbx; rbx is callee-saved */
    xorl %r8d, %r8d           /* result mask */

    xorl %eax, %eax
    cpuid                     /* eax = highest basic leaf */
    cmpl $1, %eax
    jb .Ldone

    movl $1, %eax
    cpuid                     /* edx: features; ecx: features */
    testl $(1 << 26), %edx    /* SSE2 */
    jz .Lno_sse2
    orl $1, %r8d
.Lno_sse2:
    testl $(1 << 25), %ecx    /* AES-NI */
    jz .Lno_aes
    orl $(1 << 2), %r8d
.Lno_aes:
    testl $(1 << 5), %ecx     /* VMX */
    jz .Lno_vmx
    orl $(1 << 3), %r8d
.Lno_vmx:

    xorl %eax, %eax
    cpuid
    cmpl $7, %eax             /* structured extended leaves start at 7 */
    jb .Ldone

    movl $7, %eax
    xorl %ecx, %ecx
    cpuid                     /* ebx bit 5 = AVX2 */
    testl $(1 << 5), %ebx
    jz .Ldone
    orl $(1 << 1), %r8d

.Ldone:
    movl %r8d, %eax
    popq %rbx
    ret
    .size power_cpu_features, .-power_cpu_features

    .section .note.GNU-stack,"",@progbits
