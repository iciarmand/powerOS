// power-desktop session launcher (C++20).
// Starts the containerized GNOME session on the host Wayland display.
// The host passes the Wayland socket, the GPU devices and the audio socket.

#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <iostream>
#include <string>
#include <sys/stat.h>
#include <unistd.h>
#include <vector>

namespace {

constexpr const char *kDefaultSession = "ubuntu";

std::string env_or(const char *name, const std::string &fallback) {
    const char *value = std::getenv(name);
    if (value == nullptr || *value == '\0') {
        return fallback;
    }
    return value;
}

void usage(std::ostream &out) {
    out << "Usage: power-desktop-session [--check | --help]\n"
           "\n"
           "Starts gnome-session inside the power-desktop container on the host\n"
           "Wayland socket. Environment:\n"
           "  XDG_RUNTIME_DIR           runtime directory (default /run/user/<uid>)\n"
           "  WAYLAND_DISPLAY           Wayland socket name (default wayland-0)\n"
           "  POWER_DESKTOP_SESSION     GNOME session name (default ubuntu)\n"
           "\n"
           "Options:\n"
           "  --check   verify the Wayland socket and exit\n"
           "  --help    show this help\n";
}

// Check that runtime_dir/display is a socket. Return 0 on success.
int check_wayland(const std::string &runtime_dir, const std::string &display) {
    const std::string path = runtime_dir + "/" + display;
    struct stat st {};
    if (stat(path.c_str(), &st) != 0) {
        std::cerr << "power-desktop: no Wayland socket at " << path << "\n";
        return 1;
    }
    if (!S_ISSOCK(st.st_mode)) {
        std::cerr << "power-desktop: " << path << " is not a socket\n";
        return 1;
    }
    return 0;
}

} // namespace

int main(int argc, char **argv) {
    bool check_only = false;
    for (int i = 1; i < argc; i++) {
        if (std::strcmp(argv[i], "--help") == 0 || std::strcmp(argv[i], "-h") == 0) {
            usage(std::cout);
            return 0;
        }
        if (std::strcmp(argv[i], "--check") == 0) {
            check_only = true;
        } else {
            std::cerr << "power-desktop: unknown option: " << argv[i] << "\n";
            usage(std::cerr);
            return 2;
        }
    }

    const std::string runtime_dir =
        env_or("XDG_RUNTIME_DIR", "/run/user/" + std::to_string(getuid()));
    const std::string display = env_or("WAYLAND_DISPLAY", "wayland-0");
    const std::string session = env_or("POWER_DESKTOP_SESSION", kDefaultSession);

    if (check_wayland(runtime_dir, display) != 0) {
        return 1;
    }

    if (check_only) {
        std::cout << "power-desktop: Wayland socket ok at " << runtime_dir << "/"
                  << display << "\n";
        return 0;
    }

    setenv("XDG_RUNTIME_DIR", runtime_dir.c_str(), 1);
    setenv("WAYLAND_DISPLAY", display.c_str(), 1);
    setenv("XDG_SESSION_TYPE", "wayland", 1);
    setenv("XDG_CURRENT_DESKTOP", "GNOME", 1);

    const std::string session_arg = "--session=" + session;
    std::vector<char *> args;
    args.push_back(const_cast<char *>("dbus-run-session"));
    args.push_back(const_cast<char *>("--"));
    args.push_back(const_cast<char *>("gnome-session"));
    args.push_back(const_cast<char *>(session_arg.c_str()));
    args.push_back(nullptr);

    execvp(args[0], args.data());
    std::perror("power-desktop: exec");
    return 127;
}
