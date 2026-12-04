//! Version info on the dll (publisher metadata; an anonymous dll scores worse with antivirus heuristics).
use std::{env, fs, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let (out, v) = (env::var("OUT_DIR").unwrap(), env::var("CARGO_PKG_VERSION").unwrap());
    let n = v.replace('.', ",");
    let rc = format!(
        r#"1 VERSIONINFO
FILEVERSION {n},0
PRODUCTVERSION {n},0
FILETYPE 2
BEGIN
  BLOCK "StringFileInfo" BEGIN BLOCK "040904b0" BEGIN
    VALUE "ProductName", "VI-DLL-Loader"
    VALUE "FileDescription", "DLL mod loader for VIctory (winmm.dll proxy)"
    VALUE "FileVersion", "{v}"
    VALUE "ProductVersion", "{v}"
    VALUE "OriginalFilename", "winmm.dll"
  END END
  BLOCK "VarFileInfo" BEGIN VALUE "Translation", 0x409, 1200 END
END
"#
    );
    let (src, obj) = (format!("{out}/version.rc"), format!("{out}/version.o"));
    fs::write(&src, rc).unwrap();
    match Command::new("x86_64-w64-mingw32-windres").args([&src, "-O", "coff", "-o", &obj]).status() {
        Ok(s) if s.success() => println!("cargo:rustc-cdylib-link-arg={obj}"),
        _ => println!("cargo:warning=windres not available: dll built without version info"),
    }
}
