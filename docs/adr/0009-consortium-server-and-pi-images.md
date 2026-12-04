# ADR 0009: Consortium Headless Server and Raspberry Pi 4/5 Images

- **Status:** Accepted
- **Date:** 2026-12-03

## Context

In addition to the `chelipeds` desktop workstation image, headless homelab hosts (`x86_64` servers and `arm64` Raspberry Pi 4/5 nodes) previously ran Fedora IoT (`rpm-ostree`) or separate per-repo `bootc` drafts. They need reliable atomic OS updates with instant rollback, SELinux enforcing, cgroupv2, first-class Podman Quadlet support, and minimal RAM/CPU overhead—especially on Raspberry Pi 4/5 nodes. Keeping all public OS image definitions, shared hardening, and image-level ADRs in this public repository (`chelipeds`) cleanly separates reusable public OS images from private host/service implementations (Quadlets, Caddy, SOPS/age secrets).

## Decision

Publish two minimal headless `bootc` images from this repository, both based on `quay.io/fedora/fedora-bootc:45` (lighter than Fedora IoT, with SELinux enforcing, cgroupv2, and sharing the exact same base as `chelipeds`):

1. **`ghcr.io/<owner>/consortium:45` & `:latest`** (`Containerfile.consortium`, `linux/amd64`):
   - Minimal Fedora 45 `bootc` server with `podman` (including Quadlet support), `skopeo`, `firewalld`, `openssh-server`, and `zram-generator`.
   - Reuses the shared post-quantum OpenSSH defaults, key-only `sshd` hardening (with `sshd.service` kept **enabled** for headless access), `sysctl` hardening (`rp_filter=2` for VPN/mesh compatibility), disabled coredumps, opportunistic DNS-over-TLS, and Sigstore attachment lookup.
2. **`ghcr.io/<owner>/consortium-pi:45` & `:latest`** (`Containerfile.consortium-pi`, `linux/arm64`):
   - Same minimal hardened base, explicitly labeled for **Raspberry Pi 4 and Raspberry Pi 5**, adding `bcm283x-firmware`, `i2c-tools`, and conservative `zram` swap (`min(ram, 4096)` with `zstd`).
3. **CI, Signing & Install Media** (`.github/workflows/build-iso.yml`):
   - Unified with `chelipeds` in a single workflow so all three Fedora 45 images validate, build, publish, and sign together on every push, daily schedule, and manual dispatch.
   - Builds `consortium` on `ubuntu-24.04` (`linux/amd64`) and `consortium-pi` on `ubuntu-24.04-arm` (`linux/arm64`), validates version alignment across all Containerfiles, runs `bootc container lint` + `bootc status` + headless service checks, publishes to GHCR, and signs all images with keyless Cosign (GitHub OIDC).
   - On `main`, builds signed bootable install media (`consortium.iso` for `x86_64`, `consortium-pi.raw.xz` for `arm64`), uploads them to Cloudflare R2 alongside `chelipeds.iso`, and attaches their SHA-256 checksums and Cosign signatures to the GitHub Release.

## Consequences

- **Pros:** One public repo maintains the workstation (`chelipeds`), x86_64 server (`consortium`), and Raspberry Pi 4/5 (`consortium-pi`) images with identical hardening, atomic upgrades/rollbacks, SELinux enforcing, and Cosign provenance; minimal resource footprint on Raspberry Pi nodes; zero secrets stored in the repo.
- **Cons:** Container bind mounts require `:Z` (or `:ro`) SELinux labels, and host modifications must respect immutable `/usr` and `/var/home` paths. Headless images intentionally omit desktop packages and interactive workstation helpers; host-specific Quadlets, mesh enrollment, and secrets remain in private deployment repositories.
