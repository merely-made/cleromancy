// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The persisted Today layout setting, written by the program as JSON beside
//! the window placement.

use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct TodaySettings {
    keep_form_beside: bool,
}

pub(super) struct TodayLayoutStore {
    path: Option<PathBuf>,
    saved: bool,
}

impl TodayLayoutStore {
    /// `None` keeps the setting in memory only (scenario runs).
    pub(super) fn load(path: Option<PathBuf>) -> Self {
        let saved = path
            .as_deref()
            .map(read)
            .unwrap_or_default()
            .keep_form_beside;
        Self { path, saved }
    }

    pub(super) fn keep_form_beside(&self) -> bool {
        self.saved
    }

    /// Write the setting when it changed since the last save.
    pub(super) fn sync(&mut self, keep_form_beside: bool) {
        if keep_form_beside == self.saved {
            return;
        }
        self.saved = keep_form_beside;
        let Some(path) = &self.path else { return };
        let settings = TodaySettings { keep_form_beside };
        let result = serde_json::to_vec(&settings)
            .map_err(std::io::Error::other)
            .and_then(|bytes| muniment::atomic_file::write_bytes_atomic(path, &bytes));
        if let Err(error) = result {
            eprintln!("Cleromancy could not save its Today layout: {error}");
        }
    }
}

fn read(path: &Path) -> TodaySettings {
    std::fs::File::open(path)
        .ok()
        .and_then(|file| serde_json::from_reader(file).ok())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setting_survives_relaunch_and_ignores_damage() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("today.json");
        let mut store = TodayLayoutStore::load(Some(path.clone()));
        assert!(!store.keep_form_beside());
        store.sync(true);
        assert!(TodayLayoutStore::load(Some(path.clone())).keep_form_beside());
        store.sync(false);
        assert!(!TodayLayoutStore::load(Some(path.clone())).keep_form_beside());
        std::fs::write(&path, b"partial").unwrap();
        assert!(!TodayLayoutStore::load(Some(path)).keep_form_beside());
    }
}
