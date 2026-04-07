mod error;
pub mod format;

pub use crate::error::Error;
use serde::{Deserialize, Serialize};
use std::{
    ops::{Deref, DerefMut},
    path::{Path, PathBuf},
};

pub trait ConfigData: Serialize + for<'de> Deserialize<'de> {
    fn file_name() -> &'static str;
}

pub trait Format {
    const EXTENSION: &'static str;

    fn serialize<T>(&self, data: &T, pretty: bool) -> Result<Vec<u8>, String>
    where
        T: Serialize;
    fn deserialize<T>(&self, bytes: &[u8]) -> Result<T, String>
    where
        T: for<'de> Deserialize<'de>;
}

pub struct ConfigWrapper<T, F> {
    pub data: T,

    path: PathBuf,
    mirror: Option<PathBuf>,
    formatter: F,
    pretty: bool,
}

impl<T, F> ConfigWrapper<T, F>
where
    T: ConfigData + Default + 'static,
    F: Format + Default,
{
    pub fn new<P>(path: P) -> Self
    where
        P: Into<PathBuf>,
    {
        Self {
            data: T::default(),
            path: path.into(),
            mirror: None,
            formatter: F::default(),
            pretty: false,
        }
    }

    pub fn with_formatter(mut self, formatter: F) -> Self {
        self.formatter = formatter;
        self
    }

    pub fn with_pretty(mut self, pretty: bool) -> Self {
        self.pretty = pretty;
        self
    }

    // END OF BUILDERS

    pub fn load(&mut self) -> Result<(), Error>
    where
        T: 'static,
    {
        let name = format!("{}.{}", T::file_name(), F::EXTENSION);
        let primary = self.path().join(&name);

        let bytes = if primary.is_file() {
            std::fs::read(&primary)?
        } else if let Some(mirror_dir) = self.mirror_path() {
            let mirror_path = mirror_dir.join(&name);
            std::fs::read(mirror_path)?
        } else {
            return Err(Error::LoadFailure);
        };

        let data: T = self.formatter.deserialize(&bytes)?;
        self.data = data;

        Ok(())
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn mirror_path(&self) -> Option<&Path> {
        self.mirror.as_deref()
    }

    pub fn save(&self) -> Result<(), Error> {
        let name = format!("{}.{}", T::file_name(), F::EXTENSION);
        let bytes = self.formatter.serialize(&self.data, self.pretty)?;

        std::fs::write(self.path().join(&name), &bytes)?;

        if let Some(mirror_dir) = self.mirror_path() {
            std::fs::write(mirror_dir.join(&name), &bytes)?;
        }

        Ok(())
    }
}

impl<T, F> Deref for ConfigWrapper<T, F> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.data
    }
}

impl<T, F> DerefMut for ConfigWrapper<T, F> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.data
    }
}
