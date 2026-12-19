use crate::event::{LoginStatus, SshEvent};

#[derive(Debug, Default, PartialEq)]
pub struct LoginStats {
    pub successful: u64,
    pub failed: u64,
}

impl LoginStats {
    pub fn record(&mut self, event: &SshEvent) {
        match event.status {
            LoginStatus::Success => self.successful += 1,
            LoginStatus::Failed => self.failed += 1
        }
    }

    pub fn reset(&mut self) {
        self.successful = 0;
        self.failed = 0;
    }

    pub fn total(&self) -> u64 {
        self.successful + self.failed
    }
}