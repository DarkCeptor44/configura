use crate::Format;

/// Default formatter implementation for JSON, uses [`serde_json`]
#[derive(Debug, Default)]
pub struct JsonFormat;

impl Format for JsonFormat {
    const EXTENSION: &'static str = "json";

    fn serialize<T>(&self, data: &T, pretty: bool) -> Result<Vec<u8>, String>
    where
        T: serde::Serialize,
    {
        if pretty {
            serde_json::to_vec_pretty(data)
        } else {
            serde_json::to_vec(data)
        }
        .map_err(|e| e.to_string())
    }

    fn deserialize<T>(&self, bytes: &[u8]) -> Result<T, String>
    where
        T: for<'de> serde::Deserialize<'de>,
    {
        serde_json::from_slice(bytes).map_err(|e| e.to_string())
    }
}
