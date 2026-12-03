# 0003. Package Ecosystems via Distrobox and User-Space Nix

Date: 2026-12-03

## Status

Accepted

## Context

Developers sometimes need packages from Arch Linux (`pacman`) or Nix (`nixpkgs`), as well as isolated per-project dependencies. Layering a second distro's package manager or a system-wide Nix daemon into a read-only `bootc` image fights the immutable model and breaks atomic rollbacks.

## Decision

Follow the same model as KDE Linux:

- Keep the `bootc` host pure Fedora (`dnf`).
- Expose Arch Linux as a rootless Distrobox (`archlinux:latest`) created lazily on first use via `ecosystem-shell.sh arch` (or `Mod+Shift+Return` via `ecosystem-picker.sh`).
- Leave Nix out of the base image; users who want Nix install it in single-user (`--no-daemon`) mode in their home directory.
- Keep project-specific dependencies in per-project Dev Containers.

## Consequences

- **Positive**: The host image stays atomic, reproducible, and rollback-safe while still giving developers access to Arch, Nix, and per-project environments.
- **Negative**: First entry into the Arch Distrobox requires downloading the container image and bootstrapping the pacman keyring.
