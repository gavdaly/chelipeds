use crate::catalog::{Catalog, CommandSpec};
use crate::keys;
use std::collections::HashMap;
use std::env;
use std::path::PathBuf;
use std::process::{Command, Stdio};

#[derive(Debug, Clone)]
pub struct ExecOutput {
    pub success: bool,
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

pub fn toggle_is_on(flag: &str) -> bool {
    if let Ok(home) = env::var("HOME") {
        let path = PathBuf::from(home)
            .join(".local/state/chelipeds/toggles")
            .join(flag);
        return path.exists();
    }
    false
}

pub fn run_captured(cmd: &CommandSpec, args: &HashMap<String, String>) -> Result<ExecOutput, String> {
    let rendered = Catalog::render_exec(cmd, args);
    if rendered.is_empty() {
        return Err(format!("Command '{}' has empty exec", cmd.id));
    }

    if rendered[0].starts_with("builtin:") {
        return run_builtin(&rendered);
    }

    let (program, prog_args) = if cmd.needs_sudo {
        let mut a = vec![rendered[0].clone()];
        a.extend_from_slice(&rendered[1..]);
        ("sudo".to_string(), a)
    } else {
        (rendered[0].clone(), rendered[1..].to_vec())
    };

    let output = Command::new(&program)
        .args(&prog_args)
        .output()
        .map_err(|e| format!("Failed to spawn '{}': {}", program, e))?;

    Ok(ExecOutput {
        success: output.status.success(),
        exit_code: output.status.code().unwrap_or(1),
        stdout: String::from_utf8_lossy(&output.stdout).to_string(),
        stderr: String::from_utf8_lossy(&output.stderr).to_string(),
    })
}

pub fn run_inherited(cmd: &CommandSpec, args: &HashMap<String, String>) -> Result<i32, String> {
    let rendered = Catalog::render_exec(cmd, args);
    if rendered.is_empty() {
        return Err(format!("Command '{}' has empty exec", cmd.id));
    }

    if rendered[0].starts_with("builtin:") {
        let out = run_builtin(&rendered)?;
        if !out.stdout.is_empty() {
            print!("{}", out.stdout);
        }
        if !out.stderr.is_empty() {
            eprint!("{}", out.stderr);
        }
        return Ok(out.exit_code);
    }

    let (program, prog_args) = if cmd.needs_sudo {
        let mut a = vec![rendered[0].clone()];
        a.extend_from_slice(&rendered[1..]);
        ("sudo".to_string(), a)
    } else {
        (rendered[0].clone(), rendered[1..].to_vec())
    };

    let status = Command::new(&program)
        .args(&prog_args)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .map_err(|e| format!("Failed to spawn '{}': {}", program, e))?;

    Ok(status.code().unwrap_or(1))
}

fn run_builtin(rendered: &[String]) -> Result<ExecOutput, String> {
    match rendered[0].as_str() {
        "builtin:keys:show" => {
            let binds = keys::load_keybinds();
            let text = keys::format_binds_table(&binds);
            Ok(ExecOutput {
                success: true,
                exit_code: 0,
                stdout: text,
                stderr: String::new(),
            })
        }
        "builtin:keys:search" => {
            let query = rendered.get(1).cloned().unwrap_or_default().to_lowercase();
            let binds: Vec<_> = keys::load_keybinds()
                .into_iter()
                .filter(|b| {
                    b.chord.to_lowercase().contains(&query)
                        || b.description.to_lowercase().contains(&query)
                        || b.action.to_lowercase().contains(&query)
                })
                .collect();
            let text = keys::format_binds_table(&binds);
            Ok(ExecOutput {
                success: true,
                exit_code: 0,
                stdout: text,
                stderr: String::new(),
            })
        }
        "builtin:keys:export" => {
            let binds = keys::load_keybinds();
            let json = serde_json::to_string_pretty(&binds)
                .map_err(|e| format!("JSON serialization error: {}", e))?;
            Ok(ExecOutput {
                success: true,
                exit_code: 0,
                stdout: format!("{}\n", json),
                stderr: String::new(),
            })
        }
        other => Err(format!("Unknown builtin handler: {}", other)),
    }
}
