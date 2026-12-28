# powerOS top-level build file.
# Languages: Rust (pwr), C (powerbox), C++ (power-desktop), Assembly + C (powercpu).
# Targets: all, base, ubuntu, desktop, cli, powerbox, powercpu, desktop-bin, vm, check, lint, clean

IMAGE_PREFIX ?= localhost/poweros
DOCKER       ?= docker
CC           ?= gcc
CXX          ?= g++
CARGO        ?= cargo

UNAME_ARCH := $(shell uname -m)
ifeq ($(UNAME_ARCH),aarch64)
ASM_SRC := asm/cpu_aarch64.S
else
ASM_SRC := asm/cpu_x86_64.S
endif

.PHONY: all base ubuntu desktop cli cli-test powerbox powerbox-test powercpu desktop-bin vm check lint clean

all: cli powerbox powercpu desktop-bin

# Layer 1: CentOS Stream 10 / RHEL-compatible bootc base with Docker + containerd.
base:
	$(DOCKER) build \
		--build-arg HOST_PACKAGES="$$(cat /var/lib/poweros/host-packages.txt 2>/dev/null | tr '\n' ' ')" \
		-f base/Containerfile -t $(IMAGE_PREFIX)/base:latest .

# Layer 2: Ubuntu 26.04 dev toolchain container.
ubuntu:
	$(DOCKER) build -f ubuntu/Containerfile -t $(IMAGE_PREFIX)/ubuntu:26.04 ubuntu

# Layer 2: Ubuntu 26.04 GNOME 50 desktop container (C++ launcher built inside).
desktop:
	$(DOCKER) build -f desktop/Containerfile -t $(IMAGE_PREFIX)/desktop:latest desktop

# Layer 3: pwr CLI (Rust).
cli:
	cd cli && $(CARGO) build --release
	mkdir -p build
	cp cli/target/release/pwr build/pwr

cli-test:
	cd cli && $(CARGO) test

# powerbox (C) on Docker / nerdctl.
powerbox:
	mkdir -p build
	$(CC) -std=c11 -O2 -Wall -Wextra -Werror -o build/powerbox powerbox/src/powerbox.c powerbox/src/names.c

powerbox-test:
	mkdir -p build
	$(CC) -std=c11 -O2 -Wall -Wextra -Werror -Ipowerbox/src -o build/test_powerbox powerbox/tests/test_powerbox.c powerbox/src/names.c
	./build/test_powerbox

# powercpu: Assembly CPU detection with a C front end.
powercpu:
	mkdir -p build
	$(CC) -std=c11 -O2 -Wall -Wextra -Werror -o build/powercpu asm/main.c $(ASM_SRC)

# Desktop session launcher (C++20), compiled for the host.
desktop-bin:
	mkdir -p build
	$(CXX) -std=c++20 -O2 -Wall -Wextra -Werror -o build/power-desktop-session desktop/src/session.cpp

# Boot the base image in QEMU.
vm: base
	./vm/run-vm.sh

check: cli-test cli powerbox powerbox-test powercpu desktop-bin
	@echo "== powercpu =="
	./build/powercpu
	@echo "== desktop session help =="
	./build/power-desktop-session --help
	@echo "== powerbox help =="
	./build/powerbox help >/dev/null && echo "ok powerbox help"
	@echo "== shell syntax =="
	bash -n vm/run-vm.sh && echo "ok vm/run-vm.sh"

lint:
	@command -v shellcheck >/dev/null && shellcheck vm/run-vm.sh || echo "shellcheck not installed"

clean:
	rm -rf build out cli/target
