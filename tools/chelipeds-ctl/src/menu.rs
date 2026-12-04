use crate::catalog::{Catalog, CommandSpec};
use crate::exec;
use std::collections::{BTreeMap, HashMap};
use std::io::Write;
use std::process::{Command, Stdio};

pub fn handle_menu(catalog: &Catalog, args: &[String]) -> Result<i32, String> {
    let sub = args.first().map(|s| s.as_str()).unwrap_or("open");
    match sub {
        "close" => {
            let _ = Command::new("pkill").arg("-x").arg("wofi").status();
            Ok(0)
        }
        "open" => run_menu_at(catalog, ""),
        "summon" | "toggle" => {
            let target = args.get(1).map(|s| s.as_str()).unwrap_or("");
            if sub == "toggle" {
                let running = Command::new("pgrep")
                    .arg("-x")
                    .arg("wofi")
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false);
                if running {
                    let _ = Command::new("pkill").arg("-x").arg("wofi").status();
                    return Ok(0);
                }
            }
            // Allow summoning either by group id (e.g., "toggle") or menu_path prefix (e.g., "Trigger/Toggles")
            let prefix = catalog
                .groups
                .iter()
                .find(|g| g.id.eq_ignore_ascii_case(target))
                .map(|g| g.menu_path.as_str())
                .unwrap_or(target);
            run_menu_at(catalog, prefix)
        }
        "--help" | "-h" | "help" => {
            println!("Usage: chelipeds menu <open|summon <path|group>|toggle <path|group>|close>");
            Ok(0)
        }
        other => Err(format!("Unknown menu subcommand: {}", other)),
    }
}

fn run_menu_at(catalog: &Catalog, start_prefix: &str) -> Result<i32, String> {
    let mut current_prefix = start_prefix.trim_matches('/').to_string();

    loop {
        let mut entries: BTreeMap<String, MenuEntry> = BTreeMap::new();

        if current_prefix.is_empty() {
            entries.insert("Apps".to_string(), MenuEntry::LaunchDrun);
            entries.insert("TUI Control Center".to_string(), MenuEntry::LaunchTui);
        }

        for cmd in &catalog.commands {
            if cmd.menu_path.is_empty() {
                continue;
            }
            let rel = if current_prefix.is_empty() {
                cmd.menu_path.as_str()
            } else if let Some(rest) = cmd.menu_path.strip_prefix(&format!("{}/", current_prefix)) {
                rest
            } else {
                continue;
            };

            if let Some((head, _tail)) = rel.split_once('/') {
                let next_prefix = if current_prefix.is_empty() {
                    head.to_string()
                } else {
                    format!("{}/{}", current_prefix, head)
                };
                entries
                    .entry(format!("{}  >", head))
                    .or_insert(MenuEntry::Submenu(next_prefix));
            } else {
                let mut label = rel.to_string();
                if let Some(flag) = &cmd.toggle_flag {
                    let badge = if exec::toggle_is_on(flag) {
                        "[ON]"
                    } else {
                        "[OFF]"
                    };
                    label = format!("{}  {}", label, badge);
                }
                entries.insert(label, MenuEntry::Command(cmd));
            }
        }

        let prompt = if current_prefix.is_empty() {
            "Chelipeds".to_string()
        } else {
            format!("Chelipeds / {}", current_prefix)
        };

        let mut labels: Vec<String> = entries.keys().cloned().collect();
        if !current_prefix.is_empty() {
            labels.insert(0, ".. Back".to_string());
        }

        let Some(choice) = wofi_dmenu(&prompt, &labels)? else {
            return Ok(0);
        };

        if choice == ".. Back" {
            if let Some((parent, _)) = current_prefix.rsplit_once('/') {
                current_prefix = parent.to_string();
            } else {
                current_prefix.clear();
            }
            continue;
        }

        match entries.get(&choice) {
            Some(MenuEntry::LaunchDrun) => {
                let _ = Command::new("wofi").args(["--show", "drun"]).spawn();
                return Ok(0);
            }
            Some(MenuEntry::LaunchTui) => {
                let _ = Command::new("kitty")
                    .args(["--class", "chelipeds-floating", "-e", "chelipeds", "tui"])
                    .spawn();
                return Ok(0);
            }
            Some(MenuEntry::Submenu(next)) => {
                current_prefix = next.clone();
            }
            Some(MenuEntry::Command(cmd)) => {
                let mut arg_map = HashMap::new();
                for arg in &cmd.args {
                    let val = if !arg.choices.is_empty() {
                        match wofi_dmenu(&arg.prompt, &arg.choices)? {
                            Some(v) => v,
                            None => return Ok(0),
                        }
                    } else {
                        let default_list = arg.default.clone().into_iter().collect::<Vec<_>>();
                        match wofi_dmenu(&arg.prompt, &default_list)? {
                            Some(v) => v,
                            None => return Ok(0),
                        }
                    };
                    arg_map.insert(arg.name.clone(), val);
                }

                if cmd.interactive || cmd.needs_sudo {
                    let rendered = Catalog::render_exec(cmd, &arg_map);
                    let mut kitty_args = vec![
                        "--class".to_string(),
                        "chelipeds-floating".to_string(),
                        "-e".to_string(),
                    ];
                    if cmd.needs_sudo {
                        kitty_args.push("sudo".to_string());
                    }
                    kitty_args.extend(rendered);
                    let _ = Command::new("kitty").args(&kitty_args).spawn();
                    return Ok(0);
                } else {
                    let out = exec::run_captured(cmd, &arg_map)?;
                    return Ok(out.exit_code);
                }
            }
            None => return Ok(0),
        }
    }
}

enum MenuEntry<'a> {
    LaunchDrun,
    LaunchTui,
    Submenu(String),
    Command(&'a CommandSpec),
}

fn wofi_dmenu(prompt: &str, items: &[String]) -> Result<Option<String>, String> {
    let mut child = Command::new("wofi")
        .args(["--dmenu", "--insensitive", "--prompt", prompt])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to launch wofi: {}", e))?;

    if let Some(mut stdin) = child.stdin.take() {
        let joined = items.join("\n");
        let _ = stdin.write_all(joined.as_bytes());
    }

    let output = child
        .wait_with_output()
        .map_err(|e| format!("Failed waiting for wofi: {}", e))?;

    if !output.status.success() {
        return Ok(None);
    }

    let selected = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if selected.is_empty() {
        Ok(None)
    } else {
        Ok(Some(selected))
    }
}
