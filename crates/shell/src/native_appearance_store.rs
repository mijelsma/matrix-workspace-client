use std::{
    fs::{self, File},
    io::{ErrorKind, Read, Write},
    path::{Path, PathBuf},
};

use directories::BaseDirs;
use gpui_kit::{App, BackgroundExecutor};
use matrix_workspace_core::{
    AppearancePreference, AppearancePreferenceStore, AppearanceStorageFuture,
    AppearanceStorageUnavailable,
};
use tempfile::NamedTempFile;

pub(crate) struct AppearanceStore {
    config_directory: Option<PathBuf>,
    executor: BackgroundExecutor,
}

impl AppearanceStore {
    pub(crate) fn new(cx: &App) -> Self {
        Self {
            config_directory: BaseDirs::new()
                .map(|dirs| dirs.config_dir().join("matrix-workspace-client")),
            executor: cx.background_executor().clone(),
        }
    }

    fn run<T: Send + 'static>(
        &self,
        operation: impl FnOnce(&Path) -> std::io::Result<T> + Send + 'static,
    ) -> AppearanceStorageFuture<T> {
        let directory = self.config_directory.clone();
        let task = self.executor.spawn(async move {
            let directory = directory.as_deref().ok_or(AppearanceStorageUnavailable)?;
            operation(directory).map_err(|_| AppearanceStorageUnavailable)
        });
        Box::pin(task)
    }
}

impl AppearancePreferenceStore for AppearanceStore {
    fn load(&self) -> AppearanceStorageFuture<AppearancePreference> {
        self.run(load_preference)
    }

    fn save(&self, preference: AppearancePreference) -> AppearanceStorageFuture<()> {
        self.run(move |directory| save_preference(directory, preference))
    }
}

const FILE_NAME: &str = "appearance";

fn load_preference(directory: &Path) -> std::io::Result<AppearancePreference> {
    let file = match File::open(directory.join(FILE_NAME)) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Ok(AppearancePreference::System);
        }
        Err(error) => return Err(error),
    };
    let mut value = String::new();
    file.take(32).read_to_string(&mut value)?;
    Ok(AppearancePreference::from_storage(&value))
}

fn save_preference(directory: &Path, preference: AppearancePreference) -> std::io::Result<()> {
    fs::create_dir_all(directory)?;
    let mut staged = NamedTempFile::new_in(directory)?;
    staged.write_all(preference.storage_value().as_bytes())?;
    // Keep an earlier valid preference if a save fails before replacement.
    staged.as_file().sync_all()?;
    staged.persist(directory.join(FILE_NAME))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restores_all_choices_and_uses_system_for_missing_or_unknown_records() {
        let temp = tempfile::tempdir().unwrap();
        let directory = temp.path().join("new-config");
        assert_eq!(
            load_preference(&directory).unwrap(),
            AppearancePreference::System
        );
        for preference in AppearancePreference::OPTIONS {
            save_preference(&directory, preference).unwrap();
            assert_eq!(load_preference(&directory).unwrap(), preference);
        }
        fs::write(directory.join(FILE_NAME), "unknown").unwrap();
        assert_eq!(
            load_preference(&directory).unwrap(),
            AppearancePreference::System
        );
    }

    #[test]
    fn surfaces_filesystem_errors() {
        let temp = tempfile::tempdir().unwrap();
        let directory = temp.path().join("occupied");
        fs::write(&directory, []).unwrap();
        assert!(save_preference(&directory, AppearancePreference::Dark).is_err());
        assert!(load_preference(&directory).is_err());
    }
}
