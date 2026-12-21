use ssh_watch_rs::{app::App, config::{load_config}, telegram::client::TelegramClient};


#[tokio::main]
async fn main() {
    let config_result = load_config("config.toml");
    let config = match config_result {
        Ok(c) => c,
        Err(_) => {
            println!("gagal memuat config.toml");
            return
        },
    };

    let telegram = TelegramClient::new(config.telegram.bot_token.clone(), config.telegram.chat_id.clone());
    let app = App::new(config, telegram);
    let _ = app.run().await;
}