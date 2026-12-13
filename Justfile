image := "localhost/chelipeds:45"
bib_image := "localhost/chelipeds-bib:45"

# List available recipes
default:
  @just --list

# Build the Chelipeds Fedora bootc OCI image locally
build:
  sudo podman build -t {{image}} .

# Build the Fedora 45 bootc-image-builder container
bib:
  sudo podman build -f Containerfile.bib -t {{bib_image}} .

# Smoke-test the locally built image
smoke:
  sudo podman run --rm {{image}} bootc status

# Build the interactive Anaconda Btrfs ISO (outputs to ./output/bootiso/install.iso)
iso: build bib
  mkdir -p output
  sudo podman run --rm -it --privileged \
    --security-opt label=type:unconfined_t \
    -v "$PWD/config.toml:/config.toml:ro" \
    -v "$PWD/output:/output" \
    -v /var/lib/containers/storage:/var/lib/containers/storage \
    {{bib_image}} \
    --type anaconda-iso \
    --rootfs btrfs \
    --config /config.toml \
    {{image}}

# Boot the generated ISO in QEMU/KVM for quick local testing (Linux)
vm memory="4096" cpus="4" disk="output/chelipeds-vm.qcow2" size="25G":
  test -f output/bootiso/install.iso || (echo "Run 'just iso' first" >&2; exit 1)
  test -f {{disk}} || qemu-img create -f qcow2 {{disk}} {{size}}
  qemu-system-x86_64 \
    -enable-kvm -m {{memory}} -smp {{cpus}} \
    -drive file={{disk}},format=qcow2,if=virtio \
    -cdrom output/bootiso/install.iso \
    -boot d -vga virtio -display default,gl=on

# Run local syntax, config, and script checks
check:
  python3 -m json.tool bootc-config.json >/dev/null
  python3 -c 'import tomllib; [tomllib.load(open(p, "rb")) for p in ("config.toml", "overlay/etc/greetd/config.toml", "overlay/usr/lib/bootc/kargs.d/00-plymouth.toml")]'
  find scripts overlay/usr/local/bin overlay/usr/local/libexec -type f -print0 | xargs -0 -n1 bash -n
  find scripts overlay/usr/local/bin overlay/usr/local/libexec -type f -print0 | xargs -0 shellcheck
  bash -n run-tests.sh
  shellcheck run-tests.sh
  ./run-tests.sh
  git diff --check

# Clean local build outputs
clean:
  rm -rf output
