//! Interface do terminal (subcomandos `chat`, `run`, `models`, `config`, `doctor`, `analyze`, `init`).
//!
//! Todo o parsing de flags fica em `main.rs`; este módulo executa as ações.
//! Nada aqui toca no núcleo do agente diretamente além do entrypoint.

pub mod chat;

use std::path::PathBuf;

use crate::config::Config;
use crate::error::{FluxError, Result};

/// Estrutura das opções usadas pelos subcomandos.
#[derive(Debug, Clone, Default)]
pub struct CliOptions {
    pub model: Option<String>,
    pub workdir: Option<PathBuf>,
    pub offline: bool,
    pub yes: bool,
    pub max_steps: Option<usize>,
    #[allow(dead_code)]
    pub session: Option<String>,
}

/// Carrega config + aplica overrides (--model, --workdir).
pub fn load_config(overrides: &CliOptions) -> Result<Config> {
    let mut cfg = Config::load()?;
    if let Some(m) = &overrides.model {
        cfg.model = m.clone();
    }
    if !cfg.model.is_empty() && !crate::providers::is_known(&cfg.model) {
        return Err(FluxError::Config(format!(
            "modelo desconhecido: '{}' (use halk ou kairo)",
            cfg.model
        )));
    }
    if let Some(w) = &overrides.workdir {
        cfg.workdir = Some(w.to_string_lossy().to_string());
    }
    Ok(cfg)
}

/// Constrói o provider a partir da config (ou None se não construível).
#[allow(dead_code)]
pub fn resolve_provider(cfg: &Config, offline: bool) -> Option<Box<dyn crate::providers::ModelProvider>> {
    if offline {
        return None;
    }
    crate::providers::resolve(&cfg.model, cfg)
}

/// Cria o ToolContext a partir da config.
pub fn tool_context(cfg: &Config, workdir: Option<&std::path::Path>) -> Result<crate::tools::ToolContext> {
    let dir = match workdir {
        Some(d) => d.to_path_buf(),
        None => match &cfg.workdir {
            Some(w) => PathBuf::from(w),
            None => std::env::current_dir()?,
        },
    };
    let dir = dir.canonicalize().unwrap_or(dir);
    let approval = if cfg.auto_approve {
        crate::permissions::ApprovalMode::Auto
    } else {
        crate::permissions::ApprovalMode::Ask
    };
    Ok(crate::tools::ToolContext {
        workdir: dir,
        approval,
        max_output_lines: 120,
    })
}

/// Saída amigável para `flux models`.
pub fn models_summary() -> String {
    let mut out = String::from("Providers registrados (troque via ~/.flux/config.toml):\n\n");
    for (id, name, version) in crate::providers::registered() {
        out.push_str(&format!("  ● {id}  —  {name} {version}  (config local, sem endpoint inventado)\n"));
    }
    out.push_str("\nPara configurar: crie ~/.flux/config.toml (veja flux/README.md).\n");
    out
}

/// Saída amigável para `flux config`.
pub fn config_show(cfg: &Config) -> String {
    let mut out = String::from("── Config do Flux ──\n");
    out.push_str(&format!("model: {}\n", cfg.model));
    out.push_str(&format!("auto_approve: {}\n", cfg.auto_approve));
    out.push_str(&format!("max_steps: {}\n", cfg.max_steps));
    out.push_str(&format!(
        "workdir: {}\n",
        cfg.workdir.as_deref().unwrap_or("(diretório atual)")
    ));
    out.push_str("providers:\n");
    if cfg.providers.is_empty() {
        out.push_str("  (nenhum configurado)\n");
    } else {
        for (id, p) in &cfg.providers {
            let key_env = p.api_key_env.as_deref().unwrap_or("(não configurado)");
            let base = p.base_url.as_str();
            out.push_str(&format!(
                "  {}: model={} base_url={} key_env={}\n",
                id, p.model.as_deref().unwrap_or("(padrão)"), mask_url(base), key_env
            ));
        }
    }
    out
}

fn mask_url(url: &str) -> String {
    if url.trim().is_empty() {
        return "(não configurado)".to_string();
    }
    // Mostra apenas o host
    url.split("://").nth(1).unwrap_or("?").split('/').next().unwrap_or(url).to_string()
}

/// Saída amigável para `flux doctor`.
pub fn doctor() -> String {
    let mut out = String::from("── Flux Doctor ──\n");
    out.push_str(&format!("version: {}\n", env!("CARGO_PKG_VERSION")));
    out.push_str(&format!("platform: {}-{}\n", std::env::consts::OS, std::env::consts::ARCH));
    match Config::home_dir() {
        Ok(home) => {
            if home.exists() {
                out.push_str(&format!("config dir: {} (OK)\n", home.display()));
            } else {
                out.push_str(&format!("config dir: {} (ausente — será criada na primeira execução)\n", home.display()));
            }
        }
        Err(e) => out.push_str(&format!("config dir: erro ({e})\n")),
    }
    let cfg = Config::load().unwrap_or_default();
    let provider = resolve_provider(&cfg, false);
    match provider {
        Some(_) => out.push_str(&format!("provider '{}': configurado (ou presente)\n", cfg.model)),
        None => out.push_str("provider: não configurado (modo offline disponível)\n"),
    }
    out.push_str("\nObservações honestas:\n");
    out.push_str("  - APIs não vêm configuradas — defina base_url e api_key_env no config.\n");
    out.push_str("  - Sem configurar, o Flux roda em modo offline com ferramentas reais.\n");
    out.push_str("  - Chaves nunca são gravadas no arquivo de configuração.\n");
    out
}

/// `flux init <name>` — scaffold de projeto.
pub fn init_project(name: &str, template: &str, cfg: &Config) -> Result<()> {
    let ctx = tool_context(cfg, None)?;
    let args = serde_json::json!({ "name": name, "template": template });
    let result = crate::tools::dispatch("create_project", &args, &ctx)?;
    eprintln!("⚡ {}", result.summary);
    if result.success {
        eprintln!("  {}", result.output.replace('\n', "\n  "));
    }
    Ok(())
}

/// `flux analyze [path]` — análise do projeto, imprime.
pub fn analyze_project(path: &str, cfg: &Config) -> Result<()> {
    let workdir = match path {
        "." => PathBuf::from("."),
        p => PathBuf::from(p),
    };
    let workdir = workdir.canonicalize()?;
    let mut tool_ctx = tool_context(cfg, Some(&workdir))?;
    tool_ctx.workdir = workdir.clone();
    let args = serde_json::json!({ "path": "." });
    let result = crate::tools::dispatch("project_analyze", &args, &tool_ctx)?;
    eprintln!("⚡ {}", result.summary);
    eprintln!("{}", result.output);
    Ok(())
}

/// `flux sessions` — lista sessões salvas.
pub fn list_sessions() -> Result<()> {
    let sessions = crate::session::list()?;
    if sessions.is_empty() {
        eprintln!("Nenhuma sessão salva ainda.");
        return Ok(());
    }
    eprintln!("── Sessões do Flux ──");
    for s in sessions.iter().take(10) {
        eprintln!("  {} — {}", s.id, s.summary());
    }
    Ok(())
}
