//! write_file — criar ou sobrescrever um arquivo no projeto (com confirmação).

use serde_json::Value;

use super::{resolve_path, ToolContext, ToolResult};
use crate::error::Result;
use crate::permissions;

pub fn run(args: &Value, ctx: &ToolContext) -> Result<ToolResult> {
    let path = args.get("path").and_then(|v| v.as_str()).unwrap_or_default();
    let content = args.get("content").and_then(|v| v.as_str()).unwrap_or_default();

    if path.trim().is_empty() {
        return Ok(ToolResult::error("write_file", "argumento 'path' vazio"));
    }

    let full = resolve_path(ctx, path)?;
    let exists = full.exists();

    permissions::ensure_allowed("write_file", ctx.approval, Some(&full))?;

    // Cria diretórios intermediários se necessário.
    if let Some(parent) = full.parent() {
        std::fs::create_dir_all(parent)?;
    }

    std::fs::write(&full, content)?;

    let summary = if exists {
        format!("{path} (sobrescrito)")
    } else {
        format!("{path} (novo)")
    };
    Ok(ToolResult::success("write_file", summary, format!("{path} gravado: {} bytes", content.len()))
        .with_files(vec![path.to_string()]))
}
