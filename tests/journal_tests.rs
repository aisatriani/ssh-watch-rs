
use ssh_watch_rs::journal::{
    parse_journal_entry,
    JournalError,
};

#[test]
fn j01_valid_journal_json_should_deserialize() {
    let json = r#"{
        "__REALTIME_TIMESTAMP": "1797674400000000",
        "MESSAGE": "Accepted password for root from 192.168.1.10 port 22 ssh2"
    }"#;

    let result = parse_journal_entry(json).unwrap();

    assert_eq!(
        result.message,
        "Accepted password for root from 192.168.1.10 port 22 ssh2"
    );

    assert_eq!(
        result.timestamp,
        "1797674400000000"
    );
}

#[test]
fn j02_invalid_json_should_return_error() {
    let json = r#"{"MESSAGE": "Accepted password"#;

    let result = parse_journal_entry(json);

    assert!(matches!(
        result,
        Err(JournalError::InvalidJson)
    ));
}

#[test]
fn j03_missing_message_field_should_return_error() {
    let json = r#"{
        "__REALTIME_TIMESTAMP": "1797674400000000"
    }"#;

    let result = parse_journal_entry(json);

    assert!(matches!(
        result,
        Err(JournalError::InvalidJson)
    ));
}

#[test]
fn j04_valid_timestamp_should_be_preserved() {
    let json = r#"{
        "__REALTIME_TIMESTAMP": "1797674400000000",
        "MESSAGE": "Accepted password for root from 192.168.1.10 port 22 ssh2"
    }"#;

    let result = parse_journal_entry(json).unwrap();

    assert_eq!(
        result.timestamp,
        "1797674400000000"
    );
}

#[test]
fn j05_empty_message_should_be_accepted() {
    let json = r#"{
        "__REALTIME_TIMESTAMP": "1797674400000000",
        "MESSAGE": ""
    }"#;

    let result = parse_journal_entry(json).unwrap();

    assert_eq!(result.message, "");
}

#[test]
fn j06_missing_timestamp_should_return_error() {
    let json = r#"{
        "MESSAGE": "Accepted password for root from 192.168.1.10 port 22 ssh2"
    }"#;

    let result = parse_journal_entry(json);

    assert!(matches!(
        result,
        Err(JournalError::InvalidJson)
    ));
}

#[test]
fn j07_timestamp_should_support_large_microsecond_value() {
    let json = r#"{
        "__REALTIME_TIMESTAMP": "9999999999999999",
        "MESSAGE": "Accepted password for root from 192.168.1.10 port 22 ssh2"
    }"#;

    let result = parse_journal_entry(json).unwrap();

    assert_eq!(
        result.timestamp,
        "9999999999999999"
    );
}

#[test]
fn j08_extra_json_fields_should_be_ignored() {
    let json = r#"{
        "__REALTIME_TIMESTAMP": "1797674400000000",
        "MESSAGE": "Accepted password for root from 192.168.1.10 port 22 ssh2",
        "_SYSTEMD_UNIT": "ssh.service",
        "_PID": "1234",
        "PRIORITY": "6",
        "HOSTNAME": "bengkelit"
    }"#;

    let result = parse_journal_entry(json).unwrap();

    assert_eq!(
        result.message,
        "Accepted password for root from 192.168.1.10 port 22 ssh2"
    );
}

#[test]
fn j09_empty_json_object_should_return_error() {
    let json = "{}";

    let result = parse_journal_entry(json);

    assert!(matches!(
        result,
        Err(JournalError::InvalidJson)
    ));
}

#[test]
fn j10_json_array_should_return_error() {
    let json = r#"[
        {
            "__REALTIME_TIMESTAMP": "1797674400000000",
            "MESSAGE": "Accepted password for root from 192.168.1.10 port 22 ssh2"
        }
    ]"#;

    let result = parse_journal_entry(json);

    assert!(matches!(
        result,
        Err(JournalError::InvalidJson)
    ));
}



use ssh_watch_rs::journal::{
    read_journal_with_command,
};
use tokio::sync::mpsc;

// --------------------------------------------------
// J11: Membaca dan mengirim satu baris log
// --------------------------------------------------

#[tokio::test]
async fn j11_test_read_journal_sends_log_line_to_channel() {
    let (tx, mut rx) = mpsc::channel(10);

    let output = r#"{"MESSAGE":"Accepted password for admin from 203.0.113.10 port 54321 ssh2","__REALTIME_TIMESTAMP":"1797600000000000"}"#;

    let script = format!("printf '%s\\n' '{}'", output);

    let result = read_journal_with_command(
        "sh",
        &["-c", &script],
        tx,
    )
    .await;

    assert!(result.is_ok());

    let received = rx.recv().await.unwrap();

    assert_eq!(received, output);
}

// --------------------------------------------------
// J12: Membaca beberapa baris log
// --------------------------------------------------

#[tokio::test]
async fn j12_test_read_journal_sends_multiple_log_lines() {
    let (tx, mut rx) = mpsc::channel(10);

    let first = r#"{"MESSAGE":"Accepted password for admin from 203.0.113.10 port 54321 ssh2","__REALTIME_TIMESTAMP":"1797600000000000"}"#;

    let second = r#"{"MESSAGE":"Failed password for root from 198.51.100.20 port 54321 ssh2","__REALTIME_TIMESTAMP":"1797600000000001"}"#;

    let third = r#"{"MESSAGE":"Accepted publickey for deploy from 192.0.2.30 port 54321 ssh2","__REALTIME_TIMESTAMP":"1797600000000002"}"#;

    let script = format!(
        "printf '%s\\n' '{}' '{}' '{}'",
        first, second, third
    );

    let result = read_journal_with_command(
        "sh",
        &["-c", &script],
        tx,
    )
    .await;

    assert!(result.is_ok());

    assert_eq!(rx.recv().await.unwrap(), first);
    assert_eq!(rx.recv().await.unwrap(), second);
    assert_eq!(rx.recv().await.unwrap(), third);

    assert!(rx.recv().await.is_none());
}

// --------------------------------------------------
// J13: Proses journal gagal
// --------------------------------------------------

#[tokio::test]
async fn j13_test_read_journal_returns_process_failed() {
    let (tx, _rx) = mpsc::channel(10);

    let result = read_journal_with_command(
        "sh",
        &["-c", "exit 1"],
        tx,
    )
    .await;

    assert!(matches!(
        result,
        Err(JournalError::ProcessFailed)
    ));
}

// --------------------------------------------------
// J14: Proses selesai tanpa output
// --------------------------------------------------

#[tokio::test]
async fn j14_test_read_journal_handles_empty_output() {
    let (tx, mut rx) = mpsc::channel(10);

    let result = read_journal_with_command(
        "sh",
        &["-c", "exit 0"],
        tx,
    )
    .await;

    assert!(result.is_ok());
    assert!(rx.recv().await.is_none());
}
