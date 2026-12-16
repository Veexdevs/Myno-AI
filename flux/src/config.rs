//! Configuração do Flux — persiste em ~/.flux/config.toml.
//!
//! Regras importantes:
//! - A chave de API NUNCA é gravada no arquivo, a menos que o usuário a cole
//!   explicitamente (em `.flux/secrets.toml` com permissões 600);
//!   na prática, o caminho recomendado é via variável de ambiente (`api_key_env`).
//! - Base URLs vêm da configuração, nunca hardcoded no binário.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{FluxError, Result};

/// Seção [provider.<id>] do arquivo de configuração.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    /// Endereço base da API do modelo (ex.: "https://.../v1"). Vazio = não configurado.
    #[serde(default)]
    pub base_url: String,

    /// Variável de ambiente onde a chave de API vive (nunca salva no arquivo).
    #[serde(default)]
    pub api_key_env: Option<String>,

    /// Timeout de requisição, em segundos.
    #[serde(default = "default_timeout")]
    pub timeout_secs: u64,

    /// Modelo do provedor (ex.: "halk", "kairo", variações).
    #[serde(default)]
    pub model: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Modelo padrão: "halk" ou "kairo" (id do provedor no [plugins/providers]).
    #[serde(default = "default_model")]
    pub model: String,

    /// Se true, operações de escrita/deleção não pedem confirmação (NÃO destrutivo default).
    #[serde(default)]
    pub auto_approve: bool,

    /// Máximo de etapas do agente por tarefa.
    #[serde(default = "default_max_steps")]
    pub max_steps: usize,

    /// Pasta de trabalho padrão (se vazia, usa o diretório atual do processo).
    #[serde(default)]
    pub workdir: Option<String>,

    /// Provedores ativos, chave = id (ex.: "halk", "kairo").
    #[serde(default)]
    pub providers: std::collections::HashMap<String, ProviderConfig>,
}

fn default_model() -> String {
    "kairo".to_string()
}

fn default_timeout() -> u64 {
    60
}

fn default_max_steps() -> usize {
    12
}

impl Default for Config {
    fn default() -> Self {
        Self {
            model: default_model(),
            auto_approve: false,
            max_steps: default_max_steps(),
            workdir: None,
            providers: std::collections::HashMap::new(),
        }
    }
}

impl Config {
    /// Pasta do Flux: ~/.flux (ou %APPDATA%/Flux no Windows via dirs).
    pub fn home_dir() -> Result<PathBuf> {
        let dirs = dirs::home_dir().ok_or_else(|| {
            FluxError::Config("não foi possível localizar a pasta home do usuário".into())
        })?;
        Ok(dirs.join(".flux"))
    }

    pub fn config_path() -> Result<PathBuf> {
        Ok(Self::home_dir()?.join("config.toml"))
    }

    pub fn sessions_dir() -> Result<PathBuf> {
        Ok(Self::home_dir()?.join("sessions"))
    }

    pub fn load() -> Result<Self> {
        let path = Self::config_path()?;
        if !path.exists() {
            return Ok(Self::default());
        }
        let content = fs::read_to_string(&path)?;
        let cfg: Config = toml::from_str(&content)?;
        Ok(cfg)
    }

    /// Salva a configuração com o campo de API key filtrado (nunca persistido).
    pub fn save(&self) -> Result<PathBuf> {
        let path = Self::config_path()?;
        let home = Self::home_dir()?;
        fs::create_dir_all(&home)?;
        let body = toml::to_string_pretty(self)?;
        fs::write(&path, body)?;
        Self::harden_perms(&path);
        Ok(path)
    }

    /// Permissões do arquivo de configuração: 600 no Unix.
    fn harden_perms(path: &Path) {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
        }
    }

    /// Lê a chave de API: env var do provider configurado ou padrão FLUX_API_KEY.
    pub fn api_key_for(&self, provider_id: &str) -> Option<String> {
        let prov = self.providers.get(provider_id);
        let env_name = prov
            .and_then(|p| p.api_key_env.clone())
            .unwrap_or_else(|| "FLUX_API_KEY".to_string());
        std::env::var(&env_name).ok().filter(|v| !v.trim().is_empty())
    }

    /// Configura um provedor a partir de CLI flags (não persiste).
    /// Isso é usado quando o usuário passa --base-url e --model via comando.
    #[allow(dead_code)]
    pub fn apply_overrides(&mut self, model: Option<String>) {
        if let Some(m) = model {
            self.model = m;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_model_is_kairo() {
        let cfg = Config::default();
        assert_eq!(cfg.model, "kairo");
    }

    #[test]
    fn provider_defaults() {
        let cfg = Config::default();
        assert!(cfg.providers.is_empty());
        assert!(!cfg.auto_approve);
    }
}
