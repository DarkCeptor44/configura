// This Source Code Form is subject to the terms of the
// Mozilla Public License, v. 2.0. If a copy of the MPL was not distributed
// with this file, You can obtain one at http://mozilla.org/MPL/2.0/.

use crate::Format;

/// Default formatter implementation for YAML, uses [`serde_norway`]
#[derive(Debug, Default)]
pub struct YamlFormat;

impl Format for YamlFormat {
    const EXTENSION: &'static str = "yml";

    fn serialize<T>(&self, data: &T, _pretty: bool) -> Result<Vec<u8>, String>
    where
        T: serde::Serialize,
    {
        serde_norway::to_string(data)
            .map(std::string::String::into_bytes)
            .map_err(|e| e.to_string())
    }

    fn deserialize<T>(&self, bytes: &[u8]) -> Result<T, String>
    where
        T: for<'de> serde::Deserialize<'de>,
    {
        serde_norway::from_slice(bytes).map_err(|e| e.to_string())
    }
}
