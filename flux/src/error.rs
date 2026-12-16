//! Erros centrais do Flux — mensagens amigáveis, sem vazar stack traces para o usuário.

use thiserror::Error;

#[derive(Error, Debug)]
pub enum FluxError {
    #[error("erro de configuração: {0}")]
    Config(String),

    #[error("erro do provedor de IA: {0}")]
    Provider(String),

    #[error("erro do terminal: {0}")]
    Terminal(String),

    #[error("permissão negada: {0}")]
    Permission(String),

    #[error("erro ao executar a ferramenta '{tool}': {message}")]
    Tool { tool: String, message: String },

    #[error("erro de sessão: {0}")]
    Session(String),

    #[error("erro de I/O: {0}")]
    Io(#[from] std::io::Error),

    #[error("falha no protocolo de IA: {0}")]
    Protocol(String),
}

pub type Result<T> = std::result::Result<T, FluxError>;

impl From<anyhow::Error> for FluxError {
    fn from(err: anyhow::Error) -> Self {
        FluxError::Protocol(err.to_string())
    }
}

impl From<toml::de::Error> for FluxError {
    fn from(err: toml::de::Error) -> Self {
        FluxError::Config(err.to_string())
    }
}

impl From<toml::ser::Error> for FluxError {
    fn from(err: toml::ser::Error) -> Self {
        FluxError::Config(err.to_string())
    }
}

impl From<serde_json::Error> for FluxError {
    fn from(err: serde_json::Error) -> Self {
        FluxError::Config(err.to_string())
    }
}

impl From<reqwest::Error> for FluxError {
    fn from(err: reqwest::Error) -> Self {
        FluxError::Provider(err.to_string())
    }
}

pub fn tool_err(tool: &str, message: impl Into<String>) -> FluxError {
    FluxError::Tool {
        tool: tool.to_string(),
        message: message.into(),
    }
}
