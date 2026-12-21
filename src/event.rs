use chrono::{DateTime, Utc};
use std::{net::{IpAddr, Ipv4Addr}};

// use crate::parser::ParseError;

#[derive(Debug, Clone, PartialEq)]
pub enum LoginStatus {
    Success,
    Failed,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AuthMethod {
    Password,
    PublicKey,
    Unknown,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SshEvent {
    pub timestamp: DateTime<Utc>,
    pub username: String,
    pub source_ip: IpAddr,
    pub method: AuthMethod,
    pub status: LoginStatus,
    pub host: String
}


impl SshEvent {


    pub fn new(timestamp: DateTime<Utc>) -> Self {
        Self {
            timestamp: timestamp,
            username: String::from(""),
            source_ip: IpAddr::V4(Ipv4Addr::new(1, 2, 3, 4)),
            method: AuthMethod::Unknown,
            status: LoginStatus::Success,
            host: String::from("")
        }
    }

    pub fn set_data(&mut self, _message_log: &Vec<&str>, username: String, ip: String,  method: AuthMethod, login_status: LoginStatus, host: String)  {
        self.method = method;
        self.username = username;
        self.source_ip = ip.parse::<IpAddr>().unwrap();
        self.status = login_status;
        self.host = host;
    }

    pub fn to_format_notifier(&self) -> String {
        let (status, title, emoji) = match self.status {
            LoginStatus::Success => (
                "SUCCESS",
                "SSH Login Berhasil",
                "🟢",
            ),
            LoginStatus::Failed => (
                "FAILED",
                "SSH Login Gagal",
                "🔴",
            ),
        };

        let method = match self.method {
            AuthMethod::Password => "Password",
            AuthMethod::PublicKey => "Public Key",
            AuthMethod::Unknown => "Unknown",
        };

        format!(
            "{emoji} <b>SSH LOGIN {status}</b>\n\
            \n\
            <b>{title}</b>\n\
            ━━━━━━━━━━━━━━━\n\
            🏠 <b>Host:</b> <code>{}</code>\n\
            👤 <b>Username:</b> <code>{}</code>\n\
            🌐 <b>Source IP:</b> <code>{}</code>\n\
            🔑 <b>Auth Method:</b> {}\n\
            🕒 <b>Timestamp:</b> {}\n\
            \n\
            <i>SSH Watch • Server Security Monitor</i>",
            self.host,
            self.username,
            self.source_ip,
            method,
            self.timestamp.format("%Y-%m-%d %H:%M:%S UTC"),
        )
    }


}