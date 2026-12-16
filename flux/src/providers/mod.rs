//! Camada de providers — trocar de modelo NUNCA exige reescrever o núcleo do agente.
//!
//! Cada modelo (Halk, Kairo, ...) é um provider implementando `ModelProvider`.
//! O agente pergunta ao registry pelo id escolhido na configuração e usa a
//! implementação — sem conhecer detalhes de HTTP, protocolo ou modelo.
//!
//! Nenhum endpoint ou chave de API é inventado neste arquivo: o `base_url` vem
//! sempre da configuração do usuário (arquivo ou variáveis de ambiente).

pub mod halk;
pub mod kairo;
mod openai_compatible;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::error::{FluxError, Result};

/// Uma mensagem da conversa.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: String, // "user" | "assistant" | "system"
    pub content: String,
}

/// Resposta retornada pelo provider.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelResponse {
    pub text: String,
    pub model: String,
    /// Tokens usados (se o provider reportar).
    pub usage_tokens: Option<u32>,
}

/// Requisição para um modelo.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<Message>,
    pub system: Option<String>,
    /// Temperatura de amostragem (0.0 a 2.0).
    pub temperature: f32,
}

/// Contrato de um provedor de modelo.
///
/// Implementações podem ser trocadas/estendidas sem tocar o núcleo do agente:
/// adicionar um novo modelo = adicionar um struct + uma entrada no registry.
#[async_trait]
pub trait ModelProvider: Send + Sync {
    /// Id estável usado na configuração (ex.: "halk", "kairo").
    fn id(&self) -> &'static str;

    /// Nome legível exibido ao usuário.
    fn name(&self) -> &'static str;

    /// Versão reportada (para exibição, não muda o protocolo).
    fn version(&self) -> &'static str;

    /// Envia uma conversa ao modelo e retorna texto.
    ///
    /// Erros (configuração ausente, rede, HTTP) são reportados via FluxError.
    async fn chat(&self, request: &ChatRequest) -> Result<ModelResponse>;
}

/// Registro de providers conhecidos — id → factory.
///
/// O núcleo do agente faz: `providers::from_id(id)` — nunca conhece a
/// implementação concreta. Para adicionar "Velora" ou "Solace" no futuro,
/// basta registrar aqui.
pub fn from_id(id: &str) -> Option<Box<dyn ModelProvider>> {
    match id {
        "halk" => Some(Box::new(halk::HalkProvider::new())),
        "kairo" => Some(Box::new(kairo::KairoProvider::new())),
        _ => None,
    }
}

/// Resolve o provider a partir da configuração do usuário.
///
/// Trocar de modelo = trocar `Config.model` (ou `--model`). Nenhuma linha do
/// núcleo do agente muda. Quando o provedor não está configurado
/// (base_url/api_key ausentes), ainda retorna o provider — a chamada a
/// `chat()` reportará erro claro.
pub fn resolve(
    id: &str,
    cfg: &crate::config::Config,
) -> Option<Box<dyn ModelProvider>> {
    let prov = cfg.providers.get(id);
    let base_url = prov.map(|p| p.base_url.clone()).unwrap_or_default();
    let model = prov.and_then(|p| p.model.clone()).filter(|m| !m.trim().is_empty()).unwrap_or_else(|| id.to_string());
    let api_key = cfg.api_key_for(id);
    let timeout = prov.map(|p| p.timeout_secs).unwrap_or(60);
    match id {
        "halk" => Some(Box::new(halk::HalkProvider::configured(
            &base_url, &model, api_key, timeout,
        ))),
        "kairo" => Some(Box::new(kairo::KairoProvider::configured(
            &base_url, &model, api_key, timeout,
        ))),
        _ => None,
    }
}

/// Lista os providers registrados com id + nome.
#[allow(dead_code)]
pub fn registered() -> Vec<(&'static str, &'static str, &'static str)> {
    vec![
        ("halk", "Halk", "1.0"),
        ("kairo", "Kairo", "1.0"),
    ]
}

/// Verifica se o id é conhecido.
#[allow(dead_code)]
pub fn is_known(id: &str) -> bool {
    registered().iter().any(|(i, _, _)| *i == id)
}

/// Extrai as mensagens do `ChatRequest` — helper compartilhado.
#[allow(dead_code)]
pub fn messages_of(req: &ChatRequest) -> Vec<serde_json::Value> {
    let mut out = Vec::with_capacity(req.messages.len() + 1);
    if let Some(sys) = &req.system {
        if !sys.trim().is_empty() {
            out.push(serde_json::json!({ "role": "system", "content": sys }));
        }
    }
    for m in &req.messages {
        out.push(serde_json::json!({ "role": m.role, "content": m.content }));
    }
    out
}

/// Cria uma mensagem do assistente a partir de um texto.
#[allow(dead_code)]
pub fn assistant_message(text: impl Into<String>) -> Message {
    Message {
        role: "assistant".to_string(),
        content: text.into(),
    }
}

/// Helper: provider sem API configurada — resposta honesta (nunca inventada).
#[allow(dead_code)]
pub fn not_configured(id: &str, base_url: &str) -> FluxError {
    if base_url.trim().is_empty() {
        FluxError::Provider(format!(
            "o provedor '{id}' não está configurado (base_url ausente no arquivo de config). \
             Crie/cole a chave em ~/.flux/config.toml (veja flux/README.md) para habilitar o agente."
        ))
    } else {
        FluxError::Provider(format!(
            "o provedor '{id}' não está configurado (API key ausente ou inválida)."
        ))
    }
}
