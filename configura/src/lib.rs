// This Source Code Form is subject to the terms of the
// Mozilla Public License, v. 2.0. If a copy of the MPL was not distributed
// with this file, You can obtain one at http://mozilla.org/MPL/2.0/.

#![forbid(unsafe_code)]
#![warn(clippy::pedantic, missing_docs, missing_debug_implementations)]

//! configura

mod error;
pub mod format;

pub use crate::error::Error;
use serde::{Deserialize, Serialize};
use std::{
    fs::{File, copy, create_dir_all},
    io::{ErrorKind, Read, Write},
    ops::{Deref, DerefMut},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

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
    filename: String,
    mirror: Option<PathBuf>,
    formatter: F,
    pretty: bool,
    heal: bool,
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
            filename: format!("{}.{}", T::file_name(), F::EXTENSION),
            mirror: None,
            formatter: F::default(),
            pretty: false,
            heal: true,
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

    /// Sets whether or not to automatically save to the primary file
    /// if the primary is not found but mirror is, saves with the mirror data
    ///
    /// ## Arguments
    ///
    /// * `self_heal` - Whether or not to automatically save to the primary file
    pub fn set_self_healing(&mut self, self_heal: bool) {
        self.heal = self_heal;
    }

    // END OF BUILDERS

    /// Loads the configuration data from file
    ///
    /// ## Errors
    ///
    /// Returns an error if the file does not exist
    pub fn load(&mut self) -> Result<(), Error> {
        let primary_path = self.path.join(&self.filename);
        let mut loaded_from_mirror = false;

        let open_result = File::open(&primary_path).or_else(|e| {
            if e.kind() == ErrorKind::NotFound {
                self.mirror_path()
                    .map(|m| m.join(&self.filename))
                    .and_then(|p| {
                        let f = File::open(p).ok();
                        if f.is_some() {
                            loaded_from_mirror = true;
                        }
                        f
                    })
                    .ok_or(e)
            } else {
                Err(e)
            }
        });

        let mut file = match open_result {
            Ok(f) => f,
            Err(e) if e.kind() == ErrorKind::NotFound => {
                if self.heal {
                    let _ = self.save();
                    return Ok(());
                }
                return Err(Error::LoadFailure);
            }
            Err(e) => return Err(e.into()),
        };

        file.lock_shared()?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        drop(file);

        self.data = self.formatter.deserialize(&bytes)?;

        if self.heal && loaded_from_mirror {
            let _ = self.save();
        }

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
        let primary_path = self.path.join(&self.filename);
        let bytes = self.formatter.serialize(&self.data, self.pretty)?;

        let dir = primary_path.parent().ok_or(Error::InvalidPath)?;
        create_dir_all(dir)?;
        let mut temp = NamedTempFile::new_in(dir)?;

        temp.as_file().lock()?;
        temp.write_all(&bytes)?;
        temp.as_file().sync_all()?;
        temp.persist(&primary_path)?;

        if let Some(mirror_dir) = self.mirror_path() {
            let mirror_path = mirror_dir.join(&self.filename);
            let _ = copy(&primary_path, &mirror_path);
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
