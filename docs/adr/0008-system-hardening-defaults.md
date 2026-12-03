# ADR 0008: System Hardening Defaults

- **Status:** Accepted
- **Date:** 2026-12-03

## Context

Chelipeds is a Fedora `bootc` developer workstation image. Out of the box, server-oriented base images often leave `sshd` enabled, allow unprivileged access to `dmesg` and eBPF, write process core dumps to disk, and accept legacy ICMP redirects. At the same time, developer workstations rely on rootless containers (Podman, Distrobox), local debugging, and VPN/mesh networks (such as WireGuard, Tailscale, and Nebula), so hardening must not break those workflows.

## Decision

Apply workstation-appropriate hardening defaults via drop-in configuration files and service presets:

1. **Key-only, opt-in `sshd`**:
   - Disable `sshd.service` by default in `Containerfile` so port 22 is not listening until explicitly enabled (`sudo systemctl enable --now sshd`).
   - Ship `/etc/ssh/sshd_config.d/10-chelipeds-hardening.conf` with `PasswordAuthentication no`, `PermitRootLogin no`, and `KbdInteractiveAuthentication no`.
2. **Kernel and network `sysctl` hardening** (`/etc/sysctl.d/90-chelipeds-hardening.conf`):
   - `kernel.kptr_restrict = 2` and `kernel.dmesg_restrict = 1`
   - `kernel.unprivileged_bpf_disabled = 1` and `net.core.bpf_jit_harden = 2`
   - `kernel.yama.ptrace_scope = 1`
   - Disable IPv4/IPv6 ICMP redirects and source routing; enable `net.ipv4.tcp_syncookies = 1`.
   - Use **loose** reverse-path filtering (`net.ipv4.conf.*.rp_filter = 2`) rather than strict (`1`) to avoid breaking asymmetric routing on VPNs and mesh networks.
   - Leave unprivileged user namespaces enabled so rootless Podman and Distrobox continue to work.
3. **Disable core dumps to disk** (`/etc/systemd/coredump.conf.d/10-chelipeds-coredump.conf`):
   - Set `Storage=none` and `ProcessSizeMax=0` so crashing processes do not persist memory (tokens, keys, credentials) to disk.
4. **Opportunistic DNS-over-TLS** (`/etc/systemd/resolved.conf.d/10-chelipeds-dns.conf`):
   - Set `DNSOverTLS=opportunistic` to encrypt DNS when supported without breaking captive portals or local LAN resolvers.
5. **Keyless Cosign container image signing** (`.github/workflows/build-iso.yml`):
   - Sign the published `ghcr.io/<owner>/chelipeds@<digest>` OCI image in CI using Cosign and GitHub OIDC (`id-token: write`), matching the existing ISO signing flow.

## Consequences

- **Debugging trade-offs:**
  - `kernel.dmesg_restrict = 1` means reading the kernel ring buffer requires `sudo dmesg`.
  - `kernel.yama.ptrace_scope = 1` still allows launching processes under `gdb`/`lldb`/`strace`, but attaching to an already-running process by PID (e.g., `gdb -p <pid>` or IDE "Attach to Process") requires `sudo` (or temporarily setting `sudo sysctl kernel.yama.ptrace_scope=0`).
  - Disabling core dumps prevents post-mortem core file analysis unless temporarily overridden locally.
- **Networking & containers:**
  - VPNs, mesh overlays, mDNS/LAN device discovery, and rootless Podman/Distrobox work without interference.
- **SSH access:**
  - Remote SSH access requires opting in with `sudo systemctl enable --now sshd` and authenticating with an SSH key.
