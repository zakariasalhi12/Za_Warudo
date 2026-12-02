use std::{path::{Path, PathBuf},};

use crate::Helper;

pub fn validate_file(file: &Path) -> bool {
    if !file.exists() {
        return false;
    }

    if !file.is_file() {
        return false;
    }

    std::fs::File::open(file).is_ok()
}

pub fn get_file_extension(file: &Path) -> String {
    let Some(ext) = file.extension().and_then(|e| e.to_str()) else {
        return "".to_string();
    };

    return format!(".{}", ext.to_lowercase());
}

pub fn file_size(file: &Path) -> u64 {
    let metadata = std::fs::metadata(&file);
    let file_size_mb = metadata.map(|m| m.len() / (1024 * 1024)).unwrap_or(0);

    file_size_mb
}

pub fn fallback_file() -> Option<PathBuf> {
    let appdata = std::env::var("APPDATA").ok()?;
    let program_name = Helper::global_var::program_name();
    Some(
        PathBuf::from(appdata)
            .join("Microsoft")
            .join("Windows")
            .join(format!("{}.txt", program_name)),
    )
}