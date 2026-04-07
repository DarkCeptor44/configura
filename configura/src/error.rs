/// Errors that can occur in configura
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// IO error
    #[error("IO error: {0}")]
    IO(#[from] std::io::Error),

    /// Failed to load configuration from both the primary and the mirror path
    #[error("could not load config from primary or mirror path")]
    LoadFailure,

    /// Serialization/deserialization error
    #[error("serialization error: {0}")]
    Serialization(String),
}

impl From<String> for Error {
    fn from(e: String) -> Self {
        Error::Serialization(e)
    }
}
