use serde::Serialize;
use std::env;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct KeyBind {
    pub chord: String,
    pub action: String,
    pub description: String,
}

pub fn discover_niri_config_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Ok(custom) = env::var("CHELIPEDS_NIRI_CONFIG") {
        paths.push(PathBuf::from(custom));
        return paths;
    }
    if let Ok(home) = env::var("HOME") {
        let user_cfg = PathBuf::from(&home).join(".config/niri/config.kdl");
        if user_cfg.exists() {
            paths.push(user_cfg);
        }
        let gen_cfg = PathBuf::from(&home).join(".config/niri/keys.generated.kdl");
        if gen_cfg.exists() {
            paths.push(gen_cfg);
        }
    }
    if paths.is_empty() {
        let skel = PathBuf::from("/etc/skel/.config/niri/config.kdl");
        if skel.exists() {
            paths.push(skel);
        } else {
            let repo_local = PathBuf::from("config/niri/config.kdl");
            if repo_local.exists() {
                paths.push(repo_local);
            }
        }
    }
    paths
}

pub fn load_keybinds() -> Vec<KeyBind> {
    let mut all = Vec::new();
    for path in discover_niri_config_paths() {
        if let Ok(content) = fs::read_to_string(&path) {
            all.extend(parse_kdl_binds(&content));
        }
    }
    all
}

pub fn parse_kdl_binds(content: &str) -> Vec<KeyBind> {
    let mut binds = Vec::new();
    let mut in_binds = false;
    let mut depth: i32 = 0;

    for raw_line in content.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with("//") {
            continue;
        }

        if !in_binds {
            if trimmed.starts_with("binds") && trimmed.contains('{') {
                in_binds = true;
                depth = 1;
            }
            continue;
        }

        let (code_part, comment_part) = match trimmed.split_once("//") {
            Some((c, cm)) => (c.trim(), cm.trim()),
            None => (trimmed, ""),
        };

        let opens = code_part.chars().filter(|&c| c == '{').count() as i32;
        let closes = code_part.chars().filter(|&c| c == '}').count() as i32;

        if depth == 1 && !code_part.is_empty() && code_part != "}" {
            if let Some((chord_part, rest)) = code_part.split_once('{') {
                let chord = chord_part.trim().to_string();
                let action = rest.trim().trim_end_matches('}').trim().to_string();
                let description = comment_part
                    .strip_prefix("desc:")
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| action.clone());

                if !chord.is_empty() {
                    binds.push(KeyBind {
                        chord,
                        action,
                        description,
                    });
                }
            }
        }

        depth += opens - closes;
        if depth <= 0 {
            in_binds = false;
            depth = 0;
        }
    }

    binds
}

pub fn format_binds_table(binds: &[KeyBind]) -> String {
    let mut out = String::new();
    for b in binds {
        out.push_str(&format!("{:<22} {}\n", b.chord, b.description));
    }
    out
}
