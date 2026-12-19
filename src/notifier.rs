use crate::event::SshEvent;
use crate::stats::LoginStats;


pub fn format_login_notification(event: &SshEvent) -> String {
    event.to_format_notifier()
}

pub fn format_summary(stats: &LoginStats) -> String {
    let jumlah = stats.successful + stats.failed;
    format!("Summary access success : {}, failed : {}. Total hit attack : {}", stats.successful, stats.failed, jumlah )
}