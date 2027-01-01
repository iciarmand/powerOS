# powerOS top-level build file.
# All user-space tools are written in Rust.
# Targets: all, base, ubuntu, desktop, cli, powerbox, powercpu, powerbrand, desktop-bin, test, iso, qcow2, images-check, vm, check, lint, clean

IMAGE_PREFIX ?= localhost/poweros
DOCKER       ?= docker
CARGO        ?= cargo
AARCH64_CC   ?= aarch64-linux-gnu-gcc
AARCH64_AR   ?= aarch64-linux-gnu-ar
QEMU_AARCH64 ?= qemu-aarch64

.PHONY: all base ubuntu desktop cli cli-test powerbox powerbox-test powercpu powercpu-test powerbrand powerbrand-test desktop-bin desktop-test test cross-aarch64 iso qcow2 images-check vm check lint clean

all: cli powerbox powercpu powerbrand desktop-bin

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

# Host identity and artwork branding tool.
powerbrand:
	$(call build-bin,powerbrand,powerbrand)

powerbrand-test:
	cd powerbrand && $(CARGO) test --locked

# Desktop session launcher, compiled for the host.
desktop-bin:
	$(call build-bin,desktop,power-desktop-session)

desktop-test:
	cd desktop && $(CARGO) test --locked

test: cli-test powerbox-test powercpu-test powerbrand-test desktop-test

# Cross-build powercpu for aarch64 and run it under qemu-user.
# Needs: rustup target add aarch64-unknown-linux-gnu, an aarch64 gcc, qemu-user.
cross-aarch64:
	cd powercpu && \
		CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=$(AARCH64_CC) \
		CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="$(QEMU_AARCH64) -L /usr/aarch64-linux-gnu" \
		CC_aarch64_unknown_linux_gnu=$(AARCH64_CC) \
		AR_aarch64_unknown_linux_gnu=$(AARCH64_AR) \
		$(CARGO) test --locked --target aarch64-unknown-linux-gnu
	cd powercpu && \
		CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=$(AARCH64_CC) \
		CC_aarch64_unknown_linux_gnu=$(AARCH64_CC) \
		AR_aarch64_unknown_linux_gnu=$(AARCH64_AR) \
		$(CARGO) build --release --locked --target aarch64-unknown-linux-gnu
	@echo "== powercpu aarch64 (qemu) =="
	$(QEMU_AARCH64) -L /usr/aarch64-linux-gnu powercpu/target/aarch64-unknown-linux-gnu/release/powercpu
	$(QEMU_AARCH64) -L /usr/aarch64-linux-gnu powercpu/target/aarch64-unknown-linux-gnu/release/powercpu --short

# Build the installer ISO (output: out/poweros-install.iso).
iso:
	./scripts/build-image.sh --type iso

# Build the VM disk image (output: out/poweros.qcow2).
qcow2:
	./scripts/build-image.sh --type qcow2

# Build all images and check the tools inside them (used by CI).
images-check:
	./scripts/check-images.sh

# Boot the base image in QEMU.
vm: base
	./vm/run-vm.sh

check: test all
	@echo "== powercpu =="
	./build/powercpu
	@echo "== powerbrand help =="
	./build/powerbrand --help >/dev/null && echo "ok powerbrand help"
	@echo "== desktop session help =="
	./build/power-desktop-session --help
	@echo "== powerbox help =="
	./build/powerbox help >/dev/null && echo "ok powerbox help"
	@echo "== shell syntax =="
	bash -n vm/run-vm.sh && echo "ok vm/run-vm.sh"
	bash -n scripts/build-image.sh && echo "ok scripts/build-image.sh"
	bash -n scripts/check-images.sh && echo "ok scripts/check-images.sh"

lint:
	@command -v shellcheck >/dev/null && shellcheck vm/run-vm.sh scripts/*.sh || echo "shellcheck not installed"

clean:
	rm -rf build out cli/target powerbox/target powercpu/target powerbrand/target desktop/target
