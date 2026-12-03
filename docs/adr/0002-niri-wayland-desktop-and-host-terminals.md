# 0002. Niri Wayland Desktop and Host-Level Terminals

Date: 2026-12-03

## Status

Accepted

## Context

We need a fast, keyboard-driven Wayland desktop tailored for developers, while keeping the immutable host minimal and avoiding friction with Wayland sockets, portals, and systemd user services.

## Decision

- Ship Niri as the Wayland compositor along with Waybar, Wofi, Mako, Swaylock, Greetd/Tuigreet, grim/slurp/wf-recorder, cliphist, and Tesseract OCR.
- Run terminal sessions (Kitty + Zellij) on the immutable host by default.
- Install language toolchains in user space (`rustup`, `uv`, `Volta`) via `chelipeds-devsetup.sh` and update them daily via `update-tools.timer`, rather than baking mutable toolchains into the OS image.
- Lazy-install AI CLIs (Claude, Codex, Gemini, Grok Build, Antigravity, Kimi Code) via thin wrapper scripts in `scripts/`.

## Consequences

- **Positive**: Graphical, Wayland, and systemd integration stay clean at the host level; language toolchains stay mutable and up to date per user without rebuilding the OS image.
- **Negative**: First-login setup downloads user-space toolchains and lazy-installed CLIs require network access on first invocation.
