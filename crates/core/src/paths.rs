use std::path::{Path, PathBuf};

use directories::ProjectDirs;

use crate::{Error, Result};

/// Environment variable that overrides where the database and resume files live.
pub const DATA_DIR_ENV: &str = "HOPESNDREAMS_DATA_DIR";

/// The folder holding the database and the stored resume files.
#[derive(Debug, Clone)]
pub struct DataDir(PathBuf);

impl DataDir {
    /// `$HOPESNDREAMS_DATA_DIR` when set, else the platform data directory
    /// (`~/.local/share/hopesndreams` on Linux).
    pub fn resolve() -> Result<Self> {
        if let Some(dir) = std::env::var_os(DATA_DIR_ENV).filter(|dir| !dir.is_empty()) {
            return Ok(Self(dir.into()));
        }
        ProjectDirs::from("", "", "hopesndreams")
            .map(|dirs| Self(dirs.data_dir().to_path_buf()))
            .ok_or(Error::NoDataDir)
    }

    pub fn at(path: impl Into<PathBuf>) -> Self {
        Self(path.into())
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn database(&self) -> PathBuf {
        self.0.join("tracker.db")
    }

    pub fn resumes(&self) -> PathBuf {
        self.0.join("resumes")
    }

    /// Your own resume templates, one folder each with template.html and style.css.
    pub fn templates(&self) -> PathBuf {
        self.0.join("templates")
    }

    pub(crate) fn create(&self) -> Result<()> {
        for dir in [self.path().to_path_buf(), self.resumes(), self.templates()] {
            std::fs::create_dir_all(&dir).map_err(|source| Error::Io { path: dir, source })?;
        }
        Ok(())
    }
}
