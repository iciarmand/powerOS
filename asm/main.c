/*
 * powercpu: print the CPU architecture and features detected by the
 * assembly routines in cpu_x86_64.S or cpu_aarch64.S.
 *
 * Usage: powercpu [--short]
 */
#include <stdint.h>
#include <stdio.h>
#include <string.h>

/* Implemented in Assembly (CPU-specific file). */
uint32_t power_arch_id(void);
uint32_t power_cpu_features(void);

#define ARCH_X86_64 1u
#define ARCH_AARCH64 2u

#define FEAT_SIMD (1u << 0)
#define FEAT_WIDE_SIMD (1u << 1)
#define FEAT_CRYPTO (1u << 2)
#define FEAT_VIRT (1u << 3)

int main(int argc, char **argv) {
    const int short_mode = argc > 1 && strcmp(argv[1], "--short") == 0;
    const uint32_t arch = power_arch_id();
    const uint32_t features = power_cpu_features();

    const char *arch_name = "unknown";
    if (arch == ARCH_X86_64) {
        arch_name = "x86_64";
    } else if (arch == ARCH_AARCH64) {
        arch_name = "aarch64";
    }

    if (short_mode) {
        printf("%s\n", arch_name);
        return 0;
    }

    printf("architecture: %s\n", arch_name);
    printf("features:");
    if (features & FEAT_SIMD) {
        printf(" simd");
    }
    if (features & FEAT_WIDE_SIMD) {
        printf(" wide-simd");
    }
    if (features & FEAT_CRYPTO) {
        printf(" crypto");
    }
    if (features & FEAT_VIRT) {
        printf(" virtualization");
    }
    printf("\n");
    return 0;
}
