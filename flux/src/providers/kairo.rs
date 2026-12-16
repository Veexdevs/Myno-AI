//! Kairo — modelo principal/profundo da Myno AI.
//!
//! Mesmo protocolo de integração que os demais providers (OpenAI-compatible).
//! Não inventa endpoints: base_url/api_key vêm da configuração do usuário.

use async_trait::async_trait;

use crate::error::Result;
use crate::providers::openai_compatible::OpenAiCompatibleClient;
use crate::providers::{ChatRequest, Message, ModelProvider, ModelResponse};

/// Provider do Kairo — pensamento profundo e planejamento multi-etapa.
pub struct KairoProvider {
    pub base_url: String,
    pub model: String,
    pub api_key: Option<String>,
    pub timeout_secs: u64,
}

impl KairoProvider {
    pub fn new() -> Self {
        Self {
            base_url: String::new(),
            model: "kairo".to_string(),
            api_key: None,
            timeout_secs: 60,
        }
    }

    pub fn configured(base_url: &str, model: &str, api_key: Option<String>, timeout_secs: u64) -> Self {
        Self {
            base_url: base_url.to_string(),
            model: if model.trim().is_empty() { "kairo".to_string() } else { model.to_string() },
            api_key,
            timeout_secs,
        }
    }
}

impl Default for KairoProvider {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ModelProvider for KairoProvider {
    fn id(&self) -> &'static str {
        "kairo"
    }

    fn name(&self) -> &'static str {
        "Kairo"
    }

    fn version(&self) -> &'static str {
        "1.0"
    }

    async fn chat(&self, request: &ChatRequest) -> Result<ModelResponse> {
        let client = OpenAiCompatibleClient::new(
            self.base_url.clone(),
            self.model.clone(),
            self.api_key.clone(),
            self.timeout_secs,
        );
        client.send(request).await
    }
}

/// Mensagem helper para o comando principal.
#[allow(dead_code)]
pub fn kairo_system_prompt(extra: &str) -> Message {
    Message {
        role: "system".to_string(),
        content: if extra.trim().is_empty() {
            "Você é o Flux, um agente de programação para terminal. Planeje em etapas, verifique resultados e peça autorização antes de ações destrutivas.".to_string()
        } else {
            format!("Você é o Flux, um agente de programação para terminal. Planeje em etapas, verifique resultados e peça autorização antes de ações destrutivas.\n\n{extra}")
        },
    }
}
