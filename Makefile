# powerOS top-level build file.
# Targets: base, ubuntu, desktop, cli, vm, check, lint, clean

IMAGE_PREFIX ?= localhost/poweros
DOCKER       ?= docker
PYTHON       ?= python3

.PHONY: all base ubuntu desktop cli cli-test vm check lint clean

all: base ubuntu desktop cli

# Layer 1: CentOS Stream 10 / RHEL-compatible bootc base with Docker + containerd.
base:
	$(DOCKER) build -f base/Containerfile -t $(IMAGE_PREFIX)/base:latest .

# Layer 2: Ubuntu 26.04 dev toolchain container.
ubuntu:
	$(DOCKER) build -f ubuntu/Containerfile -t $(IMAGE_PREFIX)/ubuntu:26.04 ubuntu

# Layer 2: Ubuntu 26.04 GNOME 50 desktop container.
desktop:
	$(DOCKER) build -f desktop/Containerfile -t $(IMAGE_PREFIX)/desktop:latest desktop

# Layer 3: pwr CLI (Python, no build step needed). Place it in build/.
cli:
	mkdir -p build
	cp -r cli build/cli
	chmod 0755 build/cli/pwr
	ln -sf cli/pwr build/pwr

cli-test:
	cd cli && $(PYTHON) -m unittest discover -s tests -v

# Boot the base image in QEMU.
vm: base
	./vm/run-vm.sh

check: cli-test
	@echo "== python compile =="
	$(PYTHON) -m compileall -q cli/poweros cli/tests
	@echo "== shell syntax =="
	@for f in powerbox/powerbox desktop/run-session.sh vm/run-vm.sh; do \
		bash -n "$$f" && echo "ok $$f"; \
	done

lint:
	@command -v shellcheck >/dev/null && shellcheck powerbox/powerbox vm/run-vm.sh || echo "shellcheck not installed"

clean:
	rm -rf build out
