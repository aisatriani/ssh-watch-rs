use serde::Deserialize;
use std::{fs, str::Utf8Error};
use thiserror::Error;


#[derive(Debug, Deserialize)]
pub struct Config {
    pub telegram: TelegramConfig,
    pub ssh: SshConfig,
}

#[derive(Debug, Deserialize)]
pub struct TelegramConfig {
    pub bot_token: String,
    pub chat_id: String,
}

#[derive(Debug, Deserialize)]
pub struct SshConfig {
    pub host: String,
    pub journal_unit: String,
    pub summary_interval_minutes: u64,
}

pub fn load_config(path: &str) -> Result<Config, ConfigError> {
    let content = match fs::read(path) {
        Ok(r) => r,
        Err(_) => return Err(ConfigError::FileNotFound),
    };
    let teks: &str = std::str::from_utf8(&content)?;

    let config: Config = match toml::from_str(&teks) {
        Ok(r) => r,
        Err(_) => return Err(ConfigError::InvalidFormat),
    };

    if config.telegram.bot_token.is_empty() || config.telegram.chat_id.is_empty() || config.ssh.journal_unit.is_empty() {
        return Err(ConfigError::ValidationError(String::from("Validation error: telegram config value can`t be empty")));
    }

    if config.ssh.summary_interval_minutes < 1 || config.ssh.host.is_empty() {
        return Err(ConfigError::ValidationError(String::from("Validation error: ssh config value can`t be empty")));
    }

    Ok(config)
    
}

#[derive(Debug, Error)]
pub enum ConfigError {
     #[error("file error: {0}")]
     FileError(#[from] std::io::Error),
     #[error("file error: {0}")]
     UtfError(#[from] Utf8Error),
     #[error("file not found error")]
    FileNotFound,
    #[error("invalid format")]
    InvalidFormat,
    #[error("validation error")]
    ValidationError(String),
}