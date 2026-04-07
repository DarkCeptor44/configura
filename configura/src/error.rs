// This Source Code Form is subject to the terms of the
// Mozilla Public License, v. 2.0. If a copy of the MPL was not distributed
// with this file, You can obtain one at http://mozilla.org/MPL/2.0/.

/// Errors that can occur in configura
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Parent path of the primary file is invalid
    #[error("invalid primary parent path")]
    InvalidPath,

    /// IO error
    #[error("IO error: {0}")]
    IO(#[from] std::io::Error),

    /// Failed to load configuration from both the primary and the mirror path
    #[error("could not load config from primary or mirror path")]
    LoadFailure,

    /// No home directory was found
    #[error("no home directory")]
    NoHomeDir,

    /// Temporary file persistence error
    #[error("persistence error: {0}")]
    Persistence(#[from] tempfile::PersistError),

    /// Serialization/deserialization error
    #[error("serialization error: {0}")]
    Serialization(String),
}

impl From<String> for Error {
    fn from(e: String) -> Self {
        Error::Serialization(e)
    }
}

impl PartialEq for Error {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Error::IO(e1), Error::IO(e2)) => e1.kind() == e2.kind(),
            (Error::InvalidPath, Error::InvalidPath) | (Error::LoadFailure, Error::LoadFailure) => {
                true
            }
            (Error::Persistence(e1), Error::Persistence(e2)) => e1.error.kind() == e2.error.kind(),
            (Error::Serialization(e1), Error::Serialization(e2)) => e1 == e2,
            _ => false,
        }
    }
}

impl Eq for Error {}
