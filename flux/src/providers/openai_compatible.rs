//! Cliente OpenAI-compatible usado pelos providers de Flux.
//!
//! Halk e Kairo (e qualquer novo modelo) podem ser servidos via um endpoint
//! compatível com o formato OpenAI `/chat/completions`. A Base URL vem da
//! configuração — NUNCA inventada ou embutida no binário.

use serde::Deserialize;

use crate::error::{FluxError, Result};
use crate::providers::{ChatRequest, Message, ModelResponse};

/// Linha da resposta do endpoint compatível com OpenAI.
#[derive(Debug, Clone, Deserialize)]
pub struct ChatCompletion {
    pub choices: Vec<Choice>,
    #[serde(default)]
    pub usage: Option<Usage>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Choice {
    pub message: Message,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Usage {
    pub total_tokens: u32,
}

/// Cliente HTTP mínimo para o endpoint do provedor.
///
/// Nada aqui é específico do modelo: basta trocar id/name/version e a URL.
pub struct OpenAiCompatibleClient {
    pub base_url: String,
    pub model: String,
    pub api_key: Option<String>,
    pub timeout_secs: u64,
}

impl OpenAiCompatibleClient {
    pub fn new(
        base_url: impl Into<String>,
        model: impl Into<String>,
        api_key: Option<String>,
        timeout_secs: u64,
    ) -> Self {
        Self {
            base_url: base_url.into(),
            model: model.into(),
            api_key,
            timeout_secs: if timeout_secs == 0 { 60 } else { timeout_secs },
        }
    }

    /// Endpoint de chat completions.
    pub fn endpoint(&self) -> String {
        format!("{}/chat/completions", self.base_url.trim_end_matches('/'))
    }

    /// Monta o corpo da requisição no formato OpenAI.
    pub fn build_body(req: &ChatRequest) -> serde_json::Value {
        let mut messages = Vec::with_capacity(req.messages.len() + 1);
        if let Some(sys) = &req.system {
            if !sys.trim().is_empty() {
                messages.push(serde_json::json!({
                    "role": "system",
                    "content": sys,
                }));
            }
        }
        for m in &req.messages {
            messages.push(serde_json::json!({
                "role": m.role,
                "content": m.content,
            }));
        }
        serde_json::json!({
            "model": req.model,
            "messages": messages,
            "temperature": req.temperature,
        })
    }

    /// Envia ao endpoint e converte a resposta no `ModelResponse` comum.
    pub async fn send(&self, request: &ChatRequest) -> Result<ModelResponse> {
        if self.base_url.trim().is_empty() {
            return Err(FluxError::Provider(
                "base_url não configurado — edite ~/.flux/config.toml (veja flux/README.md)".into(),
            ));
        }

        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(self.timeout_secs))
            .build()
            .map_err(|e| FluxError::Provider(e.to_string()))?;

        let mut req = client.post(self.endpoint()).json(&Self::build_body(request));
        if let Some(key) = self.api_key.as_ref().filter(|k| !k.trim().is_empty()) {
            req = req.bearer_auth(key);
        }

        let resp = req.send().await.map_err(|e| FluxError::Provider(e.to_string()))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            return Err(FluxError::Provider(format!(
                "erro do endpoint ({status}): {}",
                body.chars().take(400).collect::<String>()
            )));
        }

        let parsed: ChatCompletion = resp
            .json()
            .await
            .map_err(|e| FluxError::Provider(format!("resposta inválida do endpoint: {e}")))?;

        let text = parsed
            .choices
            .first()
            .map(|c| c.message.content.clone())
            .unwrap_or_default();

        Ok(ModelResponse {
            text,
            model: self.model.clone(),
            usage_tokens: parsed.usage.as_ref().map(|u| u.total_tokens),
        })
    }
}
