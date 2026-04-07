use configura::{ConfigData, ConfigWrapper, format::JsonFormat};
use divan::{Bencher, black_box};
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

#[divan::bench(name = "config load (no mirror)")]
fn bench_config_load_no_mirror(b: Bencher) {
    let temp_dir = tempdir().unwrap();

    b.with_inputs(|| {
        let config: ConfigWrapper<Data, JsonFormat> = ConfigWrapper::new(temp_dir.path());

        config.save().unwrap();
        config
    })
    .bench_refs(|config| {
        config.load().unwrap();
        black_box(config);
    });
}

#[divan::bench(name = "config save (no mirror)")]
fn bench_config_save_no_mirror(b: Bencher) {
    let temp_dir = tempdir().unwrap();

    b.with_inputs(|| {
        let config: ConfigWrapper<Data, JsonFormat> = ConfigWrapper::new(temp_dir.path());

        config
    })
    .bench_refs(|config| {
        config.save().unwrap();
        black_box(config);
    });
}

#[divan::bench(name = "config load (mirror)")]
fn bench_config_load_mirror(b: Bencher) {
    let temp_dir = tempdir().unwrap();
    let temp_dir_mirror = tempdir().unwrap();

    b.with_inputs(|| {
        let mut config: ConfigWrapper<Data, JsonFormat> = ConfigWrapper::new(temp_dir.path());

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
fn bench_config_save_mirror(b: Bencher) {
    let temp_dir = tempdir().unwrap();
    let temp_dir_mirror = tempdir().unwrap();

    b.with_inputs(|| {
        let mut config: ConfigWrapper<Data, JsonFormat> = ConfigWrapper::new(temp_dir.path());

        config.set_mirror(temp_dir_mirror.path());
        config
    })
    .bench_refs(|config| {
        config.save().unwrap();
        black_box(config);
    });
}
