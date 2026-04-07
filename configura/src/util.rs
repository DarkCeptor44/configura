use std::path::{Path, PathBuf};

pub trait OptionalPath {
    fn into_optional(self) -> Option<PathBuf>;
}

impl OptionalPath for PathBuf {
    fn into_optional(self) -> Option<PathBuf> {
        Some(self)
    }
}

impl OptionalPath for &Path {
    fn into_optional(self) -> Option<PathBuf> {
        Some(self.to_path_buf())
    }
}

impl OptionalPath for Option<PathBuf> {
    fn into_optional(self) -> Option<PathBuf> {
        self
    }
}

impl OptionalPath for Option<&Path> {
    fn into_optional(self) -> Option<PathBuf> {
        self.map(std::path::Path::to_path_buf)
    }
}
