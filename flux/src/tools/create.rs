//! create_project — scaffold de um projeto mínimo.

use serde_json::Value;

use super::{ToolContext, ToolResult};
use crate::error::Result;
use crate::permissions;

pub fn run(args: &Value, ctx: &ToolContext) -> Result<ToolResult> {
    let name = args.get("name").and_then(|v| v.as_str()).unwrap_or_default().trim().to_string();
    let template = args.get("template").and_then(|v| v.as_str()).unwrap_or("node");

    if name.is_empty() {
        return Ok(ToolResult::error("create_project", "argumento 'name' vazio"));
    }
    if name.contains('/') || name.contains('\\') || name.contains(':') {
        return Ok(ToolResult::error("create_project", "nome inválido (sem separadores de caminho)"));
    }

    let target = ctx.workdir.join(&name);
    if target.exists() {
        return Ok(ToolResult::error(
            "create_project",
            format!("diretório já existe: {name}"),
        ));
    }

    permissions::ensure_allowed("create_project", ctx.approval, Some(&target))?;

    std::fs::create_dir_all(&target)?;

    let mut files_created = Vec::new();

    // README do projeto
    let readme = format!(
        "# {name}\n\nProjeto criado pelo Flux CLI.\n\n- Template: {template}\n"
    );
    std::fs::write(target.join("README.md"), readme)?;
    files_created.push(format!("{name}/README.md"));

    // .gitignore básico
    std::fs::write(target.join(".gitignore"), "node_modules/\ntarget/\ndist/\n.env\n")?;
    files_created.push(format!("{name}/.gitignore"));

    match template {
        "node" => {
            let pkg = serde_json::json!({
                "name": name,
                "version": "0.1.0",
                "description": format!("Projeto {name} criado pelo Flux CLI"),
                "private": true,
                "scripts": {
                    "dev": "node index.js",
                    "start": "node index.js",
                    "test": "node --test"
                }
            });
            std::fs::write(target.join("package.json"), serde_json::to_string_pretty(&pkg)?)?;
            files_created.push(format!("{name}/package.json"));
            std::fs::write(target.join("index.js"), "// Ponto de entrada do projeto\nconsole.log('Flux — projeto iniciado');\n")?;
            files_created.push(format!("{name}/index.js"));
        }
        "rust" => {
            let cargo = format!(
                "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"
            );
            std::fs::write(target.join("Cargo.toml"), cargo)?;
            files_created.push(format!("{name}/Cargo.toml"));
            std::fs::create_dir_all(target.join("src"))?;
            std::fs::write(target.join("src").join("main.rs"), "fn main() {\n    println!(\"Flux — projeto iniciado\");\n}\n")?;
            files_created.push(format!("{name}/src/main.rs"));
        }
        other => {
            return Err(crate::error::tool_err(
                "create_project",
                format!("template '{other}' não suportado (use 'node' ou 'rust')"),
            ));
        }
    }

    Ok(ToolResult::success(
        "create_project",
        format!("projeto '{name}' criado"),
        files_created.join("\n"),
    )
    .with_files(files_created))
}

