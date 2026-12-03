use teloxide_core::{ApiError, RequestError};

pub type Result<T> = std::result::Result<T, Error>;

/// Network URLs and raw responses are intentionally omitted from errors.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Telegram rejected the request: {0}")]
    Rejected(String),
    #[error("Telegram rate limit exceeded; retry after {0} seconds")]
    RateLimited(u32),
    #[error("Telegram chat migrated to {0}")]
    ChatMigrated(i64),
    #[error("Telegram transport failed; delivery outcome is unknown")]
    Transport,
    #[error("Invalid Telegram response; delivery outcome is unknown")]
    InvalidResponse,
    #[error("Telegram file I/O failed")]
    FileIo,
    #[error("Invalid HTTPS URL")]
    InvalidUrl,
    #[error("Invalid webhook secret")]
    InvalidSecret,
}

impl From<RequestError> for Error {
    fn from(error: RequestError) -> Self {
        match error {
            RequestError::Api(error) => Self::Rejected(match error {
                ApiError::Unknown(_) => "Unknown Telegram API error".into(),
                ApiError::CantParseEntities(_) => "Telegram could not parse message entities".into(),
                known => known.to_string(),
            }),
            RequestError::RetryAfter(seconds) => Self::RateLimited(seconds.seconds()),
            RequestError::MigrateToChatId(id) => Self::ChatMigrated(id.0),
            RequestError::Network(_) => Self::Transport,
            RequestError::InvalidJson { .. } => Self::InvalidResponse,
            RequestError::Io(_) => Self::FileIo,
        }
    }
}
