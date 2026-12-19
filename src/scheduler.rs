use std::time::Duration;

use tokio::time::{self, Instant, MissedTickBehavior};

pub fn summary_interval(minutes : u64) -> Duration {
    if minutes == 0 {
        return Duration::from_mins(60);
    }
    let duration_from_minutes = Duration::from_mins(minutes);
    duration_from_minutes
}


pub async fn run_scheduler(
    interval: Duration,
    tx: tokio::sync::mpsc::Sender<()>,
) {
    if interval.is_zero() {
        return;
    }

    loop {
        tokio::select! {
            // Berhenti jika receiver sudah ditutup.
            _ = tx.closed() => {
                return;
            }

            // Tunggu sampai interval selesai.
            _ = tokio::time::sleep(interval) => {}
        }

        // Kirim sinyal ke receiver.
        if tx.send(()).await.is_err() {
            return;
        }
    }

}