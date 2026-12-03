# 0005. Local Speech-to-Text with Hex

Date: 2026-12-03

## Status

Accepted

## Context

Chelipeds previously used Voxtype for local speech-to-text, which required maintaining a custom Rust/Cargo build step in the `Containerfile`. We want local-first dictation with less build complexity and native support for both `x86_64` and `aarch64`.

## Decision

- Replace Voxtype with [Hex](https://anoma.ly/hex/), installed directly from the official Linux RPM (`linux-x64-rpm` / `linux-arm64-rpm` based on `uname -m`) in `Containerfile`.
- Autostart Hex with Niri and bind `F9` (`hex dictation toggle`), `Mod+Ctrl+X` (`hex window show`), and `Mod+Alt+V` (`hex paste-last`).
- Do not pre-wire Hex's local MCP server (`hex mcp`) into AI CLI configs; document how users can opt in.

## Consequences

- **Positive**: Removes Cargo build overhead from image builds, supports both `x86_64` and `aarch64`, and keeps dictation fully local.
- **Negative**: Depends on upstream Hex RPM availability at image build time; first login downloads the default speech model.
