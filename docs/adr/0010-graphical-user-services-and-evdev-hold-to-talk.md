# 0010. Graphical User Services, Waybar Redesign, and Evdev Hold-to-Talk for Hex

Date: 2026-12-13

## Status

Accepted

## Context

Three desktop session issues surfaced on booted Fedora 45 `bootc` + Niri installations:

1. **Graphical user units never started or targeted the wrong Wayland socket**: `waybar.service`, `mako.service`, `swaybg.service`, and `swayidle.service` were not enabled under `/etc/systemd/user/graphical-session.target.wants/` in `Containerfile`, ordered against `graphical-session-pre.target`, and hardcoded `Environment=WAYLAND_DISPLAY=wayland-0`. Under `greetd` + Fedora's `niri-session`, Niri commonly binds `wayland-1` and imports `WAYLAND_DISPLAY` into `systemd --user`, so hardcoded `wayland-0` prevented services from connecting.
2. **Waybar presentation and format bugs**: The default Waybar clock used bare `%a %b %d %H:%M` instead of Waybar's `{:...}` format, `custom/updates` rendered a bright-red `?` badge in the center before any update check had run, `niri/workspaces` was absent, and Nerd Font glyphs fell back to broken arrows under stock `jetbrains-mono-fonts`.
3. **Hold-to-talk dictation on Niri**: Niri `26.04` does not yet support press-and-release keybindings in `config.kdl`, nor does it expose an `org.freedesktop.portal.GlobalShortcuts` backend for Hex's built-in shortcut listener. Users who want macOS-style hold-to-talk (press Right Alt/Option to start, release to stop and paste) could only use press-to-toggle (`F9`).

## Decision

- **Fix and enable graphical user services**:
  - Remove hardcoded `Environment=WAYLAND_DISPLAY=wayland-0` from `waybar.service`, `mako.service`, `swaybg.service`, and `swayidle.service`.
  - Order all graphical user units with `After=graphical-session.target` and `Requisite=graphical-session.target` so they inherit the session's `WAYLAND_DISPLAY`.
  - Add `ConditionPathExists=/usr/share/backgrounds/default.png` to `swaybg.service` so it exits cleanly if no default wallpaper is present.
  - Enable `waybar.service`, `mako.service`, `swaybg.service`, `swayidle.service`, and `hex-ptt.service` under `/etc/systemd/user/graphical-session.target.wants/` in `Containerfile`.
- **Add `hex-ptt` evdev hold-to-talk listener**:
  - Ship `/usr/local/bin/hex-ptt` (a zero-dependency Python 3 evdev listener wrapped in `bash` to pass `bash -n` and `shellcheck`) and `hex-ptt.service`.
  - Watch keyboard `/dev/input/event*` devices for physical `KEY_RIGHTALT` (keycode `100`, configurable via `HEX_PTT_KEYCODE`) so hold-to-talk works identically across QWERTY, Colemak, and other XKB layouts, dispatching `hex dictation start` on press and `hex dictation stop` on release via a sequential worker queue.
  - Ship `/etc/udev/rules.d/71-chelipeds-keyboard-uaccess.rules` (`SUBSYSTEM=="input", KERNEL=="event*", ENV{ID_INPUT_KEYBOARD}=="1", TAG+="uaccess"`), numbered before `73-seat-late.rules`, so `systemd-logind` grants keyboard read access only to the active local seat user (and revokes it on lock/VT switch) without adding users permanently to the `input` group.
- **Redesign Waybar**:
  - Update `overlay/etc/skel/.config/waybar/{config.jsonc,style.css,claw.svg}` with floating espresso-dark pill modules matching the Chelipeds palette, a monochrome cyan SVG claw launcher wired to `chelipeds menu toggle`, `niri/workspaces`, a centered `{:%a %b %d  ·  %H:%M}` clock, and muted unknown-state styling for `custom/updates`.

## Consequences

- **Positive**: Graphical session services start reliably on any `WAYLAND_DISPLAY`; hold-to-talk dictation works out of the box on Niri regardless of keyboard layout; seat-scoped `uaccess` avoids broad `input` group membership; Waybar renders cleanly with stock Fedora fonts.
- **Negative**: `hex-ptt` relies on Linux evdev and seat `uaccess` ACLs until Niri gains native press/release bindings or a `GlobalShortcuts` portal backend, at which point `hex-ptt` can be retired.
