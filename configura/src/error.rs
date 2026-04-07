#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid format result type")]
    InvalidType,

    #[error("IO error: {0}")]
    IO(#[from] std::io::Error),

    #[error("could not load config from primary or mirror path")]
    LoadFailure,

    #[error("serialization error: {0}")]
    Serialization(String),

    #[error("unsupported format: {0}")]
    UnsupportedFormat(String),
}

impl From<String> for Error {
    fn from(e: String) -> Self {
        Error::Serialization(e)
    }
}
