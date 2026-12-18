pub struct TelegramClient {
    // TODO: Define client fields
}

impl TelegramClient {
    pub fn new(token: String, chat_id: String) -> Self {
        todo!()
    }

    pub async fn send_message(
        &self,
        message: &str,
    ) -> Result<(), TelegramError> {
        todo!()
    }
}

#[derive(Debug)]
pub enum TelegramError {
    RequestFailed,
    ApiError,
}