//! The proxy: this dll is named winmm.dll, so VIctory loads it; it forwards everything to System32\winmm.dll.
#![allow(unsafe_code, non_snake_case)]

use std::ffi::c_void;
use std::sync::OnceLock;

use crate::sys::{GetProcAddress, GetSystemDirectoryW, LoadLibraryW, wide};

fn real(name: &[u8]) -> *mut c_void {
    static LIB: OnceLock<usize> = OnceLock::new();
    let lib = *LIB.get_or_init(|| {
        let mut b = [0u16; 512];
        let n = unsafe { GetSystemDirectoryW(b.as_mut_ptr(), 512) } as usize;
        let mut p = String::from_utf16_lossy(&b[..n]);
        p.push_str("\\winmm.dll");
        unsafe { LoadLibraryW(wide(&p).as_ptr()) as usize }
    });
    unsafe { GetProcAddress(lib as *mut c_void, name.as_ptr()) }
}

macro_rules! forward {
    ($name:ident, $sym:expr, ($($a:ident: $t:ty),*), $ret:ty, $fallback:expr) => {
        #[unsafe(no_mangle)]
        pub unsafe extern "system" fn $name($($a: $t),*) -> $ret {
            let p = real($sym);
            if p.is_null() {
                return $fallback;
            }
            let f: unsafe extern "system" fn($($t),*) -> $ret = unsafe { std::mem::transmute(p) };
            unsafe { f($($a),*) }
        }
    };
}

// Imported directly by VIctory
forward!(timeBeginPeriod, b"timeBeginPeriod\0", (period: u32), u32, 0);
forward!(timeEndPeriod, b"timeEndPeriod\0", (period: u32), u32, 0);
forward!(timeGetTime, b"timeGetTime\0", (), u32, 0);
forward!(timeGetDevCaps, b"timeGetDevCaps\0", (ptc: *mut c_void, cbtc: u32), u32, 0);
forward!(timeGetSystemTime, b"timeGetSystemTime\0", (pmmt: *mut c_void, cbmmt: u32), u32, 0);
forward!(timeSetEvent, b"timeSetEvent\0", (delay: u32, res: u32, cb: *mut c_void, user: usize, event: u32), u32, 0);
forward!(timeKillEvent, b"timeKillEvent\0", (id: u32), u32, 0);

// Common winmm exports for compatibility with other mods or system components
forward!(PlaySoundA, b"PlaySoundA\0", (psz: *const u8, hmod: *mut c_void, fdw: u32), i32, 0);
forward!(PlaySoundW, b"PlaySoundW\0", (psz: *const u16, hmod: *mut c_void, fdw: u32), i32, 0);
forward!(sndPlaySoundA, b"sndPlaySoundA\0", (psz: *const u8, fu: u32), i32, 0);
forward!(sndPlaySoundW, b"sndPlaySoundW\0", (psz: *const u16, fu: u32), i32, 0);
forward!(joyGetNumDevs, b"joyGetNumDevs\0", (), u32, 0);
forward!(joyGetPos, b"joyGetPos\0", (id: u32, pji: *mut c_void), u32, 165);
forward!(joyGetPosEx, b"joyGetPosEx\0", (id: u32, pji: *mut c_void), u32, 165);
forward!(joyGetDevCapsA, b"joyGetDevCapsA\0", (id: usize, pjc: *mut c_void, cbjc: u32), u32, 165);
forward!(joyGetDevCapsW, b"joyGetDevCapsW\0", (id: usize, pjc: *mut c_void, cbjc: u32), u32, 165);
forward!(mciSendCommandA, b"mciSendCommandA\0", (id: u32, msg: u32, p1: usize, p2: usize), u32, 0);
forward!(mciSendCommandW, b"mciSendCommandW\0", (id: u32, msg: u32, p1: usize, p2: usize), u32, 0);
forward!(mciSendStringA, b"mciSendStringA\0", (cmd: *const u8, ret: *mut u8, len: u32, cb: *mut c_void), u32, 0);
forward!(mciSendStringW, b"mciSendStringW\0", (cmd: *const u16, ret: *mut u16, len: u32, cb: *mut c_void), u32, 0);
forward!(mciGetErrorStringA, b"mciGetErrorStringA\0", (err: u32, text: *mut u8, len: u32), i32, 0);
forward!(mciGetErrorStringW, b"mciGetErrorStringW\0", (err: u32, text: *mut u16, len: u32), i32, 0);
