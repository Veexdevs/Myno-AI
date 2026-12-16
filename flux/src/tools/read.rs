//! read_file — ler o conteúdo de um arquivo dentro do projeto.

use serde_json::Value;

use super::{resolve_path, truncate, ToolContext, ToolResult};
use crate::error::Result;

/// Máximo de bytes lidos (evitar ler arquivos gigantes).
const MAX_BYTES: u64 = 256 * 1024;

pub fn run(args: &Value, ctx: &ToolContext) -> Result<ToolResult> {
    let path = args.get("path").and_then(|v| v.as_str()).unwrap_or_default();
    if path.trim().is_empty() {
        return Ok(ToolResult::error("read_file", "argumento 'path' vazio"));
    }
    let full = resolve_path(ctx, path)?;

    if !full.is_file() {
        return Ok(ToolResult::error(
            "read_file",
            format!("arquivo não encontrado: {}", path),
        ));
    }

    let meta = std::fs::metadata(&full)?;
    let len = meta.len();
    let too_big = len > MAX_BYTES;
    let content = if too_big {
        // Lê só os primeiros bytes (sem alocar tudo).
        use std::io::Read;
        let mut f = std::fs::File::open(&full)?;
        let mut buf = vec![0u8; MAX_BYTES as usize];
        let n = f.read(&mut buf).unwrap_or(0);
        buf.truncate(n);
        String::from_utf8_lossy(&buf).to_string()
    } else {
        std::fs::read_to_string(&full)?
    };

    const MAX_FILE_LINES: usize = 400;
    let truncated = truncate(&content, MAX_FILE_LINES);

    let summary = if too_big {
        format!("{path} (truncado a 256 KiB de {} bytes)", len)
    } else {
        format!("{path} ({len} bytes)")
    };

    Ok(ToolResult::success("read_file", summary, truncated).with_files(vec![path.to_string()]))
}
