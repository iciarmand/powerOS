#ifndef POWEROS_POWERBOX_H
#define POWEROS_POWERBOX_H

#include <stddef.h>

/*
 * Build the container name for an image:
 *   localhost/poweros/ubuntu:26.04 -> powerbox-localhost-poweros-ubuntu-26-04
 * Returns 0 on success, -1 when the name does not fit in out.
 */
int powerbox_container_name(const char *image, char *out, size_t out_size);

#endif
