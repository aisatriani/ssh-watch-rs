use std::collections::HashMap;

use reqwest::{Client};
use serde_json::{Value};

pub struct TelegramClient {
    token: String,
    chat_id: String,
    base_url: String,
    client: Client
}

impl TelegramClient {
    pub fn new(token: String, chat_id: String) -> Self {
        Self { token: token, chat_id, base_url: String::from("https://api.telegram.org"), client: Client::new() }
    }

    pub fn with_base_url(
        token: String,
        chat_id: String,
        base_url: String,
    ) -> Self {
        Self { token, chat_id, base_url, client: Client::new() }
    }

    pub async fn send_message(
        &self,
        message: &str,
    ) -> Result<(), TelegramError> {
      
        let url = format!("{}/bot{}/sendMessage",self.base_url,self.token);
        // let json = json!({"chat_id": &self.chat_id, "text" : &message});
        let mut data = HashMap::new();
        data.insert("chat_id", self.chat_id.to_string());
        data.insert("text", message.to_string());
        data.insert("parse_mode", "HTML".to_string());
        let _res = self.client.post(url)
            .json(&data)
            .send()
            .await?;

        let status = _res.status();

        if status.is_success(){
            let js: Value = _res.json().await?;
            if js["ok"].as_bool().unwrap() == false {
                return Err(TelegramError::ApiError);
            }
            return Ok(());
        }else {
            if status.is_server_error() {
                return Err(TelegramError::RequestFailed);
            }
            println!("is error call???");
            return Err(TelegramError::ApiError);
        }   
    }
}

use thiserror::Error;

#[derive(Debug, Error)]
pub enum TelegramError {
    #[error("http error: {0}")]
    Http(#[from] reqwest::Error),
     #[error("request  error:")]
    RequestFailed,
     #[error("api error:")]
    ApiError,
}