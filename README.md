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

### Rebase from an existing Fedora bootc / ostree system

If you are already running a `bootc`-enabled Fedora system (back up your data first), you can switch directly without flashing a USB drive:

```bash
sudo bootc switch ghcr.io/gavdaly/chelipeds:45
sudo systemctl reboot
```

### Build & Install from USB (Anaconda ISO + Btrfs)

If you have [`just`](https://github.com/casey/just) installed on Linux, you can build the OCI image and interactive Anaconda Btrfs ISO in one command:

```bash
just iso      # builds localhost/chelipeds:45 and writes output/bootiso/install.iso
just vm       # optional: test-boot the ISO in QEMU/KVM
```

Or run the `podman` steps manually:

1. **Build the OCI image (Linux with Podman):**

   ```bash
   sudo podman build -t localhost/chelipeds:45 .
   ```

2. **Build the interactive Anaconda Btrfs ISO:**

   ```bash
   mkdir -p output
   sudo podman run --rm -it --privileged --pull=newer \
     --security-opt label=type:unconfined_t \
     -v "$PWD/config.toml:/config.toml:ro" \
     -v "$PWD/output:/output" \
     -v /var/lib/containers/storage:/var/lib/containers/storage \
     quay.io/centos-bootc/bootc-image-builder:latest \
     --type anaconda-iso \
     --rootfs btrfs \
     --config /config.toml \
     localhost/chelipeds:45
   ```

   The bootable ISO is written to `output/bootiso/install.iso` (or download a prebuilt release from the table above).

3. **Write the ISO to a USB drive:**

   - **Recommended (safest, cross-platform):** Use [Fedora Media Writer](https://fedoraproject.org/workstation/download) (verifies the write automatically), [Balena Etcher](https://etcher.balena.io/), or copy the `.iso` directly onto a [Ventoy](https://www.ventoy.net/) USB drive.
   - **Linux CLI (`dd`)** (replace `/dev/sdX` with your USB device from `lsblk`):
     ```bash
     sudo dd if=output/bootiso/install.iso of=/dev/sdX bs=4M status=progress oflag=sync
     ```
   - **macOS CLI (`dd`)** (replace `/dev/rdiskN` with your USB disk from `diskutil list`):
     ```bash
     diskutil unmountDisk /dev/diskN
     sudo dd if=output/bootiso/install.iso of=/dev/rdiskN bs=4m status=progress
     diskutil eject /dev/diskN
     ```

4. **Install & first boot:**

   Boot from the USB drive into the Fedora Anaconda graphical installer. Partitioning defaults to Btrfs with dedicated `root` (`/`), `home` (`/home`), and `var` (`/var`) subvolumes, and you can customize disks/LUKS encryption and create your `wheel` user account in the GUI. After reboot, Plymouth shows the graphical boot spinner and hands off directly to `greetd` (`tuigreet`) on `vt1`, logging straight into Niri.

   > **Secure Boot:** Chelipeds ships Fedora's signed `shim-x64`, `grub2-efi-x64`, and signed kernel, so standard UEFI Secure Boot is supported out of the box without enrolling custom keys.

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
