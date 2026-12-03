# 0001. Fedora bootc Base Image and Staged Updates

Date: 2026-12-03

## Status

Accepted

## Context

Developer workstations often drift over time as packages, dotfiles, and system tweaks accumulate. We want an opinionated, reproducible Linux base that supports atomic upgrades and reliable rollbacks without breaking an active desktop session.

## Decision

Build Chelipeds from `quay.io/fedora/fedora-bootc:45` defined in a single root `Containerfile`, with filesystem overlays under `overlay/`.

- Periodic update checks stage new `bootc` images in the background.
- On graphical login, `notify-update-on-login.sh` informs the user if an update is staged.
- The system never reboots automatically; the user applies staged updates with `sudo bootc upgrade` and reboots when ready.
- Security defaults include enforcing SELinux, `firewalld`, and OpenSSH + Mosh remote access.

## Consequences

- **Positive**: Atomic, reproducible OS upgrades and instant rollbacks; single-file base image definition.
- **Negative**: `/usr` is read-only at runtime, so mutable tooling and applications must live in user space, Flatpaks, or containers.
