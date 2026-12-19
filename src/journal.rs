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
    let de  = serde_json::from_str(&line);
    match de {
        x if x.is_ok() => Ok(x.unwrap()),
        x if x.is_err() => Err(JournalError::InvalidJson),
        _ => Err(JournalError::InvalidJson)
    }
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