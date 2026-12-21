use chrono::DateTime;

use crate::{config::Config, event::LoginStatus, journal::{parse_journal_entry, read_journal}, notifier::format_login_notification, parser::parse_ssh_log, telegram::client::TelegramClient};

pub struct App {
    // TODO: tentukan dependency yang dibutuhkan
    config: Config,
    telegram: TelegramClient
}
impl App {
    pub fn new(
        config: Config,
        telegram: TelegramClient,
    ) -> Self {
        Self { config, telegram }
    }

    pub async fn run(self) -> Result<(), AppError> {
        println!("app run..!");
        let (journal_tx, mut journal_rx) =
        tokio::sync::mpsc::channel(100);

        let journal_unit = self.config.ssh.journal_unit.clone();

        // Jalankan pembaca journal di background
        let _ = tokio::spawn(async move {
            read_journal(&journal_unit, journal_tx).await
        });

        // App menerima log dari journal
        while let Some(log) = journal_rx.recv().await {
            // println!("Received log: {}", log);

            // Proses log di sini
            let journal_entry = parse_journal_entry(&log).map_err(|_| AppError::JournalError)?;
            
            let micros: i64 = journal_entry.timestamp
                                .parse()
                                .map_err(|_| AppError::InvalidTimestamp)?;

            let timestamp = DateTime::from_timestamp_micros(micros)
                                .ok_or(AppError::InvalidTimestamp)?;

            let logssh = parse_ssh_log(timestamp, &journal_entry.message, &self.config).map_err(|_| AppError::JournalError)?;

            if logssh.is_some() {
                let ssh_access = logssh.unwrap();
                println!("logssh {:?} ", ssh_access);
                if ssh_access.status == LoginStatus::Success {
                    let format_notification = format_login_notification(&ssh_access);
                    let _ = self.telegram
                            .send_message(&format_notification)
                            .await;
                }
                
            }
            
        }


        Ok(())
    }
}

#[derive(Debug)]
pub enum AppError {
    JournalError,
    InvalidTimestamp,
    TelegramError,
}