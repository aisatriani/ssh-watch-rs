
use ssh_watch_rs::config::{
    load_config,
    ConfigError,
};
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

fn create_temp_config(content: &str) -> String {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();

    let path = std::env::temp_dir()
        .join(format!("ssh-watch-test-{timestamp}.toml"));

    fs::write(&path, content).unwrap();

    path.to_string_lossy().to_string()
}

fn valid_config() -> &'static str {
    r#"
[telegram]
bot_token = "123456:TEST_TOKEN"
chat_id = "123456789"

[ssh]
host = "demo-host"
journal_unit = "ssh"
summary_interval_minutes = 60
"#
}

// C01
#[test]
fn c01_valid_toml_should_load_successfully() {
    let path = create_temp_config(valid_config());

    let result = load_config(&path);

    assert!(result.is_ok());

    let config = result.unwrap();

    assert_eq!(config.telegram.bot_token, "123456:TEST_TOKEN");
    assert_eq!(config.telegram.chat_id, "123456789");
    assert_eq!(config.ssh.journal_unit, "ssh");
    assert_eq!(config.ssh.summary_interval_minutes, 60);

    fs::remove_file(path).unwrap();
}

// C02
#[test]
fn c02_missing_file_should_return_file_not_found() {
    let path = "/tmp/ssh-watch-config-that-does-not-exist.toml";

    let result = load_config(path);

    assert!(matches!(
        result,
        Err(ConfigError::FileNotFound)
    ));
}

// C03
#[test]
fn c03_invalid_toml_should_return_invalid_format() {
    let content = r#"
[telegram
bot_token = "TEST"
"#;

    let path = create_temp_config(content);

    let result = load_config(&path);

    assert!(matches!(
        result,
        Err(ConfigError::InvalidFormat)
    ));

    fs::remove_file(path).unwrap();
}

// C04
#[test]
fn c04_empty_telegram_token_should_be_rejected() {
    let content = r#"
[telegram]
bot_token = ""
chat_id = "123456789"

[ssh]
host = "demo-host"
journal_unit = "ssh"
summary_interval_minutes = 60
"#;

    let path = create_temp_config(content);

    let result = load_config(&path);

    assert!(matches!(
        result,
        Err(ConfigError::ValidationError(_))
    ));

    fs::remove_file(path).unwrap();
}

// C05
#[test]
fn c05_sixty_minute_interval_should_be_accepted() {
    let path = create_temp_config(valid_config());

    let result = load_config(&path).unwrap();

    assert_eq!(result.ssh.summary_interval_minutes, 60);

    fs::remove_file(path).unwrap();
}

// C06
#[test]
fn c06_zero_minute_interval_should_be_rejected() {
    let content = r#"
[telegram]
bot_token = "123456:TEST_TOKEN"
chat_id = "123456789"

[ssh]
host = "demo-host"
journal_unit = "ssh"
summary_interval_minutes = 0
"#;

    let path = create_temp_config(content);

    let result = load_config(&path);

    assert!(matches!(
        result,
        Err(ConfigError::ValidationError(_))
    ));

    fs::remove_file(path).unwrap();
}

// C07
#[test]
fn c07_empty_chat_id_should_be_rejected() {
    let content = r#"
[telegram]
bot_token = "123456:TEST_TOKEN"
chat_id = ""

[ssh]
host = "demo-host"
journal_unit = "ssh"
summary_interval_minutes = 60
"#;

    let path = create_temp_config(content);

    let result = load_config(&path);

    assert!(matches!(
        result,
        Err(ConfigError::ValidationError(_))
    ));

    fs::remove_file(path).unwrap();
}

// C08
#[test]
fn c08_empty_journal_unit_should_be_rejected() {
    let content = r#"
[telegram]
bot_token = "123456:TEST_TOKEN"
chat_id = "123456789"

[ssh]
host = "demo-host"
journal_unit = ""
summary_interval_minutes = 60
"#;

    let path = create_temp_config(content);

    let result = load_config(&path);

    assert!(matches!(
        result,
        Err(ConfigError::ValidationError(_))
    ));

    fs::remove_file(path).unwrap();
}

// C09
#[test]
fn c09_missing_required_field_should_return_error() {
    let content = r#"
[telegram]
bot_token = "123456:TEST_TOKEN"

[ssh]
host = "demo-host"
journal_unit = "ssh"
summary_interval_minutes = 60
"#;

    let path = create_temp_config(content);

    let result = load_config(&path);

    assert!(matches!(
        result,
        Err(ConfigError::InvalidFormat)
    ));

    fs::remove_file(path).unwrap();
}

// C10
#[test]
fn c10_custom_journal_unit_should_be_accepted() {
    let content = r#"
[telegram]
bot_token = "123456:TEST_TOKEN"
chat_id = "123456789"

[ssh]
host = "demo-host"
journal_unit = "sshd"
summary_interval_minutes = 30
"#;

    let path = create_temp_config(content);

    let result = load_config(&path).unwrap();

    assert_eq!(result.ssh.journal_unit, "sshd");
    assert_eq!(result.ssh.summary_interval_minutes, 30);

    fs::remove_file(path).unwrap();
}
