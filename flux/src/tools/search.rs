//! search — busca textual simples dentro do projeto (substring, case-insensitive).

use serde_json::Value;
use std::path::Path;

use super::{resolve_path, truncate, ToolContext, ToolResult};
use crate::error::Result;

const SKIP_DIRS: &[&str] = &[".git", "node_modules", "target", "dist", "build", ".cache", "coverage"];
const MAX_MATCHES: usize = 60;

pub fn run(args: &Value, ctx: &ToolContext) -> Result<ToolResult> {
    let query = args.get("query").and_then(|v| v.as_str()).unwrap_or_default();
    let path = args.get("path").and_then(|v| v.as_str()).unwrap_or(".");

    if query.trim().is_empty() {
        return Ok(ToolResult::error("search", "argumento 'query' vazio"));
    }

    let full = resolve_path(ctx, path)?;

    let needles: Vec<String> = query
        .split_whitespace()
        .map(|w| w.to_lowercase())
        .collect();

    let mut matches: Vec<String> = Vec::new();
    walk(&full, &full, &needles, &mut matches);

    if matches.is_empty() {
        return Ok(ToolResult::success(
            "search",
            format!("nenhuma ocorrência de '{query}'"),
            String::new(),
        ));
    }

    let count = matches.len();
    let truncated = truncate(&matches.join("\n"), ctx.max_output_lines);
    Ok(ToolResult::success(
        "search",
        format!("{count} ocorrência(s) de '{query}'"),
        truncated,
    ))
}

fn walk(dir: &Path, base: &Path, needles: &[String], matches: &mut Vec<String>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let p = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if p.is_dir() {
            if SKIP_DIRS.contains(&name.as_str()) || name.starts_with('.') {
                continue;
            }
            walk(&p, base, needles, matches);
        } else {
            if matches.len() >= MAX_MATCHES + 5 {
                return;
            }
            let meta = match std::fs::metadata(&p) {
                Ok(m) => m,
                Err(_) => continue,
            };
            if meta.len() > 1024 * 1024 {
                continue; // arquivos grandes: pular
            }
            let content = match std::fs::read_to_string(&p) {
                Ok(c) => c,
                Err(_) => continue,
            };
            let Ok(rel) = p.strip_prefix(base) else { continue };
            let rel_str = rel.to_string_lossy().replace('\\', "/");
            for (idx, line) in content.lines().enumerate() {
                let lower = line.to_lowercase();
                if needles.iter().all(|n| lower.contains(n)) {
                    matches.push(format!("{rel_str}:{}: {line}", idx + 1));
                    if matches.len() >= MAX_MATCHES {
                        return;
                    }
                }
            }
        }
    }
}
