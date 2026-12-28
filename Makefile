# powerOS top-level build file.
# All user-space tools are written in Rust.
# Targets: all, base, ubuntu, desktop, cli, powerbox, powercpu, desktop-bin, test, vm, check, lint, clean

IMAGE_PREFIX ?= localhost/poweros
DOCKER       ?= docker
CARGO        ?= cargo

.PHONY: all base ubuntu desktop cli cli-test powerbox powerbox-test powercpu powercpu-test desktop-bin desktop-test test vm check lint clean

all: cli powerbox powercpu desktop-bin

# Layer 1: CentOS Stream 10 / RHEL-compatible bootc base with Docker + containerd.
base:
	$(DOCKER) build \
		--build-arg HOST_PACKAGES="$$(cat /var/lib/poweros/host-packages.txt 2>/dev/null | tr '\n' ' ')" \
		-f base/Containerfile -t $(IMAGE_PREFIX)/base:latest .

# Layer 2: Ubuntu 26.04 dev toolchain container.
ubuntu:
	$(DOCKER) build -f ubuntu/Containerfile -t $(IMAGE_PREFIX)/ubuntu:26.04 ubuntu

# Layer 2: Ubuntu 26.04 GNOME 50 desktop container (Rust launcher built inside).
desktop:
	$(DOCKER) build -f desktop/Containerfile -t $(IMAGE_PREFIX)/desktop:latest desktop

# Build one Rust binary and copy it to build/<name>.
define build-bin
	cd $(1) && $(CARGO) build --release --locked
	mkdir -p build
	cp $(1)/target/release/$(2) build/$(2)
endef

# Layer 3: pwr CLI.
cli:
	$(call build-bin,cli,pwr)

cli-test:
	cd cli && $(CARGO) test --locked

# powerbox container tool on Docker / nerdctl.
powerbox:
	$(call build-bin,powerbox,powerbox)

powerbox-test:
	cd powerbox && $(CARGO) test --locked

# powercpu CPU report.
powercpu:
	$(call build-bin,powercpu,powercpu)

powercpu-test:
	cd powercpu && $(CARGO) test --locked

# Desktop session launcher, compiled for the host.
desktop-bin:
	$(call build-bin,desktop,power-desktop-session)

desktop-test:
	cd desktop && $(CARGO) test --locked

test: cli-test powerbox-test powercpu-test desktop-test

# Boot the base image in QEMU.
vm: base
	./vm/run-vm.sh

check: test all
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
	rm -rf build out cli/target powerbox/target powercpu/target desktop/target
