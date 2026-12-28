/*
 * powerbox: Distrobox-equivalent container tool on Docker or containerd (nerdctl).
 * No Podman. Uses the power-ubuntu image by default.
 *
 * Usage: powerbox <enter|create|list|stop|rm|help> [args]
 * Environment: POWERBOX_RUNTIME=docker|nerdctl (default: docker)
 */
#define _POSIX_C_SOURCE 200809L

#include <errno.h>
#include <fcntl.h>
#include <pwd.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/types.h>
#include <sys/wait.h>
#include <unistd.h>

#define DEFAULT_IMAGE "localhost/poweros/ubuntu:26.04"
#define PREFIX "powerbox-"
#define MAX_ARGS 64
#define NAME_MAX_LEN 255

typedef struct {
    char *v[MAX_ARGS];
    int n;
} Args;

static void args_init(Args *a) { a->n = 0; }

static void args_add(Args *a, char *s) {
    if (a->n >= MAX_ARGS - 1) {
        fprintf(stderr, "powerbox: too many arguments\n");
        exit(2);
    }
    a->v[a->n++] = s;
}

static void args_finish(Args *a) { a->v[a->n] = NULL; }

static const char *runtime(void) {
    const char *rt = getenv("POWERBOX_RUNTIME");
    return (rt != NULL && *rt != '\0') ? rt : "docker";
}

/* Run argv and wait. If quiet is non-zero, stdout and stderr go to /dev/null. */
static int run_cmd(char *const argv[], int quiet) {
    pid_t pid = fork();
    if (pid < 0) {
        fprintf(stderr, "powerbox: fork: %s\n", strerror(errno));
        return 1;
    }
    if (pid == 0) {
        if (quiet) {
            int devnull = open("/dev/null", O_RDWR);
            if (devnull >= 0) {
                dup2(devnull, STDOUT_FILENO);
                dup2(devnull, STDERR_FILENO);
                if (devnull > STDERR_FILENO) {
                    close(devnull);
                }
            }
        }
        execvp(argv[0], argv);
        fprintf(stderr, "powerbox: cannot run %s: %s\n", argv[0], strerror(errno));
        _exit(127);
    }

    int status = 0;
    while (waitpid(pid, &status, 0) < 0) {
        if (errno != EINTR) {
            fprintf(stderr, "powerbox: waitpid: %s\n", strerror(errno));
            return 1;
        }
    }
    return WIFEXITED(status) ? WEXITSTATUS(status) : 1;
}

/* Build the container name for an image: powerbox-localhost-poweros-ubuntu-26-04. */
static int container_name(const char *image, char *out, size_t out_size) {
    int written = snprintf(out, out_size, PREFIX "%s", image);
    if (written < 0 || (size_t)written >= out_size) {
        fprintf(stderr, "powerbox: image name is too long\n");
        return -1;
    }
    for (char *p = out + strlen(PREFIX); *p != '\0'; p++) {
        if (*p == '/' || *p == ':' || *p == '.') {
            *p = '-';
        }
    }
    return 0;
}

static int ensure_image(const char *image) {
    Args inspect;
    args_init(&inspect);
    args_add(&inspect, (char *)runtime());
    args_add(&inspect, "image");
    args_add(&inspect, "inspect");
    args_add(&inspect, (char *)image);
    args_finish(&inspect);
    if (run_cmd(inspect.v, 1) == 0) {
        return 0;
    }

    Args pull;
    args_init(&pull);
    args_add(&pull, (char *)runtime());
    args_add(&pull, "pull");
    args_add(&pull, (char *)image);
    args_finish(&pull);
    return run_cmd(pull.v, 0);
}

static int container_exists(const char *name) {
    Args a;
    args_init(&a);
    args_add(&a, (char *)runtime());
    args_add(&a, "container");
    args_add(&a, "inspect");
    args_add(&a, (char *)name);
    args_finish(&a);
    return run_cmd(a.v, 1) == 0;
}

static void usage(FILE *out) {
    fprintf(out,
            "Usage: powerbox <command> [args]\n"
            "\n"
            "Commands:\n"
            "  enter [image] [-- cmd...]   Open a shell (or run cmd) in a container\n"
            "  create [image] [name]       Create a container without starting it\n"
            "  list                        List powerbox containers\n"
            "  stop <name>                 Stop a container\n"
            "  rm <name>                   Remove a container\n"
            "  help                        Show this help\n"
            "\n"
            "Environment:\n"
            "  POWERBOX_RUNTIME   docker (default) or nerdctl\n");
}

static int cmd_enter(int argc, char **argv) {
    const char *image = DEFAULT_IMAGE;
    int i = 0;
    if (i < argc && strcmp(argv[i], "--") != 0) {
        image = argv[i++];
    }
    if (i < argc && strcmp(argv[i], "--") == 0) {
        i++;
    }

    char name[NAME_MAX_LEN + 1];
    if (container_name(image, name, sizeof name) != 0) {
        return 1;
    }
    if (ensure_image(image) != 0) {
        return 1;
    }

    if (!container_exists(name)) {
        char home_bind[4096];
        const char *home = getenv("HOME");
        const char *user = getenv("USER");
        if (home == NULL || *home == '\0') {
            home = "/";
        }
        if (user == NULL || *user == '\0') {
            struct passwd *pw = getpwuid(getuid());
            user = (pw != NULL && pw->pw_name != NULL) ? pw->pw_name : "power";
        }
        snprintf(home_bind, sizeof home_bind, "%s:/home/%s:shared", home, user);

        Args create;
        args_init(&create);
        args_add(&create, (char *)runtime());
        args_add(&create, "create");
        args_add(&create, "-it");
        args_add(&create, "--name");
        args_add(&create, name);
        args_add(&create, "--hostname");
        args_add(&create, "powerbox");
        args_add(&create, "-v");
        args_add(&create, home_bind);
        args_add(&create, "-v");
        args_add(&create, "/dev:/dev");
        args_add(&create, "--security-opt");
        args_add(&create, "label=disable");
        args_add(&create, (char *)image);
        if (i < argc) {
            for (int j = i; j < argc; j++) {
                args_add(&create, argv[j]);
            }
        } else {
            args_add(&create, "/bin/bash");
        }
        args_finish(&create);
        if (run_cmd(create.v, 0) != 0) {
            return 1;
        }
    }

    Args start;
    args_init(&start);
    args_add(&start, (char *)runtime());
    args_add(&start, "start");
    args_add(&start, "-ai");
    args_add(&start, name);
    args_finish(&start);
    return run_cmd(start.v, 0);
}

static int cmd_create(int argc, char **argv) {
    const char *image = argc >= 1 ? argv[0] : DEFAULT_IMAGE;
    char derived[NAME_MAX_LEN + 1];
    const char *name = NULL;

    if (argc >= 2) {
        name = argv[1];
    } else {
        if (container_name(image, derived, sizeof derived) != 0) {
            return 1;
        }
        name = derived;
    }

    if (ensure_image(image) != 0) {
        return 1;
    }

    Args a;
    args_init(&a);
    args_add(&a, (char *)runtime());
    args_add(&a, "create");
    args_add(&a, "-it");
    args_add(&a, "--name");
    args_add(&a, (char *)name);
    args_add(&a, "--hostname");
    args_add(&a, "powerbox");
    args_add(&a, (char *)image);
    args_add(&a, "/bin/bash");
    args_finish(&a);
    return run_cmd(a.v, 0);
}

static int cmd_list(void) {
    Args a;
    args_init(&a);
    args_add(&a, (char *)runtime());
    args_add(&a, "ps");
    args_add(&a, "-a");
    args_add(&a, "--filter");
    args_add(&a, "name=^/" PREFIX);
    args_add(&a, "--format");
    args_add(&a, "table {{.Names}}\t{{.Image}}\t{{.Status}}");
    args_finish(&a);
    return run_cmd(a.v, 0);
}

/* Return the container name, with the powerbox prefix when it is missing. */
static const char *prefixed_name(const char *arg, char *buf, size_t buf_size) {
    if (strncmp(arg, PREFIX, strlen(PREFIX)) == 0) {
        return arg;
    }
    int written = snprintf(buf, buf_size, PREFIX "%s", arg);
    if (written < 0 || (size_t)written >= buf_size) {
        return arg;
    }
    return buf;
}

static int cmd_stop_or_rm(const char *verb, const char *arg) {
    char buf[NAME_MAX_LEN + 1];
    const char *name = prefixed_name(arg, buf, sizeof buf);

    Args a;
    args_init(&a);
    args_add(&a, (char *)runtime());
    args_add(&a, (char *)verb);
    args_add(&a, (char *)name);
    args_finish(&a);
    return run_cmd(a.v, 0);
}

int main(int argc, char **argv) {
    if (argc < 2) {
        usage(stderr);
        return 2;
    }

    const char *cmd = argv[1];
    int rest_argc = argc - 2;
    char **rest_argv = argv + 2;

    if (strcmp(cmd, "help") == 0 || strcmp(cmd, "-h") == 0 || strcmp(cmd, "--help") == 0) {
        usage(stdout);
        return 0;
    }
    if (strcmp(cmd, "enter") == 0) {
        return cmd_enter(rest_argc, rest_argv);
    }
    if (strcmp(cmd, "create") == 0) {
        return cmd_create(rest_argc, rest_argv);
    }
    if (strcmp(cmd, "list") == 0) {
        return cmd_list();
    }
    if (strcmp(cmd, "stop") == 0 || strcmp(cmd, "rm") == 0) {
        if (rest_argc < 1) {
            usage(stderr);
            return 2;
        }
        return cmd_stop_or_rm(cmd, rest_argv[0]);
    }

    usage(stderr);
    return 2;
}
