//! git — operações read-only: status, log, diff.

use serde_json::Value;
use std::process::Command;

use super::{truncate, ToolContext, ToolResult};
use crate::error::Result;

#[allow(dead_code)]
const GIT_TIMEOUT_SECS: u64 = 30;

pub fn status(args: &Value, ctx: &ToolContext) -> Result<ToolResult> {
    let _ = args;
    run_git(&["status", "--short", "--branch"], ctx, "git_status", "git status")
}

pub fn log(args: &Value, ctx: &ToolContext) -> Result<ToolResult> {
    let n = args.get("count").and_then(|v| v.as_u64()).unwrap_or(10);
    let n_str = n.to_string();
    run_git(&["log", "--oneline", "-n", &n_str], ctx, "git_log", "git log")
}

pub fn diff(args: &Value, ctx: &ToolContext) -> Result<ToolResult> {
    let _ = args;
    run_git(&["diff"], ctx, "git_diff", "git diff")
}

fn run_git(args: &[&str], ctx: &ToolContext, name: &str, summary: &str) -> Result<ToolResult> {
    let mut cmd = Command::new("git");
    cmd.current_dir(&ctx.workdir);
    cmd.args(args);
    cmd.stdin(std::process::Stdio::null());
    cmd.stdout(std::process::Stdio::piped());
    cmd.stderr(std::process::Stdio::piped());

    let output = match cmd.output() {
        Ok(o) => o,
        Err(e) => return Ok(ToolResult::error(name, format!("git indisponível: {e}"))),
    };

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let mut tail = truncate(&stdout, ctx.max_output_lines);
    if !stderr.is_empty() && !output.status.success() {
        tail = format!("{tail}\n[stderr]\n{stderr}");
        tail = truncate(&tail, ctx.max_output_lines);
    }

    let success = output.status.success();
    let mut summary = format!("{summary} — exit {}", output.status.code().unwrap_or(-1));
    if !success {
        summary = format!("{summary} (falha)");
    }

    let mut result = ToolResult::success(name, summary, tail);
    result.success = success;
    Ok(result)
}
