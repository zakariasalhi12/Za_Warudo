
use std::{ path::{Path, PathBuf}};
use sysinfo::Disks;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use windows::Win32::Storage::FileSystem::*;
use windows::{core::PCWSTR};

fn wide_to_string(buf: &[u16]) -> String {
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len])
}

pub fn drive_roots() -> Vec<PathBuf> {
    Disks::new_with_refreshed_list()
        .list()
        .iter()
        .map(|d| d.mount_point().to_path_buf())
        .collect()
}

pub fn collect_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    // for d in [
    //     dirs::desktop_dir(),
    //     dirs::document_dir(),
    //     dirs::download_dir(),
    //     dirs::picture_dir(),
    //     dirs::video_dir(),
    //     dirs::audio_dir(),
    // ]
    // .into_iter()
    // .flatten()
    // {
        // roots.push(d);
    // }
    roots.extend(drive_roots());
    // roots.sort();
    roots
}

pub fn is_excluded_dir(p: &Path) -> bool {
    let excluded = [
        "windows",
        "program files",
        "program files (x86)",
        "programdata",
        "$recycle.bin",
        "system volume information",
        "recovery",
        "perflogs",
        "documents and settings",
    ];
    for component in p.components() {
        if let std::path::Component::Normal(name) = component {
            let name = name.to_string_lossy().to_lowercase();
            if excluded.contains(&name.as_str()) {
                return true;
            }
        }
    }
    false
}

pub fn extract_files_stealthy(ext: Vec<String>, root: &Path) -> Vec<PathBuf> {
    let mut targets = Vec::new();

    for ext in ext {
        let pattern = root.join(ext);
        let wide_path: Vec<u16> = OsStr::new(&pattern).encode_wide().chain(std::iter::once(0)).collect();

        unsafe {
            let mut data = WIN32_FIND_DATAW::default();
            // FindFirstFileExW returns Result<HANDLE, Error>
            let handle_result = FindFirstFileExW(
                PCWSTR(wide_path.as_ptr()),
                FindExInfoBasic,
                &mut data as *mut _ as *mut _,
                FindExSearchNameMatch,
                None,
                FIND_FIRST_EX_FLAGS(0),
            );

            let handle = match handle_result {
                Ok(h) => h,
                Err(_) => continue,
            };

            loop {
                let name = wide_to_string(&data.cFileName);
                if name != "." && name != ".." {
                    targets.push(root.join(name));
                }
                // FindNextFileW takes &mut WIN32_FIND_DATAW and returns Result<(), Error>
                if FindNextFileW(handle, &mut data).is_err() {
                    break;
                }
            }
            let _ = FindClose(handle);
        }
    }
    targets
}

fn subdirs(parent: &Path) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let pattern = parent.join("*");
    let wide_path: Vec<u16> = OsStr::new(&pattern).encode_wide().chain(std::iter::once(0)).collect();

    unsafe {
        let mut data = WIN32_FIND_DATAW::default();
        let handle_result = FindFirstFileExW(
            PCWSTR(wide_path.as_ptr()),
            FindExInfoBasic,
            &mut data as *mut _ as *mut _,
            FindExSearchNameMatch,
            None,
            FIND_FIRST_EX_FLAGS(0),
        );
        let handle = match handle_result {
            Ok(h) => h,
            Err(_) => return dirs,
        };

        loop {
            let name = wide_to_string(&data.cFileName);
            if name != "." && name != ".." {
                dirs.push(parent.join(&name));
            }
            if FindNextFileW(handle, &mut data).is_err() {
                break;
            }
        }
        let _ = FindClose(handle);
    }
    dirs
}


pub fn walk_volume(root: &Path, ext: Vec<String>) -> Vec<PathBuf> {
    use std::collections::VecDeque;

    let mut found = Vec::new();
    let mut queue: VecDeque<PathBuf> = VecDeque::new();
    queue.push_back(root.to_path_buf());

    while let Some(dir) = queue.pop_front() {
        if is_excluded_dir(&dir) {
            continue;
        }

        // Collect matching files in this directory.
        found.extend(extract_files_stealthy(ext.clone(), &dir));

        // Enqueue immediate subdirectories.
        for sub in subdirs(&dir) {
            queue.push_back(sub);
        }

        // std::thread::sleep(Duration::from_millis(15));
    }
    found
}