//! Win32 declarations and cross-platform filesystem helpers (for Linux unit tests).
#![allow(unsafe_code, non_snake_case)]

#[cfg(windows)]
use std::path::{Path, PathBuf};

#[cfg(windows)]
mod imp {
    use std::ffi::c_void;
    use std::os::windows::io::AsRawHandle;
    use std::path::{Path, PathBuf};

    #[repr(C)]
    #[derive(Default)]
    struct ByHandleFileInformation {
        file_attributes: u32,
        creation_time: [u32; 2],
        last_access_time: [u32; 2],
        last_write_time: [u32; 2],
        volume_serial_number: u32,
        file_size_high: u32,
        file_size_low: u32,
        number_of_links: u32,
        file_index_high: u32,
        file_index_low: u32,
    }

    unsafe extern "system" {
        pub fn LoadLibraryW(name: *const u16) -> *mut c_void;
        pub fn GetProcAddress(m: *mut c_void, name: *const u8) -> *mut c_void;
        pub fn GetSystemDirectoryW(buf: *mut u16, n: u32) -> u32;
        pub fn GetModuleHandleExW(flags: u32, addr: *const c_void, out: *mut *mut c_void) -> i32;
        pub fn GetModuleFileNameW(m: *mut c_void, buf: *mut u16, n: u32) -> u32;
        pub fn DisableThreadLibraryCalls(m: *mut c_void) -> i32;
        fn CreateHardLinkW(new_file: *const u16, existing_file: *const u16, sec_attrs: *mut c_void) -> i32;
        fn GetFileInformationByHandle(handle: *mut c_void, info: *mut ByHandleFileInformation) -> i32;
    }

    pub fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    pub fn wide_path(p: &Path) -> Vec<u16> {
        use std::os::windows::ffi::OsStrExt;
        p.as_os_str().encode_wide().chain(Some(0)).collect()
    }

    /// Directory containing this DLL (i.e. the game directory next to victory.exe).
    #[allow(dead_code)]
    pub fn dll_dir() -> PathBuf {
        let mut m = std::ptr::null_mut();
        let mut buf = [0u16; 1024];
        unsafe {
            GetModuleHandleExW(4 | 2, dll_dir as *const c_void, &mut m); // FROM_ADDRESS | UNCHANGED_REFCOUNT
            let n = GetModuleFileNameW(m, buf.as_mut_ptr(), 1024) as usize;
            PathBuf::from(String::from_utf16_lossy(&buf[..n]))
                .parent()
                .map(|p| p.to_path_buf())
                .unwrap_or_default()
        }
    }

    /// Creates a hardlink at `link` pointing to `existing`.
    pub fn hard_link(existing: &Path, link: &Path) -> std::io::Result<()> {
        let ok = unsafe { CreateHardLinkW(wide_path(link).as_ptr(), wide_path(existing).as_ptr(), std::ptr::null_mut()) };
        if ok != 0 {
            Ok(())
        } else {
            Err(std::io::Error::last_os_error())
        }
    }

    fn file_id(p: &Path) -> Option<(u32, u32, u32)> {
        let f = std::fs::File::open(p).ok()?;
        let mut info = ByHandleFileInformation::default();
        let ok = unsafe { GetFileInformationByHandle(f.as_raw_handle(), &mut info) };
        (ok != 0).then_some((info.volume_serial_number, info.file_index_high, info.file_index_low))
    }

    pub fn same_file(a: &Path, b: &Path) -> bool {
        matches!((file_id(a), file_id(b)), (Some(x), Some(y)) if x == y)
    }

    pub fn load_dll(path: &Path) -> Result<(), std::io::Error> {
        let h = unsafe { LoadLibraryW(wide_path(path).as_ptr()) };
        if h.is_null() {
            Err(std::io::Error::last_os_error())
        } else {
            Ok(())
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use std::os::unix::fs::MetadataExt;
    use std::path::{Path, PathBuf};

    #[allow(dead_code)]
    pub fn dll_dir() -> PathBuf {
        std::env::current_dir().unwrap_or_default()
    }

    pub fn hard_link(existing: &Path, link: &Path) -> std::io::Result<()> {
        std::fs::hard_link(existing, link)
    }

    pub fn same_file(a: &Path, b: &Path) -> bool {
        match (std::fs::metadata(a), std::fs::metadata(b)) {
            (Ok(ma), Ok(mb)) => ma.dev() == mb.dev() && ma.ino() == mb.ino(),
            _ => false,
        }
    }
}

pub use imp::*;

#[cfg(windows)]
pub fn loader_dir(base: &Path) -> PathBuf {
    base.join("DLL_Loader")
}
