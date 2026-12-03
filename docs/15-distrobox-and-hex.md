# Distrobox and Hex

Chelipeds runs terminals on the immutable host. Project work happens in
per-project dev containers, and optional ecosystems like Arch are offered as
Distrobox environments. The immutable host retains only desktop, Wayland,
systemd, networking, and bootc integration packages.

Development toolchains live in user space (rustup, uv, Volta) so they stay
mutable without changing the bootc image.

## Speech-to-text with Hex

[Hex](https://anoma.ly/hex/) is preinstalled from the official Linux RPM for local-first speech-to-text and starts automatically with Niri. On first login, Hex downloads its default speech model (Parakeet Unified English on English systems, with Whisper and other models available in Settings).

Niri binds `F9` to `hex dictation toggle`, `Mod+Ctrl+X` to `hex window show`, and `Mod+Alt+V` to `hex paste-last`. You can also configure Hex's own push-to-talk hotkey or transcribe audio/video files directly with `hex transcribe <file>`.

### Optional: Hex MCP server for AI CLIs

Hex includes a read-only local MCP server (`hex mcp`) over stdio for searching and reading recorded meeting transcripts without sending audio or text off-device. Chelipeds does not pre-wire MCP configs so installs stay minimal, but you can register it in your AI CLI of choice:

```json
{
  "mcpServers": {
    "hex": {
      "command": "hex",
      "args": ["mcp"]
    }
  }
}
```

Or with Claude Code:

```bash
claude mcp add hex -- hex mcp
```
