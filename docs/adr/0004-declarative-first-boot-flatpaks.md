# 0004. Declarative First-Boot Flatpak Manifest

Date: 2026-12-03

## Status

Accepted

## Context

Desktop GUI applications (browser, editor, notes) should stay decoupled from the base RPM layer. Because `/var` is host-persistent state in `bootc`, Flatpak applications cannot simply be baked into `/var/lib/flatpak` during the container build. Previously, the first-boot Flatpak list was hardcoded inline inside `scripts/install-flatpaks.sh`.

## Decision

- Maintain the default first-boot Flatpak list declaratively in `overlay/etc/chelipeds/flatpaks.txt` (one Flathub application ID per line, supporting `#` comments and blank lines).
- Have `install-flatpaks.service` run `scripts/install-flatpaks.sh`, which ensures the Flathub system remote exists and installs each app listed in `/etc/chelipeds/flatpaks.txt` non-interactively.
- Keep optional user-space Flatpaks available on demand via `install-userspace-apps.sh`.

## Consequences

- **Positive**: Adding or removing default desktop apps is a one-line edit to a plain text manifest with clean diffs and no shell script edits; `install-flatpaks.sh` is straightforward to unit-test with Bats.
- **Negative**: First boot requires network access to pull the listed Flatpaks from Flathub.
