#include "powerbox.h"

#include <stdio.h>
#include <string.h>

#define PREFIX "powerbox-"

int powerbox_container_name(const char *image, char *out, size_t out_size) {
    int written = snprintf(out, out_size, PREFIX "%s", image);
    if (written < 0 || (size_t)written >= out_size) {
        return -1;
    }
    for (char *p = out + strlen(PREFIX); *p != '\0'; p++) {
        if (*p == '/' || *p == ':' || *p == '.') {
            *p = '-';
        }
    }
    return 0;
}
