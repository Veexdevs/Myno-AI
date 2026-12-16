//! Registro de ferramentas do Flux.
//!
//! Cada ferramenta implementa uma operação concreta de projeto com:
//! - validação de entrada (paths dentro da pasta de trabalho),
//! - classificação de risco,
//! - execução real (sem simular resultados).

pub mod create;
pub mod delete;
pub mod git;
pub mod list;
pub mod read;
pub mod run_tests;
pub mod search;
pub mod shell;
pub mod write;

pub mod project_analyze;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;

use crate::error::Result;
use crate::permissions::ApprovalMode;

/// Contexto comum usado pelas ferramentas.
#[derive(Debug, Clone)]
pub struct ToolContext {
    /// Diretório raiz de trabalho (onde todas as ferramentas operam).
    pub workdir: PathBuf,
    /// Modo de aprovação (Ask | Auto | Deny).
    pub approval: ApprovalMode,
    /// Máximo de linhas de saída por ferramenta.
    pub max_output_lines: usize,
}

/// Resultado de uma ferramenta.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResult {
    pub tool: String,
    pub success: bool,
    pub summary: String,
    pub output: String,
    /// Arquivos modificados (para log de sessão).
    pub files_touched: Vec<String>,
}

impl ToolResult {
    pub fn success(tool: &str, summary: impl Into<String>, output: impl Into<String>) -> Self {
        Self {
            tool: tool.to_string(),
            success: true,
            summary: summary.into(),
            output: output.into(),
            files_touched: Vec::new(),
        }
    }

    pub fn error(tool: &str, message: impl Into<String>) -> Self {
        Self {
            tool: tool.to_string(),
            success: false,
            summary: message.into(),
            output: String::new(),
            files_touched: Vec::new(),
        }
    }

    pub fn with_files<I, S>(mut self, files: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.files_touched = files.into_iter().map(|s| s.into()).collect();
        self
    }
}

/// Busca o id de uma ferramenta pelo nome.
pub fn is_known_tool(name: &str) -> bool {
    matches!(
        name,
        "read_file" | "write_file" | "delete_file" | "list_files" | "search"
        | "shell" | "git_status" | "git_log" | "git_diff" | "run_tests"
        | "project_analyze" | "create_project"
    )
}

/// Dispatch central de ferramentas.
pub fn dispatch(name: &str, args: &Value, ctx: &ToolContext) -> Result<ToolResult> {
    match name {
        "read_file" => read::run(args, ctx),
        "write_file" => write::run(args, ctx),
        "delete_file" => delete::run(args, ctx),
        "list_files" => list::run(args, ctx),
        "search" => search::run(args, ctx),
        "shell" => shell::run(args, ctx),
        "git_status" => git::status(args, ctx),
        "git_log" => git::log(args, ctx),
        "git_diff" => git::diff(args, ctx),
        "run_tests" => run_tests::run(args, ctx),
        "project_analyze" => project_analyze::run(args, ctx),
        "create_project" => create::run(args, ctx),
        _ => Err(crate::error::tool_err(name, "ferramenta desconhecida")),
    }
}

/// Normaliza um caminho lexicamente (resolve `.`, `..`, separadores).
fn normalize_lexically(path: &std::path::Path) -> PathBuf {
    use std::path::Component;
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                let _ = out.pop();
            }
            Component::RootDir => out.push("/"),
            Component::Prefix(p) => out.push(p.as_os_str()),
            Component::Normal(s) => out.push(s),
        }
    }
    out
}

/// Canonicaliza o ancestral mais longo que existe e reconstrói o resto.
/// (O arquivo final pode não existir — ainda precisa ser válido.)
fn canonicalize_existing_prefix(path: &std::path::Path) -> PathBuf {
    let mut cur = path.to_path_buf();
    let mut suffix: Vec<std::ffi::OsString> = Vec::new();
    loop {
        if let Ok(mut base) = cur.canonicalize() {
            for s in suffix.iter().rev() {
                base.push(s);
            }
            return base;
        }
        if let Some(parent) = cur.parent() {
            if let Some(name) = cur.file_name() {
                suffix.push(name.to_os_string());
                cur = parent.to_path_buf();
                continue;
            }
        }
        return path.to_path_buf();
    }
}

/// Resolve um caminho relativo ao workdir (recusa escapar para fora).
///
/// Segurança: antes de qualquer operação, o caminho final é normalizado
/// (lexicamente) e canonicalizado — se ele escapar do workdir (via `..` ou
/// symlink), a operação é recusada.
pub fn resolve_path(ctx: &ToolContext, raw: &str) -> Result<PathBuf> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(crate::error::tool_err("path", "caminho vazio"));
    }
    let base = ctx.workdir.canonicalize().unwrap_or_else(|_| ctx.workdir.clone());
    let p = PathBuf::from(trimmed);
    let full = if p.is_absolute() {
        p
    } else {
        base.join(p)
    };
    let normalized = normalize_lexically(&full);
    if !normalized.starts_with(&base) {
        return Err(crate::error::tool_err(
            "path",
            format!("caminho fora do diretório de trabalho: {trimmed}"),
        ));
    }
    // Resolvido via ancestral existente: aponta para o caminho real (symlinks
    // seguidos) sem precisar que o arquivo final exista.
    let resolved = canonicalize_existing_prefix(&normalized);
    if !resolved.starts_with(&base) {
        return Err(crate::error::tool_err(
            "path",
            format!("caminho fora do diretório de trabalho: {trimmed}"),
        ));
    }
    Ok(resolved)
}

/// Truncate output to max_output_lines lines.
pub fn truncate(s: &str, max_lines: usize) -> String {
    let mut lines = s.lines().take(max_lines).collect::<Vec<&str>>();
    if s.lines().count() > max_lines {
        lines.push("… (saída truncada)");
        lines.join("\n")
    } else {
        s.to_string()
    }
}
