//! Contexto de execução do agente — o que ficou feito, o que faltou, arquivos tocados.
//!
//! Passa por todas as etapas; ao final, vira o relatório da tarefa.

/// Contexto mutável passada por etapas.
#[derive(Debug, Clone, Default)]
pub struct AgentContext {
    /// Arquivos criados/modificados/excluídos (paths relativos).
    pub files_touched: Vec<String>,
    ///Achados (resumos textuais das etapas).
    pub findings: Vec<String>,
    /// Erros acumulados (nunca abortam o plano inteiro).
    pub errors: Vec<String>,
    /// Etapas concluídas com sucesso.
    pub steps_done: usize,
}

impl AgentContext {
    pub fn note(&mut self, step: &str, summary: &str) {
        self.findings.push(format!("{step} — {summary}"));
    }

    pub fn error_note(&mut self, step: &str, error: &str) {
        self.errors.push(format!("{step} — {error}"));
    }

    pub fn record_files<I, S>(&mut self, files: I)
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        for f in files {
            let s = f.into();
            if !self.files_touched.contains(&s) {
                self.files_touched.push(s);
            }
        }
    }

    pub fn mark_done(&mut self) {
        self.steps_done += 1;
    }

    pub fn is_clean(&self) -> bool {
        self.errors.is_empty()
    }
}
