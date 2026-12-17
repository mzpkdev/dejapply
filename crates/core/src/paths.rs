use std::fs;
use std::path::{Path, PathBuf};

use directories::ProjectDirs;

use crate::{Error, Result};

/// Environment variable that overrides where the database and resume files live.
pub const DATA_DIR_ENV: &str = "DEJAPPLY_DATA_DIR";

// Shared with the installer, which removes only the old executables and desktop files.
const LEGACY_APP_NAME: &str = include_str!("../legacy-app-name.txt");

/// Never open an empty database if moving the existing one failed.
fn migrate_legacy_dir(legacy: &Path, current: &Path) -> Result<()> {
    if current.try_exists().map_err(Error::io(current))? {
        return Ok(());
    }
    let metadata = match fs::metadata(legacy) {
        Ok(metadata) => metadata,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(source) => return Err(Error::io(legacy)(source)),
    };
    if !metadata.is_dir() {
        return Err(Error::invalid(format!(
            "Expected a directory at {}",
            legacy.display()
        )));
    }
    // Some platforms use a separate parent directory per app.
    if let Some(parent) = current.parent() {
        fs::create_dir_all(parent).map_err(Error::io(parent))?;
    }
    match fs::rename(legacy, current) {
        Ok(()) => Ok(()),
        // The desktop app and MCP server can start together.
        Err(err) if err.kind() == std::io::ErrorKind::NotFound && current.is_dir() => Ok(()),
        Err(source) => Err(Error::io(legacy)(source)),
    }
}

/// The folder holding the database and the stored resume files.
#[derive(Debug, Clone)]
pub struct DataDir(PathBuf);

impl DataDir {
    /// `$DEJAPPLY_DATA_DIR` when set, else the platform data directory
    /// (`~/.local/share/dejapply` on Linux).
    pub fn resolve() -> Result<Self> {
        if let Some(dir) = std::env::var_os(DATA_DIR_ENV).filter(|dir| !dir.is_empty()) {
            return Ok(Self(dir.into()));
        }
        let current = ProjectDirs::from("", "", "dejapply").ok_or(Error::NoDataDir)?;
        let legacy = ProjectDirs::from("", "", LEGACY_APP_NAME.trim()).ok_or(Error::NoDataDir)?;
        migrate_legacy_dir(legacy.data_dir(), current.data_dir())?;
        Ok(Self::at(current.data_dir()))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moves_the_entire_legacy_directory_once() {
        let root = tempfile::tempdir().unwrap();
        let legacy = root.path().join(LEGACY_APP_NAME.trim());
        let current = root.path().join("dejapply");
        fs::create_dir_all(legacy.join("resumes")).unwrap();
        fs::write(legacy.join("tracker.db"), b"original").unwrap();

        migrate_legacy_dir(&legacy, &current).unwrap();
        migrate_legacy_dir(&legacy, &current).unwrap();

        assert!(!legacy.exists());
        assert!(current.join("resumes").is_dir());
        assert_eq!(fs::read(current.join("tracker.db")).unwrap(), b"original");
    }

    #[test]
    fn leaves_both_directories_alone_if_destination_exists() {
        let root = tempfile::tempdir().unwrap();
        let legacy = root.path().join("old");
        let current = root.path().join("new");
        fs::create_dir(&legacy).unwrap();
        fs::write(legacy.join("tracker.db"), b"original").unwrap();
        fs::create_dir(&current).unwrap();

        migrate_legacy_dir(&legacy, &current).unwrap();

        assert_eq!(fs::read(legacy.join("tracker.db")).unwrap(), b"original");
        assert!(current.read_dir().unwrap().next().is_none());
    }

    #[test]
    fn fresh_install_creates_nothing_during_migration() {
        let root = tempfile::tempdir().unwrap();
        migrate_legacy_dir(&root.path().join("old"), &root.path().join("new")).unwrap();
        assert!(root.path().read_dir().unwrap().next().is_none());
    }
}
