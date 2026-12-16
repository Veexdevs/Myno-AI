//! project_analyze — análise do projeto: stack, git, contagem de arquivos.
//!
//! Tudo é lido do filesystem (sem chamadas externas). Não modifica nada.

use serde_json::Value;

use super::{ToolContext, ToolResult};
use crate::error::Result;

pub fn run(_args: &Value, ctx: &ToolContext) -> Result<ToolResult> {
    let mut lines = Vec::new();
    lines.push(format!("Diretório de trabalho: {}", ctx.workdir.display()));

    // Stack detection
    let mut stacks: Vec<&str> = Vec::new();
    if ctx.workdir.join("package.json").exists() { stacks.push("Node.js / npm"); }
    if ctx.workdir.join("Cargo.toml").exists() { stacks.push("Rust"); }
    if ctx.workdir.join("go.mod").exists() { stacks.push("Go"); }
    if ctx.workdir.join("requirements.txt").exists() || ctx.workdir.join("pyproject.toml").exists() { stacks.push("Python"); }
    if ctx.workdir.join("composer.json").exists() { stacks.push("PHP"); }
    if ctx.workdir.join("Gemfile").exists() { stacks.push("Ruby"); }
    if ctx.workdir.join("mix.exs").exists() { stacks.push("Elixir"); }
    if ctx.workdir.join("CMakeLists.txt").exists() { stacks.push("C/C++"); }
    if ctx.workdir.join("Makefile").exists() { stacks.push("Make"); }

    if stacks.is_empty() {
        lines.push("Stack: não detectado".to_string());
    } else {
        lines.push(format!("Stack detectado: {}", stacks.join(", ")));
    }

    // Git state
    let git_dir = ctx.workdir.join(".git");
    if git_dir.exists() {
        lines.push("Git: repositório inicializado".to_string());
        // remotes (a partir de git remote -v)
        let output = std::process::Command::new("git")
            .current_dir(&ctx.workdir)
            .args(["remote", "-v"])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .output();
        if let Ok(out) = output {
            let stdout = String::from_utf8_lossy(&out.stdout).to_string();
            for line in stdout.lines().take(5) {
                let trimmed = line.trim();
                if !trimmed.is_empty() {
                    lines.push(format!("  remote: {trimmed}"));
                }
            }
        }
    } else {
        lines.push("Git: não é um repositório".to_string());
    }

    // Count files (skip node_modules/.git/target)
    let mut file_count = 0usize;
    count_files(&ctx.workdir, &mut file_count);
    lines.push(format!("Arquivos (excluindo .git/node_modules/target): {file_count}"));

    // Read project description / package name
    if let Ok(content) = std::fs::read_to_string(ctx.workdir.join("package.json")) {
        if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&content) {
            if let Some(name) = parsed.get("name").and_then(|v| v.as_str()) {
                lines.push(format!("Pacote: {name}"));
            }
            if let Some(desc) = parsed.get("description").and_then(|v| v.as_str()) {
                if !desc.is_empty() {
                    lines.push(format!("Descrição: {desc}"));
                }
            }
        }
    }

    let summary = format!("análise de {} ({} stack(s))", ctx.workdir.display(), stacks.len());
    Ok(ToolResult::success("project_analyze", summary, lines.join("\n")))
}

fn count_files(dir: &std::path::Path, count: &mut usize) {
    const SKIP: &[&str] = &[".git", "node_modules", "target", "dist", "build", ".cache", "coverage"];
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let p = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if p.is_dir() {
            if SKIP.contains(&name.as_str()) || name.starts_with('.') {
                continue;
            }
            count_files(&p, count);
        } else {
            *count += 1;
        }
    }
}
