# Plan 03: Desktop Polish, Everyday Toggles, Capture, Multi-Theme Engine & Hooks

> **Status:** Draft — **everything still needs to be checked** (re-verify Fedora 45 package availability, Niri/Waybar/keyd interactions, theme templates, and every checklist item against current `main` before implementing).
> **Depends on:** [Plan 00: Fix Existing Wiring Bugs](00-wiring-bugs.md) and [Plan 01: Unified Control Plane](01-unified-control-plane-cli-menu-tui.md)
> **Goal:** Bring Omarchy-grade day-to-day polish to Chelipeds's Niri desktop: persistent toggles with Waybar indicators, display & scaling ergonomics, unified macOS-style clipboard bindings, upgraded capture tooling, a true system-wide multi-theme engine with live reload & wallpapers, and user event hooks that survive `bootc` updates.

---

## Feature Breakdown

### 3.1 Everyday Toggles & Waybar Indicators (`chelipeds toggle`)

Every toggle follows one consistent model: a state flag under `~/.local/state/chelipeds/toggles/`, accessible via **CLI** (`chelipeds toggle <name>`), **TUI** (`chelipeds tui toggle`), **Wofi menu** (`Mod+Ctrl+O`), **direct hotkey**, and **Waybar clickable indicator**.

| Toggle | Backing Mechanism | Hotkey | Waybar Indicator |
| --- | --- | --- | --- |
| **Night light** | `wlsunset -t 4000 -T 6500` (user service or managed process) | `Mod+Ctrl+Alt+L` | Amber moon icon when active |
| **Do Not Disturb** | `makoctl mode -t do-not-disturb` | `Mod+Ctrl+Alt+N` | Bell-slash icon when active |
| **Stay Awake (no idle lock)** | `systemd-inhibit` / pause `swayidle` (replaces manual Waybar-only `idle_inhibitor`) | `Mod+Ctrl+Alt+I` | Coffee/eye icon when active |
| **Top Bar visibility** | `pkill -SIGUSR1 waybar` (Waybar built-in hide/show) | `Mod+Shift+B` (or `Mod+Ctrl+Alt+B`) | — |
| **Touchpad** | Niri input toggle / state file persisted across reloads | `XF86TouchpadToggle` | Touchpad-off icon when disabled |
| **Suspend on lid/idle** | `systemd-inhibit --what=sleep` toggle | via menu/TUI | Sleep-off icon when inhibited |
| **Crash diagnostics watch** | `systemctl --user start/stop chelipeds-crash-watch` (Plan 02) | via menu/TUI | Subtle bug icon when active |

**Hardware Reload Helpers (`chelipeds network/bluetooth/audio restart`)**
- One-command recovery without rebooting:
  - Wi-Fi: `nmcli radio wifi off && sleep 1 && nmcli radio wifi on` (or `systemctl restart NetworkManager` with sudo if needed)
  - Bluetooth: `bluetoothctl power off && sleep 1 && bluetoothctl power on`
  - Audio: `systemctl --user restart pipewire pipewire-pulse wireplumber`
  - Bar/Notifications: `systemctl --user restart waybar mako`

**Helper Command for Scripts**
- `chelipeds toggle status <name>` returns exit code `0` (enabled) or `1` (disabled) and optional `--json` for Waybar/TUI polling (plus signal-driven `pkill -RTMIN+8 waybar` so Waybar updates instantly with zero polling lag).

---

### 3.2 Display, Scaling & Input UX (`chelipeds display`)

Niri already supports live output scaling via `niri msg output <name> scale <value>`—wrap it into ergonomic, persistent controls:

- **Per-monitor scaling stepper:**
  - `Mod+Slash` (`chelipeds display scale up`) and `Mod+Alt+Slash` (`chelipeds display scale down`) step the **focused** monitor through `[1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0]`.
  - Applies immediately via `niri msg output <focused> scale <next>` and persists the per-output `output "<name>" { scale <val>; }` rule into `~/.config/niri/outputs.kdl` (included from `config.kdl`).
- **Single-knob global text size (`chelipeds display text-size <9..20|reset>`):**
  - Updates Kitty font size (and live-reloads via `kitty @ set-font-size` when remote control is enabled), Waybar CSS font size, Wofi font size, and GTK `font-name` via `gsettings`, keeping the entire desktop proportional.
- **Laptop display modes (Extend / Mirror / Lid-close):**
  - `chelipeds display mirror` using `wl-mirror` (for projector/presentation sharing) and `chelipeds display extend` to restore normal multi-head layout.
  - `chelipeds display lid-toggle` to disable/enable the internal laptop panel (`eDP-1`) when docked.
- **Sensible Input Defaults in `config/niri/config.kdl`:**
  - Touchpad: `tap`, `natural-scroll`, `dwt` (disable-while-typing), `click-method "clickfinger"` (two-finger right-click like macOS).
  - Keyboard: `repeat-delay 300`, `repeat-rate 40`, optional `Shift+CapsLock` compose key documented in `docs/usage.md`.

---

### 3.3 Unified macOS-Style Clipboard (`Super+C / V / X / A`)

Chelipeds explicitly targets developers migrating from macOS ([docs/usage.md](../usage.md)), where Linux's split `Ctrl+C/V` vs `Ctrl+Shift+C/V` is the #1 daily friction point.

**Design**
- Provide an **opt-in (or default-on, cleanly toggleable)** unified clipboard mode (`chelipeds toggle unified-clipboard`):
  - **Terminal (`config/kitty/kitty.conf`):** Map `super+c` -> `copy_to_clipboard`, `super+v` -> `paste_from_clipboard` (leaving `Ctrl+C` untouched for `SIGINT`!).
  - **GUI apps (Wayland-native remapping via `keyd` system service or Niri/app-level bindings):**
    - Use `keyd` (with per-application overrides via `keyd-application-mapper` or a clean default profile) so `Super+C/V/X/A` translates to `Ctrl+C/V/X/A` in non-terminal windows (Chromium, Zed, Obsidian, Typora) while passing through cleanly in Kitty/Ghostty where Kitty handles `Super+C/V` directly.
    - Keep `Mod+Ctrl+V` for `cliphist` clipboard history picker (and add image-thumbnail preview support via `wofi` or `fuzzel` + `cliphist`).
- Document exact behavior and how to revert to traditional Linux `Ctrl`-only bindings in `docs/usage.md` (and make `keyd` cleanly toggleable via `chelipeds`).

---

### 3.4 Upgraded Capture Suite (`chelipeds capture`)

Replace the basic raw `grim`/`slurp`/`wf-recorder` one-liners with a cohesive capture suite bound to `Print` and `Mod+Ctrl+C` (Capture Menu):

| Action | CLI | Hotkey | Backing Tool |
| --- | --- | --- | --- |
| **Smart Screenshot (region/window/full)** | `chelipeds capture screenshot [region\|window\|screen]` | `Print` / `Mod+Ctrl+Alt+C` | `grim` + `slurp` (or Niri's built-in `screenshot` / `screenshot-window` / `screenshot-screen` actions!) |
| **Screenshot + Annotate/Redact** | `chelipeds capture screenshot --edit` | `Mod+Shift+S` | Pipe capture into **`satty`** (arrows, boxes, blur/redaction, numbered steps, crop, save + copy) |
| **Color Picker** | `chelipeds capture color` | `Mod+Print` / `Mod+Ctrl+C -> Color` | `grim`+`slurp -p`+`imagemagick` or **`hyprpicker`** (Wayland-generic layer-shell picker) -> copies `#RRGGBB` + shows Mako color swatch notification |
| **Text Extraction (OCR)** | `chelipeds capture ocr` | `Mod+Shift+O` | Existing `tesseract` flow, upgraded with notification preview of extracted snippet |
| **QR Code Decode from Screen** | `chelipeds capture qr` | `Mod+Ctrl+C -> QR` | `grim -g "$(slurp)"` -> **`zbarimg`** -> copies decoded URL/text to clipboard (with optional "Open URL" Mako action) |
| **Screen Recording (upgraded)** | `chelipeds capture record [--fullscreen] [--audio] [--mic]` | `Alt+Print` / `Mod+Shift+R` | `wf-recorder` (or `gpu-screen-recorder`) with optional PipeWire desktop audio (`--audio`), microphone mix, Waybar live red recording indicator (`REC 00:42`), and click-to-stop |

**Bonus:** Every saved screenshot/recording shows a Mako notification with the thumbnail and action buttons (`Open`, `Annotate`, `Copy Path`).

---

### 3.5 System-Wide Multi-Theme Engine + Live Reload + Wallpapers (`chelipeds theme`)

**Current limitation:** `scripts/apply-theme.sh` only has 1 theme (`chelipeds`), only copies `waybar.css`, `mako.ini`, and `btop.theme`, and never reloads running processes or touches Kitty, Niri, Wofi, Swaylock, Zellij, Starship, Zed, or GTK.

**Target Architecture**
- **Theme directory layout:**
  - Built-in themes in `overlay/usr/share/chelipeds/themes/<name>/`
  - User/custom themes in `~/.config/chelipeds/themes/<name>/` (user themes override built-ins with the same name)
  - Active symlink: `~/.config/chelipeds/current -> <theme-dir>`
- **Single source of truth per theme (`colors.toml` + `backgrounds/`):**
  - Each theme defines a clean `colors.toml` (background, surface, foreground, muted, accent, border_active, border_inactive, urgent, and ANSI 0–15) plus 1–3 curated wallpapers in `backgrounds/`.
  - `chelipeds theme set <name>` renders lightweight templates (or copies theme-specific overrides) into:
    1. **Niri:** `~/.config/niri/theme.kdl` (active/inactive focus ring & border colors) -> live reloads automatically (Niri watches config files!).
    2. **Waybar:** `~/.config/waybar/colors.css` -> live reloads via `pkill -SIGUSR2 waybar`.
    3. **Mako:** `~/.config/mako/config` -> live reloads via `makoctl reload`.
    4. **Wofi:** `~/.config/wofi/style.css` -> applies on next open.
    5. **Kitty:** `~/.config/kitty/theme.conf` -> live reloads across **all open Kitty windows** via `kill -SIGUSR1 $(pidof kitty)` (or `kitty @ set-colors --all`).
    6. **Zellij:** `~/.config/zellij/themes/chelipeds-active.kdl`.
    7. **btop:** `~/.config/btop/themes/chelipeds.theme`.
    8. **Swaylock:** `~/.config/swaylock/config` (background, ring, inside, text colors).
    9. **GTK / Dark-Light preference:** `gsettings set org.gnome.desktop.interface color-scheme prefer-dark|prefer-light` (so Chromium, Zed, Obsidian, and GTK apps follow dark vs. light themes automatically!).
    10. **Chelipeds TUI:** Reads `~/.config/chelipeds/current/colors.toml` directly.
    11. **Wallpaper:** Restarts `swaybg` (or switches via `swww` for smooth animated fade transitions) to the theme's default wallpaper.
- **Curated Built-in Theme Pack (8–10 high-craft themes to start, including light options):**
  - `chelipeds` (default warm obsidian/cyan signature palette)
  - `tokyo-night`
  - `catppuccin-mocha` & `catppuccin-latte` (light)
  - `gruvbox-dark`
  - `kanagawa`
  - `everforest`
  - `rose-pine`
  - `nord`
  - `flexoki-light` (light)
- **Wallpaper Cycling:** `Mod+Ctrl+W` (`chelipeds theme wallpaper next`) cycles wallpapers inside the active theme (or `chelipeds theme wallpaper pick` opens a picker).

---

### 3.6 User Event Hooks (`~/.config/chelipeds/hooks/`)

Allow users (and agents) to extend Chelipeds cleanly without touching `/usr` on the immutable `bootc` root:
- Create a shared hook runner `overlay/usr/local/libexec/chelipeds/run-hooks.sh <event> [args...]`:
  - Runs all executable files in `~/.config/chelipeds/hooks/<event>.d/` in lexical order.
  - Logs failures cleanly without breaking the primary command.
- **Supported Events:**
  - `post-boot` — runs once after `graphical-session.target` starts (via user systemd service).
  - `post-update` — runs after `chelipeds update` finishes (`bootc` / tools).
  - `theme-set <theme-name>` — runs after `chelipeds theme set` (e.g., to sync Neovim/Obsidian/VS Code/Zed or custom scripts).
  - `wallpaper-set <path>` — runs after wallpaper changes.
  - `display-change` — runs after `chelipeds display` changes scale/layout.

---

## Package & File Changes

- **`Containerfile` additions:**
  - `wlsunset`, `satty` (or `swappy`), `zbar` (`zbarimg`), `wl-mirror`, `hyprpicker` (or ImageMagick fallback), `swww` (optional smooth wallpaper daemon; or stick with `swaybg`), `keyd` (if unified clipboard uses `keyd`), `brightnessctl`, `wireplumber`.
- **New/updated files:**
  - `overlay/usr/local/libexec/chelipeds/toggle-*.sh` and `run-hooks.sh`
  - `overlay/usr/local/libexec/chelipeds/display-*.sh`
  - `overlay/usr/local/libexec/chelipeds/capture-*.sh`
  - `overlay/usr/local/libexec/chelipeds/theme-engine.sh` (and keep `scripts/apply-theme.sh` as a backwards-compatible wrapper calling `chelipeds theme set`)
  - `overlay/usr/share/chelipeds/themes/<theme>/{colors.toml,backgrounds/}` + `overlay/usr/share/chelipeds/theme-templates/`
  - `overlay/etc/skel/.config/waybar/config.jsonc` (add live toggle indicators + recording badge)
  - `config/niri/config.kdl` (include `theme.kdl` & `outputs.kdl`, touchpad/input defaults, toggle & capture binds)
  - `overlay/etc/systemd/user/chelipeds-post-boot-hooks.service`

---

## Implementation Phases

1. **Phase 3.1 — Hooks & Toggle Engine:** Build `run-hooks.sh`, `~/.local/state/chelipeds/toggles/` manager, `wlsunset`/`makoctl`/`swayidle`/Waybar toggle scripts, and Waybar indicator modules.
2. **Phase 3.2 — Multi-Theme Engine & Wallpapers:** Build template renderer from `colors.toml`, add 8–10 built-in themes + wallpapers, wire live reload for Niri/Waybar/Mako/Kitty/Swaylock/GTK, and fire `theme-set` hooks.
3. **Phase 3.3 — Capture Upgrade:** Wire `satty` annotation, `zbarimg` QR decode, color picker, upgraded `wf-recorder` (with audio + Waybar REC badge), and Mako thumbnail actions.
4. **Phase 3.4 — Display, Scaling & Unified Clipboard:** Wire `niri msg` per-monitor scaling + `outputs.kdl` persistence, global text-size knob, `wl-mirror` mirroring, touchpad defaults, and toggleable `Super+C/V/X/A` unified clipboard.

---

## Verification Checklist

- [ ] `shellcheck` and Bats unit tests pass for:
  - Toggle state transitions (`chelipeds toggle nightlight`, `dnd`, `idle`) and `status` exit codes.
  - Theme template rendering for every built-in theme (valid TOML, valid KDL/CSS/INI outputs, unknown-theme error exit code `1`).
  - Hook execution order, non-executable file skipping, and argument passing (`theme-set <name>`).
  - Display scale stepping and `outputs.kdl` idempotent updates.
- [ ] In a live VM session:
  - Switching between dark (`tokyo-night`) and light (`catppuccin-latte`) live-updates Niri borders, Waybar, Mako, open Kitty windows, wallpaper, and Chromium/GTK dark/light scheme without restarting Niri.
  - `Print`, `Mod+Shift+S` (Satty editor), `Mod+Shift+O` (OCR), QR decode, color picker, and screen recording with Waybar indicator all work end-to-end.
  - `Mod+Slash` / `Mod+Alt+Slash` scales the focused display and persists across logout/login.
  - `Super+C/V` works cleanly in both Kitty and Chromium without breaking `Ctrl+C` (`SIGINT`) in the terminal.
- [ ] Unified CI ([`.github/workflows/build-iso.yml`](../../.github/workflows/build-iso.yml)) stays green across `chelipeds`, `consortium`, and `consortium-pi`.
