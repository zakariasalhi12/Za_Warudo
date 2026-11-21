use std::fs;
use dirs::desktop_dir;
use std::{path::PathBuf};

// use walkdir::WalkDir;

// fn collect_roots() -> Vec<std::path::PathBuf> {
//     let mut roots = Vec::new();

//     // 1. User profile data dirs (via `dirs` crate)
//     for d in [
//         dirs::desktop_dir(),
//         dirs::document_dir(),
//         dirs::download_dir(),
//         dirs::picture_dir(),
//         dirs::video_dir(),
//         dirs::audio_dir(),
//         dirs::data_dir(),   // %APPDATA%\Roaming
//         dirs::data_local_dir(), // %APPDATA%\Local
//     ].into_iter().flatten() {
//         roots.push(d);
//     }

//     // 2. Drive roots (C:\, D:\, etc.)
//     //    Windows: use `sysinfo` or `windows` crate to list drives
//     roots
// }


pub fn black_list() -> Vec<String> {
    vec![
    ".exe".to_string(),
    ".sys".to_string(),
    ".dll".to_string(),
    ".link".to_string(),
    ".ini".to_string(),
    ".inf".to_string(),
    ".cab".to_string(),
    ".bat".to_string(),
    ".cmd".to_string(),
    ".ps1".to_string(),
    ".drv".to_string(),
    ".ico".to_string(),
    ".scr".to_string(),
    ]
}