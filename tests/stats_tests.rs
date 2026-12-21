
use chrono::{TimeZone, Utc};
use ssh_watch_rs::event::{AuthMethod, LoginStatus, SshEvent};
use ssh_watch_rs::stats::LoginStats;
use std::net::IpAddr;

fn create_event(status: LoginStatus) -> SshEvent {
    SshEvent {
        timestamp: Utc.with_ymd_and_hms(2026, 12, 19, 10, 0, 0)
            .unwrap(),
        username: "root".to_string(),
        source_ip: "192.168.1.10".parse::<IpAddr>().unwrap(),
        method: AuthMethod::Password,
        status,
        host: "".to_string()
    }
}

#[test]
fn s01_record_one_successful_login() {
    let mut stats = LoginStats::default();

    let event = create_event(LoginStatus::Success);

    stats.record(&event);

    assert_eq!(stats.successful, 1);
    assert_eq!(stats.failed, 0);
}

#[test]
fn s02_record_one_failed_login() {
    let mut stats = LoginStats::default();

    let event = create_event(LoginStatus::Failed);

    stats.record(&event);

    assert_eq!(stats.successful, 0);
    assert_eq!(stats.failed, 1);
}

#[test]
fn s03_record_mixed_login_events() {
    let mut stats = LoginStats::default();

    stats.record(&create_event(LoginStatus::Success));
    stats.record(&create_event(LoginStatus::Failed));
    stats.record(&create_event(LoginStatus::Success));
    stats.record(&create_event(LoginStatus::Failed));
    stats.record(&create_event(LoginStatus::Failed));

    assert_eq!(stats.successful, 2);
    assert_eq!(stats.failed, 3);
    assert_eq!(stats.total(), 5);
}

#[test]
fn s04_record_one_hundred_successful_logins() {
    let mut stats = LoginStats::default();

    for _ in 0..100 {
        stats.record(&create_event(LoginStatus::Success));
    }

    assert_eq!(stats.successful, 100);
    assert_eq!(stats.failed, 0);
}

#[test]
fn s05_record_one_hundred_failed_logins() {
    let mut stats = LoginStats::default();

    for _ in 0..100 {
        stats.record(&create_event(LoginStatus::Failed));
    }

    assert_eq!(stats.successful, 0);
    assert_eq!(stats.failed, 100);
}

#[test]
fn s06_reset_statistics_should_clear_all_counters() {
    let mut stats = LoginStats::default();

    stats.record(&create_event(LoginStatus::Success));
    stats.record(&create_event(LoginStatus::Failed));

    stats.reset();

    assert_eq!(stats.successful, 0);
    assert_eq!(stats.failed, 0);
    assert_eq!(stats.total(), 0);
}

#[test]
fn s07_total_should_return_success_plus_failed() {
    let mut stats = LoginStats::default();

    stats.record(&create_event(LoginStatus::Success));
    stats.record(&create_event(LoginStatus::Success));
    stats.record(&create_event(LoginStatus::Failed));

    assert_eq!(stats.total(), 3);
}

#[test]
fn s08_default_statistics_should_be_zero() {
    let stats = LoginStats::default();

    assert_eq!(stats.successful, 0);
    assert_eq!(stats.failed, 0);
    assert_eq!(stats.total(), 0);
}

#[test]
fn s09_record_events_sequentially_should_preserve_counts() {
    let mut stats = LoginStats::default();

    for _ in 0..50 {
        stats.record(&create_event(LoginStatus::Success));
    }

    for _ in 0..75 {
        stats.record(&create_event(LoginStatus::Failed));
    }

    for _ in 0..25 {
        stats.record(&create_event(LoginStatus::Success));
    }

    assert_eq!(stats.successful, 75);
    assert_eq!(stats.failed, 75);
    assert_eq!(stats.total(), 150);
}

#[test]
fn s10_multiple_resets_should_keep_statistics_zero() {
    let mut stats = LoginStats::default();

    stats.record(&create_event(LoginStatus::Success));

    stats.reset();
    stats.reset();

    assert_eq!(stats.successful, 0);
    assert_eq!(stats.failed, 0);
    assert_eq!(stats.total(), 0);
}
