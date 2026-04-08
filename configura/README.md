# configura

[API Documentation](https://docs.rs/configura) | [Workspace](../README.md)

**configura** (Portuguese for "configure") is a Rust crate that provides a simple struct-based configuration loading and saving logic. This allows you to add configuration files to any Rust project.

## Key Features

- Easy to use and setup
- Supports multiple serialization formats out of the box (JSON, Postcard, TOML, YAML), gated by features
- Easy to implement more formats
- Supports a optional mirror path, which allows the crate to save to a mirror file and load from it if the primary file is not found
- Self-healing by default, if the primary file is not found but the mirror is, the crate will load from the mirror and automatically save to the primary again

## MSRV

| Version | MSRV | Edition |
| --- | --- | --- |
| 2.0.0 | 1.89 | 2024 |
| 1.0.0 - 1.1.0 | 1.78 | 2021 |

## Installation

In your `Cargo.toml`:

```toml
[dependencies]
configura = "2.0.0"  # by default it doesn't come with any formats
serde = { version = "1.0.228", features = ["derive"] }  # required since configura doesnt
                                                        # implement Serialize and Deserialize
                                                        # automatically for config data type

# optional features
configura = { version = "2.0.0", features = ["json"] }
```

## Crate Features

No features are enabled by default.

| Feature | Description |
| --- | --- |
| `json` | Adds `JsonFormat` for JSON serialization |
| `postcard` | Adds `PostcardFormat` for Postcard serialization |
| `toml` | Adds `TomlFormat` for TOML serialization |
| `yaml` | Adds `YamlFormat` for YAML serialization |
| `full` | Enables all formats |

## Usage

Full examples can be found in the [examples](./examples) directory, remember to enable all features when running them (e.g. `cargo run --example simple --all-features`).

**Note:** This example requires the `json` feature and uses [tempfile](https://crates.io/crates/tempfile) for the creation of a temporary directory.

```rust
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
```

## Audits

From [cargo-audit](https://crates.io/crates/cargo-audit):

```bash
$ cargo audit
    Fetching advisory database from `https://github.com/RustSec/advisory-db.git`
      Loaded 1027 security advisories (from C:\Users\darkceptor44\.cargo\advisory-db)
    Updating crates.io index
    Scanning Cargo.lock for vulnerabilities (75 crate dependencies)
Crate:     fastrand
Version:   2.4.0
Warning:   yanked
Dependency tree:
fastrand 2.4.0
└── tempfile 3.27.0
    └── configura 2.0.0

warning: 1 allowed warning found
```

## Tests

The tests can be run with:

```bash
cargo test --all-features
```

## Benchmarks

The benchmarks can be run with:

```bash
cargo bench --all-features
```

```text
Timer precision: 100 ns
config                         fastest       │ slowest       │ median        │ mean          │ samples │ iters
├─ json                                      │               │               │               │         │
│  ├─ config load (mirror)     74.59 µs      │ 7.831 ms      │ 206.4 µs      │ 323.4 µs      │ 100     │ 100
│  ├─ config load (no mirror)  430 µs        │ 2.067 ms      │ 780.9 µs      │ 870.3 µs      │ 100     │ 100
│  ├─ config save (mirror)     1.849 ms      │ 4.554 ms      │ 2.34 ms       │ 2.41 ms       │ 100     │ 100
│  ╰─ config save (no mirror)  1.367 ms      │ 3.315 ms      │ 1.713 ms      │ 1.858 ms      │ 100     │ 100
├─ postcard                                  │               │               │               │         │
│  ├─ config load (mirror)     62.79 µs      │ 612.4 µs      │ 74.84 µs      │ 91.83 µs      │ 100     │ 100
│  ├─ config load (no mirror)  68.29 µs      │ 278 µs        │ 76.99 µs      │ 90.89 µs      │ 100     │ 100
│  ├─ config save (mirror)     1.816 ms      │ 4.016 ms      │ 2.393 ms      │ 2.486 ms      │ 100     │ 100
│  ╰─ config save (no mirror)  1.301 ms      │ 3.8 ms        │ 1.571 ms      │ 1.693 ms      │ 100     │ 100
├─ toml                                      │               │               │               │         │
│  ├─ config load (mirror)     81.69 µs      │ 1.291 ms      │ 227 µs        │ 302.4 µs      │ 100     │ 100
│  ├─ config load (no mirror)  493.8 µs      │ 1.742 ms      │ 696.2 µs      │ 727.5 µs      │ 100     │ 100
│  ├─ config save (mirror)     1.796 ms      │ 3.741 ms      │ 2.175 ms      │ 2.302 ms      │ 100     │ 100
│  ╰─ config save (no mirror)  1.356 ms      │ 3.433 ms      │ 1.539 ms      │ 1.703 ms      │ 100     │ 100
╰─ yaml                                      │               │               │               │         │
   ├─ config load (mirror)     95.19 µs      │ 5.558 ms      │ 224.9 µs      │ 359.6 µs      │ 100     │ 100
   ├─ config load (no mirror)  529.6 µs      │ 1.803 ms      │ 720.8 µs      │ 784.5 µs      │ 100     │ 100
   ├─ config save (mirror)     1.789 ms      │ 4.209 ms      │ 2.086 ms      │ 2.306 ms      │ 100     │ 100
   ╰─ config save (no mirror)  1.355 ms      │ 2.746 ms      │ 1.675 ms      │ 1.729 ms      │ 100     │ 100
```

## License

This project is licensed under the Mozilla Public License, version 2.0. See the [LICENSE](LICENSE) file for details.
