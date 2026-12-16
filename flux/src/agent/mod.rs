//! Agente do Flux — loop principal de tarefas autônomas.
//!
//! O agente opera em etapas:
//!   1. Planejar — quebrar a tarefa em etapas concretas.
//!   2. Executar — cada etapa chama uma ferramenta real.
//!   3. Observar — no fim de cada etapa, verifica o resultado.
//!   4. Relatar — ao final, reporta o que foi feito (ou o que faltou).
//!
//! No modo offline (sem chave de API) o agente faz trabalho real:
//! análise de projeto, listagem, busca, `git status`, execução de testes —
//! e reporta os resultados. Ele nunca inventa respostas do modelo.

pub mod context;
pub mod loop_;
pub mod planner;

use crate::config::Config;
use crate::error::Result;
use crate::providers::ModelProvider;

/// Decisão de execução.
pub struct AgentOptions<'a> {
    pub model_id: &'a str,
    pub approval: crate::permissions::ApprovalMode,
    pub max_steps: usize,
    /// Se true, força o modo offline (mesmo que a API esteja configurada).
    pub offline: bool,
}

/// Entrada para rodar uma tarefa.
pub struct RunArgs<'a> {
    pub task: &'a str,
    pub workdir: std::path::PathBuf,
    pub config: &'a Config,
    pub provider: Option<Box<dyn ModelProvider>>,
    pub options: AgentOptions<'a>,
}

/// Relatório final de uma tarefa.
#[derive(Debug, Clone)]
pub struct AgentReport {
    pub task: String,
    pub steps_completed: usize,
    pub steps_total: usize,
    pub findings: Vec<String>,
    pub files_touched: Vec<String>,
    pub success: bool,
    pub summary: String,
}

/// Executa uma tarefa.
pub async fn run_task(args: RunArgs<'_>) -> Result<AgentReport> {
    loop_::run(args).await
}

/// Constrói o contexto do agente a partir da configuração (workdir padrão).
pub fn default_workdir(config: &Config) -> std::path::PathBuf {
    match &config.workdir {
        Some(w) => std::path::PathBuf::from(w),
        None => std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from(".")),
    }
}
