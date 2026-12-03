# ADR 0009: Consortium Headless Server and Raspberry Pi 4/5 Images

- **Status:** Accepted
- **Date:** 2026-12-03

## Context

In addition to the `chelipeds` desktop workstation image, homelab infrastructure (such as `kxv` running Podman Quadlets) needs minimal, hardened headless Fedora `bootc` images for both `x86_64` servers and `arm64` Raspberry Pi 4/5 nodes. Keeping these images as small and low-overhead as possible leaves maximum RAM and CPU headroom for workloads on Raspberry Pi hardware, while keeping all public image definitions and shared hardening in one repository with zero secrets.

## Decision

Publish two additional minimal headless `bootc` images from this repository, both based on `quay.io/fedora/fedora-bootc:45` (lighter than Fedora IoT and sharing the same base as `chelipeds`):

1. **`ghcr.io/<owner>/consortium:45` & `:latest`** (`Containerfile.consortium`, `linux/amd64`):
   - Minimal Fedora 45 `bootc` server with `podman` (including Quadlet support), `skopeo`, `firewalld`, `openssh-server`, and `zram-generator`.
   - Reuses the shared post-quantum OpenSSH defaults, key-only `sshd` hardening (with `sshd.service` kept **enabled** for headless access), `sysctl` hardening (`rp_filter=2` for VPN/mesh compatibility), disabled coredumps, opportunistic DNS-over-TLS, and Sigstore attachment lookup.
2. **`ghcr.io/<owner>/consortium-pi:45` & `:latest`** (`Containerfile.consortium-pi`, `linux/arm64`):
   - Same minimal hardened base, explicitly labeled for **Raspberry Pi 4 and Raspberry Pi 5**, adding `bcm283x-firmware`, `i2c-tools`, and conservative `zram` swap (`min(ram, 4096)` with `zstd`).
3. **CI & Signing** (`.github/workflows/build-consortium.yml`):
   - Builds `consortium` on `ubuntu-latest` (`linux/amd64`) and `consortium-pi` on `ubuntu-24.04-arm` (`linux/arm64`), runs `bootc container lint` + `bootc status`, publishes to GHCR, and signs both images with keyless Cosign (GitHub OIDC).

## Consequences

- **Pros:** One public repo maintains the workstation (`chelipeds`), x86_64 server (`consortium`), and Raspberry Pi 4/5 (`consortium-pi`) images with identical hardening and Cosign provenance; minimal resource footprint on Raspberry Pi nodes; zero secrets stored in the repo.
- **Cons:** Headless images intentionally omit desktop packages and interactive workstation helpers; host-specific Quadlets and secrets remain managed outside this repository.
