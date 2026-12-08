# VI-DLL-Loader

A lightweight drop-in `winmm.dll` proxy that loads mod DLLs for GTA VI on the PC ports: VIctory, CNF / LARP, PengVIn and Mandy / Leonida, and their forks. Enable or disable individual mods in one ini, keep their settings organized, and change nothing in the ports themselves.

## Features

- **Automatic mod discovery**: every `.dll` in `DLL_Loader/dlls/` is added to `config.ini` and loaded by default.
- **Per-mod toggles**: set a mod to `disabled` without deleting or renaming its DLL.
- **Organized settings**: mod ini files are linked into `DLL_Loader/configs/`, including files created after startup.
- **Automatic cleanup**: removing a mod DLL also removes its entry from `config.ini`; your other entries and formatting stay intact.
- **Readable load log**: `DLL_Loader/DLL_Loader.log` reports which mods loaded, were skipped, or failed.
- **Drop-in proxy**: forwards `winmm.dll` calls to Windows' real system DLL; no port or game files are modified.

## Install

The loader goes next to the executable you actually launch, **not normally in the GTA VI game folder**. Pick your port:

<details>
<summary><b>VIctory &amp; PengVIn</b></summary>

<blockquote>

1. Download `winmm.dll` from the latest VI-DLL-Loader release and copy it next to `victory.exe` (`target/x86_64-pc-windows-msvc/release/`).
2. Create `DLL_Loader/dlls/` beside it and put your mod DLLs there, for example VI-Ultrawide's `dxgi.dll` renamed to `VI-Ultrawide.dll`:
   ```text
   victory.exe
   winmm.dll
   DLL_Loader/
     config.ini
     DLL_Loader.log
     dlls/
       VIewport.dll
       VI-Ultrawide.dll
     configs/
       viewport-options.ini
       uw-options.ini
   ```
   `config.ini`, the log and the settings files are created automatically; the ZIP release also includes the empty folder layout.
3. **Windows:** no override is needed. **Linux/Proton:** add `winmm=n,b` to the fork's `WINEDLLOVERRIDES`, keeping its own overrides.
   - VIctory xmem-family:
     ```sh
     ./run.sh play 'WINEDLLOVERRIDES=mmdevapi=b;d3d12,d3d12core,dxgi=n;d3dcompiler_47=n,b;winemenubuilder.exe=d;winmm=n,b'
     ```
   - PengVIn:
     ```sh
     ./run.sh play 'WINEDLLOVERRIDES=mmdevapi=b;d3dcompiler_47=n,b;winmm=n,b;winemenubuilder.exe=d'
     ```

</blockquote>
</details>

<details>
<summary><b>CNF / larp</b></summary>

<blockquote>

1. Put `winmm.dll` and the `DLL_Loader/` folder (same layout as above) next to `larp.exe`.
2. **Windows:** launch as usual. **Linux/Proton:** start CNF's launcher with `winmm=n,b`. It keeps its own `d3d12`/`dxgi` overrides and merges yours:
   ```sh
   GAME_DIR=/path/to/game WINEDLLOVERRIDES='winmm=n,b' LARP_EXE=/path/to/larp.exe ./launch-linux.sh
   ```

</blockquote>
</details>

<details>
<summary><b>Mandy (Leonida)</b></summary>

<blockquote>

1. Put `winmm.dll` and the `DLL_Loader/` folder (same layout as above) next to `leonida.exe` (`d3d12/target/x86_64-pc-windows-msvc/release/`).
2. **Windows:** launch as usual. **Linux/Proton:** add `winmm=n,b` to the overrides your launch command sets:
   ```sh
   WINEDLLOVERRIDES='d3d12,d3d12core=n;dxgi=n,b;d3dcompiler_47=n,b;mmdevapi=b;winmm=n,b;winemenubuilder.exe=d' \
     wine leonida.exe run /path/to/game/game_scarlett_master.exe --execute --console series-x
   ```

</blockquote>
</details>

Then start the game and check `DLL_Loader/DLL_Loader.log` for one `loaded` line per enabled mod.

To uninstall, close the game, remove `winmm.dll` and then delete `DLL_Loader/` if you no longer need its mods and settings.

## Configuration

### Enable or disable mods

`DLL_Loader/config.ini` is synchronized at every launch:

- New DLLs in `DLL_Loader/dlls/` are added as `<name>.dll = enabled`.
- Entries for removed DLLs are deleted automatically.
- Accepted enabled values: `enabled`, `true`, `1`, `on`, `yes`.
- Accepted disabled values: `disabled`, `false`, `0`, `off`, `no`.

Example:

```ini
VIewport.dll = enabled
VI-Ultrawide.dll = disabled
```

Restart the game after changing this file.

### Mod settings

`DLL_Loader/configs/` contains hard links to the ini files in `DLL_Loader/dlls/`. Edit settings in either place; both names refer to the same file. Links are restored at startup and checked once per second while the game runs, so mods that create their ini later need no special support.

## How it works

1. The port's executable (`victory.exe`, `larp.exe`, `leonida.exe`) loads the proxy as `winmm.dll`.
2. The proxy loads Windows' real `winmm.dll` and forwards its exports.
3. The loader synchronizes `config.ini`, loads each enabled DLL from `DLL_Loader/dlls/`, and records the result in `DLL_Loader.log`.
4. A small background task keeps mod settings linked into `DLL_Loader/configs/`.

## Tested on

| Fork | Mod | Result | OS | Hardware |
|---|---|---|---|---|
| [lobomfz/VIctory-xmem](https://github.com/lobomfz/VIctory-xmem) | VI-Ultrawide v0.1.6 | 3440x1440, 115 patches | Arch | 7900XTX |
| [Tim-van-Oudheusden/VIctory-xmem-RDNA3](https://github.com/Tim-van-Oudheusden/VIctory-xmem-RDNA3) | VI-Ultrawide v0.1.6 | 3440x1440, 125 patches | Arch | 7900XTX |
| [dfmbrollins/victory-linux-nvidia](https://github.com/dfmbrollins/victory-linux-nvidia) | VI-Ultrawide v0.1.6 | 3440x1440, 115 patches | Arch | RTX 3060 |
| CNF (`larp`) | VI-Ultrawide v0.1.9 (unreleased) | 3440x1440, 128 patches, world/menus/map checked | Arch | RTX 3060 |
| Mandy (Leonida) | VI-Ultrawide v0.1.9 (unreleased) | 3440x1440, 128 patches, world/menus/map checked | Arch | RTX 3060 |
| [lobomfz/PengVIn](https://github.com/lobomfz/PengVIn) `fast` branch | VI-Ultrawide v0.1.9 (unreleased) | 3440x1440, 120-128 patches, world/menus/map checked | Arch | 7900XTX |

## Feedback

Issues are very welcome and appreciated: load failures, proxy compatibility, configuration problems, or results on another fork. Please [open an issue](https://github.com/outcome/VI-DLL-Loader/issues) with your fork, OS, GPU, `DLL_Loader/config.ini` and `DLL_Loader/DLL_Loader.log`.

## Build

```sh
cargo test --target x86_64-unknown-linux-gnu
cargo xwin build --release   # on Linux (cargo install cargo-xwin); plain cargo build --release on Windows
```

Output: `target/x86_64-pc-windows-msvc/release/winmm.dll`. The version info needs mingw's `x86_64-w64-mingw32-windres`.
