//! Estado de sessão do Flux — histórico, contexto e arquivos tocados.
//!
//! Sessões persistem em ~/.flux/sessions/<id>.json (JSON), preservando o
//! contexto entre comandos (ex.: `flux run "..."` seguida de `flux chat`).
//! O modelo de contexto é simples: o agente mantém as últimas N mensagens
//! e a lista de arquivos tocados.

use std::fs;
use std::io::Write;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::error::{FluxError, Result};

/// Uma mensagem salva na sessão.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionMessage {
    pub role: String,
    pub content: String,
}

/// Sessão persistida em disco.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub task: String,
    pub started_at_unix: u64,
    pub messages: Vec<SessionMessage>,
    pub files_touched: Vec<String>,
    pub steps_completed: usize,
    pub model: String,
}

impl Session {
    pub fn new(task: &str, model: &str) -> Self {
        let started = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        Self {
            id: format!("{started}-{}", std::process::id()),
            task: task.to_string(),
            started_at_unix: started,
            messages: Vec::new(),
            files_touched: Vec::new(),
            steps_completed: 0,
            model: model.to_string(),
        }
    }

    pub fn push(&mut self, role: &str, content: &str) {
        self.messages.push(SessionMessage {
            role: role.to_string(),
            content: content.to_string(),
        });
        // Limitar o histórico salvo: mantém as últimas 40 mensagens
        const MAX_KEPT: usize = 40;
        if self.messages.len() > MAX_KEPT {
            let drop = self.messages.len() - MAX_KEPT;
            self.messages.drain(0..drop);
        }
    }

    pub fn remember_file(&mut self, path: &str) {
        if !self.files_touched.contains(&path.to_string()) {
            self.files_touched.push(path.to_string());
        }
    }
}

/// Pasta das sessões.
fn sessions_dir() -> Result<PathBuf> {
    let home = crate::config::Config::home_dir()?;
    let dir = home.join("sessions");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Salva a sessão em disco.
pub fn save(session: &Session) -> Result<PathBuf> {
    let dir = sessions_dir()?;
    let path = dir.join(format!("{}.json", session.id));
    let body = serde_json::to_string_pretty(session)?;
    let mut f = fs::File::create(&path)?;
    f.write_all(body.as_bytes())?;
    Ok(path)
}

/// Carrega uma sessão por id (de ~/.flux/sessions/).
pub fn load(id: &str) -> Result<Session> {
    let dir = sessions_dir()?;
    let path = dir.join(format!("{id}.json"));
    if !path.exists() {
        return Err(FluxError::Session(format!("sessão não encontrada: {id}")));
    }
    let body = fs::read_to_string(path)?;
    let session: Session = serde_json::from_str(&body)?;
    Ok(session)
}

/// Lista as sessões salvas (mais recentes primeiro).
pub fn list() -> Result<Vec<Session>> {
    let dir = sessions_dir()?;
    let mut out = Vec::new();
    for entry in fs::read_dir(&dir)?.flatten() {
        let path = entry.path();
        if path.extension().map(|e| e == "json").unwrap_or(false) {
            if let Ok(body) = fs::read_to_string(&path) {
                if let Ok(session) = serde_json::from_str::<Session>(&body) {
                    out.push(session);
                }
            }
        }
    }
    out.sort_by(|a, b| b.started_at_unix.cmp(&a.started_at_unix));
    Ok(out)
}

/// Remove uma sessão (com confirmação interna da CLI).
pub fn remove(id: &str) -> Result<()> {
    let dir = sessions_dir()?;
    let path = dir.join(format!("{id}.json"));
    if path.exists() {
        fs::remove_file(path)?;
    }
    Ok(())
}

impl Session {
    /// Exibe resumo para toasts/retornos ao usuário.
    pub fn summary(&self) -> String {
        format!(
            "sessão {} · {} etapa(s) · {} mensagens · {} arquivo(s)",
            self.id,
            self.steps_completed,
            self.messages.len(),
            self.files_touched.len()
        )
    }
}
