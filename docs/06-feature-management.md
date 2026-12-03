Our spins are modular. Features can be toggled at build/install time.

## Post-install storage

Bcachefs is not currently included in the base image because Bcachefs support on Fedora is still maturing. An optional post-install Bcachefs `/data` volume (leaving the bootc root filesystem unchanged and requiring explicit device selection) is tracked as a future item in `docs/13-future-development.md`.

Examples:

- **Development**: Podman Desktop, Wireshark, DBeaver, Zed, Insomnia.
- **Media (optional)**: OBS Studio, DaVinci Resolve, Blender.
- **Browsers**: Brave, Epiphany, Ladybird, Servo (experimental).
