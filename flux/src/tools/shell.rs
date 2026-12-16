//! shell — executar comando no terminal (com gate de permissões).
//!
//! Comandos de leitura correm sem perguntar. Demais comandos (escrever,
//! excluir, `sudo`, `rm -rf`...) exigem autorização explícita antes.

use serde_json::Value;

use super::{truncate, ToolContext, ToolResult};
use crate::error::Result;
use crate::permissions;

pub fn run(args: &Value, ctx: &ToolContext) -> Result<ToolResult> {
    let command = args.get("command").and_then(|v| v.as_str()).unwrap_or_default().trim().to_string();
    if command.is_empty() {
        return Ok(ToolResult::error("shell", "argumento 'command' vazio"));
    }

    let risk = permissions::risk_of_shell(&command);
    if risk != permissions::Risk::ReadOnly {
        let prompt = format!("executar comando: {command}");
        permissions::confirm_or_err(&prompt, ctx.approval, Some(&ctx.workdir))?;
    }

    let mut child_cmd = shell_command(&command);
    child_cmd.current_dir(&ctx.workdir);
    child_cmd.stdin(std::process::Stdio::null());
    child_cmd.stdout(std::process::Stdio::piped());
    child_cmd.stderr(std::process::Stdio::piped());

    let output = match child_cmd.output() {
        Ok(o) => o,
        Err(e) => return Err(crate::error::tool_err("shell", format!("falha ao executar comando: {e}"))),
    };

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let status = output.status;

    let success = status.success();
    let tail = truncate(
        &format!(
            "{}{}{}",
            stdout,
            if !stderr.is_empty() { "\n[stderr]\n" } else { "" },
            stderr
        ),
        ctx.max_output_lines,
    );

    let summary = if success {
        format!("{command} — exit 0")
    } else {
        format!("{command} — exit {}", status.code().unwrap_or(-1))
    };

    let mut files = Vec::new();
    if let Some(f) = args.get("files_touched").and_then(|v| v.as_array()) {
        for f in f.iter().filter_map(|v| v.as_str()) {
            files.push(f.to_string());
        }
    }

    let mut result = ToolResult::success("shell", summary, tail);
    result.success = success;
    if !result.success {
        result.summary = format!("{} (falha)", summary);
    }
    if !files.is_empty() {
        result = result.with_files(files);
    }
    Ok(result)
}

#[cfg(unix)]
fn shell_command(cmd: &str) -> std::process::Command {
    let mut c = std::process::Command::new("sh");
    c.arg("-c").arg(cmd);
    c
}

#[cfg(not(unix))]
fn shell_command(cmd: &str) -> std::process::Command {
    let mut c = std::process::Command::new("cmd");
    c.arg("/C").arg(cmd);
    c
}
