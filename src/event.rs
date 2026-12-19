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
}


impl SshEvent {


    pub fn new(timestamp: DateTime<Utc>) -> Self {
        Self {
            timestamp: timestamp,
            username: String::from(""),
            source_ip: IpAddr::V4(Ipv4Addr::new(1, 2, 3, 4)),
            method: AuthMethod::Unknown,
            status: LoginStatus::Success
        }
    }

    pub fn set_data(&mut self, _message_log: &Vec<&str>, username: String, ip: String,  method: AuthMethod, login_status: LoginStatus)  {
        self.method = method;
        self.username = username;
        self.source_ip = ip.parse::<IpAddr>().unwrap();
        self.status = login_status;
    }

    pub fn to_format_notifier(&self) -> String {
        format!("user : {} from ip : {} with method : {:?} {:?}",self.username, self.source_ip,self.method, self.status)
    }


}