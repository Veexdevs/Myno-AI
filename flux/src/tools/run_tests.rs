//! run_tests — detectar e executar o comando de teste do projeto.
//!
//! A Detecção é honesta: sem comando conhecido, a ferramenta retorna o erro
//! sem inventar nada (o agente pode rodar `shell` com um comando que o usuário
//! aprovar).

use serde_json::Value;

use super::{shell, ToolContext, ToolResult};
use crate::error::Result;

pub fn run(args: &Value, ctx: &ToolContext) -> Result<ToolResult> {
    let command = match detect_test_command(ctx) {
        Some(c) => c,
        None => {
            return Ok(ToolResult::error(
                "run_tests",
                "comando de teste não detectado (verifique package.json, Cargo.toml, pytest, etc.)",
            ));
        }
    };

    let run_args = serde_json::json!({ "command": command });
    let mut result = shell::run(&run_args, ctx)?;

    result.tool = "run_tests".to_string();
    if !result.success {
        result.summary = format!("testes falharam — {command}");
    } else {
        result.summary = format!("testes OK — {command}");
    }
    Ok(result)
}

/// Detecta o comando de teste mais provável a partir dos arquivos do projeto.
pub fn detect_test_command(ctx: &ToolContext) -> Option<String> {
    // package.json com script "test"
    let package = ctx.workdir.join("package.json");
    if package.exists() {
        if let Ok(content) = std::fs::read_to_string(&package) {
            if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&content) {
                if let Some(scripts) = parsed.get("scripts") {
                    if scripts.get("test").map(|v| v.as_str().unwrap_or("").trim().len()).unwrap_or(0) > 0 {
                        return Some("npm test".to_string());
                    }
                }
            }
        }
        // Fallback: npm test
        return Some("npm test".to_string());
    }

    // Cargo.toml
    if ctx.workdir.join("Cargo.toml").exists() {
        return Some("cargo test".to_string());
    }

    // pytest / requirements.txt
    if ctx.workdir.join("pytest.ini").exists()
        || ctx.workdir.join("pyproject.toml").exists()
        || ctx.workdir.join("requirements.txt").exists()
    {
        return Some("pytest".to_string());
    }

    // go.mod
    if ctx.workdir.join("go.mod").exists() {
        return Some("go test ./...".to_string());
    }

    None
}
