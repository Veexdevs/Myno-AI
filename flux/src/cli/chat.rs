//! `flux chat` — REPL interativo no terminal.
//!
//! Cada mensagem é interpretada pelo loop do agente. No modo offline, o
//! agente executa o plano heurístico com as ferramentas reais do terminal.

use std::io::{BufRead, Write};

use crate::agent::{run_task, AgentOptions, RunArgs};
use crate::config::Config;
use crate::error::Result;

/// REPL interativo.
pub async fn run_chat(cfg: &Config, offline: bool) -> Result<()> {
    println!("⚡ Flux CLI");
    println!(
        "   modelo: {} · modo: {}",
        cfg.model,
        if offline { "offline" } else { "API" }
    );
    println!("   /help para comandos · /exit para sair");
    println!();

    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();
    let workdir = crate::agent::default_workdir(cfg);
    let approval = if cfg.auto_approve {
        crate::permissions::ApprovalMode::Auto
    } else {
        crate::permissions::ApprovalMode::Ask
    };

    loop {
        print!("flux ▸ ");
        let _ = stdout.flush();
        let mut line = String::new();
        if stdin.lock().read_line(&mut line).unwrap_or(0) == 0 {
            println!();
            break;
        }
        let input = line.trim().to_string();
        if input.is_empty() {
            continue;
        }

        // Comandos de slash
        match input.as_str() {
            "/exit" | "/quit" | "/sair" => break,
            "/help" => {
                println!("Comandos:");
                println!("  /help            mostra esta ajuda");
                println!("  /clear           limpa o histórico da sessão");
                println!("  /tools           mostra as ferramentas");
                println!("  /exit            sai do chat");
                println!();
                continue;
            }
            "/clear" => {
                println!("(histórico anterior já é apagado pelo loop — próximo turno começa limpo)");
                println!();
                continue;
            }
            "/tools" => {
                println!("Ferramentas: read_file, write_file, delete_file, list_files, search, shell, git_status, git_log, git_diff, run_tests, project_analyze, create_project");
                println!();
                continue;
            }
            _ => {}
        }

        let provider = if offline {
            None
        } else {
            crate::providers::resolve(&cfg.model, cfg)
        };

        let args = RunArgs {
            task: &input,
            workdir: workdir.clone(),
            config: cfg,
            provider,
            options: AgentOptions {
                model_id: &cfg.model,
                approval,
                max_steps: cfg.max_steps,
                offline,
            },
        };

        match run_task(args).await {
            Ok(report) => {
                println!("{}", report.summary);
                println!();
            }
            Err(e) => {
                eprintln!("✘ erro: {e}");
                println!();
            }
        }
    }

    println!("Flux — até logo.");
    Ok(())
}
