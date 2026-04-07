// This Source Code Form is subject to the terms of the
// Mozilla Public License, v. 2.0. If a copy of the MPL was not distributed
// with this file, You can obtain one at http://mozilla.org/MPL/2.0/.

//! # Serialization Formats
//!
//! Configura supports the following formats out-of-the-box (none are enabled by default):
//!
//! | Format | Feature | Extension |
//! | --- | --- | --- |
//! | JSON ([`JsonFormat`]) | `json` | `.json` |
//! | Postcard ([`PostcardFormat`]) | `postcard` | `.bin` |
//! | TOML ([`TomlFormat`]) | `toml` | `.toml` |
//! | YAML ([`YamlFormat`]) | `yaml` | `.yml` |
//! | All of the above | `full` |  |
//!
//! ## Implement Your Own
//!
//! It's very easy to implement one yourself:
//!
//! ```rust,no_run
//! use configura::Format;
//! use serde::{Deserialize, Serialize};
//!
//! #[derive(Default)]
//! pub struct SomeFormat;
//!
//! impl Format for SomeFormat {
//!     const EXTENSION: &'static str = "some";
//!
//!     fn serialize<T>(&self, data: &T, pretty: bool) -> Result<Vec<u8>, String>
//!     where
//!         T: serde::Serialize,
//!     {
//!         // data is a reference to the configuration data type.
//!         // pretty is whether or not the wrapper wants the formatter to pretty-format,
//!         // which is not available for every format, if the crate has a "_pretty" variant,
//!         // then it probably supports it
//!
//!         // serialize the data to a Vec<u8> here
//!         // and map the error to a string
//!
//!         unimplemented!()
//!     }
//!
//!     fn deserialize<T>(&self, bytes: &[u8]) -> Result<T, String>
//!     where
//!         T: for<'de> serde::Deserialize<'de>,
//!     {
//!         // deserialize the byte-slice to the configuration data type (T) here,
//!         // and map the error to a string.
//!         // most crates have a "_from_slice" or "_from_bytes" method for this
//!
//!         unimplemented!()
//!     }
//! }
//! ```

#[cfg(feature = "json")]
mod json;
#[cfg(feature = "json")]
pub use crate::format::json::JsonFormat;

#[cfg(feature = "postcard")]
mod postcard;
#[cfg(feature = "postcard")]
pub use crate::format::postcard::PostcardFormat;

#[cfg(feature = "toml")]
mod toml;
#[cfg(feature = "toml")]
pub use crate::format::toml::TomlFormat;

#[cfg(feature = "yaml")]
mod yaml;
#[cfg(feature = "yaml")]
pub use crate::format::yaml::YamlFormat;
