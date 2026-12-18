use std::net::{IpAddr, Ipv4Addr};

use crate::event::{AuthMethod, LoginStatus, SshEvent};
use chrono::{DateTime, Utc};

pub fn parse_ssh_log(
    timestamp: DateTime<Utc>,
    message: &str,
) -> Result<Option<SshEvent>, ParseError> {


    if !message.contains("ssh2") {
        return Ok(None);
    }

    match message {
        x if x.starts_with("Accepted password") => {
            let access_log: Vec<&str> = message.split(' ').collect();
            let mut ssh_event = SshEvent::new(timestamp);
            if !access_log[5].parse::<IpAddr>().is_ok() {
                return Err(ParseError::InvalidIpAddress);
            }
            ssh_event.setData(&access_log, access_log[3].to_string(), access_log[5].to_string(),AuthMethod::Password, LoginStatus::Success);
            Ok(Some(ssh_event))
        },
        x if x.starts_with("Accepted publickey") => {
            let access_log: Vec<&str> = message.split(' ').collect();

             if !access_log[5].parse::<IpAddr>().is_ok() {
                return Err(ParseError::InvalidIpAddress);
            }

            let mut ssh_event = SshEvent::new(timestamp);
            ssh_event.setData(&access_log, access_log[3].to_string(), access_log[5].to_string(),AuthMethod::PublicKey, LoginStatus::Success);
            Ok(Some(ssh_event))
        },
        x if x.starts_with("Failed password for invalid") => {
            let access_log: Vec<&str> = message.split(' ').collect();
             if !access_log[7].parse::<IpAddr>().is_ok() {
                return Err(ParseError::InvalidIpAddress);
            }
            let mut ssh_event = SshEvent::new(timestamp);
            ssh_event.setData(&access_log, access_log[5].to_string(), access_log[7].to_string(),AuthMethod::Password, LoginStatus::Failed);
            Ok(Some(ssh_event))
        },
        x if x.starts_with("Failed password") => {
            let access_log: Vec<&str> = message.split(' ').collect();

             if !access_log[5].parse::<IpAddr>().is_ok() {
                return Err(ParseError::InvalidIpAddress);
            }

            let mut ssh_event = SshEvent::new(timestamp);
            ssh_event.setData(&access_log, access_log[3].to_string(), access_log[5].to_string(),AuthMethod::Password, LoginStatus::Failed);
            Ok(Some(ssh_event))
        },
        x if x.starts_with("Failed publickey") => {
            let access_log: Vec<&str> = message.split(' ').collect();
             if !access_log[5].parse::<IpAddr>().is_ok() {
                return Err(ParseError::InvalidIpAddress);
            }
            let mut ssh_event = SshEvent::new(timestamp);
            ssh_event.setData(&access_log, access_log[3].to_string(), access_log[5].to_string(),AuthMethod::PublicKey, LoginStatus::Failed);
            Ok(Some(ssh_event))
        },
        _ => Err(ParseError::InvalidLogFormat)
    }


}

#[derive(Debug, PartialEq)]
pub enum ParseError {
    InvalidLogFormat,
    InvalidIpAddress,
    InvalidTimestamp,
}