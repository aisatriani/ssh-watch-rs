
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
