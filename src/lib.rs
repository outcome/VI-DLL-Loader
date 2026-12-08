//! VI-DLL-Loader: winmm.dll proxy for the GTA VI PC ports (VIctory, CNF/LARP, PengVIn, Mandy/Leonida) that loads mod DLLs from `DLL_Loader/dlls/`,
//! manages `DLL_Loader/config.ini` automatically, and links mod `.ini` files into `DLL_Loader/configs/`.
#![allow(unsafe_code)]

mod config;
mod ini_sync;
#[cfg(windows)]
mod proxy;
mod sys;

#[cfg(windows)]
mod loader {
    use std::ffi::c_void;
    use std::fs::{self, OpenOptions};
    use std::io::Write;
    use std::path::Path;
    use std::time::Duration;

    use crate::{config, ini_sync, sys};

    fn log_line(log_path: &Path, msg: &str) {
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(log_path) {
            let _ = writeln!(f, "{msg}");
        }
    }

    fn init() {
        let base = sys::dll_dir();
        let loader_dir = sys::loader_dir(&base);
        let dlls_dir = loader_dir.join("dlls");
        let configs_dir = loader_dir.join("configs");
        let config_path = loader_dir.join("config.ini");
        let log_path = loader_dir.join("DLL_Loader.log");

        let _ = fs::create_dir_all(&dlls_dir);
        let _ = fs::create_dir_all(&configs_dir);
        let _ = fs::write(&log_path, "");

        // Link any existing configs/*.ini into dlls/ before mods run DllMain.
        ini_sync::sync_once(&dlls_dir, &configs_dir);

        let entries = config::sync_config(&config_path, &dlls_dir);
        if entries.is_empty() {
            log_line(&log_path, "no DLLs found in DLL_Loader/dlls/");
        }

        for entry in entries {
            if !entry.enabled {
                log_line(&log_path, &format!("{}: disabled (skipped)", entry.name));
                continue;
            }
            let path = dlls_dir.join(&entry.name);
            match sys::load_dll(&path) {
                Ok(()) => log_line(&log_path, &format!("{}: loaded", entry.name)),
                Err(e) => log_line(&log_path, &format!("{}: failed to load ({e})", entry.name)),
            }
        }

        // Catch .ini files created synchronously during mod DllMain (e.g. uw-options.ini).
        ini_sync::sync_once(&dlls_dir, &configs_dir);

        // Watch for .ini files created asynchronously later (e.g. viewport-options.ini).
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(Duration::from_secs(1));
                ini_sync::sync_once(&dlls_dir, &configs_dir);
            }
        });
    }

    #[unsafe(no_mangle)]
    pub unsafe extern "system" fn DllMain(h: *mut c_void, reason: u32, _r: *mut c_void) -> i32 {
        if reason == 1 {
            unsafe { sys::DisableThreadLibraryCalls(h) };
            init();
        }
        1
    }
}
