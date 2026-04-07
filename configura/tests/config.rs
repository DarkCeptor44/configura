use configura::{ConfigData, ConfigWrapper};
use serde::{Deserialize, Serialize};
use tempfile::tempdir;

#[derive(Serialize, Deserialize, Default, Debug)]
struct Data {
    pub name: String,
    pub age: u8,
}

impl ConfigData for Data {
    fn file_name() -> &'static str {
        "test"
    }
}

#[test]
#[cfg(feature = "json")]
fn test_configwrapper_json_works() {
    use configura::format::JsonFormat;

    let temp_dir = tempdir().unwrap();
    let mut config1: ConfigWrapper<Data, JsonFormat> = ConfigWrapper::new(temp_dir.path());

    config1.name = "John Doe".to_string();
    config1.age = 31;
    config1.save().unwrap();

    let mut config2: ConfigWrapper<Data, JsonFormat> = ConfigWrapper::new(temp_dir.path());

    assert_eq!(config2.name, "");
    assert_eq!(config2.age, 0);

    config2.load().unwrap();

    assert_eq!(config2.name, "John Doe");
    assert_eq!(config2.age, 31);
}

#[test]
#[cfg(feature = "yaml")]
fn test_configwrapper_yaml_works() {
    use configura::format::YamlFormat;

    let temp_dir = tempdir().unwrap();
    let mut config1: ConfigWrapper<Data, YamlFormat> = ConfigWrapper::new(temp_dir.path());

    config1.name = "John Doe".to_string();
    config1.age = 31;
    config1.save().unwrap();

    let mut config2: ConfigWrapper<Data, YamlFormat> = ConfigWrapper::new(temp_dir.path());

    assert_eq!(config2.name, "");
    assert_eq!(config2.age, 0);

    config2.load().unwrap();

    assert_eq!(config2.name, "John Doe");
    assert_eq!(config2.age, 31);
}

#[test]
#[cfg(feature = "toml")]
fn test_configwrapper_toml_works() {
    use configura::format::TomlFormat;

    let temp_dir = tempdir().unwrap();
    let mut config1: ConfigWrapper<Data, TomlFormat> = ConfigWrapper::new(temp_dir.path());

    config1.name = "John Doe".to_string();
    config1.age = 31;
    config1.save().unwrap();

    let mut config2: ConfigWrapper<Data, TomlFormat> = ConfigWrapper::new(temp_dir.path());

    assert_eq!(config2.name, "");
    assert_eq!(config2.age, 0);

    config2.load().unwrap();

    assert_eq!(config2.name, "John Doe");
    assert_eq!(config2.age, 31);
}
