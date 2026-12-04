mod catalog;
mod exec;
mod keys;
mod menu;
mod theme;
mod tui;

use catalog::Catalog;
use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(0) => ExitCode::SUCCESS,
        Ok(code) => ExitCode::from(code as u8),
        Err((code, msg)) => {
            eprintln!("error: {}", msg);
            ExitCode::from(code)
        }
    }
}

fn run(args: &[String]) -> Result<i32, (u8, String)> {
    let catalog = Catalog::load().map_err(|e| (1, e))?;

    if args.is_empty() || matches!(args[0].as_str(), "-h" | "--help" | "help") {
        print_root_help(&catalog);
        return Ok(0);
    }

    match args[0].as_str() {
        "tui" => {
            let group = args.get(1).map(|s| s.as_str());
            tui::run_tui(catalog, group).map_err(|e| (1, e))
        }
        "menu" => menu::handle_menu(&catalog, &args[1..]).map_err(|e| (1, e)),
        "commands" => handle_commands(&catalog, &args[1..]),
        group => {
            if args.len() == 1 || matches!(args[1].as_str(), "-h" | "--help" | "help") {
                if catalog.groups.iter().any(|g| g.id == group) {
                    print_group_help(&catalog, group);
                    return Ok(0);
                }
                return Err((2, format!("Unknown group '{}'. Run `chelipeds --help`.", group)));
            }

            let sub = &args[1];
            let Some(cmd) = catalog.find_command(group, sub) else {
                return Err((
                    2,
                    format!(
                        "Unknown command `chelipeds {} {}`. Run `chelipeds {} --help`.",
                        group, sub, group
                    ),
                ));
            };

            let rest = &args[2..];
            if rest.iter().any(|a| a == "-h" || a == "--help") {
                print_command_help(cmd);
                return Ok(0);
            }

            let json_mode = rest.iter().any(|a| a == "--json");
            let positional: Vec<String> = rest
                .iter()
                .filter(|a| *a != "--json")
                .cloned()
                .collect();

            let resolved = Catalog::resolve_args(cmd, &positional).map_err(|e| (2, e))?;

            if json_mode {
                let out = exec::run_captured(cmd, &resolved).map_err(|e| (1, e))?;
                let payload = serde_json::json!({
                    "id": cmd.id,
                    "exit_code": out.exit_code,
                    "success": out.success,
                    "stdout": out.stdout,
                    "stderr": out.stderr,
                });
                println!("{}", serde_json::to_string_pretty(&payload).unwrap());
                Ok(out.exit_code)
            } else {
                exec::run_inherited(cmd, &resolved).map_err(|e| (1, e))
            }
        }
    }
}

fn handle_commands(catalog: &Catalog, args: &[String]) -> Result<i32, (u8, String)> {
    let sub = args.first().map(|s| s.as_str()).unwrap_or("list");
    if matches!(sub, "-h" | "--help" | "help") {
        println!("Usage: chelipeds commands [list] [--all] [--json] [--check]");
        return Ok(0);
    }

    let json = args.iter().any(|a| a == "--json");
    let check = args.iter().any(|a| a == "--check");

    if check {
        let results = catalog.check_all();
        let all_ok = results.iter().all(|r| r.ok);
        if json {
            println!("{}", serde_json::to_string_pretty(&results).unwrap());
        } else {
            for r in &results {
                if r.ok {
                    println!("[OK]   {:<26} ({})", r.id, r.executable);
                } else {
                    println!(
                        "[FAIL] {:<26} ({})",
                        r.id,
                        r.reason.as_deref().unwrap_or("missing")
                    );
                }
            }
        }
        return Ok(if all_ok { 0 } else { 1 });
    }

    if json {
        println!("{}", serde_json::to_string_pretty(catalog).unwrap());
    } else {
        for cmd in &catalog.commands {
            println!("{:<24} {}", format!("{} {}", cmd.group, cmd.name), cmd.summary);
        }
    }
    Ok(0)
}

fn print_root_help(catalog: &Catalog) {
    println!("chelipeds - Unified Chelipeds Control Plane");
    println!();
    println!("USAGE:");
    println!("  chelipeds <group> <command> [args...] [--json]");
    println!("  chelipeds tui [group]");
    println!("  chelipeds menu <open|summon <path>|toggle <path>|close>");
    println!("  chelipeds commands [list] [--json] [--check]");
    println!();
    println!("GROUPS:");
    for g in &catalog.groups {
        println!("  {:<14} {}", g.id, g.summary);
    }
}

fn print_group_help(catalog: &Catalog, group: &str) {
    println!("Usage: chelipeds {} <command> [args...]", group);
    println!();
    println!("COMMANDS:");
    for cmd in catalog.commands_in_group(group) {
        println!("  {:<18} {}", cmd.name, cmd.summary);
    }
}

fn print_command_help(cmd: &catalog::CommandSpec) {
    let arg_sig: Vec<String> = cmd
        .args
        .iter()
        .map(|a| {
            if a.required {
                format!("<{}>", a.name)
            } else {
                format!("[{}]", a.name)
            }
        })
        .collect();
    println!(
        "Usage: chelipeds {} {} {}",
        cmd.group,
        cmd.name,
        arg_sig.join(" ")
    );
    println!();
    println!("{}", cmd.summary);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::{format_binds_table, parse_kdl_binds, KeyBind};
    use crate::theme::{parse_hex, ThemePalette};
    use crate::tui::{AppState, FocusPane, Mode};
    use ratatui::style::Color;
    use std::collections::HashSet;

    fn s(items: &[&str]) -> Vec<String> {
        items.iter().map(|v| v.to_string()).collect()
    }

    #[test]
    fn catalog_loads_and_finds_commands() {
        let cat = Catalog::load().expect("catalog should load");
        assert!(!cat.groups.is_empty());
        assert!(!cat.commands.is_empty());
        assert!(cat.find_command("theme", "set").is_some());
        assert!(cat.find_command("toggle", "dnd").is_some());
        assert!(cat.find_command("keys", "show").is_some());
    }

    #[test]
    fn catalog_integrity_unique_ids_valid_groups_and_nonempty_exec() {
        let cat = Catalog::load().unwrap();
        let group_ids: HashSet<&str> = cat.groups.iter().map(|g| g.id.as_str()).collect();
        let mut seen_ids = HashSet::new();

        for cmd in &cat.commands {
            assert!(
                seen_ids.insert(cmd.id.as_str()),
                "Duplicate command id: {}",
                cmd.id
            );
            assert!(
                group_ids.contains(cmd.group.as_str()),
                "Command {} references unknown group {}",
                cmd.id,
                cmd.group
            );
            assert!(!cmd.name.is_empty(), "Empty command name in {}", cmd.id);
            assert!(!cmd.summary.is_empty(), "Empty summary in {}", cmd.id);
            assert!(!cmd.exec.is_empty(), "Empty exec in {}", cmd.id);
        }
    }

    #[test]
    fn arg_validation_and_rendering() {
        let cat = Catalog::load().unwrap();
        let cmd = cat.find_command("power", "profile").unwrap();
        let ok = Catalog::resolve_args(cmd, &["performance".to_string()]).unwrap();
        assert_eq!(ok.get("profile").unwrap(), "performance");
        let rendered = Catalog::render_exec(cmd, &ok);
        assert_eq!(rendered, vec!["/usr/local/bin/power-mode", "performance"]);

        let err = Catalog::resolve_args(cmd, &["invalid-mode".to_string()]);
        assert!(err.is_err());
    }

    #[test]
    fn arg_resolution_missing_required_and_defaults() {
        let cat = Catalog::load().unwrap();
        // toggle.status has required `name` with no default
        let status_cmd = cat.find_command("toggle", "status").unwrap();
        assert!(Catalog::resolve_args(status_cmd, &[]).is_err());
        let ok = Catalog::resolve_args(status_cmd, &["dnd".to_string()]).unwrap();
        assert_eq!(ok.get("name").unwrap(), "dnd");

        // reminder.add has defaults for both args
        let rem_cmd = cat.find_command("reminder", "add").unwrap();
        let defaults = Catalog::resolve_args(rem_cmd, &[]).unwrap();
        assert_eq!(defaults.get("minutes").unwrap(), "10");
        assert_eq!(defaults.get("message").unwrap(), "Time is up!");
    }

    #[test]
    fn cli_dispatch_help_and_error_codes() {
        assert_eq!(run(&s(&[])).unwrap(), 0);
        assert_eq!(run(&s(&["--help"])).unwrap(), 0);
        assert_eq!(run(&s(&["theme", "--help"])).unwrap(), 0);
        assert_eq!(run(&s(&["theme", "set", "--help"])).unwrap(), 0);
        assert_eq!(run(&s(&["commands", "--help"])).unwrap(), 0);
        assert_eq!(run(&s(&["commands", "list"])).unwrap(), 0);
        assert_eq!(run(&s(&["commands", "--json"])).unwrap(), 0);

        let err_group = run(&s(&["not-a-group"])).unwrap_err();
        assert_eq!(err_group.0, 2);

        let err_cmd = run(&s(&["theme", "not-a-cmd"])).unwrap_err();
        assert_eq!(err_cmd.0, 2);
    }

    #[test]
    fn cli_dispatch_builtin_keys_commands() {
        assert_eq!(run(&s(&["keys", "show"])).unwrap(), 0);
        assert_eq!(run(&s(&["keys", "search", "Mod"])).unwrap(), 0);
        assert_eq!(run(&s(&["keys", "export"])).unwrap(), 0);
        assert_eq!(run(&s(&["keys", "show", "--json"])).unwrap(), 0);
    }

    #[test]
    fn parse_kdl_binds_extracts_descriptions_and_handles_edge_cases() {
        let kdl = r#"
// top-level comment
window-rule {
  match app-id="chelipeds-floating"
}
binds {
  // comment inside binds
  Mod+Space { spawn "chelipeds" "menu" "open" } // desc: Open Chelipeds system menu
  Mod+Return { spawn "kitty" }
  Mod+K { spawn "sh" "-c" "echo hi" } // desc:
}
"#;
        let binds = parse_kdl_binds(kdl);
        assert_eq!(binds.len(), 3);
        assert_eq!(binds[0].chord, "Mod+Space");
        assert_eq!(binds[0].description, "Open Chelipeds system menu");
        assert_eq!(binds[1].chord, "Mod+Return");
        assert_eq!(binds[1].description, r#"spawn "kitty""#);
        // Empty `desc:` falls back to action
        assert_eq!(binds[2].chord, "Mod+K");
        assert_eq!(binds[2].description, r#"spawn "sh" "-c" "echo hi""#);

        let table = format_binds_table(&[KeyBind {
            chord: "Mod+K".into(),
            action: "spawn".into(),
            description: "Hotkeys".into(),
        }]);
        assert!(table.contains("Mod+K"));
        assert!(table.contains("Hotkeys"));
    }

    #[test]
    fn theme_hex_parser_and_default_palette() {
        assert_eq!(parse_hex("#1A1410"), Some(Color::Rgb(0x1A, 0x14, 0x10)));
        assert_eq!(parse_hex("  #00a8e8 "), Some(Color::Rgb(0x00, 0xA8, 0xE8)));
        assert_eq!(parse_hex("1A1410"), None);
        assert_eq!(parse_hex("#FFF"), None);
        assert_eq!(parse_hex("#GGGGGG"), None);

        let def = ThemePalette::default();
        assert_eq!(def.name, "chelipeds");
        assert_eq!(def.bg, Color::Rgb(0x1A, 0x14, 0x10));
    }

    #[test]
    fn tui_state_transitions_filter_and_select() {
        let cat = Catalog::load().unwrap();
        let mut app = AppState::new(cat, None);
        assert_eq!(app.focus, FocusPane::Commands);
        assert_eq!(app.mode, Mode::Normal);

        let all_count = app.visible_commands().len();
        app.filter = "nightlight".to_string();
        app.clamp_selection();
        let filtered = app.visible_commands();
        assert_eq!(filtered.len(), 1);
        assert!(all_count > filtered.len());
        assert_eq!(filtered[0].id, "toggle.nightlight");
    }
}
