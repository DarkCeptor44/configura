//! # Serialization formats
//!
//! Configura supports the following formats out of the box:
//!
//! * JSON ([`JsonFormat`])
//! * Postcard ([`PostcardFormat`])
//! * TOML ([`TomlFormat`])
//! * YAML ([`YamlFormat`])
//!
//! But it's very easy to implement your own:
//!
//! ```rust,ignore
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
//!         // data is a reference to the configuration data type
//!         // pretty is whether or not the wrapper wants the formatter to pretty-format,
//!         // which is not available for every format, if the crate has a "_pretty" variant,
//!         // then it probably supports it
//!
//!         format_crate::to_vec(data)
//!             .map_err(|e| e.to_string()) // map the error to a string to return
//!     }
//!
//!     fn deserialize<T>(&self, bytes: &[u8]) -> Result<T, String>
//!     where
//!         T: for<'de> serde::Deserialize<'de>,
//!     {
//!         // most formats have a "_from_slice" or "_from_bytes" method for this
//!
//!         format_crate::from_slice(bytes)
//!             .map_err(|e| e.to_string())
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
