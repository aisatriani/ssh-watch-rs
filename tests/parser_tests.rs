
use chrono::{TimeZone, Utc};
use ssh_watch_rs::config::{Config, SshConfig, TelegramConfig};
use ssh_watch_rs::event::{AuthMethod, LoginStatus};
use ssh_watch_rs::parser::{parse_ssh_log, ParseError};
use std::net::IpAddr;

    fn timestamp() -> chrono::DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 19, 10, 0, 0)
            .unwrap()
    }

    fn get_config() -> Config {
        let cfg = Config {telegram : TelegramConfig { bot_token: "".to_string(), chat_id: "".to_string() }, ssh: SshConfig{journal_unit:"".to_string(), host: "".to_string(),summary_interval_minutes: 60}};
        return cfg;
    }

#[test]
fn p01_accepted_password_should_return_success() {
    let log = "Accepted password for root from 192.168.1.10 port 22 ssh2";

    let result = parse_ssh_log(timestamp(), log,&get_config()).unwrap().unwrap();

    assert_eq!(result.username, "root");
    assert_eq!(
        result.source_ip,
        "192.168.1.10".parse::<IpAddr>().unwrap()
    );
    assert_eq!(result.method, AuthMethod::Password);
    assert_eq!(result.status, LoginStatus::Success);
}

#[test]
fn p02_accepted_publickey_should_return_success() {
    let log = "Accepted publickey for admin from 192.168.1.20 port 22 ssh2";

    let result = parse_ssh_log(timestamp(), log, &get_config()).unwrap().unwrap();

    assert_eq!(result.username, "admin");
    assert_eq!(
        result.source_ip,
        "192.168.1.20".parse::<IpAddr>().unwrap()
    );
    assert_eq!(result.method, AuthMethod::PublicKey);
    assert_eq!(result.status, LoginStatus::Success);
}

#[test]
fn p03_failed_password_should_return_failed() {
    let log = "Failed password for root from 192.168.1.30 port 22 ssh2";

    let result = parse_ssh_log(timestamp(), log, &get_config()).unwrap().unwrap();

    assert_eq!(result.username, "root");
    assert_eq!(result.status, LoginStatus::Failed);
    assert_eq!(result.method, AuthMethod::Password);
}

#[test]
fn p04_failed_password_for_invalid_user_should_return_failed() {
    let log = "Failed password for invalid user hacker from 192.168.1.40 port 22 ssh2";

    let result = parse_ssh_log(timestamp(), log, &get_config()).unwrap().unwrap();

    assert_eq!(result.username, "hacker");
    assert_eq!(
        result.source_ip,
        "192.168.1.40".parse::<IpAddr>().unwrap()
    );
    assert_eq!(result.status, LoginStatus::Failed);
    assert_eq!(result.method, AuthMethod::Password);
}

#[test]
fn p05_non_ssh_authentication_log_should_return_none() {
    let log = "Server listening on 0.0.0.0 port 22.";

    let result = parse_ssh_log(timestamp(), log, &get_config()).unwrap();

    assert!(result.is_none());
}

#[test]
fn p06_invalid_ip_address_should_return_error() {
    let log = "Accepted password for root from invalid-ip port 22 ssh2";

    let result = parse_ssh_log(timestamp(), log, &get_config());

    assert_eq!(result, Err(ParseError::InvalidIpAddress));
}

#[test]
fn p07_username_with_special_characters_should_be_parsed() {
    let log = "Accepted password for user_test-01 from 192.168.1.50 port 22 ssh2";

    let result = parse_ssh_log(timestamp(), log, &get_config()).unwrap().unwrap();

    assert_eq!(result.username, "user_test-01");
}

#[test]
fn p08_empty_log_should_return_none() {
    let log = "";

    let result = parse_ssh_log(timestamp(), log,&get_config()).unwrap();

    assert!(result.is_none());
}

#[test]
fn p09_unknown_authentication_format_should_return_none() {
    let log = "Authentication failure from 192.168.1.60 port 22";

    let result = parse_ssh_log(timestamp(), log, &get_config()).unwrap();

    assert!(result.is_none());
}

#[test]
fn p10_ipv6_address_should_be_supported() {
    let log = "Accepted password for root from 2001:db8::1 port 22 ssh2";

    let result = parse_ssh_log(timestamp(), log, &get_config()).unwrap().unwrap();

    assert_eq!(
        result.source_ip,
        "2001:db8::1".parse::<IpAddr>().unwrap()
    );
}

#[test]
fn p11_failed_publickey_should_return_failed() {
    let log = "Failed publickey for admin from 192.168.1.70 port 22 ssh2";

    let result = parse_ssh_log(timestamp(), log, &get_config()).unwrap().unwrap();

    assert_eq!(result.username, "admin");
    assert_eq!(result.method, AuthMethod::PublicKey);
    assert_eq!(result.status, LoginStatus::Failed);
}

#[test]
fn p12_timestamp_should_be_preserved() {
    let expected = timestamp();

    let log = "Accepted password for root from 192.168.1.10 port 22 ssh2";

    let result = parse_ssh_log(expected, log, &get_config()).unwrap().unwrap();

    assert_eq!(result.timestamp, expected);
}
