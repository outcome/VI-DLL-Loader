//! Dynamically links/forwards mod `.ini` files between `DLL_Loader/dlls/` and `DLL_Loader/configs/`
//! using NTFS hardlinks (no admin/dev-mode required, zero hooks, works inside DllMain).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::sys::{hard_link, same_file};

fn list_inis(dir: &Path) -> BTreeMap<String, PathBuf> {
    let mut map = BTreeMap::new();
    let Ok(rd) = fs::read_dir(dir) else {
        return map;
    };
    for entry in rd.flatten() {
        if !entry.file_type().is_ok_and(|t| t.is_file()) {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.to_ascii_lowercase().ends_with(".ini") {
            map.entry(name.to_ascii_lowercase()).or_insert_with(|| entry.path());
        }
    }
    map
}

fn mtime(p: &Path) -> Option<SystemTime> {
    fs::metadata(p).ok()?.modified().ok()
}

fn link_or_copy(src: &Path, dst: &Path) {
    if hard_link(src, dst).is_ok() {
        return;
    }
    // Fallback for filesystems without hardlink support (e.g. exFAT/FAT32): copy if contents differ.
    if let (Ok(a), Ok(b)) = (fs::read(src), fs::read(dst))
        && a == b
    {
        return;
    }
    let _ = fs::copy(src, dst);
}

fn replace_link(newer: &Path, older: &Path) {
    // Only replace if hardlinkable or contents actually differ.
    if hard_link(newer, older).is_err() {
        let same_bytes = matches!((fs::read(newer), fs::read(older)), (Ok(a), Ok(b)) if a == b);
        if same_bytes {
            return;
        }
        let _ = fs::remove_file(older);
        if hard_link(newer, older).is_err() {
            let _ = fs::copy(newer, older);
        }
    }
}

/// Ensures every `.ini` in `dlls_dir` and `configs_dir` is hardlinked (or synced) across both.
pub fn sync_once(dlls_dir: &Path, configs_dir: &Path) {
    let dll_inis = list_inis(dlls_dir);
    let cfg_inis = list_inis(configs_dir);

    let mut all_keys: Vec<String> = dll_inis.keys().chain(cfg_inis.keys()).cloned().collect();
    all_keys.sort();
    all_keys.dedup();

    for key in all_keys {
        match (dll_inis.get(&key), cfg_inis.get(&key)) {
            (Some(d_path), None) => {
                let name = d_path.file_name().unwrap_or_default();
                link_or_copy(d_path, &configs_dir.join(name));
            }
            (None, Some(c_path)) => {
                let name = c_path.file_name().unwrap_or_default();
                link_or_copy(c_path, &dlls_dir.join(name));
            }
            (Some(d_path), Some(c_path)) => {
                if same_file(d_path, c_path) {
                    continue;
                }
                // Both exist as separate files (e.g. editor atomic save): keep the newer one.
                let (dm, cm) = (mtime(d_path), mtime(c_path));
                if dm > cm {
                    let _ = fs::remove_file(c_path);
                    replace_link(d_path, c_path);
                } else {
                    let _ = fs::remove_file(d_path);
                    replace_link(c_path, d_path);
                }
            }
            (None, None) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    fn tmp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let d = std::env::temp_dir().join(format!("vi_dll_loader_ini_{tag}_{nanos}"));
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn hardlinks_both_directions() {
        let root = tmp_dir("both");
        let dlls = root.join("dlls");
        let configs = root.join("configs");
        fs::create_dir_all(&dlls).unwrap();
        fs::create_dir_all(&configs).unwrap();

        // Mod creates ini in dlls/
        fs::write(dlls.join("viewport-options.ini"), "fov = 1.5\n").unwrap();
        // User places ini in configs/
        fs::write(configs.join("uw-options.ini"), "auto_res = true\n").unwrap();

        sync_once(&dlls, &configs);

        assert!(same_file(&dlls.join("viewport-options.ini"), &configs.join("viewport-options.ini")));
        assert!(same_file(&dlls.join("uw-options.ini"), &configs.join("uw-options.ini")));
        assert_eq!(fs::read_to_string(configs.join("viewport-options.ini")).unwrap(), "fov = 1.5\n");
        assert_eq!(fs::read_to_string(dlls.join("uw-options.ini")).unwrap(), "auto_res = true\n");

        // Editing configs/ immediately reflects in dlls/
        fs::write(configs.join("uw-options.ini"), "auto_res = false\n").unwrap();
        assert_eq!(fs::read_to_string(dlls.join("uw-options.ini")).unwrap(), "auto_res = false\n");

        // Atomic save (replace file in configs/) re-links on next sync
        std::thread::sleep(Duration::from_millis(20));
        let tmp = configs.join("uw-options.ini.tmp");
        fs::write(&tmp, "auto_res = true\nfov_scale = 1.2\n").unwrap();
        fs::rename(&tmp, configs.join("uw-options.ini")).unwrap();
        assert!(!same_file(&dlls.join("uw-options.ini"), &configs.join("uw-options.ini")));

        sync_once(&dlls, &configs);
        assert!(same_file(&dlls.join("uw-options.ini"), &configs.join("uw-options.ini")));
        assert_eq!(
            fs::read_to_string(dlls.join("uw-options.ini")).unwrap(),
            "auto_res = true\nfov_scale = 1.2\n"
        );

        let _ = fs::remove_dir_all(root);
    }
}
