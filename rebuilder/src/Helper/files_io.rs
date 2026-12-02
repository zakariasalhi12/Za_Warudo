use std::path::{Path, PathBuf};
use crate::Helper;

pub fn file_size(file: &Path) -> u64 {
    std::fs::metadata(file).map(|m| m.len()).unwrap_or(0)
}

pub fn get_file_extension(file: &Path) -> String {
    let Some(ext) = file.extension().and_then(|e| e.to_str()) else {
        return "".to_string();
    };

    return format!(".{}", ext.to_lowercase());
}

pub fn fallback_file() -> Option<PathBuf> {
    let appdata = std::env::var("APPDATA").ok()?;
    let program_name = Helper::global::program_name();
    Some(
        PathBuf::from(appdata)
            .join("Microsoft")
            .join("Windows")
            .join(format!("{}.txt", program_name)),
    )
}