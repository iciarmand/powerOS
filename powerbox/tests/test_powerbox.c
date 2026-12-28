/* Unit tests for powerbox name handling. */
#include <stdio.h>
#include <string.h>

#include "powerbox.h"

static int failures = 0;

#define CHECK(cond)                                                          \
    do {                                                                     \
        if (!(cond)) {                                                       \
            fprintf(stderr, "FAIL %s:%d: %s\n", __FILE__, __LINE__, #cond); \
            failures++;                                                      \
        }                                                                    \
    } while (0)

int main(void) {
    char buf[256];

    CHECK(powerbox_container_name("localhost/poweros/ubuntu:26.04", buf, sizeof buf) == 0);
    CHECK(strcmp(buf, "powerbox-localhost-poweros-ubuntu-26-04") == 0);

    CHECK(powerbox_container_name("ubuntu", buf, sizeof buf) == 0);
    CHECK(strcmp(buf, "powerbox-ubuntu") == 0);

    char tiny[8];
    CHECK(powerbox_container_name("localhost/poweros/ubuntu:26.04", tiny, sizeof tiny) == -1);

    /* An exact fit must succeed. */
    char exact[sizeof("powerbox-ubuntu")];
    CHECK(powerbox_container_name("ubuntu", exact, sizeof exact) == 0);
    CHECK(strcmp(exact, "powerbox-ubuntu") == 0);

    if (failures > 0) {
        fprintf(stderr, "%d powerbox test(s) failed\n", failures);
        return 1;
    }
    printf("powerbox tests ok\n");
    return 0;
}
