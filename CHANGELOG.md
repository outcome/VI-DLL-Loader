# Changelog

## Unreleased

### Verified
- Loads VI-Ultrawide (v0.1.9, unreleased) and it patches GTA VI v1.0.2.1 on CNF (`larp`), Mandy (Leonida) and PengVIn's `fast` branch under Proton, without any loader change. Install notes for each launcher are in the README.

## v0.1.0

First public release.

### Added
- Drop-in `winmm.dll` proxy for VIctory and its forks.
- Automatic discovery and loading of DLLs in `DLL_Loader/dlls/`.
- Automatic `config.ini` synchronization and per-mod enable/disable values.
- Hard-linked mod settings in `DLL_Loader/configs/`, including settings created after startup.
- Per-launch load results in `DLL_Loader/DLL_Loader.log`.
- MSVC/static-CRT Windows build with DLL version information.

### Verified
- VI-Ultrawide v0.1.6 loads and patches GTA VI v1.0.2.1 on VIctory-xmem, VIctory-xmem-RDNA3 and victory-linux-nvidia under Proton.
