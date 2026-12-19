use tokio::sync::mpsc;

use crate::{config::Config, telegram::client::TelegramClient};

pub struct App {
    // TODO: tentukan dependency yang dibutuhkan
}
impl App {
    pub fn new(
        config: Config,
        journal_rx: mpsc::Receiver<String>,
        telegram: TelegramClient,
    ) -> Self {
        todo!()
    }

    pub async fn run(self) -> Result<(), AppError> {
        todo!()
    }
}

#[derive(Debug)]
pub enum AppError {
    JournalError,
    InvalidTimestamp,
    TelegramError,
}