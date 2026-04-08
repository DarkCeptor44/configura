use configura::{ConfigData, ConfigWrapper, format::JsonFormat};
use serde::{Deserialize, Serialize};
use tempfile::tempdir;

#[derive(Serialize, Deserialize, Default)]
struct Data {
    current_language: Language,
}

impl ConfigData for Data {
    fn file_name() -> &'static str {
        "test_config"
    }
}

#[derive(Debug, Serialize, Deserialize, Default, PartialEq, Eq)]
enum Language {
    Cpp,
    #[default]
    Rust,
    Go,
}

fn main() {
    let temp_dir = tempdir().unwrap();
    let temp_path = temp_dir.path().to_path_buf();
    let mut config: ConfigWrapper<Data, JsonFormat> = ConfigWrapper::new(temp_path).unwrap();
    config.load().unwrap();

    // config initializes with its default so change something and save it
    config.current_language = Language::Go;
    config.save().unwrap();

    // in a different session, load it.
    // note that simply creating the ConfigWrapper doesnt load the config
    config.load().unwrap();

    assert_eq!(config.current_language, Language::Go);
}
