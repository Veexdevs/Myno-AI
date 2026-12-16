//! delete_file — excluir um arquivo (destrutivo — exige confirmação explícita).

use serde_json::Value;

use super::{resolve_path, ToolContext, ToolResult};
use crate::error::Result;
use crate::permissions;

pub fn run(args: &Value, ctx: &ToolContext) -> Result<ToolResult> {
    let path = args.get("path").and_then(|v| v.as_str()).unwrap_or_default();
    if path.trim().is_empty() {
        return Ok(ToolResult::error("delete_file", "argumento 'path' vazio"));
    }

    let full = resolve_path(ctx, path)?;

    if !full.exists() {
        return Ok(ToolResult::error("delete_file", format!("não existe: {path}")));
    }

    // Destrutivo: garante confirmação explícita.
    permissions::ensure_allowed("delete_file", ctx.approval, Some(&full))?;

    let is_dir = full.is_dir();
    if is_dir {
        return Ok(ToolResult::error(
            "delete_file",
            "diretório não suportado — exclua arquivo por arquivo",
        ));
    }

    std::fs::remove_file(&full)?;

    Ok(ToolResult::success("delete_file", format!("{path} excluído"), String::new())
        .with_files(vec![path.to_string()]))
}
