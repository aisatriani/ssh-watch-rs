use crate::event::{LoginStatus, SshEvent};

#[derive(Debug, Default, PartialEq)]
pub struct LoginStats {
    pub successful: u64,
    pub failed: u64,
}

impl LoginStats {
    pub fn record(&mut self, event: &SshEvent) {
        todo!()
    }

    pub fn reset(&mut self) {
        todo!()
    }

    pub fn total(&self) -> u64 {
        todo!()
    }
}