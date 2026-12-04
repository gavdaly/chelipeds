# Plan 00: Fix Existing Wiring Bugs (Prerequisite)

> **Status:** Draft — **everything still needs to be checked** (re-verify every bug claim, file path, Fedora 45 package, and checklist item against current `main` before implementing).
> **Priority:** Execute first, before any feature plans (`01`–`04`).
> **Goal:** Make the existing Fedora 45 `bootc` + Niri workstation image boot into a functional, self-consistent graphical session with working keybindings, services, updates, and AI CLI wrappers.

---

## Summary of Bugs Identified

1. **Incomplete Niri config & invalid generated bindings** (`config/niri/config.kdl`, `overlay/usr/local/bin/chelipeds-generate-keys`)
2. **Session & systemd user/system units never started** (`overlay/usr/bin/niri-session`, `Containerfile`, `overlay/etc/systemd/user/`, `overlay/etc/systemd/system/chelipeds-update-check.timer`)
3. **Stale references in Waybar** (`overlay/etc/skel/.config/waybar/config.jsonc`)
4. **Hardcoded `/root/.volta/bin/` in AI CLI wrappers** (`scripts/claude`, `scripts/codex`, `scripts/gemini`)
5. **Broken `update-tools.sh` timer flow** (`scripts/update-tools.sh`, `systemd/update-tools.service`, `systemd/update-tools.timer`)
6. **Missing referenced assets, packages, and unsupported flags** (`mimeapps.list`, `swaybg.service`, `power-mode`, `swaylock` effects flags, `zellij/config.kdl` theme)

---

## Detailed Fix Plan

### Bug 1: Niri Config & Dynamic Hotkey Generator

**Current state**
- `config/niri/config.kdl` is 19 lines long and only defines terminal, lock, screenshot, OCR, cliphist, reminder, and Hex bindings. It has **no** window focus/move/close bindings, workspace switching, app launcher (`wofi --show drun`), audio/brightness media keys, touchpad/input config, or layout defaults.
- `overlay/usr/local/bin/chelipeds-generate-keys` writes `keys { ("Hyper+F") => spawn "..." }`, which is invalid Niri KDL syntax, and `config/niri/config.kdl` never includes `keys.generated.kdl`.
- Line 6 invokes `swaylock -f -c 1A1410 --effect-blur 7x5 --clock --indicator`. Fedora's stock `swaylock` package does **not** support `--effect-blur` or `--clock` (those belong to `swaylock-effects`).

**Fixes**
- Expand `config/niri/config.kdl` with a complete, usable baseline:
  - `input {}` block (keyboard repeat rate/delay, touchpad tap-to-click, natural scroll, `dwt`).
  - `layout {}` block (sensible gaps, focus ring colors matching Chelipeds palette, default column width presets).
  - Core window/workspace binds (`Mod+Q` close, `Mod+H/J/K/L` & `Mod+Arrows` focus, `Mod+Shift+...` move, `Mod+1..9` workspaces, `Mod+F` maximize column, `Mod+Shift+F` fullscreen, `Mod+R` cycle column width, `Mod+V` toggle floating).
  - App launcher (`Mod+D` / `Mod+Space` -> `wofi --show drun`, later promoted to the Chelipeds menu in Plan 01).
  - Media/audio (`XF86AudioRaiseVolume`, `XF86AudioLowerVolume`, `XF86AudioMute`, `XF86AudioMicMute` via `wpctl`) and backlight (`XF86MonBrightnessUp/Down` via `brightnessctl`).
  - Replace unsupported `swaylock` flags with stock `swaylock -f -c 1A1410` (or install `swaylock-effects` / `hyprlock` explicitly if blurred lock screens are desired; keep stock `swaylock` flags for zero-failure baseline).
- Fix or retire `overlay/usr/local/bin/chelipeds-generate-keys` and `overlay/etc/systemd/user/chelipeds-generate-keys.service`:
  - Emit valid Niri KDL syntax inside a `binds { ... }` block (`Mod+Shift+B { spawn "flatpak" "run" "org.chromium.Chromium"; }`) or migrate app-launcher bindings into the Plan 01 menu/hotkey layout.
  - Ensure `config/niri/config.kdl` uses `include "keys.generated.kdl"` only if the file is guaranteed to exist (or keep generated binds in `~/.config/niri/config.d/` / explicit pre-created file).
- Add `wireplumber` / `brightnessctl` to `Containerfile` if not already pulled in by base dependencies.

---

### Bug 2: Session Bootstrap & Unenabled Systemd Units

**Current state**
- `overlay/usr/bin/niri-session` overwrites Fedora's `/usr/bin/niri-session` with a 4-line script that imports env vars and runs `exec /usr/bin/niri`, **never starting `graphical-session.target`**. Consequently, every user service with `WantedBy=graphical-session.target` (`waybar`, `mako`, `swaybg`, `swayidle`, `polkit-agent`, `blueman-applet`, `gnome-keyring-daemon`, `chelipeds-generate-keys`) is never started.
- `Containerfile` only symlinks `cliphist.service`, `update-tools.timer`, and `chelipeds-update-notify.service` into `/etc/systemd/user/default.target.wants/`. None of the units in `overlay/etc/systemd/user/` are enabled, and `overlay/etc/systemd/system/chelipeds-update-check.timer` is not enabled in `/etc/systemd/system/timers.target.wants/`.
- `overlay/etc/systemd/user/chelipeds-devsetup.service` has no `[Install]` section and is never triggered on first login.

**Fixes**
- Do **not** clobber Fedora's upstream `/usr/bin/niri-session` (which properly starts `niri.service` and `graphical-session.target` under `systemd --user`). Remove `overlay/usr/bin/niri-session` and verify `overlay/usr/share/wayland-session/niri.desktop` points to Fedora's `/usr/bin/niri-session` (also fix directory name: Wayland session files belong in `/usr/share/wayland-sessions/`, plural, not `wayland-session/`!).
- Enable the graphical user units in `Containerfile` under `/etc/systemd/user/graphical-session.target.wants/` (or `niri.service.wants/`):
  - `waybar.service`
  - `mako.service`
  - `swaybg.service`
  - `swayidle.service`
  - `polkit-agent.service`
  - `blueman-applet.service`
  - `gnome-keyring-daemon.service`
  - `cliphist.service` (move from `default.target.wants` to `graphical-session.target.wants` so `WAYLAND_DISPLAY` is live when `wl-paste` starts)
- Enable `/etc/systemd/system/chelipeds-update-check.timer` via symlink in `/etc/systemd/system/timers.target.wants/`.
- Add a `[Install] WantedBy=default.target` + `ConditionPathExists=!%h/.local/state/chelipeds/devsetup-done` guard to `chelipeds-devsetup.service` and write the marker file at the end of `overlay/usr/local/libexec/chelipeds-devsetup.sh` so first-boot setup runs once and doesn't re-run on every boot.
- Fix `systemd/swaylock-suspend.service` to use valid `swaylock` flags (or wire suspend locking through `swayidle before-sleep` in `swayidle.service`, which cleanly inherits `WAYLAND_DISPLAY`).

---

### Bug 3: Stale References in Waybar Config

**Current state**
- `overlay/etc/skel/.config/waybar/config.jsonc`:
  - Line 29: `"on-click": "ghostty -e bash -lc 'echo Updating…; sudo rpm-ostree upgrade || read -p \"Press Enter\"'"` — `ghostty` is not installed (`kitty` is) and Chelipeds uses `bootc`, not `rpm-ostree`.
  - Line 51: `"on-click": "nm-connection-editor"` — `nm-connection-editor` (`nm-connection-editor` package) is not installed (`NetworkManager-tui` / `nmtui` is).
  - Line 41: `"on-click": "pavucontrol"` — `pavucontrol` is only installed as an optional user Flatpak (`org.pulseaudio.pavucontrol`), not a host binary.
  - Trailing commas in JSONC (lines 19, 30, 35, 44, 52, 62, 70, 72) — valid in Waybar's JSONC parser, keep clean formatting.

**Fixes**
- Update `custom/updates` `on-click` to launch `kitty -e bash -lc 'echo "Applying staged Chelipeds update..."; sudo bootc upgrade; read -rp "Press Enter to close..."'`.
- Update `network` `on-click` to `kitty --class chelipeds-floating -e nmtui` (or install `nm-connection-editor`).
- Update `pulseaudio` `on-click` to launch `wiremix` / `pulsemixer` in `kitty` (or install host `pavucontrol`).
- Verify `custom/chelipeds` `on-click` opens Wofi launcher (later Chelipeds menu in Plan 01).

---

### Bug 4: Hardcoded `/root/.volta/bin/` in AI CLI Wrappers

**Current state**
- `scripts/claude`, `scripts/codex`, and `scripts/gemini` all hardcode `/root/.volta/bin/<tool>` instead of `$HOME/.volta/bin/<tool>`. For any normal user account, these scripts fail on every run.
- `Containerfile` line 40 also sets `ENV PATH="/root/.cargo/bin:/root/.local/bin:${PATH}"` instead of user-scoped profile paths.

**Fixes**
- Update `scripts/claude`, `scripts/codex`, and `scripts/gemini` to resolve `${VOLTA_HOME:-$HOME/.volta}/bin/<tool>` (and check `command -v volta` with a clear error/install message if `volta` isn't bootstrapped yet).
- Note: Plan 02 will migrate lazy AI agent installs to `mise`, but fixing these wrappers now guarantees non-root users can immediately run `claude`, `codex`, and `gemini`.
- Add `/etc/profile.d/chelipeds-path.sh` so interactive shells automatically prepend `$HOME/.local/bin`, `$HOME/.cargo/bin`, and `$HOME/.volta/bin` to `PATH`.

---

### Bug 5: Broken `update-tools.sh` & User/System Update Separation

**Current state**
- `scripts/update-tools.sh` runs:
  ```bash
  /usr/local/libexec/update-tools.sh
  bootc upgrade
  ```
- `/usr/local/libexec/update-tools.sh` **does not exist** anywhere in the repository.
- `update-tools.service` runs as a **user** systemd timer (`default.target.wants/update-tools.timer`), where `bootc upgrade` fails due to lack of root privileges (and OS update staging is already handled at the system level by `overlay/etc/systemd/system/chelipeds-update-check.timer`).

**Fixes**
- Make `scripts/update-tools.sh` self-contained and user-space only:
  - Update `rustup` (`rustup update`) if installed.
  - Update `uv` (`uv self update && uv tool upgrade --all`) if installed.
  - Update `volta` / Node packages if installed.
  - Update `cargo-binstall` tools or `flatpak update --user -y --noninteractive` if available.
  - Remove the nonexistent `/usr/local/libexec/update-tools.sh` call and remove `bootc upgrade` from the user script.
- Keep system-level OS update staging strictly in `/etc/systemd/system/chelipeds-update-check.{service,timer}` -> `/usr/local/bin/check-ostree-updates.sh` (rename or alias to `check-bootc-updates.sh` while keeping backwards compatibility with existing Bats tests).
- Symlink `update-tools.timer` into `/etc/systemd/user/timers.target.wants/` instead of `default.target.wants/`.

---

### Bug 6: Missing Referenced Assets, Packages & Config Mismatches

**Current state**
- `overlay/etc/skel/.config/mimeapps.list` sets `inode/directory=org.gnome.Nautilus.desktop` and `text/plain=com.visualstudio.code.desktop`, neither of which is installed by default.
- `overlay/etc/systemd/user/swaybg.service` runs `swaybg -m fill -i /usr/share/backgrounds/default.png`, which does not exist in `overlay/`.
- `overlay/usr/local/bin/power-mode` calls `ppdctl`, but `power-profiles-daemon` is not installed in `Containerfile` (and Fedora's CLI is `powerprofilesctl`, not `ppdctl`!).
- `config/zellij/config.kdl` sets `theme "chelipeds"` without defining a `themes { chelipeds { ... } }` block, causing Zellij to warn or fail on startup.
- `overlay/usr/share/wayland-session/niri.desktop` uses singular `wayland-session/` instead of `wayland-sessions/` (greetd/tuigreet scans `/usr/share/wayland-sessions`).

**Fixes**
- Ship a default wallpaper at `overlay/usr/share/backgrounds/chelipeds/default.png` (or symlink `/usr/share/backgrounds/default.png` to it) so `swaybg.service` never crash-loops.
- Fix `overlay/etc/skel/.config/mimeapps.list` to reference installed defaults (`dev.zed.Zed.desktop` for `text/plain`, and the graphical file manager added in Plan 04 or `kitty` + `yazi` desktop entry in the interim).
- Install `power-profiles-daemon` in `Containerfile` and update `overlay/usr/local/bin/power-mode` to use `powerprofilesctl set "$1"` and `powerprofilesctl get` with argument validation (`performance|balanced|power-saver`).
- Add the matching `themes { chelipeds { ... } }` palette block to `config/zellij/config.kdl`.
- Move `overlay/usr/share/wayland-session/niri.desktop` to `overlay/usr/share/wayland-sessions/niri.desktop` (or remove it if Fedora's `niri` RPM already provides `/usr/share/wayland-sessions/niri.desktop` cleanly).

---

## Verification Checklist

- [ ] `bash -n` and `shellcheck` pass on all modified scripts in `scripts/` and `overlay/usr/local/{bin,libexec}/`.
- [ ] `./run-tests.sh` passes, plus new Bats tests added for:
  - `scripts/claude`, `scripts/codex`, `scripts/gemini` respecting `$HOME/.volta/bin`.
  - `scripts/update-tools.sh` succeeding without root or `/usr/local/libexec/update-tools.sh`.
  - `overlay/usr/local/bin/power-mode` validating arguments and invoking `powerprofilesctl`.
  - `overlay/usr/local/bin/chelipeds-generate-keys` producing valid Niri KDL syntax.
- [ ] `systemd-analyze verify` passes on every unit in `systemd/` and `overlay/etc/systemd/{system,user}/`.
- [ ] `podman build -t chelipeds:dev .` succeeds cleanly, and unified CI ([`.github/workflows/build-iso.yml`](../../.github/workflows/build-iso.yml)) stays green across `chelipeds`, `consortium`, and `consortium-pi`.
- [ ] Booting the built image/ISO in a VM confirms:
  - `greetd`/`tuigreet` finds Niri session and starts cleanly.
  - `systemctl --user status waybar mako swaybg swayidle cliphist polkit-agent gnome-keyring-daemon` all report `active`.
  - `systemctl status chelipeds-update-check.timer` reports `active (waiting)`.
  - Waybar update click, network click, audio click, `Mod+Return`, `Mod+D`/`Mod+Space`, and lock screen (`Mod+Shift+L`) all work without errors.
