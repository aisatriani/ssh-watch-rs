use serde::Deserialize;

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
    pub journal_unit: String,
    pub summary_interval_minutes: u64,
}

pub fn load_config(_path: &str) -> Result<Config, ConfigError> {
    todo!()
}

#[derive(Debug)]
pub enum ConfigError {
    FileNotFound,
    InvalidFormat,
    ValidationError(String),
}