# Plan 04: Missing Everyday Workstation Apps, Integrations & Developer Ergonomics

> **Status:** Draft — **everything still needs to be checked** (re-verify Fedora 45 RPM/Flathub package names, `firewalld`/Tailscale behavior, shell functions, and every checklist item against current `main` before implementing).
> **Depends on:** [Plan 00: Fix Existing Wiring Bugs](00-wiring-bugs.md) and [Plan 01: Unified Control Plane](01-unified-control-plane-cli-menu-tui.md)
> **Goal:** Inventory every everyday workstation app, network/sharing integration, and developer shell ergonomics tool currently missing from Chelipeds compared to Omarchy, and integrate them cleanly across the right layer (`bootc` RPMs vs. declarative Flatpaks vs. user-space tools) without bloating the immutable host.

---

## Complete Inventory: What Is Missing & Where Each Piece Belongs

Chelipeds follows a strict layering rule (ADRs 0001–0004):
- **Host RPM (`Containerfile`):** Wayland plumbing, lightweight core viewers/system services, file manager, shell utilities, and networking daemons that need system integration.
- **Declarative System Flatpak (`/etc/chelipeds/flatpaks.txt`):** Rich daily-driver desktop GUI apps sandboxed from the host.
- **Optional Userspace Flatpak (`install-userspace-apps.sh`):** Specialized creative/heavy apps.
- **User-space / Config (`overlay/etc/profile.d/`, `config/`):** Shell functions, aliases, Zellij layouts, Neovim config, PWA wrappers.

### Gap Matrix

| Category | Missing Item | Omarchy Equivalent | Target Layer in Chelipeds |
| --- | --- | --- | --- |
| **Graphical File Manager** | **Nautilus** (`nautilus`) + GVFS/USB automount (`gvfs`, `udisks2`, `file-roller`) + `gnome-disk-utility` | Folio / Nautilus + Disks | Host RPM (`Containerfile`) — fixes existing `mimeapps.list` too! |
| **Image Viewer** | **Loupe** (`org.gnome.Loupe`) or **`imv`** (fast keyboard-first Wayland viewer) | Omaview / `imv` | Host RPM (`imv`) + optional Flatpak `org.gnome.Loupe` |
| **Media Player** | **`mpv`** (video/audio playback + Wayland hardware decode) | Omaview / `mpv` | Host RPM (`mpv`) |
| **PDF Viewer & Signer** | **Evince / Papers** (`org.gnome.Papers`) + **Xournal++** (`com.github.xournalpp.xournalpp`) for filling/signing PDFs | Document Viewer + Signed | Declarative Flatpak (`flatpaks.txt`) |
| **Disk Usage Visualizer** | **`baobab`** (or TUI `dua-cli`/`dust` desktop entry) | Disktree | Host RPM (`baobab`) / already have `dua-cli`+`dust` in CLI |
| **Quick Image Editor** | **Pinta** (`com.github.PintaProject.Pinta`) | Pinta | Optional Flatpak (`install-userspace-apps.sh`) |
| **LAN File Sharing** | **LocalSend** (`org.localsend.localsend_app`) + firewall port `53317` (TCP/UDP) | LocalSend + `Super+Ctrl+S` Share menu | Declarative Flatpak + `firewalld` rule + `chelipeds share` wrapper |
| **Mesh VPN & Taildrop** | **Tailscale** (`tailscale` RPM, disabled by default) + `chelipeds network tailscale` + Taildrop receive/send | Built-in Tailscale + bar panel + Taildrop | Host RPM (opt-in service, disabled by default per `AGENTS.md`) |
| **Frameless Web Apps (PWAs)** | `chelipeds apps webapp-add` / `webapp-remove` creating Chromium `--app=<url>` `.desktop` entries with favicon fetch + curated presets (Gmail/Outlook/M365, Linear, Slack, GitHub, Tailscale Admin) | `Install > Web App` + default web apps | `overlay/usr/local/libexec/chelipeds/apps-webapp.sh` |
| **TUI App Launcher Wrapper** | `chelipeds apps tui-add` to turn any CLI/TUI (`btop`, `lazygit`, `yazi`, `lazydocker`, `k9s`) into a first-class `.desktop` launcher entry | `Install > TUI` + `Super+Shift+T` Activity (`btop`) | `overlay/usr/local/libexec/chelipeds/apps-tui.sh` + default `.desktop` entries for `btop`, `yazi`, `lazygit` |
| **Terminal Editor Baseline** | **Neovim** (`neovim`) + curated LazyVim starter config (or `helix`) + `EDITOR`/`SUDO_EDITOR` (`sudoedit`) | `omarchy-nvim` (LazyVim) + `sudoedit` | Host RPM (`neovim`) + `/etc/skel/.config/nvim` starter + `/etc/profile.d/chelipeds-editor.sh` |
| **Audio / Bluetooth / Wi-Fi TUIs** | **`wiremix`** or **`pulsemixer`** (audio), **`bluetui`** (Bluetooth), **`nmtui`** (already installed) | Quickshell panels / `nmtui` | Host RPM / Rust binary (`wiremix`/`pulsemixer` + `bluetui`) for instant keyboard panels |
| **Shell Aliases & Ergonomics** | `eza` (`ls`, `lt`, `lsa`, `lta`), `bat` (`cat`, `MANPAGER`), `fzf` (`ff` with `bat` preview, `Ctrl+R`), `compress`/`decompress`, `iso2sd`, `format-drive` | `Shell Tools` + `Shell Functions` | `overlay/etc/profile.d/chelipeds-shell-extras.sh` |
| **Git & Remote Dev Functions** | Git worktree helpers (`ga`, `gd`), SSH port forwarding (`fip`, `dip`, `lip`), `rsync` auto-watcher (`rsw`, `lsw`, `dsw`), auto-reconnecting `ssh` wrapper | `Shell Functions` (`ga`/`gd`, `fip`/`dip`/`lip`, `rsw`) | `overlay/etc/profile.d/chelipeds-dev-functions.sh` |
| **Dev Multiplexer Layouts** | **Zellij** KDL layouts + helpers (`zdl [agent]`, `zds`, `zsl [count] [cmd]`) mirroring Omarchy's `tdl`/`tds`/`tsl` (editor + AI agent + live diff + terminal) | Tmux `tdl`/`tds`/`tdlm`/`tsl` | `config/zellij/layouts/` + shell functions in `chelipeds-dev-functions.sh` |
| **Hardware Auth & Firmware** *(Bonus / Lifecycle)* | `fprintd` + `pam-u2f` setup helpers, `fwupd` firmware update command, Wi-Fi QR sharing (`qrencode`), timed passwordless `sudo` (`chelipeds security sudo-temp`) | `Setup > Security > Fingerprint/FIDO2`, `Update > Firmware`, `Passwordless Sudo` | Host RPMs (`fprintd`, `pam-u2f`, `fwupd`, `qrencode`) + `chelipeds security` / `update firmware` |

---

## Detailed Integration Plan

### 4.1 Baseline Desktop Apps & Default MIME Associations

**Packages to add in `Containerfile`**
- `nautilus`, `gvfs`, `gvfs-mtp`, `gvfs-smb`, `udisks2`, `file-roller`, `gnome-disk-utility` — graphical file manager with automatic USB/SD/phone mounting and archive extraction.
- `imv`, `mpv`, `baobab` — lightweight Wayland-native image viewer, media player, and disk treemap analyzer.
- `neovim`, `wl-clipboard` (already present), `ripgrep`, `fd-find` — ensures Neovim works immediately on first boot even before `chelipeds-devsetup.sh` finishes installing Rust CLIs.
- `qrencode`, `fwupd`, `fprintd`, `pam-u2f`, `pulsemixer` (or `pavucontrol`).

**Declarative First-Boot Flatpaks (`overlay/etc/chelipeds/flatpaks.txt`)**
Add to the first-boot manifest:
- `org.localsend.localsend_app` (LAN AirDrop-style sharing)
- `org.gnome.Papers` (modern GTK4 PDF viewer)
- `com.github.xournalpp.xournalpp` (PDF annotation & signing)
- `org.gnome.Loupe` (optional modern image viewer alongside `imv`)

**Optional Userspace Apps (`overlay/usr/local/bin/install-userspace-apps.sh`)**
- Add `com.github.PintaProject.Pinta` (quick image editor) and optional gaming/VM installers (e.g., `com.valvesoftware.Steam`, `org.libretro.RetroArch`, `com.usebottles.bottles`) behind opt-in category flags (`--dev`, `--media`, `--gaming`, `--all`) so users don't have to install Blender + OBS just to get DBeaver.

**Fix `overlay/etc/skel/.config/mimeapps.list`**
Wire sensible defaults across all shipped apps:
- `inode/directory=org.gnome.Nautilus.desktop`
- `image/*=imv.desktop;org.gnome.Loupe.desktop`
- `video/*=mpv.desktop`
- `audio/*=mpv.desktop`
- `application/pdf=org.gnome.Papers.desktop;com.github.xournalpp.xournalpp.desktop`
- `text/plain=dev.zed.Zed.desktop;nvim.desktop`
- `text/markdown=io.typora.Typora.desktop;md.obsidian.Obsidian.desktop`
- `x-scheme-handler/http(s)=org.chromium.Chromium.desktop`

---

### 4.2 LAN File Sharing (LocalSend) & Mesh Networking (Tailscale + Taildrop)

**LocalSend**
- Add a declarative `firewalld` service/rule in `overlay/etc/firewalld/services/localsend.xml` allowing TCP & UDP port `53317` on the default workstation zone (matching Omarchy's firewall posture—everything else incoming stays blocked).
- Implement `chelipeds share` (`overlay/usr/local/libexec/chelipeds/share.sh`):
  - `chelipeds share clipboard` — writes `wl-paste` content to a temp `.txt` file and launches LocalSend to send it.
  - `chelipeds share file [path]` — opens file picker (`zenity` or `wofi`/Nautilus) if no path given, sends via LocalSend.
  - `chelipeds share folder [path]` — sends a directory.
  - `chelipeds share receive` — opens LocalSend receiver window.
- Bind `Mod+Ctrl+S` to `chelipeds menu summon share` (move save-screenshot to `Mod+Shift+S` / Capture menu).

**Tailscale & Taildrop (Opt-in, Disabled by Default)**
- Add the official Tailscale repo in `overlay/etc/yum.repos.d/tailscale.repo` and install `tailscale` in `Containerfile`, with `systemctl disable tailscaled.service` (strictly following `AGENTS.md`: new services default to disabled and document opt-in).
- Implement `chelipeds network tailscale`:
  - `enable` (`sudo systemctl enable --now tailscaled && sudo tailscale up --operator="$USER"`)
  - `status`, `exit-node` (interactive picker), `send <peer> <file...>` (Taildrop), `receive` (pulls Taildrop files into `~/Downloads` + desktop notification), `admin` (opens Tailscale admin console as Web App).
- Add optional Waybar Tailscale status icon (hidden unless `tailscaled` is active).

---

### 4.3 Frameless Web Apps (PWAs) & TUI Desktop Entries (`chelipeds apps`)

**Web Apps (`chelipeds apps webapp-add` / `webapp-remove`)**
- Prompts (or accepts CLI flags `--name`, `--url`, `--icon`, `--preset`) for an app name, URL, and icon (auto-fetches favicon if omitted).
- Writes `~/.local/share/applications/chelipeds-webapp-<slug>.desktop` launching:
  ```ini
  Exec=flatpak run org.chromium.Chromium --app=https://example.com --class=webapp-<slug>
  ```
- Includes one-click preset packs under `chelipeds apps webapp-preset`:
  - `m365` (Outlook, Word, Excel, PowerPoint, Teams, OneDrive)
  - `google` (Gmail, Calendar, Drive, Messages, Meet)
  - `ai-web` (ChatGPT, Claude Web, Gemini Web, Grok Web)
- Immediately appears in Wofi (`Mod+Space -> Apps`) and `chelipeds tui`.

**TUI App Wrappers (`chelipeds apps tui-add` / `tui-remove`)**
- Ships default `.desktop` entries in `overlay/usr/share/applications/` for built-in TUIs:
  - **Activity (`btop`)** — bound to `Mod+Shift+T` (opens floating Kitty running `btop`)
  - **Files TUI (`yazi`)**
  - **Git (`lazygit`)**
  - **Containers (`lazydocker`)**
  - **Chelipeds Control Center (`chelipeds tui`)**
- `chelipeds apps tui-add <name> <command>` lets users wrap any CLI/TUI into a launcher entry with optional `--floating` window class.

---

### 4.4 Developer Shell Ergonomics & Zellij Multi-Pane Dev Layouts

**Shell Tools & Aliases (`overlay/etc/profile.d/chelipeds-shell-extras.sh`)**
- `eza` aliases (guarded by `command -v eza`):
  - `ls='eza --icons --group-directories-first'`
  - `ll='eza -la --icons --group-directories-first'`
  - `lt='eza --tree --level=2 --icons'`
  - `lsa='eza -a --icons'` / `lta='eza --tree --level=2 -a --icons'`
- `bat` integration:
  - `MANPAGER="sh -c 'col -bx | bat -l man -p'"` and `MANROFFOPT="-c"` for syntax-highlighted man pages.
- `fzf` helper:
  - `ff` function: `fzf --preview 'bat --style=numbers --color=always {}'` (opens selected file in `$EDITOR` if passed `-e`).

**Developer Shell Functions (`overlay/etc/profile.d/chelipeds-dev-functions.sh`)**
- **Archives:** `compress <path>` (`tar -czf`), `decompress <archive>` (handles `.tar.gz`, `.tar.zst`, `.tar.xz`, `.zip`).
- **Removable media:** `iso2sd <file.iso>` (interactive `lsblk` picker + `dd status=progress` with explicit confirmation), `format-drive <dev> <label>` (safe single-partition exFAT with double confirmation).
- **Git worktrees:**
  - `ga <branch>` — creates a sibling worktree (`../<repo>-<branch>`) and `cd`s into it.
  - `gd` — confirms and removes the current worktree + cleans up its branch.
- **SSH port forwarding & resilience:**
  - `fip <host> <port...>` — starts background SSH local port forwards (`-fN -L`) tracked via ControlMaster sockets in `$XDG_RUNTIME_DIR/chelipeds-fip/`.
  - `lip` — lists active port forwards; `dip [host|all]` — cleanly disconnects them.
  - `ssh-keep` (optional alias/wrapper) — resets terminal state (`stty sane`) and reconnects cleanly if an interactive remote session drops.
- **Rsync live watcher:**
  - `rsw <src> <dst>` — background `inotifywait` loop (install `inotify-tools` in `Containerfile`) syncing changes to local or remote SSH destinations, with `lsw` (list) and `dsw` (stop).

**Zellij Dev & Agent Layouts (`config/zellij/layouts/`)**
Since Chelipeds ships **Zellij** on the host instead of Tmux, provide native KDL layouts + short shell launchers:
- `dev-ide.kdl` -> `zdl [agent]` (3-pane IDE: `$EDITOR` left, chosen coding agent right, terminal bottom).
- `dev-square.kdl` -> `zds [agent]` (4-pane square: `$EDITOR` top-left, live `git diff` / `lazygit` top-right, terminal bottom-left, AI agent bottom-right).
- `agent-swarm.kdl` -> `zsl <count> <cmd>` (grid of N tiled panes running parallel agents or workers).

---

### 4.5 Neovim Baseline & `sudoedit`

- Install `neovim` in `Containerfile`.
- Ship a minimal, self-contained Neovim starter config under `overlay/etc/skel/.config/nvim/` (either LazyVim bootstrap or clean native Lua config with `fzf`/`ripgrep` integration and Chelipeds colorscheme support) so `nvim` is immediately productive without bloating the image.
- Add `overlay/etc/profile.d/chelipeds-editor.sh`:
  - Sets `EDITOR=nvim`, `VISUAL=zed` (if installed, else `nvim`), and `SUDO_EDITOR=nvim` so `sudoedit /etc/...` works with the user's editor config cleanly.
  - Adds short `n` alias (`nvim "${@:-.}"`).
  - Integrates with `chelipeds config default-editor <nvim|zed|code|helix>` to update both `EDITOR` and `mimeapps.list`.

---

### 4.6 Hardware Auth, Firmware & Timed Passwordless `sudo` (`chelipeds security` / `update`)

Lightweight, high-trust workstation utilities that fit directly into the `chelipeds` CLI & TUI:
- **Firmware updates:** `chelipeds update firmware` runs `fwupdmgr refresh && fwupdmgr get-updates` and prompts to apply via `fwupdmgr update`.
- **Fingerprint & FIDO2 PAM helpers:** `chelipeds security fprint [enable|disable]` (enrolls via `fprintd-enroll` and enables `authselect enable-feature with-fingerprint`) and `chelipeds security fido2 [enable|disable]` (`pamu2fcfg` + `with-pam-u2f`).
- **Wi-Fi QR sharing:** `chelipeds network qr` extracts current SSID/PSK via `nmcli -s -g 802-11-wireless-security.psk` and renders a terminal QR code via `qrencode -t UTF8`.
- **Timed passwordless `sudo`:** `chelipeds security sudo-temp <15|60|1440|off>` writes a scoped drop-in `/etc/sudoers.d/90-chelipeds-temp` paired with a `systemd-run --on-active=<N>m` auto-cleanup timer (plus boot cleanup via `tmpfiles.d`), and displays a **red warning badge** in Waybar until it expires or is revoked.

---

## Implementation Phases

1. **Phase 4.1 — Core Desktop Apps & MIME Defaults:** Add `nautilus`, `gvfs`, `imv`, `mpv`, `baobab`, `neovim`, `inotify-tools`, `qrencode`, `fwupd`, `fprintd`, `pam-u2f` to `Containerfile`; add LocalSend, Papers, Xournal++ to `flatpaks.txt`; fix `mimeapps.list`; categorize `install-userspace-apps.sh`.
2. **Phase 4.2 — LocalSend & Tailscale Integrations:** Add `firewalld` LocalSend rule, `chelipeds share` commands, opt-in Tailscale repo/package (disabled by default), and `chelipeds network tailscale` + Taildrop helpers.
3. **Phase 4.3 — Web Apps (PWAs) & TUI Desktop Entries:** Implement `chelipeds apps webapp-{add,remove,preset}` and `tui-{add,remove}` plus built-in `.desktop` entries for `btop`, `yazi`, `lazygit`, `lazydocker`, and `chelipeds tui`.
4. **Phase 4.4 — Shell Ergonomics, Zellij Layouts & Neovim:** Ship `chelipeds-shell-extras.sh`, `chelipeds-dev-functions.sh`, `chelipeds-editor.sh`, Zellij KDL dev/swarm layouts (`zdl`/`zds`/`zsl`), and Neovim starter config.
5. **Phase 4.5 — Security & Firmware Helpers:** Wire `chelipeds update firmware`, `chelipeds network qr`, `chelipeds security {fprint,fido2,sudo-temp}`, and the red Waybar badge for active temporary passwordless `sudo`.

---

## Verification Checklist

- [ ] `bash -n` and `shellcheck` pass on all new scripts under `overlay/etc/profile.d/` and `overlay/usr/local/libexec/chelipeds/`.
- [ ] Bats tests added and passing for:
  - `webapp-add` / `webapp-remove` `.desktop` generation and cleanup.
  - `tui-add` / `tui-remove` `.desktop` generation.
  - `compress` / `decompress` and `ga` / `gd` git worktree helpers in a temporary git repo.
  - `sudo-temp` drop-in validation and automatic revocation cleanup.
- [ ] `podman build -t chelipeds:dev .` succeeds and confirms `tailscaled.service` is disabled by default (`systemctl is-enabled tailscaled` != `enabled`).
- [ ] `firewall-cmd --info-service=localsend` validates cleanly and only opens `53317/tcp` and `53317/udp`.
- [ ] In a live VM session:
  - Clicking directories opens Nautilus; images open in `imv`; videos open in `mpv`; PDFs open in Papers/Xournal++.
  - `zdl` opens the 3-pane Zellij IDE layout; `Mod+Shift+T` opens floating `btop`; `Mod+Ctrl+S` opens the LocalSend Share menu.
  - Adding a Web App via `chelipeds apps webapp-add` (or `chelipeds tui`) makes it immediately launchable from Wofi as a frameless Chromium window.
- [ ] Unified CI ([`.github/workflows/build-iso.yml`](../../.github/workflows/build-iso.yml)) stays green across `chelipeds`, `consortium`, and `consortium-pi`.
