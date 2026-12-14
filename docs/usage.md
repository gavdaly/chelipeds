# Using Chelipeds

This guide covers day-to-day usage of Chelipeds: ecosystems, Flatpaks, speech-to-text, post-quantum SSH keys, system updates, hardware notes, and migrating from macOS.

## Package Ecosystems

Chelipeds keeps the `bootc` host pure Fedora and exposes other ecosystems on top of it (see [ADR 0003](adr/0003-package-ecosystems-and-distrobox.md)):

```bash
ecosystem-shell.sh fedora   # Host shell with dnf (default)
ecosystem-shell.sh arch     # Arch Linux Distrobox (pacman)
ecosystem-shell.sh list
```

Press `Mod+Shift+Return` in Niri to open a graphical picker (`ecosystem-picker.sh`) that launches Kitty in the chosen ecosystem.

### Arch Linux (Distrobox)

The `arch` Distrobox is created lazily on first entry, bootstrapping the pacman keyring and core utilities while sharing your home directory and Wayland/X11 sockets. To recreate it from scratch:

```bash
distrobox rm -f arch
distrobox create --name arch --image archlinux:latest --yes
distrobox enter arch
```

### Nix (Optional, User-Managed)

Nix is not baked into the read-only host image. Install it in single-user (`--no-daemon`) mode:

```bash
mkdir -p ~/nix/store
sudo ln -s ~/nix /nix
sh <(curl --proto '=https' --tlsv1.2 -L https://nixos.org/nix/install) --no-daemon
```

## Flatpaks & Optional Userspace Apps

First-boot desktop Flatpaks are declared in `/etc/chelipeds/flatpaks.txt` (Chromium, Zed, Obsidian, Typora, and Font Downloader) and installed by `install-flatpaks.service`.

To install an additional curated set of optional user-space Flatpaks (Podman Desktop, Wireshark, DBeaver, Insomnia, VS Code, DevPod, OBS Studio, Blender, extra browsers, and utilities) without root privileges:

```bash
install-userspace-apps.sh
```

## Speech-to-Text with Hex

[Hex](https://anoma.ly/hex/) starts automatically with Niri for local-first dictation and downloads its default speech model on first login.

- **Hold Right Alt / Right Option** — hold-to-talk via `hex-ptt.service` (`hex dictation start` on press, `hex dictation stop` on release; works on QWERTY, Colemak, and other layouts; override keycode with `HEX_PTT_KEYCODE`)
- `F9` — `hex dictation toggle`
- `Mod+Ctrl+X` — `hex window show`
- `Mod+Alt+V` — `hex paste-last`
- `hex transcribe <file>` — transcribe audio/video files locally

### Optional: Hex MCP Server

Hex includes a read-only local MCP server (`hex mcp`) over stdio for searching recorded transcripts. Register it in Claude Code with:

```bash
claude mcp add hex -- hex mcp
```

Or add to any MCP-compatible CLI config:

```json
{
  "mcpServers": {
    "hex": {
      "command": "hex",
      "args": ["mcp"]
    }
  }
}
```

## Desktop Bar (Waybar)

Waybar starts automatically with the Niri graphical session (`waybar.service`) with floating pill modules:

- **Claw launcher (top-left)** — left-click toggles the Chelipeds/Wofi launcher (`chelipeds menu toggle`); right-click opens the Chelipeds TUI Control Center.
- **Workspaces** — live `niri/workspaces` indicator next to the launcher.
- **Updates indicator** — highlights in amber when a `bootc` update is staged; click to run `sudo bootc upgrade`.

## Mesh Networking (Defined Networking / Nebula)

Chelipeds ships Defined Networking's `dnclient` from the official signed RPM repository (`/etc/yum.repos.d/defined-net.repo`, see [ADR 0011](adr/0011-managed-nebula-mesh-with-dnclient.md)). The service stays disabled until you enroll the machine:

```bash
sudo dnclient enroll <your-enrollment-code>
sudo systemctl enable --now dnclient
```

## Post-Quantum SSH Keys & Hardened `sshd`

Chelipeds configures OpenSSH 10.6+ to prefer `ssh-mldsa44-ed25519` signatures and `mlkem768x25519-sha256` key exchange, while automatically falling back to RSA-8192 and Ed25519 for hosts that do not support PQ signatures yet (such as GitHub and Forgejo).

`sshd` is disabled by default and ships with key-only authentication defaults (`/etc/ssh/sshd_config.d/10-chelipeds-hardening.conf`: `PasswordAuthentication no`, `PermitRootLogin no`, `KbdInteractiveAuthentication no`). Enable it when needed with `sudo systemctl enable --now sshd`, or override locally with a `00-*.conf` drop-in.

Generate all three keys in one command:

```bash
ssh-keygen-pq.sh
```

This creates `~/.ssh/id_mldsa44_ed25519` (primary), `~/.ssh/id_rsa` (8192-bit fallback), and `~/.ssh/id_ed25519` (fallback) without overwriting existing keys unless `--force` is passed.

## System & Tool Updates

- **User-space toolchains**: `update-tools.timer` runs daily at 03:00 to update Rust (`rustup`), Node (`volta`), Python (`uv`), and CLI tools.
- **OS image updates**: `bootc` checks periodically and stages updates in the background. On graphical login, you are notified if an update is staged. Chelipeds never reboots automatically—apply updates when ready:

```bash
sudo bootc upgrade
```

Published container images on GHCR (`chelipeds`, `consortium`, and `consortium-pi`) are signed with keyless Cosign (GitHub OIDC), and `/etc/containers/registries.d/{chelipeds,consortium}.yaml` enables Sigstore attachment lookup. You can verify any image signature at any time with:

```bash
cosign verify \
  --certificate-identity-regexp='^https://github\.com/gavdaly/chelipeds/\.github/workflows/build-iso\.yml@refs/heads/main$' \
  --certificate-oidc-issuer='https://token.actions.githubusercontent.com' \
  ghcr.io/gavdaly/chelipeds:45
```

## Hardware & macOS Migration Notes

- **Hardware**: If Fedora runs on your machine, Chelipeds runs (UEFI `x86_64` and `aarch64` supported; laptops like Framework, ThinkPad X/T/P, and Dell XPS work out of the box).
- **From macOS**:
  - Homebrew → Fedora packages / Flatpak / Distrobox
  - Dotfiles → managed with `chezmoi` (`chezmoi-init.sh <repo>`)
  - Shortcuts → Niri uses `Mod` (Super) for window management and `Ctrl`-based bindings in apps

## Storage, Btrfs & Encryption

### Recommended Btrfs Subvolumes

During the interactive Anaconda install, **Installation Destination** defaults to Btrfs (`root` and `home`). For optimal isolation on `bootc`, choose **Custom** partitioning and use:

| Subvolume | Mountpoint | Mount Options | Purpose |
| --- | --- | --- | --- |
| `root` | `/` | `compress=zstd:1,noatime` | OSTree/`bootc` deployments and `/etc` |
| `home` | `/var/home` | `compress=zstd:1,noatime` | User data (`/home` symlinks to `/var/home` on `bootc`) |
| `var` | `/var` | `compress=zstd:1,noatime` | Podman/Distrobox containers, Flatpaks, and logs |

Chelipeds enables `zram-generator-defaults` (compressed RAM swap), `fstrim.timer` (weekly SSD TRIM), and `btrfs-scrub.timer` (monthly Btrfs checksum scrub) out of the box.

### LUKS + TPM2 Auto-Unlock

If you enable disk encryption (LUKS) in Anaconda and your machine has a TPM2 chip, you can enroll it for automatic unlock at boot:

```bash
lsblk -f   # find your crypto_LUKS partition (e.g. /dev/nvme0n1p3)
sudo systemd-cryptenroll --tpm2-device=auto /dev/<luks-partition>
```

### Older Intel Mac Wi-Fi Note

Older Intel Macs (e.g., 2012–2019 MacBooks) often use Broadcom Wi-Fi chips (`BCM4360`) that require the proprietary out-of-tree `broadcom-wl` driver not included in Fedora's stock kernel. During install or daily use on those models, use Ethernet, phone USB tethering, or a Linux-compatible USB Wi-Fi adapter (`mt76` / `rtw88` / `ath9k`).
