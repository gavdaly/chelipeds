# Contributing & Running Locally

This guide covers building Chelipeds locally, running tests, configuring cloud ISO builds, and contributing changes.

## Repository Layout

- `Containerfile`, `Containerfile.consortium`, `Containerfile.consortium-pi` — Fedora 45 `bootc` image definitions for the Chelipeds workstation (`x86_64`), Consortium server (`x86_64`), and Consortium Pi (`arm64`).
- `overlay/` — filesystem tree copied directly into `/` of the image (including `/etc/chelipeds/flatpaks.txt`, OpenSSH drop-ins, and `/usr/local/bin` helpers).
- `scripts/` — helper scripts copied into `/usr/local/bin/` in the image.
- `config/` — default user configs copied into `/etc/skel/.config/`.
- `systemd/` — systemd unit and timer files.
- `tests/` — Bats unit tests for shell scripts.
- `docs/adr/` — Architecture Decision Records ([index](adr/README.md)).

## Local Build & Smoke Test

Requires Linux with Podman:

```bash
# Build the bootc container image
podman build -t chelipeds:dev .

# Quick smoke test
podman run --rm chelipeds:dev bootc status
```

To build a bootable Anaconda ISO locally with `Containerfile.bib` (Fedora 45 `bootc-image-builder`, outputs to `./output/bootiso/install.iso`):

```bash
# Recommended: one-command via Justfile
just iso
just vm      # optional: test-boot the ISO in QEMU/KVM
just check   # run local config, ShellCheck, and Bats checks
```

Or run the `podman` commands directly:

```bash
mkdir -p output
sudo podman build -f Containerfile.bib -t localhost/chelipeds-bib:45 .
sudo podman run --rm -it --privileged \
  --security-opt label=type:unconfined_t \
  -v "$PWD/config.toml:/config.toml:ro" \
  -v "$PWD/output:/output" \
  -v /var/lib/containers/storage:/var/lib/containers/storage \
  localhost/chelipeds-bib:45 \
  --type anaconda-iso \
  --rootfs btrfs \
  --config /config.toml \
  localhost/chelipeds:dev
```

## Running Tests & Validation

Shell scripts are validated with `bash -n`, `shellcheck`, and [Bats](https://github.com/bats-core/bats-core):

```bash
# Syntax check all scripts
find scripts -type f -print0 | xargs -0 -n1 bash -n

# Static analysis
find scripts -type f -print0 | xargs -0 shellcheck
shellcheck run-tests.sh

# Run Bats unit test suite
./run-tests.sh

# Check whitespace / patch cleanliness
git diff --check
```

When editing systemd units, validate them on Linux with:

```bash
systemd-analyze verify systemd/<unit>.service
```

## Cloud Build & Release Process (GitHub Actions → Cloudflare R2)

The unified CI workflow (`.github/workflows/build-iso.yml`) runs on pushes to any branch, daily schedules, and manual dispatches so `chelipeds`, `consortium`, and `consortium-pi` update together:

1. Checks the upstream `quay.io/fedora/fedora-bootc:45` digest.
2. Runs `validate-shell` (ShellCheck + Bats), `validate-metadata`, and `validate-containerfile` (including Fedora version alignment across all three Containerfiles).
3. Builds, smoke-tests, publishes, and Cosign-signs all three OCI images to GHCR (`ghcr.io/<owner>/{chelipeds,consortium,consortium-pi}` — branch + SHA tags on all branches, plus `:45` and `:latest` on `main`).
4. On `main`, builds bootable install media (`chelipeds.iso`, `consortium.iso`, and `consortium-pi.raw.xz`), generates SHA-256 checksums, signs each asset with Cosign, verifies all outputs, uploads them to Cloudflare R2, and creates a unified GitHub Release with all checksums and signatures.

To enable R2 uploads in your fork, configure these secrets in the `Actions` environment:

- `R2_ACCOUNT_ID`
- `R2_ACCESS_KEY_ID`
- `R2_SECRET_ACCESS_KEY`
- `R2_BUCKET` (e.g., `chelipeds`)

Uploaded R2 object paths:

```text
r2://<R2_BUCKET>/iso/chelipeds.iso{,.sha256,.sig}
r2://<R2_BUCKET>/iso/consortium.iso{,.sha256,.sig}
r2://<R2_BUCKET>/iso/consortium-pi.raw.xz{,.sha256,.sig}
```

## Customizing Your Fork

- **System packages**: Edit `dnf -y install` in `Containerfile`.
- **First-boot Flatpaks**: Add or remove Flathub app IDs in `overlay/etc/chelipeds/flatpaks.txt`.
- **Installer config**: Customize `bootc-config.json` with your user and SSH public key before deploying.

## Commit & Pull Request Guidelines

- Follow conventional commits: `type: short imperative description` (`feat:`, `fix:`, `docs:`, `chore:`, `test:`).
- Keep commits focused on one functional change and update relevant docs or ADRs alongside code.
- Shell scripts must start with `#!/usr/bin/env bash`, enable `set -euo pipefail`, use 2-space continuation indents, and pass `shellcheck`.
- Never commit secrets or credentials; new systemd services should default to disabled unless explicitly documented.

## Roadmap / TODO

- **`chelipeds` Rust CLI (`chelipeds doctor`)**: Build a single `chelipeds` binary in Rust starting with a `chelipeds doctor` subcommand (and optional read-only MCP server) to check system health in one place—`bootc` status/staged updates, Wayland/Niri portals, OpenSSH PQ & hardening config, `sysctl` hardening, Flatpaks, Distrobox, and Hex.
- **Rex (`https://www.superlogical.com/rex`)**: Install Rex in the image once a Linux release is available.
