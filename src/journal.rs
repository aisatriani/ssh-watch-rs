use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct JournalEntry {
    #[serde(rename = "MESSAGE")]
    pub message: String,

    #[serde(rename = "__REALTIME_TIMESTAMP")]
    pub timestamp: String,
}

pub fn parse_journal_entry(
    line: &str,
) -> Result<JournalEntry, JournalError> {
    todo!()
}

pub async fn read_journal() -> Result<(), JournalError> {
    todo!()
}

#[derive(Debug)]
pub enum JournalError {
    InvalidJson,
    ProcessFailed,
    ReadFailed,
}