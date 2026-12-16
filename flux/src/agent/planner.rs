//! Planner — quebra a tarefa do usuário em etapas concretas (modo offline).
//!
//! No modo API, a mesma lógica serve como esboço de plano enviado ao modelo
//! como contexto — o modelo ainda decide o que fazer dentro de cada etapa.

/// Etapa do plano.
#[derive(Debug, Clone, PartialEq)]
pub struct PlanStep {
    /// Nome curto para exibição.
    pub title: &'static str,
    /// Ferramenta a executar (ou `None` para etapa textual).
    pub tool: &'static str,
}

/// Constrói o plano a partir da tarefa do usuário.
pub fn plan_for(task: &str) -> Vec<PlanStep> {
    let lower = task.to_lowercase();

    let is_analyze = ["analisa", "analisar", "analyze", "mapa", "structure"].iter().any(|w| lower.contains(w));
    let is_test = ["test", "teste", "verify", "verificar"].iter().any(|w| lower.contains(w));
    let is_git = ["git", "commit", "push", "merge"].iter().any(|w| lower.contains(w));
    let is_create = ["cria", "criar", "create", "iniciar", "novo", "scaffold"].iter().any(|w| lower.contains(w));

    let mut steps: Vec<PlanStep> = Vec::new();

    steps.push(PlanStep {
        title: "Analisar projeto",
        tool: "project_analyze",
    });

    if is_analyze || is_git || is_test {
        steps.push(PlanStep {
            title: "Listar arquivos",
            tool: "list_files",
        });
    }

    if is_git {
        steps.push(PlanStep {
            title: "Estado do git",
            tool: "git_status",
        });
    }

    if is_test {
        steps.push(PlanStep {
            title: "Executar testes",
            tool: "run_tests",
        });
    }

    if is_create {
        steps.push(PlanStep {
            title: "Listar diretório (contexto)",
            tool: "list_files",
        });
    }

    if steps.len() == 1 {
        // Tarefa genérica: ao menos lista os arquivos para contexto
        steps.push(PlanStep {
            title: "Listar arquivos",
            tool: "list_files",
        });
    }

    steps
}
