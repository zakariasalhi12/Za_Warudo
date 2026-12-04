use crate::helper;
use std::path::PathBuf;

pub fn fallback_file() -> Option<PathBuf> {
    let appdata = std::env::var("APPDATA").ok()?;
    let program_name = helper::global::program_name();
    Some(
        PathBuf::from(appdata)
            .join("Microsoft")
            .join("Windows")
            .join(format!("{}.txt", program_name)),
    )
}
