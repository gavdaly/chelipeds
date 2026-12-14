# 0011. Managed Nebula Mesh Networking with Defined Networking (`dnclient`)

Date: 2026-12-13

## Status

Accepted

## Context

Chelipeds workstations need encrypted peer-to-peer mesh networking across developer machines and servers. Because Chelipeds is an immutable Fedora `bootc` image, installing host network daemons ad hoc after boot is brittle; baking the client into the image ensures atomic updates and consistent packaging across `x86_64` and `aarch64`.

## Decision

- Add Defined Networking's official signed RPM repository at `overlay/etc/yum.repos.d/defined-net.repo` (`gpgcheck=1`, `repo_gpgcheck=1`, `$basearch`).
- Install `dnclient` in `Containerfile` alongside core networking utilities.
- Leave `dnclient.service` disabled by default until the user enrolls the host with `sudo dnclient enroll <code-from-admin-panel>` and enables the service (`sudo systemctl enable --now dnclient`).

## Consequences

- **Positive**: Managed Nebula (`dnclient`) is available out of the box on both `x86_64` and `aarch64` images, receives signed RPM updates on image rebuilds, and follows least-privilege defaults by staying inactive until enrolled.
- **Negative**: Image builds depend on `dl.defined.net` repository availability; users must perform one-time enrollment per machine.
