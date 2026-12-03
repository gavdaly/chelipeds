# 0007. Defer Bcachefs from the Base Image

Date: 2026-12-03

## Status

Accepted

## Context

Bcachefs was previously considered for inclusion (`bcachefs-tools`) in the base image, but kernel and userspace tooling support on Fedora is still maturing.

## Decision

Exclude `bcachefs-tools` from the base `Containerfile` image. Keep the `bootc` root filesystem on standard Fedora defaults (`ext4` in ISO builds). Revisit an opt-in post-install helper for a separate `/data` Bcachefs volume once Fedora's kernel and tooling support stabilize.

## Consequences

- **Positive**: Smaller, more reliable base image with fewer kernel/filesystem edge cases.
- **Negative**: Users who want Bcachefs today must configure it outside the base image.
