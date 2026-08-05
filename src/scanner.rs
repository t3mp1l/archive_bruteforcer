use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::archive;

pub fn scan_archives(dir: &Path) -> Vec<PathBuf> {
    let mut archives: Vec<PathBuf> = WalkDir::new(dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .filter(|e| archive::detect_format(e.path()).is_some())
        .map(|e| e.path().to_path_buf())
        .collect();
    archives.sort();
    archives
}
