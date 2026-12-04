# Plan 01: Unified Control Plane — `chelipeds` CLI, Interactive TUI, Wofi Menu & Hotkey Discovery

> **Status:** Draft — **everything still needs to be checked** (re-verify architecture, command inventory, dependencies, and every checklist item against current `main` before implementing).
> **Depends on:** [Plan 00: Fix Existing Wiring Bugs](00-wiring-bugs.md)
> **Goal:** Replace scattered scripts with a single, scriptable `chelipeds` CLI, an interactive **TUI exposing 100% of the same commands**, a hierarchical Wofi system menu (`Mod+Space`), and a searchable hotkey cheatsheet (`Mod+K`).

---

## Architectural Design: Single Command Registry

To guarantee the **CLI**, **TUI**, **Wofi Menu**, and **AI Agents** never drift out of sync, every command is defined once in a structured declarative command catalog (`/usr/share/chelipeds/commands.json`, or embedded in the `chelipeds` binary/tool).

```
                     /usr/share/chelipeds/commands.json
                      (id, group, summary, args, exec,
                       interactive, needs_sudo, menu_path)
                       /         |          |         \
                      v          v          v          v
             chelipeds CLI   chelipeds-tui  Wofi Menu  AI Agents
            (subcommands +  (full-featured  (Mod+Space (chelipeds
             --json/--help)  keyboard TUI)   tree nav)  commands --json)
```

### Why a Shared Registry?
- Adding a new toggle, theme command, capture mode, or agent action in Plans 02–04 automatically surfaces it in:
  1. `chelipeds <group> <command>`
  2. `chelipeds tui` (interactive full-screen TUI)
  3. `Mod+Space` Wofi menu
  4. `chelipeds commands --json` (machine-readable discovery for coding agents)

---

## 1. The `chelipeds` CLI

Install at `overlay/usr/local/bin/chelipeds` (with modular subcommand handlers in `overlay/usr/local/libexec/chelipeds/cmd-*.sh` or a small compiled Rust binary—see Implementation Choice below).

### Command Groups

| Group | Subcommands | Notes |
| --- | --- | --- |
| `tui` | `chelipeds tui [group]` | Launch the interactive TUI (optionally focused on a group) |
| `menu` | `open`, `summon <path>`, `toggle <path>`, `close` | Scriptable Wofi menu launcher for keybindings |
| `commands` | `list [--all] [--json] [--check]` | Self-documenting command catalog & health check |
| `theme` | `list`, `set <name>`, `current`, `wallpaper [next\|pick]` | Wired to Plan 03 multi-theme engine |
| `toggle` | `list`, `status <name>`, `nightlight`, `dnd`, `idle`, `bar`, `touchpad`, `suspend` | Wired to Plan 03 state flags (`~/.local/state/chelipeds/toggles/`) |
| `capture` | `screenshot [region\|window\|screen\|edit]`, `record [start\|stop\|toggle]`, `ocr`, `color`, `qr` | Unified capture frontend (Plan 03) |
| `display` | `scale [up\|down\|set <n>]`, `text-size [set <px>\|reset]`, `mirror`, `extend`, `lid-toggle` | Niri output/scaling control (Plan 03) |
| `agent` | `default [set <name>]`, `console`, `list`, `usage`, `account`, `local`, `diagnose` | Unified agent control plane (Plan 02) |
| `ecosystem` | `list`, `enter <fedora\|arch>`, `picker`, `rebuild <arch>` | Wraps existing `ecosystem-shell.sh` / `ecosystem-picker.sh` |
| `network` | `tui`, `dns [status\|set <provider>]`, `qr`, `band [2.4\|5\|6\|auto]`, `tailscale`, `restart` | NetworkManager + `systemd-resolved` + Tailscale |
| `audio` | `mixer`, `mute`, `mic-mute`, `restart` | PipeWire / WirePlumber controls |
| `bluetooth` | `tui`, `toggle`, `restart` | BlueZ / `bluetui` controls |
| `power` | `profile [performance\|balanced\|power-saver]`, `lock`, `suspend`, `reboot`, `shutdown` | Wraps `powerprofilesctl` & `systemctl` |
| `apps` | `flatpaks-sync`, `userspace-install`, `webapp-add`, `webapp-remove`, `tui-add` | Flatpaks + PWAs + TUI desktop entries (Plan 04) |
| `share` | `clipboard`, `file [path]`, `folder [path]`, `receive` | LocalSend / Taildrop wrapper (Plan 04) |
| `reminder` | `add <min> <msg>`, `list`, `clear` | Wraps `reminder.sh` |
| `update` | `all`, `os`, `tools`, `flatpaks`, `firmware`, `status` | Safe wrapper for `bootc` + `update-tools` + `fwupd` |
| `security` | `ssh-keygen-pq`, `sshd [enable\|disable\|status]`, `sudo-temp <min>`, `fprint`, `fido2` | Hardening & auth helpers |
| `debug` | `info`, `portals`, `services`, `logs [unit]`, `bundle` | System diagnostics (replaces standalone `portal-check` / ad-hoc checks) |
| `keys` | `show`, `search`, `export` | Hotkey cheatsheet viewer |

### CLI UX Standards
- Every group and subcommand supports `--help` and `--json` (where structured output applies).
- Consistent exit codes (`0` success, `1` runtime error, `2` usage error).
- Bash/Zsh tab completion generated from the command catalog (`/usr/share/bash-completion/completions/chelipeds`).

---

## 2. Interactive TUI (`chelipeds tui`) — Full Command Parity

The user specifically requested **a TUI with all of the same commands**. Rather than a thin `fzf` wrapper, build a crisp, keyboard-first terminal control center backed by the exact same command registry so every CLI command is discoverable, configurable, and executable inside the TUI.

### Implementation Choice
**Recommended: Rust + `ratatui` (built in a multi-stage `Containerfile` builder stage)**
- **Why Rust + `ratatui`:**
  - Single static/native binary (`/usr/local/bin/chelipeds-tui`, or unified `chelipeds` binary with `tui` subcommand) — zero runtime dependencies (no Python/Node startup latency), instant `<20ms` launch, clean integration with Fedora `bootc` image builds.
  - Can read the same `/usr/share/chelipeds/commands.json` registry AND read current Chelipeds theme colors (`~/.config/chelipeds/current/colors.toml`) so the TUI automatically matches the active desktop theme.
  - Fits Chelipeds's Rust-first CLI stack (`zellij`, `yazi`, `starship`, `btop`, `macchina`).
- *(Lightweight fallback/prototype option: `gum` + `fzf` shell TUI if rapid prototyping is preferred first, though `ratatui` gives real multi-pane layout, live status indicators, form prompts for args, and zero flicker.)*

### TUI Layout & UX Design
```
+-----------------------------------------------------------------------------+
| CHELIPEDS COMMAND CENTER   [Theme: chelipeds]  [OS: up-to-date]  [DND: off] |
+-----------------------+-----------------------------------------------------+
| GROUPS                | COMMANDS (Filter: / )                               |
| > All / Favorites     |  * theme set        Apply a desktop theme           |
|   Theme & Appearance  |    theme wallpaper  Pick or cycle wallpaper         |
|   Toggles             |    toggle nightlight  [OFF] Warm display colors     |
|   Capture             |    toggle dnd         [OFF] Silence notifications   |
|   Display             |    toggle idle        [OFF] Stay awake              |
|   Agents & AI         |    agent console      Open dropdown agent console   |
|   Ecosystems          |    update os          Apply staged bootc update     |
|   Network & Sharing   +-----------------------------------------------------+
|   Audio & Bluetooth   | DETAILS / LIVE PREVIEW                              |
|   Power & System      | Command: chelipeds toggle nightlight                |
|   Apps & Web Apps     | Status:  Inactive                                   |
|   Security & Updates  | Bind:    Mod+Ctrl+O -> Night Light                  |
|   Debug & Logs        | Args:    none (press Enter to run, e to edit args)  |
+-----------------------+-----------------------------------------------------+
| [j/k] Move  [/] Fuzzy Search  [Enter] Run  [e] Args  [?] Keys  [q] Quit     |
+-----------------------------------------------------------------------------+
```

### TUI Capabilities
- **100% Command Parity:** Dynamically populated from `/usr/share/chelipeds/commands.json`. Every command runnable via `chelipeds <group> <cmd>` is runnable in the TUI.
- **Live Status Badges:** Reads toggle flag files (`~/.local/state/chelipeds/toggles/`), active theme, `bootc` staged-update status, active power profile, and running agent/service state.
- **Interactive Argument Prompts:** Commands that accept arguments (e.g., `theme set <name>`, `reminder add <min> <msg>`, `display text-size <px>`, `apps webapp-add`) present either a dynamic picker (populated by the command's `--list-choices` provider) or inline text inputs.
- **Output / Interactive Execution Handling:**
  - Quick commands run inline and stream stdout/stderr into a bottom output drawer (with copy-to-clipboard).
  - Interactive commands (`nmtui`, `ecosystem enter arch`, `sudo bootc upgrade`, `btop`) suspend the TUI raw mode cleanly, hand over the TTY, and return to the TUI on exit.
  - Commands marked `needs_sudo: true` prompt cleanly via `sudo` in the terminal.
- **Theme Sync:** Reads `~/.config/chelipeds/current/colors.toml` so borders, accents, and selection highlights match the active Chelipeds theme.
- **Quick Launch:** Bound to `Mod+Shift+Space` (opens floating Kitty running `chelipeds tui`) and accessible from Waybar's `custom/chelipeds` right-click.

---

## 3. Wofi System Menu (`Mod+Space`)

For quick mouse/keyboard desktop launches without opening a terminal:
- `overlay/usr/local/bin/chelipeds-menu`: reads the same `commands.json` tree and renders hierarchical Wofi `--dmenu` pickers:
  - `Apps` (`wofi --show drun`)
  - `TUI Control Center` (launches `kitty --class chelipeds-floating -e chelipeds tui`)
  - `Appearance` -> Theme, Wallpaper, Text Size
  - `Trigger` -> Toggles, Capture, Share, Reminder, Ecosystem Picker
  - `Agents` -> Console, Switch Default, Usage, Local Models, Diagnose
  - `Setup` -> Network, Bluetooth, Audio, Display, Fingerprint/FIDO2, Dotfiles
  - `Install` -> Userspace Flatpaks, Web App, TUI App
  - `Update` -> OS (`bootc`), Dev Tools, Flatpaks, Firmware
  - `System` -> Lock, Power Profile, Suspend, Reboot, Shutdown, Debug Info
- Supports direct jump via `chelipeds menu summon <group>` (e.g., `Mod+Ctrl+O` -> `chelipeds menu summon toggle`, `Mod+Ctrl+C` -> `chelipeds menu summon capture`, `Mod+Ctrl+T` -> `chelipeds menu summon theme`).

---

## 4. Modifier-Plane Hotkey Architecture & Cheatsheet (`Mod+K`)

Adopt a predictable modifier-plane convention in `config/niri/config.kdl` (inspired by Omarchy's discipline, tailored to Niri):

| Plane | Responsibility | Examples |
| --- | --- | --- |
| `Mod + key` | Core window/column/workspace navigation & primary menus | `Mod+Space` Menu, `Mod+Return` Terminal, `Mod+K` Hotkey Cheatsheet, `Mod+Q` Close, `Mod+F` Maximize, `Mod+H/J/K/L` Focus |
| `Mod + Shift + key` | Launch apps & primary workspaces/tools | `Mod+Shift+Space` Chelipeds TUI, `Mod+Shift+Return` Ecosystem Picker, `Mod+Shift+B` Browser, `Mod+Shift+E` Editor, `Mod+Shift+F` Files, `Mod+Shift+L` Lock |
| `Mod + Ctrl + key` | System panels, menus & drawers | `Mod+Ctrl+O` Toggle menu, `Mod+Ctrl+C` Capture menu, `Mod+Ctrl+T` Theme picker, `Mod+Ctrl+V` Clipboard history, `Mod+Ctrl+A` Audio, `Mod+Ctrl+N` Network, `Mod+Ctrl+B` Bluetooth, `Mod+Ctrl+R` Reminder |
| `Mod + Ctrl + Alt + key` | Instant actions & status notices | `Mod+Ctrl+Alt+C` Quick screenshot, `Mod+Ctrl+Alt+N` Toggle DND, `Mod+Ctrl+Alt+I` Toggle Stay Awake, `Mod+Ctrl+Alt+T` Date/Time notice |
| `Mod + ~` | Quake-style Agent Console | Toggle dropdown AI agent terminal (Plan 02) |

### Hotkey Cheatsheet (`Mod+K`)
- `chelipeds keys show` parses `config/niri/config.kdl` (and `~/.config/niri/config.kdl` + optional `keys.generated.kdl`) along with inline `// desc:` comments to produce a live, always-accurate searchable cheatsheet in Wofi (when invoked via `Mod+K`) or inside `chelipeds tui` (`?` key).

---

## File & Build Changes

- **New Rust crate** (in-repo `tools/chelipeds-ctl/`): builds `chelipeds` CLI + `chelipeds tui` in a `FROM rust:1-slim` (or `fedora:45` + `cargo`) build stage in `Containerfile`, copying `/usr/local/bin/chelipeds` into the final `bootc` image.
- `overlay/usr/share/chelipeds/commands.json` — canonical command catalog.
- `overlay/usr/local/libexec/chelipeds/` — thin shell action scripts invoked by catalog entries where shell tooling is cleanest.
- `overlay/usr/local/bin/chelipeds-menu` — Wofi hierarchical menu powered by `commands.json`.
- `overlay/usr/share/bash-completion/completions/chelipeds` — shell completions.
- `config/niri/config.kdl` — structured modifier-plane bindings with `// desc:` annotations for `chelipeds keys`.
- `overlay/etc/skel/.config/waybar/config.jsonc` — left-click `custom/chelipeds` opens Wofi menu, right-click opens `chelipeds tui`.

---

## Implementation Phases

1. **Phase 1.1 — Command Catalog & CLI Core:** Define `commands.json` schema, build `chelipeds` CLI dispatcher with `--help`, `--json`, and `commands --check`, and wire all existing Chelipeds scripts (`ecosystem`, `reminder`, `ocr`, `screenrecord`, `apply-theme`, `power-mode`, `ssh-keygen-pq`, `update-tools`, `install-userspace-apps`).
2. **Phase 1.2 — Interactive TUI (`chelipeds tui`):** Implement `ratatui` interface with group sidebar, fuzzy filter (`/`), live status badges, argument prompts/pickers, TTY handoff for interactive tools, and `colors.toml` theme loading.
3. **Phase 1.3 — Wofi Menu & Hotkey Cheatsheet:** Implement `chelipeds-menu` reading `commands.json` and `chelipeds keys show` parsing Niri KDL binds with descriptions.
4. **Phase 1.4 — Wire Niri & Waybar:** Add modifier-plane keybindings, floating window rule for `chelipeds-floating` class in Niri, and Waybar click handlers.

---

## Verification Checklist

- [ ] `chelipeds commands --check` verifies every command in `commands.json` resolves to an existing executable/handler.
- [ ] `chelipeds commands --json | jq` returns valid JSON listing all groups and commands.
- [ ] Automated unit tests (Rust `cargo test` + Bats) verify CLI dispatch, argument validation, catalog integrity, and TUI state transitions (filter, select, execute, missing-theme fallback).
- [ ] `chelipeds tui` launches cleanly in Kitty, renders every catalog command, toggles state live, and cleanly restores TTY after launching interactive subcommands (`nmtui`, `btop`).
- [ ] `Mod+Space` opens Wofi menu, `Mod+Shift+Space` opens TUI, and `Mod+K` lists all active Niri bindings accurately.
- [ ] `podman build -t chelipeds:dev .` builds the multi-stage Rust binary and installs it cleanly into the `bootc` image, and unified CI ([`.github/workflows/build-iso.yml`](../../.github/workflows/build-iso.yml)) stays green across `chelipeds`, `consortium`, and `consortium-pi`.
