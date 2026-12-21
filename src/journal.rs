use serde::{Deserialize, Serialize};
use tokio::{
    io::{AsyncBufReadExt, BufReader},
    process::Command,
    sync::mpsc,
};
use std::process::Stdio;

#[derive(Debug, Deserialize, Serialize)]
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

pub async fn read_journal(
    journal_unit: &str,
    tx: mpsc::Sender<String>,
) -> Result<(), JournalError> {
    read_journal_with_command(
        "journalctl",
        &[
            "-n",
            "0",
            "-f",
            "-u",
            journal_unit,
            "-o",
            "json",
        ],
        tx,
    )
    .await
}

// Fungsi ini digunakan agar proses journalctl
// bisa disimulasikan dalam integration test.
pub async fn read_journal_with_command(
    program: &str,
    args: &[&str],
    tx: mpsc::Sender<String>,
) -> Result<(), JournalError> {
    // 1. Jalankan proses eksternal.
    let mut child = Command::new(program)
        .args(args)
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|_| JournalError::ProcessFailed)?;

    // 2. Ambil stdout dari proses child.
    let stdout = child
        .stdout
        .take()
        .ok_or(JournalError::ReadFailed)?;

    // 3. Bungkus stdout menggunakan BufReader.
    let reader = BufReader::new(stdout);

    // 4. Baca stdout baris demi baris.
    let mut lines = reader.lines();

    loop {
        tokio::select! {
            // Berhenti jika receiver sudah ditutup.
            _ = tx.closed() => {
                let _ = child.kill().await;
                let _ = child.wait().await;
                return Ok(());
            }

            // Baca baris berikutnya.
            result = lines.next_line() => {
                match result {
                    Ok(Some(line)) => {
                        // Kirim baris ke channel.
                        if tx.send(line).await.is_err() {
                            let _ = child.kill().await;
                            let _ = child.wait().await;
                            return Ok(());
                        }
                    }

                    // EOF: stdout sudah selesai dibaca.
                    Ok(None) => {
                        break;
                    }

                    // Gagal membaca stdout.
                    Err(_) => {
                        let _ = child.kill().await;
                        let _ = child.wait().await;
                        return Err(JournalError::ReadFailed);
                    }
                }
            }
        }
    }

    // 5. Tunggu proses child selesai.
    let status = child
        .wait()
        .await
        .map_err(|_| JournalError::ProcessFailed)?;

    // 6. Periksa exit status.
    if status.success() {
        Ok(())
    } else {
        Err(JournalError::ProcessFailed)
    }
}

#[derive(Debug)]
pub enum JournalError {
    InvalidJson,
    ProcessFailed,
    ReadFailed,
}