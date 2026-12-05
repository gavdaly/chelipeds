# Chelipeds — Fedora 45 bootc Dev Image

![crab typing](cheliped_cover.avif)

Custom Fedora 45 `bootc` images: **Chelipeds** (Niri developer workstation) and **Consortium** (minimal hardened headless servers & Raspberry Pi 4/5 nodes for Podman Quadlets).

## Images

| Image | Architecture | Install Media | Purpose |
| --- | --- | --- | --- |
| `ghcr.io/gavdaly/chelipeds:45` (`:latest`) | `x86_64` | [chelipeds.iso](https://chelipeds.gavdev.xyz/iso/chelipeds.iso) ([sha256](https://chelipeds.gavdev.xyz/iso/chelipeds.iso.sha256), [sig](https://chelipeds.gavdev.xyz/iso/chelipeds.iso.sig)) | Fedora 45 `bootc` Niri developer workstation |
| `ghcr.io/gavdaly/consortium:45` (`:latest`) | `x86_64` | [consortium.iso](https://chelipeds.gavdev.xyz/iso/consortium.iso) ([sha256](https://chelipeds.gavdev.xyz/iso/consortium.iso.sha256), [sig](https://chelipeds.gavdev.xyz/iso/consortium.iso.sig)) | Minimal hardened Fedora 45 `bootc` headless server (Podman Quadlets) |
| `ghcr.io/gavdaly/consortium-pi:45` (`:latest`) | `arm64` | [consortium-pi.raw.xz](https://chelipeds.gavdev.xyz/iso/consortium-pi.raw.xz) ([sha256](https://chelipeds.gavdev.xyz/iso/consortium-pi.raw.xz.sha256), [sig](https://chelipeds.gavdev.xyz/iso/consortium-pi.raw.xz.sig)) | Minimal hardened Fedora 45 `bootc` image for Raspberry Pi 4 / 5 (Podman Quadlets) |

## Documentation

- **Using Chelipeds**: [docs/usage.md](docs/usage.md) — ecosystems, Flatpaks, Hex dictation, post-quantum SSH keys, updates, and macOS migration
- **Building, Testing & Contributing**: [docs/contributing.md](docs/contributing.md) — local builds, cloud ISO/R2 releases, Bats/ShellCheck tests, and commit guidelines
- **Architecture Decisions (ADRs)**: [docs/adr/README.md](docs/adr/README.md) — why Chelipeds is built the way it is

## What you get

- **Desktop**: Niri, Waybar, Wofi, Mako notifications, screenshots, screen recording, OCR, and clipboard history
- **Host toolchains**: Rust (`rustup`), Python (`uv`), Node.js (`volta`), and C/C++ (`gcc`, `clang`, `cmake`, `ninja`, `gdb`) — all user-space toolchains stay mutable without modifying the `bootc` image
- **Package ecosystems**: Pure Fedora host (`ecosystem-shell.sh fedora`), Arch Linux Distrobox (`ecosystem-shell.sh arch`), and per-project dev containers; `Mod+Shift+Return` opens the ecosystem picker
- **Containers**: Podman, Buildah, Skopeo, Toolbox, Distrobox
- **Terminals**: Kitty and Zellij on the host by default
- **Flatpaks**: Flathub enabled + declarative first-boot list in `/etc/chelipeds/flatpaks.txt` (Chromium, Zed, Obsidian, Typora, Font Downloader)
- **Voice & AI**: Local speech-to-text with [Hex](https://anoma.ly/hex/) (`F9` to toggle dictation), plus lazy-installed AI CLIs (Claude, Codex, Gemini, Grok Build, Antigravity, Kimi Code)
- **Security**: Enforcing SELinux, `firewalld`, SSH + Mosh, and post-quantum OpenSSH defaults (`ssh-mldsa44-ed25519` + `mlkem768x25519-sha256` with automatic RSA-8192/Ed25519 fallback)

## Quick Start

### Switch package ecosystems

```bash
ecosystem-shell.sh arch     # Enter Arch Linux Distrobox (pacman)
ecosystem-shell.sh fedora   # Host Fedora shell (default)
ecosystem-shell.sh list
```

### Generate post-quantum SSH keys (with GitHub/Forgejo fallback)

```bash
ssh-keygen-pq.sh
```

Generates `~/.ssh/id_mldsa44_ed25519` (primary), `~/.ssh/id_rsa` (8192-bit fallback), and `~/.ssh/id_ed25519` (fallback). SSH tries the PQ key first and falls back automatically.

### Install optional userspace Flatpaks

```bash
install-userspace-apps.sh
```

### Apply staged OS updates

Chelipeds checks for `bootc` updates periodically, stages them in the background, and notifies you on graphical login without auto-rebooting. Apply when ready:

```bash
sudo bootc upgrade
```

User-space toolchains (`rustup`, `volta`, `uv`) update automatically at 03:00 daily via `update-tools.timer`.

## Included CLI Utilities

- **Core**: `fzf`, `ripgrep`, `fd`, `bat`, `yq`, `eza`
- **Git / VCS**: `gitui`, `lazygit`, `jj`, `lazyjj`, `delta`
- **File managers**: `yazi`, `nnn`, `ranger`, `broot`, `dua-cli`, `dust`
- **System monitors**: `bottom`, `btop`, `bandwhich`, `kmon`
- **Productivity**: `just`, `cargo-edit`, `cargo-watch`, `nextest`
- **Helpers**: `tokei`, `tealdeer`, `xh`, `gping`, `eva`, `pastel`, `hyperfine`
- **Shell / UX**: `starship`, `zellij`, `lazydocker`

For building, running tests, configuring Cloudflare R2 ISO builds, or contributing PRs, see [docs/contributing.md](docs/contributing.md).
