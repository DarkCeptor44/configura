// This Source Code Form is subject to the terms of the
// Mozilla Public License, v. 2.0. If a copy of the MPL was not distributed
// with this file, You can obtain one at http://mozilla.org/MPL/2.0/.

use configura::{ConfigData, ConfigWrapper};
use divan::{Bencher, black_box};
use pastey::paste;
use serde::{Deserialize, Serialize};
use tempfile::tempdir;

fn main() {
    divan::main();
}

#[derive(Deserialize, Serialize, Default)]
struct Data {
    name: String,
    age: u8,
}

impl ConfigData for Data {
    fn file_name() -> &'static str {
        "test"
    }
}

macro_rules! bench_format {
    ($name:ident, $format:ty) => {
        mod $name {
            use super::*;

            paste! {
                #[divan::bench(name = "config load (no mirror)")]
                fn [<bench_config_ $name _load_no_mirror>](b: Bencher) {
                    let temp_dir = tempdir().unwrap();
                    let temp_path = temp_dir.path().to_path_buf();

                    b.with_inputs(|| {
                        let config: ConfigWrapper<Data, $format> = ConfigWrapper::new(temp_path.clone()).unwrap();

                        config.save().unwrap();
                        config
                    })
                    .bench_refs(|config| {
                        config.load().unwrap();
                        black_box(config);
                    });
                }

                #[divan::bench(name = "config save (no mirror)")]
                fn [<bench_config_ $name _save_no_mirror>](b: Bencher) {
                    let temp_dir = tempdir().unwrap();
                    let temp_path = temp_dir.path().to_path_buf();

                    b.with_inputs(|| {
                        let config: ConfigWrapper<Data, $format> = ConfigWrapper::new(temp_path.clone()).unwrap();

                        config
                    })
                    .bench_refs(|config| {
                        config.save().unwrap();
                        black_box(config);
                    });
                }

                #[divan::bench(name = "config load (mirror)")]
                fn [<bench_config_ $name _load_mirror>](b: Bencher) {
                    let temp_dir = tempdir().unwrap();
                    let temp_dir_mirror = tempdir().unwrap();
                    let temp_path = temp_dir.path().to_path_buf();

                    b.with_inputs(|| {
                        let mut config: ConfigWrapper<Data, $format> = ConfigWrapper::new(temp_path.clone()).unwrap();

                        config.set_mirror(temp_dir_mirror.path());
                        config.save().unwrap();
                        config
                    })
                    .bench_refs(|config| {
                        config.load().unwrap();
                        black_box(config);
                    });
                }

                #[divan::bench(name = "config save (mirror)")]
                fn [<bench_config_ $name _save_mirror>](b: Bencher) {
                    let temp_dir = tempdir().unwrap();
                    let temp_dir_mirror = tempdir().unwrap();
                    let temp_path = temp_dir.path().to_path_buf();

                    b.with_inputs(|| {
                        let mut config: ConfigWrapper<Data, $format> = ConfigWrapper::new(temp_path.clone()).unwrap();

                        config.set_mirror(temp_dir_mirror.path());
                        config
                    })
                    .bench_refs(|config| {
                        config.save().unwrap();
                        black_box(config);
                    });
                }
            }
        }
    };
}

bench_format!(json, configura::format::JsonFormat);
bench_format!(postcard, configura::format::PostcardFormat);
bench_format!(toml, configura::format::TomlFormat);
bench_format!(yaml, configura::format::YamlFormat);
