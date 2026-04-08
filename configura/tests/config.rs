// This Source Code Form is subject to the terms of the
// Mozilla Public License, v. 2.0. If a copy of the MPL was not distributed
// with this file, You can obtain one at http://mozilla.org/MPL/2.0/.

use configura::{ConfigData, ConfigWrapper};
use pastey::paste;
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

macro_rules! test_configwrapper {
    ($name:ident, $feature:literal, $format:ty) => {
        paste! {
            #[test]
            #[cfg(feature = $feature)]
            fn [<test_configwrapper_ $name>]() {
                use configura::format::$format;

                let temp_dir = tempdir().unwrap();
                let temp_path = temp_dir.path().to_path_buf();
                let mut config1: ConfigWrapper<Data, $format> = ConfigWrapper::new(temp_path.clone()).unwrap();

                config1.name = "John Doe".to_string();
                config1.age = 31;
                config1.save().unwrap();

                let mut config2: ConfigWrapper<Data, $format> = ConfigWrapper::new(temp_path).unwrap();

                assert_eq!(config2.name, "");
                assert_eq!(config2.age, 0);

                config2.load().unwrap();

                assert_eq!(config2.name, "John Doe");
                assert_eq!(config2.age, 31);
            }

            #[test]
            #[cfg(feature = $feature)]
            fn [<test_configwrapper_ $name _with_mirror>]() {
                use configura::format::$format;

                let temp_dir = tempdir().unwrap();
                let temp_dir_mirror = tempdir().unwrap();
                let temp_path = temp_dir.path().to_path_buf();

                let mut config: ConfigWrapper<Data, $format> = ConfigWrapper::new(temp_path).unwrap();
                config.set_mirror(temp_dir_mirror.path());
                config.load().unwrap();

                config.name = "John Doe".to_string();
                config.age = 31;

                config.save().unwrap();

                drop(temp_dir);

                config.load().unwrap();

                assert_eq!(config.name, "John Doe");
                assert_eq!(config.age, 31);

                drop(temp_dir_mirror);

                config.load().unwrap();

                assert_eq!(config.name, "John Doe");
                assert_eq!(config.age, 31);
            }

            #[test]
            #[cfg(feature = $feature)]
            fn [<test_configwrapper_ $name _with_mirror_and_no_self_healing>]() {
                use configura::format::$format;
                use configura::Error;

                let temp_dir = tempdir().unwrap();
                let temp_dir_mirror = tempdir().unwrap();
                let temp_path = temp_dir.path().to_path_buf();

                let mut config: ConfigWrapper<Data, $format> = ConfigWrapper::new(temp_path).unwrap();
                config.set_self_healing(false);
                config.set_mirror(temp_dir_mirror.path());

                config.name = "John Doe".to_string();
                config.age = 31;

                config.save().unwrap();

                drop(temp_dir);

                config.load().unwrap();

                assert_eq!(config.name, "John Doe");
                assert_eq!(config.age, 31);

                drop(temp_dir_mirror);

                assert_eq!(config.load(), Err(Error::LoadFailure));
            }
        }
    };
}

test_configwrapper!(json, "json", JsonFormat);
test_configwrapper!(postcard, "postcard", PostcardFormat);
test_configwrapper!(toml, "toml", TomlFormat);
test_configwrapper!(yaml, "yaml", YamlFormat);
