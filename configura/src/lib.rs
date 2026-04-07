// This Source Code Form is subject to the terms of the
// Mozilla Public License, v. 2.0. If a copy of the MPL was not distributed
// with this file, You can obtain one at http://mozilla.org/MPL/2.0/.

#![forbid(unsafe_code)]
#![warn(clippy::pedantic, missing_docs, missing_debug_implementations)]

//! # configura
//!
//! **configura** (Portuguese for "configure") is a Rust crate that provides a simple struct-based configuration loading and saving logic. This allows you to add configuration files to any Rust project.
//!
//! ## Key Features
//!
//! - Easy to use and setup
//! - Supports multiple serialization formats out of the box (JSON, Postcard, TOML, YAML), gated by features
//! - Easy to implement more formats
//! - Supports a optional mirror path, which allows the crate to save to a mirror file and load from it if the primary file is not found
//! - Self-healing by default, if the primary file is not found but the mirror is, the crate will load from the mirror and automatically save to the primary again
//!
//! ## MSRV
//!
//! | Version | MSRV | Edition |
//! | --- | --- | --- |
//! | 2.0.0 | 1.89 | 2024 |
//! | 1.0.0 - 1.1.0 | 1.78 | 2021 |
//!
//! ## Installation
//!
//! In your `Cargo.toml`:
//!
//! ```toml
//! [dependencies]
//! configura = "2.0.0"  # by default it doesn't come with any formats
//! serde = { version = "1.0.228", features = ["derive"] }  # required since configura doesnt
//!                                                         # implement Serialize and Deserialize
//!                                                         # automatically for config data type
//!
//! # optional features
//! configura = { version = "2.0.0", features = ["json"] }
//! ```
//!
//! ## Crate Features/Formats
//!
//! Check out what the crate supports out-of-the-box [here](mod@format).
//!
//! ## Usage
//!
//! Full examples can be found in the [examples](./examples) directory, remember to enable all features when running them (e.g. `cargo run --example simple --all-features`).
//!
//! **Note:** This example requires the `json` feature and uses [tempfile](https://crates.io/crates/tempfile) for the creation of a temporary directory.
//!
//! ```rust
//! use configura::{ConfigData, ConfigWrapper, format::JsonFormat};
//! use serde::{Deserialize, Serialize};
//! use tempfile::tempdir;
//!
//! #[derive(Serialize, Deserialize, Default)]
//! struct Data {
//!     current_language: Language,
//! }
//!
//! impl ConfigData for Data {
//!     fn file_name() -> &'static str {
//!         "test_config"
//!     }
//! }
//!
//! #[derive(Debug, Serialize, Deserialize, Default, PartialEq, Eq)]
//! enum Language {
//!     Cpp,
//!     #[default]
//!     Rust,
//!     Go,
//! }
//!
//! let temp_dir = tempdir().unwrap();
//! let mut config: ConfigWrapper<Data, JsonFormat> = ConfigWrapper::new(temp_dir.path()).unwrap();
//! config.load().unwrap();
//!
//! // config initializes with its default so change something and save it
//! config.current_language = Language::Go;
//! config.save().unwrap();
//!
//! // in a different session, load it.
//! // note that simply creating the ConfigWrapper doesnt load the config
//! config.load().unwrap();
//!
//! assert_eq!(config.current_language, Language::Go);
//! ```
//!
//! ## Audits
//!
//! From [cargo-audit](https://crates.io/crates/cargo-audit):
//!
//! ```bash
//! $ cargo audit
//!     Fetching advisory database from `https://github.com/RustSec/advisory-db.git`
//!       Loaded 1027 security advisories (from C:\Users\darkceptor44\.cargo\advisory-db)
//!     Updating crates.io index
//!     Scanning Cargo.lock for vulnerabilities (75 crate dependencies)
//! Crate:     fastrand
//! Version:   2.4.0
//! Warning:   yanked
//! Dependency tree:
//! fastrand 2.4.0
//! └── tempfile 3.27.0
//!     └── configura 2.0.0
//!
//! warning: 1 allowed warning found
//! ```
//!
//! ## Benchmarks
//!
//! ```text
//! Timer precision: 100 ns
//! config                         fastest       │ slowest       │ median        │ mean          │ samples │ iters
//! ├─ json                                      │               │               │               │         │
//! │  ├─ config load (mirror)     74.59 µs      │ 7.831 ms      │ 206.4 µs      │ 323.4 µs      │ 100     │ 100
//! │  ├─ config load (no mirror)  430 µs        │ 2.067 ms      │ 780.9 µs      │ 870.3 µs      │ 100     │ 100
//! │  ├─ config save (mirror)     1.849 ms      │ 4.554 ms      │ 2.34 ms       │ 2.41 ms       │ 100     │ 100
//! │  ╰─ config save (no mirror)  1.367 ms      │ 3.315 ms      │ 1.713 ms      │ 1.858 ms      │ 100     │ 100
//! ├─ postcard                                  │               │               │               │         │
//! │  ├─ config load (mirror)     62.79 µs      │ 612.4 µs      │ 74.84 µs      │ 91.83 µs      │ 100     │ 100
//! │  ├─ config load (no mirror)  68.29 µs      │ 278 µs        │ 76.99 µs      │ 90.89 µs      │ 100     │ 100
//! │  ├─ config save (mirror)     1.816 ms      │ 4.016 ms      │ 2.393 ms      │ 2.486 ms      │ 100     │ 100
//! │  ╰─ config save (no mirror)  1.301 ms      │ 3.8 ms        │ 1.571 ms      │ 1.693 ms      │ 100     │ 100
//! ├─ toml                                      │               │               │               │         │
//! │  ├─ config load (mirror)     81.69 µs      │ 1.291 ms      │ 227 µs        │ 302.4 µs      │ 100     │ 100
//! │  ├─ config load (no mirror)  493.8 µs      │ 1.742 ms      │ 696.2 µs      │ 727.5 µs      │ 100     │ 100
//! │  ├─ config save (mirror)     1.796 ms      │ 3.741 ms      │ 2.175 ms      │ 2.302 ms      │ 100     │ 100
//! │  ╰─ config save (no mirror)  1.356 ms      │ 3.433 ms      │ 1.539 ms      │ 1.703 ms      │ 100     │ 100
//! ╰─ yaml                                      │               │               │               │         │
//!    ├─ config load (mirror)     95.19 µs      │ 5.558 ms      │ 224.9 µs      │ 359.6 µs      │ 100     │ 100
//!    ├─ config load (no mirror)  529.6 µs      │ 1.803 ms      │ 720.8 µs      │ 784.5 µs      │ 100     │ 100
//!    ├─ config save (mirror)     1.789 ms      │ 4.209 ms      │ 2.086 ms      │ 2.306 ms      │ 100     │ 100
//!    ╰─ config save (no mirror)  1.355 ms      │ 2.746 ms      │ 1.675 ms      │ 1.729 ms      │ 100     │ 100
//! ```
//!
//! ## License
//!
//! This project is licensed under the Mozilla Public License, version 2.0 ([MPL-2.0](https://www.mozilla.org/en-US/MPL/2.0/)).

mod error;
pub mod format;
mod util;

pub use crate::error::Error;
use crate::util::OptionalPath;
use dirs::home_dir;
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
    /// * `path` - The path to the configuration directory, defaults to the home directory if [None]
    ///
    /// ## Returns
    ///
    /// * `Result<ConfigWrapper<T, F>, Error>`
    ///
    /// ## Errors
    ///
    /// Returns an error if the home directory could not be found
    pub fn new<P>(path: P) -> Result<Self, Error>
    where
        P: OptionalPath,
    {
        Ok(Self {
            data: T::default(),
            path: path
                .into_optional()
                .unwrap_or(home_dir().ok_or(Error::NoHomeDir)?),
            filename: format!("{}.{}", T::file_name(), F::EXTENSION),
            mirror: None,
            formatter: F::default(),
            pretty: false,
            heal: true,
        })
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
