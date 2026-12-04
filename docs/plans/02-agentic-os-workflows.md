# Plan 02: First-Class "Agentic OS" Workflows

> **Status:** Draft — **everything still needs to be checked** (re-verify agent package/installer availability, security assumptions, `mise` integration, and every checklist item against current `main` before implementing).
> **Depends on:** [Plan 00: Fix Existing Wiring Bugs](00-wiring-bugs.md) and [Plan 01: Unified Control Plane](01-unified-control-plane-cli-menu-tui.md)
> **Goal:** Make Chelipeds an OS where coding agents feel native: unified lazy-installed agent harnesses, OS-level agent skills, a one-key dropdown agent console, first-boot default agent setup, local & tailnet LLM orchestration, usage/account tracking, and journal-based crash-to-agent diagnostics.

---

## Scope & Design Principles

- **Respect Chelipeds's immutability & hardening (ADR 0001, 0002, 0008):**
  - Agents and models stay in user space (`~/.local/share/`, `~/.config/`), never mutating the read-only `bootc` root.
  - Core dumps remain disabled by default (ADR 0008); crash-to-agent diagnosis uses `systemd-journald` / process exit metadata by default, with an explicit opt-in toggle if deeper crash capture is ever wanted.
  - Credentials and tokens stay in user-scoped configs (`0700`) or `gnome-keyring`; never baked into the image.

---

## Feature Breakdown

### 2.1 Unified Lazy Agent Management via `mise`

**Why:** Currently Chelipeds has 6 hand-rolled wrapper scripts (`scripts/{claude,codex,gemini,grok,agy,kimi}`) mixing Volta and `curl | bash`. Migrating agent and tool laziness to `mise` (while keeping `rustup`/`uv` or managing them uniformly) gives instant, declarative lazy-installation, automatic background update checks, and clean updates via `chelipeds update tools`.

**Expanded Agent Catalog**
Ship default lazy shims / `mise` definitions for:
- **Existing 6:** `claude` (Claude Code), `codex` (OpenAI Codex), `gemini` (Gemini CLI), `agy` (Antigravity CLI), `grok` (Grok Build), `kimi` (Kimi Code)
- **New additions:** `opencode`, `copilot` (GitHub Copilot CLI), `amp`, `pi`, `ori` (OpenRouter harness), `hermes`, `cursor-agent`, `qwen` (Qwen Code), `kilo`

**Implementation**
- Install `mise` in `Containerfile` (or via official RPM/repo) and ship `/etc/chelipeds/mise-defaults.toml` copied/included into `~/.config/mise/config.toml` on first login.
- Add `overlay/etc/profile.d/chelipeds-mise.sh` to activate `mise` shims cleanly in both interactive shells and graphical desktop sessions (`~/.config/environment.d/20-chelipeds-mise.conf`).
- Keep thin fallback scripts in `/usr/local/bin/` only for agents not yet packaged in a `mise` backend (e.g., vendor installer scripts like `agy`, `grok`, `kimi`), all honoring `$HOME` rather than `/root`.
- Wire `chelipeds agent list` (and `chelipeds tui -> Agents`) to show installed vs. lazy-available agents, versions, and active default.

---

### 2.2 First-Boot Default Agent Picker & `chelipeds agent default`

**Behavior**
- On first graphical login (when `~/.config/chelipeds/default-agent` does not exist), launch a clean one-time onboarding prompt (via `chelipeds tui agent` or a focused Wofi/Kitty wizard) inviting the user to:
  1. Pick a default coding agent (or skip for now).
  2. Optionally authenticate immediately.
  3. Optionally register the built-in Hex dictation MCP server (`hex mcp`) with the chosen agent.
- Store the choice in `~/.config/chelipeds/default-agent` (e.g., `claude`, `opencode`, `codex`, `agy`).
- Provide `chelipeds agent default [name]` to view or switch the default at any time (and expose it in `chelipeds tui` and `Mod+Space -> Agents -> Set Default`).

---

### 2.3 Quake-Style Dropdown Agent Console (`Mod+~`)

**Behavior**
- Pressing `Mod+grave` (`Mod+~`) toggles a persistent, dedicated terminal window running the user's default agent inside a named Zellij session (`chelipeds-agent`).
- First press: launches Kitty with `--class chelipeds-agent-console` running `zellij attach --create chelipeds-agent` with the default agent command.
- Subsequent presses: hides/moves the window to a Niri scratchpad/background workspace or focuses & floats it centered at the top of the active monitor (`85%` width, `70%` height), preserving full session state.
- Implementation:
  - Script `overlay/usr/local/bin/chelipeds-agent-console` using `niri msg --json windows` and `niri msg action ...` to focus, toggle floating/visibility, or spawn if absent.
  - Matching Niri `window-rule` in `config/niri/config.kdl` for `app-id="^chelipeds-agent-console$"` (`open-floating true`, `default-column-width { proportion 0.85; }`, `default-window-height { proportion 0.70; }`, subtle border highlight).

---

### 2.4 OS-Level Agent Skills (`/usr/share/chelipeds/skills/`)

**Why:** This is what turns an OS with AI CLIs into an *agentic OS*. When you open your agent and say *"make my Waybar taller, add a Gruvbox theme, and figure out why Bluetooth isn't pairing"*, the agent shouldn't guess—it should already know Chelipeds's exact architecture.

**Skills to ship in `overlay/usr/share/chelipeds/skills/`** (and symlink/wire into `~/.agents/skills/chelipeds-*` on first login):
1. `chelipeds-os/SKILL.md` — Architecture overview (Fedora 45 `bootc` immutable root vs. mutable `/etc` & `~`, `chelipeds` CLI & `commands --json`, Niri config paths, Waybar/Mako/Kitty/Zellij locations, systemd user units, Distrobox ecosystems, SELinux/hardening guardrails from ADR 0008).
2. `chelipeds-themes/SKILL.md` — Exact `colors.toml` schema, template files, wallpaper placement, and `chelipeds theme set` verification workflow so an agent can generate and apply a new theme in one turn.
3. `chelipeds-troubleshoot/SKILL.md` — Read-only diagnostic flow using `chelipeds debug info`, `journalctl --user`, `systemctl --failed`, `bootc status`, `portal-check`, and `nmcli`/`bluetoothctl` before suggesting fixes.
4. `chelipeds-apps/SKILL.md` — How to add Flatpaks, Web Apps (PWAs), TUI `.desktop` entries, and Distrobox exported binaries cleanly without breaking the immutable host.
5. `chelipeds-hooks-and-binds/SKILL.md` — How to safely add Niri keybindings following modifier planes and attach scripts under `~/.config/chelipeds/hooks/<event>.d/`.

---

### 2.5 Local & Tailnet LLM Runner (`chelipeds agent local`)

**Goal:** Let coding agents run fully offline on local hardware or against a beefier machine on the user's Tailnet/LAN, without manual server wrangling.

**Design**
- **Hardware-aware recommendations:** `chelipeds agent local recommend` inspects total RAM + GPU VRAM (`lspci`, `/sys/class/drm`, `nvidia-smi`/`rocm-smi` if present) and categorizes the machine (e.g., 16 GB CPU/iGPU, 32 GB, 64 GB, 128 GB+) with recommended open coding models and quantizations.
- **Pluggable local engine (opt-in, user-space or Podman container):**
  - Support `ollama` or `llama-server` (`llama.cpp`) running cleanly as a user systemd unit (`chelipeds-llm.service`, disabled by default per `AGENTS.md`).
  - Expose an OpenAI-compatible endpoint on `127.0.0.1:11434` (or `127.0.0.1:8080`).
- **Tailnet / LAN model sharing:**
  - `chelipeds agent local share --tailscale` exposes the local endpoint over `tailscale serve` (never on `0.0.0.0` public interfaces!) and advertises/discovers peers via Tailscale status (`tailscale status --json`).
  - `chelipeds agent local connect <host>` configures a remote tailnet model endpoint so `opencode`, `claude` (via Anthropic-compatible bridge), `codex`, or `ori` can target it seamlessly.
- **TUI Integration:** `chelipeds tui -> Agents -> Local Models` shows detected memory budget, installed models, running status, start/stop toggle, and Tailnet share toggle.

---

### 2.6 Agent Usage Indicator & Multi-Account Switching

**Design**
- **Multi-account profile switcher (`chelipeds agent account`):**
  - Manages isolated auth profiles per provider (e.g., `claude` personal vs. work) under `~/.local/state/chelipeds/agent-accounts/<agent>/<profile>/`, symlinking/swapping credentials while keeping shared history, skills, and MCP configs intact.
  - Commands: `chelipeds agent account list`, `add <agent> <label>`, `use <agent> <label>`, `copy <ssh-host>` (syncs encrypted/SSH-tunneled account configs to another Chelipeds box).
- **Waybar Agents Module (`custom/agents`):**
  - Only appears in Waybar once at least one agent is configured/active.
  - Displays active default agent + active account label + optional local LLM running indicator (and quota/reset countdown for providers that expose local session/usage telemetry).
  - Left-click: opens `chelipeds tui agent`; Right-click: toggles `Mod+~` agent console; Middle-click: cycles configured accounts for the active agent.

---

### 2.7 Crash-to-Agent Diagnostics (`chelipeds agent diagnose`)

**Design (Security-Conscious, Aligned with ADR 0008)**
- Because Chelipeds disables disk core dumps by default (`Storage=none` in `10-chelipeds-coredump.conf`), full memory dumps containing secrets are not written to disk.
- Instead, ship a lightweight user watcher service (`chelipeds-crash-watch.service`, **opt-in / disabled by default**, toggled via `chelipeds toggle crash-watch`):
  - Watches `journalctl --user` and systemd unit failure events (`systemd-coredump` signal notices, failed user units, Niri/Flatpak abnormal exits).
  - Sends a Mako notification with an action button: **`Diagnose with Agent`**.
  - Clicking the action runs `chelipeds agent diagnose --unit <unit> --since "2 min ago"`, which collects a **redacted** diagnostic bundle (last 80 journal lines, exit code, `bootc status`, GPU/Wayland env—stripping common secret patterns) and opens the default agent in Kitty pre-prompted with that context and the `chelipeds-troubleshoot` skill.
- Also works manually anytime from CLI/TUI: `chelipeds agent diagnose [unit|app]`.

---

## File & Build Changes

- `Containerfile` — install `mise` (and optionally `llama.cpp` / `ollama` opt-in installer references; keep heavy LLM runtimes user-space/containerized to keep the `bootc` image lean).
- `overlay/etc/chelipeds/mise-defaults.toml` — declarative lazy agent & dev tool catalog.
- `overlay/etc/profile.d/chelipeds-mise.sh` & `overlay/etc/skel/.config/environment.d/20-chelipeds-mise.conf`.
- `overlay/usr/share/chelipeds/skills/chelipeds-{os,themes,troubleshoot,apps,hooks-and-binds}/SKILL.md`.
- `overlay/usr/local/bin/chelipeds-agent-console` — `Mod+~` dropdown console controller.
- `overlay/usr/local/libexec/chelipeds/agent-*.sh` — subcommand handlers for `default`, `account`, `local`, `usage`, `diagnose`, `firstboot`.
- `overlay/etc/systemd/user/chelipeds-agent-firstboot.service` (guarded by `ConditionPathExists=!%h/.config/chelipeds/default-agent`).
- `overlay/etc/systemd/user/chelipeds-crash-watch.service` (default disabled, opt-in via toggle).
- `overlay/etc/systemd/user/chelipeds-llm.service` (default disabled, opt-in via `chelipeds agent local`).
- `overlay/etc/skel/.config/waybar/config.jsonc` — add `custom/agents` module.
- `docs/adr/0010-agentic-os-workflows.md` — document the architecture and ADR 0008 security alignment.

---

## Implementation Phases

1. **Phase 2.1 — `mise` Lazy Agents & Default Picker:** Wire `mise` catalog, replace hardcoded Volta wrappers, add `chelipeds agent list/default`, and add first-boot agent onboarding.
2. **Phase 2.2 — OS Agent Skills & Dropdown Console:** Author the 5 Chelipeds `SKILL.md` files, symlink on first login, and ship `Mod+~` Quake console with Niri window rules.
3. **Phase 2.3 — Local & Tailnet LLM Support:** Add hardware RAM/VRAM recommender, user-space/Podman LLM runner service, and `tailscale serve` peer discovery.
4. **Phase 2.4 — Account Switcher, Waybar Widget & Crash Diagnostics:** Add multi-account profile switching, Waybar `custom/agents` indicator, and journal-based redacted `chelipeds agent diagnose` + opt-in watcher.

---

## Verification Checklist

- [ ] `shellcheck` and Bats tests pass for all `agent-*.sh` scripts, including redaction tests for `chelipeds agent diagnose` (verifying tokens/API keys are stripped).
- [ ] Running an unconfigured agent (e.g., `opencode --version`) triggers lazy installation under `$HOME` without root privileges.
- [ ] `Mod+~` launches, hides, and re-focuses the persistent agent console without losing terminal state.
- [ ] First-boot onboarding runs once on a fresh user home and does not re-trigger after selection or skip.
- [ ] Starting an agent in a test prompt ("what themes are available in Chelipeds and how do I toggle night light?") succeeds using the installed `chelipeds-os` skill and `chelipeds commands --json`.
- [ ] `chelipeds-crash-watch.service` and `chelipeds-llm.service` are disabled by default in the built image (`systemctl --user is-enabled` check) and pass `systemd-analyze verify`.
- [ ] Unified CI ([`.github/workflows/build-iso.yml`](../../.github/workflows/build-iso.yml)) stays green across `chelipeds`, `consortium`, and `consortium-pi`.
