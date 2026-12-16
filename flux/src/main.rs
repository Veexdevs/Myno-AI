//! flux — CLI do agente autônomo de desenvolvimento e programação.
//!
//! Ponto de entrada. Parsing de flags via clap; toda a lógica fica no crate
//! `flux_cli`.

use clap::{Parser, Subcommand};
use std::path::PathBuf;

/// Flux CLI — agente autônomo de desenvolvimento e programação.
#[derive(Parser, Debug)]
#[command(name = "flux", version, about = "Agente autônomo de desenvolvimento e programação — Myno AI")]
struct Cli {
    /// Modelo padrão (halk ou kairo) — equivale a ~/.flux/config.toml
    #[arg(long, global = true, value_name = "ID")]
    model: Option<String>,

    /// Força o modo offline (sem chamadas à API)
    #[arg(long, global = true)]
    offline: bool,

    /// Auto-aprova ações de escrita/deleção
    #[arg(long, short = 'y', global = true)]
    yes: bool,

    /// Pasta de trabalho (padrão: diretório atual)
    #[arg(long, global = true, value_name = "DIR")]
    workdir: Option<PathBuf>,

    /// Máximo de etapas por tarefa
    #[arg(long, global = true, value_name = "N")]
    max_steps: Option<usize>,

    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Conversa interativa no terminal
    Chat,
    /// Roda uma tarefa de ponta a ponta e reporta
    Run {
        /// Tarefa do agente
        task: String,
    },
    /// Analisa o projeto (stack, git, contagem de arquivos)
    Analyze {
        /// Pasta do projeto (padrão: atual)
        path: Option<String>,
    },
    /// Scaffold de novo projeto
    Init {
        /// Nome do projeto
        name: String,
        /// node | rust (padrão: node)
        #[arg(short, long, value_name = "TEMPLATE")]
        template: Option<String>,
    },
    /// Lista os providers de modelo registrados
    Models,
    /// Mostra a configuração atual
    Config,
    /// Lista sessões salvas
    Sessions,
    /// Verifica a instalação
    Doctor,
}

/// Ponto de entrada.
#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    let cli_opts = flux_cli::cli::CliOptions {
        model: cli.model.clone(),
        workdir: cli.workdir.clone(),
        offline: cli.offline,
        yes: cli.yes,
        max_steps: cli.max_steps,
        session: None,
    };

    let mut cfg = flux_cli::cli::load_config(&cli_opts).unwrap_or_else(|e| {
        eprintln!("⚠ erro de config: {e} (usando padrões)");
        flux_cli::config::Config::default()
    });

    if cli_opts.yes {
        cfg.auto_approve = true;
    }

    let result = match &cli.command {
        Some(Command::Chat) => flux_cli::cli::chat::run_chat(&cfg, cli.offline).await,
        Some(Command::Run { task }) => run_one(&cfg, task, &cli_opts).await,
        Some(Command::Analyze { path }) => {
            let p = path.clone().unwrap_or_else(|| ".".to_string());
            flux_cli::cli::analyze_project(&p, &cfg)
        }
        Some(Command::Init { name, template }) => {
            let t = template.clone().unwrap_or_else(|| "node".to_string());
            flux_cli::cli::init_project(name, &t, &cfg)
        }
        Some(Command::Models) => {
            println!("{}", flux_cli::cli::models_summary());
            Ok(())
        }
        Some(Command::Config) => {
            println!("{}", flux_cli::cli::config_show(&cfg));
            Ok(())
        }
        Some(Command::Sessions) => flux_cli::cli::list_sessions(),
        Some(Command::Doctor) => {
            println!("{}", flux_cli::cli::doctor());
            Ok(())
        }
        None => flux_cli::cli::chat::run_chat(&cfg, cli.offline).await,
    };

    if let Err(e) = result {
        eprintln!("✘ {e}");
        std::process::exit(1);
    }
}

/// `flux run <task>` — loop do agente com relatório.
async fn run_one(
    cfg: &flux_cli::config::Config,
    task: &str,
    cli_opts: &flux_cli::cli::CliOptions,
) -> flux_cli::error::Result<()> {
    let workdir = cli_opts
        .workdir
        .clone()
        .or_else(|| cfg.workdir.as_ref().map(PathBuf::from))
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));

    let provider = if cli_opts.offline {
        None
    } else {
        flux_cli::providers::resolve(&cfg.model, cfg)
    };

    let args = flux_cli::agent::RunArgs {
        task,
        workdir,
        config: cfg,
        provider,
        options: flux_cli::agent::AgentOptions {
            model_id: &cfg.model,
            approval: if cfg.auto_approve {
                flux_cli::permissions::ApprovalMode::Auto
            } else {
                flux_cli::permissions::ApprovalMode::Ask
            },
            max_steps: cfg.max_steps,
            offline: cli_opts.offline,
        },
    };

    let report = flux_cli::agent::run_task(args).await?;

    println!();
    println!("⚡ {}", report.summary);
    if !report.findings.is_empty() {
        println!("   achados:");
        for f in &report.findings {
            println!("   · {f}");
        }
    }
    if !report.files_touched.is_empty() {
        println!("   arquivos:");
        for f in &report.files_touched {
            println!("   · {f}");
        }
    }

    if !report.success {
        std::process::exit(2);
    }
    Ok(())
}
