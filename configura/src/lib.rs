#![forbid(unsafe_code)]
#![warn(clippy::pedantic, missing_docs, missing_debug_implementations)]

//! configura

mod error;
pub mod format;

pub use crate::error::Error;
use serde::{Deserialize, Serialize};
use std::{
    ops::{Deref, DerefMut},
    path::{Path, PathBuf},
};

/// Represents the configuration data
///
/// The data type must implement [`Serialize`] and [`Deserialize`]
pub trait ConfigData: Serialize + for<'de> Deserialize<'de> {
    /// Returns the file name of the config file without extension
    fn file_name() -> &'static str;
}

/// Represents a serialization format
pub trait Format {
    /// The file extension
    const EXTENSION: &'static str;

    /// Serializes the data into bytes
    ///
    /// ## Arguments
    ///
    /// * `data` - The data to serialize
    /// * `pretty` - Whether to use pretty formatting
    ///
    /// ## Returns
    ///
    /// * `Result<Vec<u8>, String>` - The serialized bytes or an error message
    ///
    /// ## Errors
    ///
    /// Whatever happens in the serialization is returned as a [String]
    fn serialize<T>(&self, data: &T, pretty: bool) -> Result<Vec<u8>, String>
    where
        T: Serialize;

    /// Deserializes the bytes into the data type
    ///
    /// ## Arguments
    ///
    /// * `bytes` - The bytes to deserialize
    ///
    /// ## Returns
    ///
    /// * `Result<T, String>` - The deserialized data or an error message
    ///
    /// ## Errors
    ///
    /// Whatever happens in the deserialization is returned as a [String]
    fn deserialize<T>(&self, bytes: &[u8]) -> Result<T, String>
    where
        T: for<'de> Deserialize<'de>;
}

/// A wrapper for the configuration data and formatter
#[derive(Debug, Clone)]
pub struct ConfigWrapper<T, F> {
    /// The configuration data
    pub data: T,

    path: PathBuf,
    mirror: Option<PathBuf>,
    formatter: F,
    pretty: bool,
}

impl<T, F> ConfigWrapper<T, F>
where
    T: ConfigData + Default + 'static,
    F: Format + Default,
{
    /// Creates a new [`ConfigWrapper`]
    ///
    /// ## Arguments
    ///
    /// * `path` - The path to the configuration directory
    ///
    /// ## Returns
    ///
    /// * `ConfigWrapper<T, F>`
    pub fn new<P>(path: P) -> Self
    where
        P: Into<PathBuf>,
    {
        Self {
            data: T::default(),
            path: path.into(),
            mirror: None,
            formatter: F::default(),
            pretty: false,
        }
    }

    /// Sets the formatter data to use
    ///
    /// The formatter's default will be used if you don't call this
    ///
    /// ## Arguments
    ///
    /// * `formatter` - The formatter to use
    pub fn set_formatter(&mut self, formatter: F) {
        self.formatter = formatter;
    }

    /// Sets the path to the mirror directory
    ///
    /// ## Arguments
    ///
    /// * `path` - The path to the mirror directory
    pub fn set_mirror<P>(&mut self, path: P)
    where
        P: Into<PathBuf>,
    {
        self.mirror = Some(path.into());
    }

    /// Sets whether or not to use pretty formatting
    ///
    /// ## Arguments
    ///
    /// * `pretty` - Whether or not to use pretty formatting
    pub fn set_pretty(&mut self, pretty: bool) {
        self.pretty = pretty;
    }

    // END OF BUILDERS

    /// Loads the configuration data from file
    ///
    /// ## Errors
    ///
    /// Returns an error if the file does not exist
    pub fn load(&mut self) -> Result<(), Error>
    where
        T: 'static,
    {
        let name = format!("{}.{}", T::file_name(), F::EXTENSION);
        let primary = self.path().join(&name);

        let bytes = if primary.is_file() {
            std::fs::read(&primary)?
        } else if let Some(mirror_dir) = self.mirror_path() {
            let mirror_path = mirror_dir.join(&name);
            std::fs::read(mirror_path)?
        } else {
            return Err(Error::LoadFailure);
        };

        let data: T = self.formatter.deserialize(&bytes)?;
        self.data = data;

        Ok(())
    }

    /// Returns a reference to the configuration path
    ///
    /// ## Returns
    ///
    /// * `&Path` - The configuration path
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Returns a reference to the mirror path
    ///
    /// ## Returns
    ///
    /// * `Option<&Path>` - The mirror path
    pub fn mirror_path(&self) -> Option<&Path> {
        self.mirror.as_deref()
    }

    /// Saves the configuration data to file
    ///
    /// ## Errors
    ///
    /// Returns an error if the file could not be saved
    pub fn save(&self) -> Result<(), Error> {
        let name = format!("{}.{}", T::file_name(), F::EXTENSION);
        let bytes = self.formatter.serialize(&self.data, self.pretty)?;

        std::fs::write(self.path().join(&name), &bytes)?;

        if let Some(mirror_dir) = self.mirror_path() {
            std::fs::write(mirror_dir.join(&name), &bytes)?;
        }

        Ok(())
    }
}

impl<T, F> Deref for ConfigWrapper<T, F> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.data
    }
}

impl<T, F> DerefMut for ConfigWrapper<T, F> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.data
    }
}
