//! list_files — lista arquivos do projeto (ignorando .git/node_modules).

use serde_json::Value;
use std::path::Path;

use super::{resolve_path, truncate, ToolContext, ToolResult};
use crate::error::Result;

const SKIP_DIRS: &[&str] = &[".git", "node_modules", "target", "dist", "build", ".cache", "coverage"];
const MAX_ENTRIES: usize = 300;

pub fn run(args: &Value, ctx: &ToolContext) -> Result<ToolResult> {
    let path = args.get("path").and_then(|v| v.as_str()).unwrap_or(".");
    let full = resolve_path(ctx, path)?;

    if !full.exists() {
        return Ok(ToolResult::error("list_files", format!("caminho não existe: {path}")));
    }

    let mut entries = Vec::new();
    collect(&full, &full, &mut entries);
    entries.truncate(MAX_ENTRIES);

    let mut text = entries.join("\n");
    if entries.len() >= MAX_ENTRIES {
        text = format!("{text}\n… (máx. {MAX_ENTRIES} entradas)");
    }
    let truncated = truncate(&text, ctx.max_output_lines);

    Ok(ToolResult::success(
        "list_files",
        format!("{} arquivo(s) em {path}", entries.len()),
        truncated,
    ))
}

fn collect(base: &Path, dir: &Path, out: &mut Vec<String>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let p = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if p.is_dir() {
            if SKIP_DIRS.contains(&name.as_str()) || name.starts_with('.') {
                continue;
            }
            collect(base, &p, out);
        } else {
            if let Ok(rel) = p.strip_prefix(base) {
                out.push(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
}
