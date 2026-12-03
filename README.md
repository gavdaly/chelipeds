# Chelipeds — Fedora 45 bootc Dev Image

![crab typing](cheliped_cover.avif)

Custom Fedora bootc image with Niri, developer tooling, and a warm dark `chelipeds` theme.

## What you get

- Niri, Waybar, Wofi, Mako notifications, screenshots, recording, OCR, and clipboard history
- Dev tooling runs on the host: rustup/cargo, uv, Volta/Node, plus a curated set of CLIs
- Multiple ecosystems (`ecosystem-shell.sh`): `arch` Distrobox (pacman) and the `fedora` host shell; project work happens in per-project dev containers
- Containers: podman/buildah/skopeo/toolbox/distrobox
- Terminals: Kitty and Zellij on the host by default; `Mod+Shift+Return` picks an ecosystem
- Flatpak + Flathub (declarative first-boot list in `/etc/chelipeds/flatpaks.txt`: Chromium, Zed, Obsidian, Typora, and Font Downloader)
- Dictation with [Hex](https://anoma.ly/hex/) (local speech-to-text), plus lazy-installed AI CLIs: Claude, Codex, Gemini, Grok Build, Antigravity, and Kimi Code

Terminal sessions run on the immutable host; development toolchains are installed per-user and never modify the bootc image. Graphical, Wayland, and systemd integration stay host-level, while project-specific environments live in dev containers.

Node.js is managed with `volta`, Python with `uv`, and Rust with `rustup`, all in user space. Hex is preinstalled and starts automatically with Niri for local speech-to-text, downloading its default speech model on first login.

## Paths

- CI workflow: `.github/workflows/build-iso.yml`

## Cloud build (GitHub Actions → R2)

1. Add repo secrets (in the `Actions` environment):
   - `R2_ACCOUNT_ID`
   - `R2_ACCESS_KEY_ID`
   - `R2_SECRET_ACCESS_KEY`
   - `R2_BUCKET` (e.g. `chelipeds`)
2. Push to `main` (or run the workflow manually).
3. Workflow builds the ISO, signs it with Cosign, uploads it to R2, and creates a GitHub Release with the checksum and signature.

R2 object paths:
```text
r2://<R2_BUCKET>/iso/boot.iso
r2://<R2_BUCKET>/iso/boot.iso.sha256
r2://<R2_BUCKET>/iso/boot.iso.sig
```

## Local build (optional)

Requires Linux with Podman. The image build uses Fedora bootc; ISO generation uses `bootc-image-builder`.

```bash
podman build -t chelipeds:dev .
podman run --rm chelipeds:dev bootc status
```

## Distro Layout

### User Projects & Workflows

- Codebases: Rust, Node.js, Python, C/C++
- AI workflows: Claude, Gemini, Codex, Grok Build, Antigravity, and Kimi Code CLIs

### Toolchains & CLIs

- 🦀 Rust (rustup, cargo, cargo-binstall)
- 🟢 Node.js (Volta) → TS, ESLint, Prettier, Vite, Vitest…
- 🐍 Python (uv, pinned latest)
- ⚙️ C/C++ (gcc, clang, cmake, ninja, gdb from Fedora)
- 🤖 AI CLIs (lazy-installed): Claude, Codex, Gemini, Grok Build, Antigravity, and Kimi Code

### Dev Utilities & TUIs

- Core: fzf, ripgrep, fd, bat, yq, eza
- Git/Versioning: gitui, lazygit, jj, lazyjj, delta
- File managers: yazi, nnn, ranger, broot, dua-cli, dust
- System monitors: bottom, btop, bandwhich, kmon
- Productivity: just, cargo-edit, cargo-watch, nextest
- Helpers: tokei, tealdeer, xh, gping, eva, pastel, hyperfine
- Shell/UX: starship, zellij, lazydocker

### Container & Virtualization Layer

- Podman, podman-compose, podman-tui, buildah, skopeo, crun
- Toolbox, Distrobox
- Arch Linux Distrobox (`ecosystem-shell.sh arch`) on the immutable host. Nix stays user-managed. Project work happens in per-project dev containers. See `docs/16-ecosystems.md`.

### Automation & Maintenance (systemd timers)

- 03:00 daily: `update-tools.sh` (Rust, Node, Python, and user-space tools)
- bootc update checks run periodically and stage an image update when available.
- On graphical login, Chelipeds notifies the user when an update has been staged. It never reboots automatically.

To apply a staged image update, run `sudo bootc upgrade` and reboot when convenient.

### Networking, Access, and Security

- SELinux (enforcing)
- firewalld enabled
- SSH + Mosh remote access
- Post-quantum OpenSSH defaults (`mlkem768x25519-sha256` key exchange + `ssh-mldsa44-ed25519` preferred signatures via `/etc/ssh/ssh_config.d/90-chelipeds-pq.conf` and `/etc/ssh/sshd_config.d/90-chelipeds-pq.conf`). Run `ssh-keygen-pq.sh` to generate all three keys (`id_mldsa44_ed25519` primary, `id_rsa` 8192-bit fallback for GitHub/Forgejo, and `id_ed25519` fallback); SSH tries the PQ key first and falls back automatically.
