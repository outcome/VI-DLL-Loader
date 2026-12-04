//! Manages DLL_Loader/config.ini: auto-adds new DLLs from dlls/ (default enabled),
//! auto-removes missing DLLs, and parses enabled/disabled states.

use std::collections::HashSet;
use std::fs;
use std::path::Path;

const HEADER: &str = "\
# VI-DLL-Loader configuration
# DLLs in DLL_Loader/dlls/ are added/removed here automatically (default: enabled).
# Values: enabled / true / 1 / on  |  disabled / false / 0 / off
";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DllEntry {
    pub name: String,
    pub enabled: bool,
}

fn strip_comment(line: &str) -> &str {
    let mut end = line.len();
    for marker in ["//", ";", "#"] {
        if let Some(i) = line.find(marker) {
            end = end.min(i);
        }
    }
    line[..end].trim()
}

pub fn parse_bool(raw: &str) -> bool {
    let v = strip_comment(raw).trim();
    if v.eq_ignore_ascii_case("disabled")
        || v.eq_ignore_ascii_case("disable")
        || v.eq_ignore_ascii_case("false")
        || v == "0"
        || v.eq_ignore_ascii_case("off")
        || v.eq_ignore_ascii_case("no")
    {
        false
    } else {
        // enabled, enable, true, 1, on, yes, or empty -> enabled by default
        true
    }
}

fn parse_kv(line: &str) -> Option<(&str, &str)> {
    let clean = strip_comment(line);
    if clean.is_empty() {
        return None;
    }
    let (k, v) = clean.split_once('=')?;
    let k = k.trim();
    (!k.is_empty()).then_some((k, v.trim()))
}

fn scan_dlls(dlls_dir: &Path) -> Vec<String> {
    let Ok(rd) = fs::read_dir(dlls_dir) else {
        return Vec::new();
    };
    let mut names: Vec<String> = rd
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            name.to_ascii_lowercase().ends_with(".dll").then_some(name)
        })
        .collect();
    names.sort_by_key(|a| a.to_ascii_lowercase());
    names
}

/// Synchronizes `config_path` with the `.dll` files currently in `dlls_dir`.
/// Returns the list of DLLs with their resolved enabled/disabled status.
pub fn sync_config(config_path: &Path, dlls_dir: &Path) -> Vec<DllEntry> {
    let present = scan_dlls(dlls_dir);
    let present_lower: HashSet<String> = present.iter().map(|s| s.to_ascii_lowercase()).collect();

    let existing = fs::read_to_string(config_path).ok();
    let mut out_lines: Vec<String> = Vec::new();
    let mut seen_lower: HashSet<String> = HashSet::new();
    let mut entries: Vec<DllEntry> = Vec::new();
    let mut dirty = existing.is_none();

    if let Some(text) = &existing {
        for line in text.lines() {
            if let Some((k, v)) = parse_kv(line) {
                let kl = k.to_ascii_lowercase();
                if present_lower.contains(&kl) && seen_lower.insert(kl.clone()) {
                    // Preserve the exact disk filename casing while keeping the user's line formatting.
                    let disk_name = present
                        .iter()
                        .find(|p| p.to_ascii_lowercase() == kl)
                        .cloned()
                        .unwrap_or_else(|| k.to_string());
                    entries.push(DllEntry {
                        name: disk_name,
                        enabled: parse_bool(v),
                    });
                    out_lines.push(line.to_string());
                } else {
                    // DLL was removed from dlls/ (or duplicate key) -> drop line.
                    dirty = true;
                }
            } else {
                out_lines.push(line.to_string());
            }
        }
    } else {
        out_lines.extend(HEADER.lines().map(String::from));
        out_lines.push(String::new());
    }

    for dll in &present {
        let kl = dll.to_ascii_lowercase();
        if seen_lower.insert(kl) {
            entries.push(DllEntry {
                name: dll.clone(),
                enabled: true,
            });
            out_lines.push(format!("{dll} = enabled"));
            dirty = true;
        }
    }

    if dirty {
        let mut content = out_lines.join("\n");
        if !content.ends_with('\n') {
            content.push('\n');
        }
        let _ = fs::write(config_path, content);
    }

    entries
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn tmp_dir(tag: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let d = std::env::temp_dir().join(format!("vi_dll_loader_cfg_{tag}_{nanos}"));
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn parse_bool_variants() {
        for t in ["enabled", "ENABLED", "enable", "true", "TRUE", "1", "on", "ON", "yes", "enabled # note", ""] {
            assert!(parse_bool(t), "expected true for {t:?}");
        }
        for f in ["disabled", "DISABLED", "disable", "false", "FALSE", "0", "off", "OFF", "no", "off // note"] {
            assert!(!parse_bool(f), "expected false for {f:?}");
        }
    }

    #[test]
    fn auto_adds_and_removes_dlls() {
        let root = tmp_dir("sync");
        let dlls = root.join("dlls");
        let cfg = root.join("config.ini");
        fs::create_dir_all(&dlls).unwrap();
        fs::write(dlls.join("VIewport.dll"), b"").unwrap();
        fs::write(dlls.join("VI-Ultrawide.dll"), b"").unwrap();

        let list = sync_config(&cfg, &dlls);
        assert_eq!(list.len(), 2);
        assert!(list.iter().all(|e| e.enabled));

        // User disables VI-Ultrawide.dll using `0`, removes VIewport.dll, adds Foo.dll
        let text = fs::read_to_string(&cfg).unwrap().replace("VI-Ultrawide.dll = enabled", "VI-Ultrawide.dll = 0");
        fs::write(&cfg, text).unwrap();
        fs::remove_file(dlls.join("VIewport.dll")).unwrap();
        fs::write(dlls.join("Foo.dll"), b"").unwrap();

        let list2 = sync_config(&cfg, &dlls);
        assert_eq!(
            list2,
            vec![
                DllEntry { name: "VI-Ultrawide.dll".into(), enabled: false },
                DllEntry { name: "Foo.dll".into(), enabled: true },
            ]
        );
        let updated = fs::read_to_string(&cfg).unwrap();
        assert!(!updated.contains("VIewport.dll"));
        assert!(updated.contains("VI-Ultrawide.dll = 0"));
        assert!(updated.contains("Foo.dll = enabled"));

        let _ = fs::remove_dir_all(root);
    }
}
