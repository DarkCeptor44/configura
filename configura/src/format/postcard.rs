use crate::Format;

/// Default formatter implementation for Postcard, uses [postcard].
///
/// Although it's lightweight and faster than anything else, you probably don't want a configuration file in a binary format
#[derive(Debug, Default)]
pub struct PostcardFormat;

impl Format for PostcardFormat {
    const EXTENSION: &'static str = "bin";

    fn serialize<T>(&self, data: &T, _pretty: bool) -> Result<Vec<u8>, String>
    where
        T: serde::Serialize,
    {
        postcard::to_stdvec(data).map_err(|e| e.to_string())
    }

    fn deserialize<T>(&self, bytes: &[u8]) -> Result<T, String>
    where
        T: for<'de> serde::Deserialize<'de>,
    {
        postcard::from_bytes(bytes).map_err(|e| e.to_string())
    }
}
