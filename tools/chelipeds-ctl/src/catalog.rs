use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

pub const DEFAULT_CATALOG_PATH: &str = "/usr/share/chelipeds/commands.json";
const EMBEDDED_CATALOG: &str = include_str!("../../../overlay/usr/share/chelipeds/commands.json");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Catalog {
    pub version: u32,
    pub groups: Vec<GroupSpec>,
    pub commands: Vec<CommandSpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupSpec {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub menu_path: String,
    #[serde(default)]
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArgSpec {
    pub name: String,
    #[serde(default)]
    pub prompt: String,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub default: Option<String>,
    #[serde(default)]
    pub choices: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandSpec {
    pub id: String,
    pub group: String,
    pub name: String,
    pub summary: String,
    pub exec: Vec<String>,
    #[serde(default)]
    pub args: Vec<ArgSpec>,
    #[serde(default)]
    pub interactive: bool,
    #[serde(default)]
    pub needs_sudo: bool,
    #[serde(default)]
    pub menu_path: String,
    #[serde(default)]
    pub toggle_flag: Option<String>,
    #[serde(default)]
    pub bind: Option<String>,
    #[serde(default)]
    pub favorite: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct CheckResult {
    pub id: String,
    pub executable: String,
    pub ok: bool,
    pub reason: Option<String>,
}

impl Catalog {
    pub fn load() -> Result<Self, String> {
        if let Ok(custom) = env::var("CHELIPEDS_COMMANDS_PATH") {
            let content = fs::read_to_string(&custom)
                .map_err(|e| format!("Failed to read {}: {}", custom, e))?;
            return serde_json::from_str(&content)
                .map_err(|e| format!("Invalid JSON in {}: {}", custom, e));
        }

        let sys_path = Path::new(DEFAULT_CATALOG_PATH);
        if sys_path.exists() {
            let content = fs::read_to_string(sys_path)
                .map_err(|e| format!("Failed to read {}: {}", DEFAULT_CATALOG_PATH, e))?;
            return serde_json::from_str(&content)
                .map_err(|e| format!("Invalid JSON in {}: {}", DEFAULT_CATALOG_PATH, e));
        }

        serde_json::from_str(EMBEDDED_CATALOG)
            .map_err(|e| format!("Invalid embedded commands.json: {}", e))
    }

    pub fn find_command(&self, group: &str, name: &str) -> Option<&CommandSpec> {
        self.commands
            .iter()
            .find(|c| c.group == group && c.name == name)
    }

    pub fn commands_in_group(&self, group: &str) -> Vec<&CommandSpec> {
        self.commands.iter().filter(|c| c.group == group).collect()
    }

    pub fn resolve_args(
        cmd: &CommandSpec,
        positional: &[String],
    ) -> Result<HashMap<String, String>, String> {
        let mut map = HashMap::new();
        for (idx, arg) in cmd.args.iter().enumerate() {
            let val = if let Some(v) = positional.get(idx) {
                v.clone()
            } else if let Some(def) = &arg.default {
                def.clone()
            } else if arg.required {
                return Err(format!(
                    "Missing required argument <{}> for `chelipeds {} {}`",
                    arg.name, cmd.group, cmd.name
                ));
            } else {
                String::new()
            };

            if !arg.choices.is_empty() && !val.is_empty() && !arg.choices.contains(&val) {
                return Err(format!(
                    "Invalid value '{}' for <{}>. Allowed: {}",
                    val,
                    arg.name,
                    arg.choices.join(", ")
                ));
            }
            map.insert(arg.name.clone(), val);
        }
        Ok(map)
    }

    pub fn render_exec(cmd: &CommandSpec, values: &HashMap<String, String>) -> Vec<String> {
        cmd.exec
            .iter()
            .map(|token| {
                let mut out = token.clone();
                for (k, v) in values {
                    out = out.replace(&format!("{{{}}}", k), v);
                }
                out
            })
            .collect()
    }

    pub fn check_all(&self) -> Vec<CheckResult> {
        self.commands
            .iter()
            .map(|cmd| {
                let exe = cmd.exec.first().cloned().unwrap_or_default();
                if exe.is_empty() {
                    return CheckResult {
                        id: cmd.id.clone(),
                        executable: exe,
                        ok: false,
                        reason: Some("empty exec array".into()),
                    };
                }
                if exe.starts_with("builtin:") {
                    return CheckResult {
                        id: cmd.id.clone(),
                        executable: exe,
                        ok: true,
                        reason: None,
                    };
                }
                let ok = executable_exists(&exe);
                CheckResult {
                    id: cmd.id.clone(),
                    executable: exe.clone(),
                    ok,
                    reason: if ok {
                        None
                    } else {
                        Some(format!("executable not found: {}", exe))
                    },
                }
            })
            .collect()
    }
}

fn executable_exists(exe: &str) -> bool {
    let p = Path::new(exe);
    if p.is_absolute() {
        return p.exists();
    }
    if let Ok(path_var) = env::var("PATH") {
        for dir in env::split_paths(&path_var) {
            let candidate: PathBuf = dir.join(exe);
            if candidate.is_file() {
                return true;
            }
        }
    }
    false
}
