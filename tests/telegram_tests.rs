
use chrono::{TimeZone, Utc};
use ssh_watch_rs::event::{AuthMethod, LoginStatus, SshEvent};
use ssh_watch_rs::notifier::{
    format_login_notification,
    format_summary,
};
use ssh_watch_rs::stats::LoginStats;
use ssh_watch_rs::telegram::client::{
    TelegramClient,
    TelegramError,
};
use std::net::IpAddr;
use wiremock::matchers::{body_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn create_event(status: LoginStatus) -> SshEvent {
    SshEvent {
        timestamp: Utc.with_ymd_and_hms(2026, 12, 19, 10, 30, 0)
            .unwrap(),
        username: "root".to_string(),
        source_ip: "192.168.1.10".parse::<IpAddr>().unwrap(),
        method: AuthMethod::Password,
        status,
        host: "".to_string()
    }
}

// T01
#[test]
fn t01_format_successful_login_notification() {
    let event = create_event(LoginStatus::Success);

    let message = format_login_notification(&event);

    assert!(message.contains("root"));
    assert!(message.contains("192.168.1.10"));
    assert!(message.contains("Password"));
    assert!(message.contains("SUCCESS"));
}

// T02
#[test]
fn t02_format_failed_login_notification() {
    let event = create_event(LoginStatus::Failed);

    let message = format_login_notification(&event);

    assert!(message.contains("root"));
    assert!(message.contains("192.168.1.10"));
    assert!(message.contains("FAILED"));
}

// T03
#[test]
fn t03_format_summary_should_contain_correct_counters() {
    let stats = LoginStats {
        successful: 12,
        failed: 47,
    };

    let message = format_summary(&stats);

    assert!(message.contains("12"));
    assert!(message.contains("47"));
    assert!(message.contains("59"));
}

// T04
#[tokio::test]
async fn t04_telegram_api_should_accept_valid_message() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/botTEST_TOKEN/sendMessage"))
        .and(body_json(serde_json::json!({
            "chat_id": "123456789",
            "text": "SSH login notification",
            "parse_mode" : "HTML",
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(
            serde_json::json!({
                "ok": true,
                "result": {
                    "message_id": 100
                }
            })
        ))
        .mount(&server)
        .await;

    let client = TelegramClient::with_base_url(
        "TEST_TOKEN".to_string(),
        "123456789".to_string(),
        server.uri()
    );

    // TODO: Inject mock server URL into TelegramClient.
    let result = client
        .send_message("SSH login notification")
        .await;

    assert!(result.is_ok());
}

// T05
#[tokio::test]
async fn t05_telegram_api_server_error_should_return_error() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&server)
        .await;

    let client = TelegramClient::with_base_url(
        "TEST_TOKEN".to_string(),
        "123456789".to_string(),
        server.uri()
    );

    // TODO: Inject mock server URL into TelegramClient.
    let result = client.send_message("Test message").await;

    assert!(matches!(
        result,
        Err(TelegramError::RequestFailed)
    ));
}

// T06
#[tokio::test]
async fn t06_invalid_bot_token_should_return_api_error() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(401).set_body_json(
            serde_json::json!({
                "ok": false,
                "description": "Unauthorized"
            })
        ))
        .mount(&server)
        .await;

    let client = TelegramClient::with_base_url(
        "INVALID_TOKEN".to_string(),
        "123456789".to_string(),
        server.uri()
    );

    // TODO: Inject mock server URL into TelegramClient.
    let result = client.send_message("Test message").await;

    assert!(matches!(
        result,
        Err(TelegramError::ApiError)
    ));
}

// T07
#[tokio::test]
async fn t07_telegram_api_ok_false_should_return_api_error() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_json(
            serde_json::json!({
                "ok": false,
                "description": "Bad Request: chat not found"
            })
        ))
        .mount(&server)
        .await;

    let client = TelegramClient::with_base_url(
        "TEST_TOKEN".to_string(),
        "INVALID_CHAT_ID".to_string(),
        server.uri()
    );

    // TODO: Inject mock server URL into TelegramClient.
    let result = client.send_message("Test message").await;

    assert!(matches!(
        result,
        Err(TelegramError::ApiError)
    ));
}
