/*
 * Omnis Core Manager & Runtime Core Downloader
 *
 * Strictly separates:
 * - Bucket 1 (Bundled Non-GPL): 34 built-in permissive cores + optional permissive runtime cores
 *   (Ryubing MIT, Xenia Edge BSD-3, Cemu MPL-2.0, Iris MIT, SameBoy MIT, mGBA MPL-2.0).
 * - Bucket 2 (Runtime Core Downloader — GPL, NEVER bundled in repo or installer):
 *   Fetches official upstream builds at runtime into %APPDATA%\Omnis\cores\ and
 *   system assets (Dolphin Sys, PPSSPP assets) into %APPDATA%\Omnis\system\.
 *
 * Multi-Core Rule: Systems with a bundled non-GPL core ALWAYS default to the bundled
 * core out of the box, with optional one-click "Download Enhanced Core" upgrades.
 */
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock};

#[derive(Clone, Default, Serialize)]
pub struct DownloadProgress {
    pub active: bool,
    pub core_id: String,
    pub stage: String,
    pub bytes_done: u64,
    pub bytes_total: u64,
    pub percent: u8,
}

fn dl_progress_lock() -> &'static Mutex<DownloadProgress> {
    static DL: OnceLock<Mutex<DownloadProgress>> = OnceLock::new();
    DL.get_or_init(|| Mutex::new(DownloadProgress::default()))
}

pub fn get_download_progress() -> DownloadProgress {
    dl_progress_lock().lock().map(|g| g.clone()).unwrap_or_default()
}

fn set_dl_progress(active: bool, core_id: &str, stage: &str, done: u64, total: u64) {
    if let Ok(mut g) = dl_progress_lock().lock() {
        g.active = active;
        g.core_id = core_id.to_string();
        g.stage = stage.to_string();
        g.bytes_done = done;
        g.bytes_total = total;
        g.percent = if total > 0 { ((done.saturating_mul(100)) / total).min(100) as u8 } else { 0 };
    }
}

pub fn save_path_for_rom(rom_path: &str, ext: &str) -> PathBuf {
    let stem = Path::new(rom_path)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "game".to_string());
    let clean: String = stem.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == ' ' { c } else { '_' }).collect();
    saves_dir().join(format!("{clean}.{ext}"))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CoreSource {
    /// Direct URL to a .zip containing a *_libretro.dll
    BuildbotZip(&'static str),
    /// GitHub Releases API (`owner/repo`) + substring matcher (e.g. "windows-x64.zip")
    GitHubRelease { repo: &'static str, match_sub: &'static str, avoid_sub: &'static str },
    /// Forgejo Releases API (Ryubing on git.ryujinx.app)
    ForgejoRelease { api_url: &'static str, match_sub: &'static str, avoid_sub: &'static str },
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CoreKind {
    Libretro,
    Standalone,
}

#[derive(Clone, Copy)]
pub struct CoreSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub systems: &'static [&'static str],
    pub bucket: &'static str,     // "non-gpl" | "gpl"
    pub license: &'static str,
    pub kind: CoreKind,
    pub is_upgrade: bool,         // true when system already has a bundled non-GPL core
    pub dll_name: &'static str,   // for Libretro cores
    pub exe_hint: &'static str,   // for Standalone cores (lowercase substring of .exe)
    pub cli_mode: &'static str,   // "arg" | "cemu" | "rpcs3" | "xemu" | "vita3k"
    pub source: CoreSource,
    pub asset_zip: Option<(&'static str, &'static str)>, // (url, subdir under system/)
    pub note: &'static str,
}

const BB: &str = "https://buildbot.libretro.com/nightly/windows/x86_64/latest/";

pub const CORE_CATALOG: &[CoreSpec] = &[
    // --- Bucket 1: Permissive / File-Level Copyleft Runtime & Enhanced Cores ---
    CoreSpec {
        id: "sameboy",
        name: "SameBoy",
        systems: &["gb", "gbc"],
        bucket: "non-gpl",
        license: "MIT",
        kind: CoreKind::Libretro,
        is_upgrade: true,
        dll_name: "sameboy_libretro.dll",
        exe_hint: "",
        cli_mode: "",
        source: CoreSource::BuildbotZip("sameboy_libretro.dll.zip"),
        asset_zip: None,
        note: "Cycle-accurate Game Boy / GBC / SGB core (optional upgrade over bundled binjgb).",
    },
    CoreSpec {
        id: "mgba",
        name: "mGBA",
        systems: &["gba", "gb", "gbc"],
        bucket: "non-gpl",
        license: "MPL-2.0",
        kind: CoreKind::Libretro,
        is_upgrade: true,
        dll_name: "mgba_libretro.dll",
        exe_hint: "",
        cli_mode: "",
        source: CoreSource::BuildbotZip("mgba_libretro.dll.zip"),
        asset_zip: None,
        note: "High-compatibility GBA / GB / GBC core (optional upgrade over bundled SkyEmu / ares).",
    },
    CoreSpec {
        id: "xenia_canary",
        name: "Xenia Canary",
        systems: &["x360"],
        bucket: "non-gpl",
        license: "BSD-3-Clause",
        kind: CoreKind::Standalone,
        is_upgrade: false,
        dll_name: "",
        exe_hint: "xenia_canary.exe",
        cli_mode: "arg",
        source: CoreSource::GitHubRelease { repo: "xenia-canary/xenia-canary-releases", match_sub: "windows", avoid_sub: "linux" },
        asset_zip: None,
        note: "Playable D3D12/Vulkan Xbox 360 emulator (BSD-3-Clause, launches via CLI).",
    },
    CoreSpec {
        id: "xenia_edge",
        name: "Xenia Edge (Libretro)",
        systems: &["x360"],
        bucket: "non-gpl",
        license: "BSD-3-Clause",
        kind: CoreKind::Libretro,
        is_upgrade: true,
        dll_name: "xenia_edge_libretro.dll",
        exe_hint: "",
        cli_mode: "",
        source: CoreSource::BuildbotZip("xenia_edge_libretro.dll.zip"),
        asset_zip: None,
        note: "Experimental Xbox 360 libretro core (requires D3D12/Vulkan HW context).",
    },
    CoreSpec {
        id: "cemu",
        name: "Cemu",
        systems: &["wiiu"],
        bucket: "non-gpl",
        license: "MPL-2.0",
        kind: CoreKind::Standalone,
        is_upgrade: false,
        dll_name: "",
        exe_hint: "cemu.exe",
        cli_mode: "cemu",
        source: CoreSource::GitHubRelease { repo: "cemu-project/Cemu", match_sub: "windows-x64.zip", avoid_sub: "pdb" },
        asset_zip: None,
        note: "Official Wii U emulator (MPL-2.0) launched seamlessly via CLI.",
    },
    CoreSpec {
        id: "ryubing",
        name: "Ryubing (Ryujinx)",
        systems: &["switch"],
        bucket: "non-gpl",
        license: "MIT",
        kind: CoreKind::Standalone,
        is_upgrade: false,
        dll_name: "",
        exe_hint: "ryujinx.exe",
        cli_mode: "arg",
        source: CoreSource::ForgejoRelease {
            api_url: "https://git.ryujinx.app/api/v1/repos/ryubing/ryujinx/releases?limit=1",
            match_sub: "win_x64.zip",
            avoid_sub: "arm64",
        },
        asset_zip: None,
        note: "MIT-licensed Nintendo Switch emulator (active Ryujinx fork).",
    },
    CoreSpec {
        id: "iris",
        name: "Iris (PS2 Vulkan)",
        systems: &["ps2"],
        bucket: "non-gpl",
        license: "MIT",
        kind: CoreKind::Standalone,
        is_upgrade: true,
        dll_name: "",
        exe_hint: "iris.exe",
        cli_mode: "arg",
        source: CoreSource::GitHubRelease { repo: "allkern/iris", match_sub: "windows.zip", avoid_sub: "arm" },
        asset_zip: None,
        note: "2026 MIT PlayStation 2 emulator with Vulkan GS up to 16x SSAA (alongside bundled Play!).",
    },

    // --- Bucket 2: Runtime Core Downloader (GPL — Never Bundled) ---
    CoreSpec {
        id: "gambatte",
        name: "Gambatte",
        systems: &["gb", "gbc"],
        bucket: "gpl",
        license: "GPLv2",
        kind: CoreKind::Libretro,
        is_upgrade: true,
        dll_name: "gambatte_libretro.dll",
        exe_hint: "",
        cli_mode: "",
        source: CoreSource::BuildbotZip("gambatte_libretro.dll.zip"),
        asset_zip: None,
        note: "Ultra-fast, accurate Game Boy / GBC core beloved by speedrunners & RetroAchievements.",
    },
    CoreSpec {
        id: "mesen",
        name: "Mesen (NES)",
        systems: &["nes"],
        bucket: "gpl",
        license: "GPLv3",
        kind: CoreKind::Libretro,
        is_upgrade: true,
        dll_name: "mesen_libretro.dll",
        exe_hint: "",
        cli_mode: "",
        source: CoreSource::BuildbotZip("mesen_libretro.dll.zip"),
        asset_zip: None,
        note: "Gold-standard cycle-accurate NES / Famicom core with HD pack & mapper support.",
    },
    CoreSpec {
        id: "fceumm",
        name: "FCEUmm (NES)",
        systems: &["nes"],
        bucket: "gpl",
        license: "GPLv2",
        kind: CoreKind::Libretro,
        is_upgrade: true,
        dll_name: "fceumm_libretro.dll",
        exe_hint: "",
        cli_mode: "",
        source: CoreSource::BuildbotZip("fceumm_libretro.dll.zip"),
        asset_zip: None,
        note: "Fast, ultra-compatible NES core supporting rare homebrew & ROM-hack mappers.",
    },
    CoreSpec {
        id: "bsnes",
        name: "bsnes (SNES)",
        systems: &["snes"],
        bucket: "gpl",
        license: "GPLv3",
        kind: CoreKind::Libretro,
        is_upgrade: true,
        dll_name: "bsnes_libretro.dll",
        exe_hint: "",
        cli_mode: "",
        source: CoreSource::BuildbotZip("bsnes_libretro.dll.zip"),
        asset_zip: None,
        note: "Cycle-accurate Super Nintendo core with widescreen HD Mode 7 support.",
    },
    CoreSpec {
        id: "snes9x",
        name: "Snes9x (SNES)",
        systems: &["snes"],
        bucket: "gpl",
        license: "Non-Commercial",
        kind: CoreKind::Libretro,
        is_upgrade: true,
        dll_name: "snes9x_libretro.dll",
        exe_hint: "",
        cli_mode: "",
        source: CoreSource::BuildbotZip("snes9x_libretro.dll.zip"),
        asset_zip: None,
        note: "Fast, rock-solid SNES core great for Kaizo ROM hacks & low-latency play.",
    },
    CoreSpec {
        id: "genesis_plus_gx",
        name: "Genesis Plus GX",
        systems: &["gen", "mcd"],
        bucket: "gpl",
        license: "Non-Commercial",
        kind: CoreKind::Libretro,
        is_upgrade: true,
        dll_name: "genesis_plus_gx_libretro.dll",
        exe_hint: "",
        cli_mode: "",
        source: CoreSource::BuildbotZip("genesis_plus_gx_libretro.dll.zip"),
        asset_zip: None,
        note: "Gold-standard Sega Genesis, Master System, Game Gear & Sega CD core.",
    },
    CoreSpec {
        id: "mupen64plus_next",
        name: "Mupen64Plus-Next (N64)",
        systems: &["n64"],
        bucket: "gpl",
        license: "GPLv2",
        kind: CoreKind::Libretro,
        is_upgrade: true,
        dll_name: "mupen64plus_next_libretro.dll",
        exe_hint: "",
        cli_mode: "",
        source: CoreSource::BuildbotZip("mupen64plus_next_libretro.dll.zip"),
        asset_zip: None,
        note: "Enhanced N64 core with GLideN64 HD upscaling & custom texture packs.",
    },
    CoreSpec {
        id: "swanstation",
        name: "SwanStation (PS1)",
        systems: &["ps1"],
        bucket: "gpl",
        license: "GPLv3",
        kind: CoreKind::Libretro,
        is_upgrade: true,
        dll_name: "swanstation_libretro.dll",
        exe_hint: "",
        cli_mode: "",
        source: CoreSource::BuildbotZip("swanstation_libretro.dll.zip"),
        asset_zip: None,
        note: "DuckStation libretro core with PGXP geometry correction & HD PS1 upscaling.",
    },
    CoreSpec {
        id: "beetle_psx",
        name: "Beetle PSX (PS1)",
        systems: &["ps1"],
        bucket: "gpl",
        license: "GPLv2",
        kind: CoreKind::Libretro,
        is_upgrade: true,
        dll_name: "mednafen_psx_libretro.dll",
        exe_hint: "",
        cli_mode: "",
        source: CoreSource::BuildbotZip("mednafen_psx_libretro.dll.zip"),
        asset_zip: None,
        note: "Software-accurate Mednafen PlayStation 1 core.",
    },
    CoreSpec {
        id: "beetle_pce",
        name: "Beetle PCE (PC Engine)",
        systems: &["pce"],
        bucket: "gpl",
        license: "GPLv2",
        kind: CoreKind::Libretro,
        is_upgrade: true,
        dll_name: "mednafen_pce_libretro.dll",
        exe_hint: "",
        cli_mode: "",
        source: CoreSource::BuildbotZip("mednafen_pce_libretro.dll.zip"),
        asset_zip: None,
        note: "High-accuracy PC Engine / TurboGrafx-16 / SuperGrafx & CD core.",
    },
    CoreSpec {
        id: "dolphin",
        name: "Dolphin",
        systems: &["gc"],
        bucket: "gpl",
        license: "GPLv2+",
        kind: CoreKind::Libretro,
        is_upgrade: false,
        dll_name: "dolphin_libretro.dll",
        exe_hint: "",
        cli_mode: "",
        source: CoreSource::BuildbotZip("dolphin_libretro.dll.zip"),
        asset_zip: Some(("https://buildbot.libretro.com/assets/system/Dolphin.zip", "dolphin-emu")),
        note: "GameCube & Wii libretro core + Sys assets (plays inside Omnis).",
    },
    CoreSpec {
        id: "lazuli",
        name: "Lazuli (Rust GC/Wii)",
        systems: &["gc"],
        bucket: "gpl",
        license: "GPLv3",
        kind: CoreKind::Standalone,
        is_upgrade: true,
        dll_name: "",
        exe_hint: "lazuli",
        cli_mode: "arg",
        source: CoreSource::GitHubRelease { repo: "vxpm/lazuli", match_sub: "windows", avoid_sub: "arm" },
        asset_zip: None,
        note: "2026 Rust-native GameCube/Wii emulator using wgpu & Cranelift JIT.",
    },
    CoreSpec {
        id: "melondsds",
        name: "melonDS DS",
        systems: &["nds"],
        bucket: "gpl",
        license: "GPLv3",
        kind: CoreKind::Libretro,
        is_upgrade: true,
        dll_name: "melondsds_libretro.dll",
        exe_hint: "",
        cli_mode: "",
        source: CoreSource::BuildbotZip("melondsds_libretro.dll.zip"),
        asset_zip: None,
        note: "Enhanced Nintendo DS / DSi core with OpenGL & Wi-Fi (optional upgrade over bundled SkyEmu).",
    },
    CoreSpec {
        id: "azahar",
        name: "Azahar (3DS)",
        systems: &["3ds"],
        bucket: "gpl",
        license: "GPLv2+",
        kind: CoreKind::Libretro,
        is_upgrade: false,
        dll_name: "azahar_libretro.dll",
        exe_hint: "",
        cli_mode: "",
        source: CoreSource::BuildbotZip("azahar_libretro.dll.zip"),
        asset_zip: None,
        note: "Active Nintendo 3DS successor to Citra/Lime3DS (plays inside Omnis).",
    },
    CoreSpec {
        id: "ppsspp",
        name: "PPSSPP",
        systems: &["psp"],
        bucket: "gpl",
        license: "GPLv2+",
        kind: CoreKind::Libretro,
        is_upgrade: false,
        dll_name: "ppsspp_libretro.dll",
        exe_hint: "",
        cli_mode: "",
        source: CoreSource::BuildbotZip("ppsspp_libretro.dll.zip"),
        asset_zip: Some(("https://buildbot.libretro.com/assets/system/PPSSPP.zip", "PPSSPP")),
        note: "PlayStation Portable libretro core + asset pack (plays inside Omnis).",
    },
    CoreSpec {
        id: "flycast",
        name: "Flycast",
        systems: &["dc"],
        bucket: "gpl",
        license: "GPLv2",
        kind: CoreKind::Libretro,
        is_upgrade: false,
        dll_name: "flycast_libretro.dll",
        exe_hint: "",
        cli_mode: "",
        source: CoreSource::BuildbotZip("flycast_libretro.dll.zip"),
        asset_zip: None,
        note: "High-accuracy Sega Dreamcast, NAOMI & Atomiswave core (plays inside Omnis).",
    },
    CoreSpec {
        id: "beetle_saturn",
        name: "Beetle Saturn",
        systems: &["sat"],
        bucket: "gpl",
        license: "GPLv2",
        kind: CoreKind::Libretro,
        is_upgrade: false,
        dll_name: "mednafen_saturn_libretro.dll",
        exe_hint: "",
        cli_mode: "",
        source: CoreSource::BuildbotZip("mednafen_saturn_libretro.dll.zip"),
        asset_zip: None,
        note: "Cycle-accurate Sega Saturn libretro core (plays inside Omnis).",
    },
    CoreSpec {
        id: "pcsx2",
        name: "PCSX2 (Libretro)",
        systems: &["ps2"],
        bucket: "gpl",
        license: "GPLv3",
        kind: CoreKind::Libretro,
        is_upgrade: true,
        dll_name: "pcsx2_libretro.dll",
        exe_hint: "",
        cli_mode: "",
        source: CoreSource::BuildbotZip("pcsx2_libretro.dll.zip"),
        asset_zip: None,
        note: "High-compatibility PlayStation 2 upgrade over bundled Play! (plays inside Omnis).",
    },
    CoreSpec {
        id: "vita3k",
        name: "Vita3K",
        systems: &["vita"],
        bucket: "gpl",
        license: "GPLv2",
        kind: CoreKind::Standalone,
        is_upgrade: false,
        dll_name: "",
        exe_hint: "vita3k.exe",
        cli_mode: "vita3k",
        source: CoreSource::GitHubRelease { repo: "Vita3K/Vita3K", match_sub: "windows-latest.zip", avoid_sub: "arm64" },
        asset_zip: None,
        note: "Official PlayStation Vita emulator (runtime downloaded).",
    },
    CoreSpec {
        id: "rpcs3",
        name: "RPCS3",
        systems: &["ps3"],
        bucket: "gpl",
        license: "GPLv2",
        kind: CoreKind::Standalone,
        is_upgrade: false,
        dll_name: "",
        exe_hint: "rpcs3.exe",
        cli_mode: "rpcs3",
        source: CoreSource::GitHubRelease { repo: "RPCS3/rpcs3-binaries-win", match_sub: "win64_msvc.7z", avoid_sub: "sha256" },
        asset_zip: None,
        note: "Official PlayStation 3 emulator (runtime downloaded).",
    },
    CoreSpec {
        id: "shadps4",
        name: "shadPS4",
        systems: &["ps4"],
        bucket: "gpl",
        license: "GPLv2",
        kind: CoreKind::Standalone,
        is_upgrade: false,
        dll_name: "",
        exe_hint: "shadps4.exe",
        cli_mode: "arg",
        source: CoreSource::GitHubRelease { repo: "shadps4-emu/shadPS4", match_sub: "win64-sdl", avoid_sub: "arm" },
        asset_zip: None,
        note: "PlayStation 4 desktop emulator (runtime downloaded).",
    },
    CoreSpec {
        id: "xemu",
        name: "xemu",
        systems: &["xbox"],
        bucket: "gpl",
        license: "GPLv2",
        kind: CoreKind::Standalone,
        is_upgrade: false,
        dll_name: "",
        exe_hint: "xemu.exe",
        cli_mode: "xemu",
        source: CoreSource::GitHubRelease { repo: "xemu-project/xemu", match_sub: "xemu-win-x86_64-release.zip", avoid_sub: "pdb" },
        asset_zip: None,
        note: "Original Xbox emulator (runtime downloaded).",
    },
    CoreSpec {
        id: "xbased",
        name: "xbased (Xbox / Chihiro)",
        systems: &["xbox"],
        bucket: "gpl",
        license: "GPLv3",
        kind: CoreKind::Standalone,
        is_upgrade: true,
        dll_name: "",
        exe_hint: "xbased",
        cli_mode: "arg",
        source: CoreSource::GitHubRelease { repo: "crazyriddler/xbased", match_sub: "windows-x64.zip", avoid_sub: "arm" },
        asset_zip: None,
        note: "2026 cross-platform Original Xbox & Sega Chihiro emulator.",
    },
];

pub fn portable_marker_path() -> Option<PathBuf> {
    std::env::current_exe().ok()?.parent().map(|d| d.join("portable.txt"))
}

pub fn is_portable() -> bool {
    portable_marker_path().map(|p| p.is_file()).unwrap_or(false)
}

pub fn toggle_portable_mode() -> Result<bool, String> {
    let marker = portable_marker_path().ok_or_else(|| "cannot locate executable folder".to_string())?;
    if marker.is_file() {
        fs::remove_file(&marker).map_err(|e| e.to_string())?;
        Ok(false)
    } else {
        fs::write(&marker, "Omnis Portable Mode — data is stored in .\\OmnisData\\\r\n").map_err(|e| e.to_string())?;
        let data_dir = marker.parent().unwrap().join("OmnisData");
        let _ = fs::create_dir_all(&data_dir);
        Ok(true)
    }
}

pub fn app_data_root() -> PathBuf {
    if let Some(marker) = portable_marker_path() {
        if marker.is_file() {
            if let Some(dir) = marker.parent() {
                let d = dir.join("OmnisData");
                let _ = fs::create_dir_all(&d);
                return d;
            }
        }
    }
    let base = std::env::var("APPDATA")
        .or_else(|_| std::env::var("USERPROFILE").map(|u| format!("{u}\\AppData\\Roaming")))
        .unwrap_or_else(|_| ".".to_string());
    let dir = PathBuf::from(base).join("Omnis");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn cores_dir() -> PathBuf {
    let d = app_data_root().join("cores");
    let _ = fs::create_dir_all(&d);
    d
}

pub fn system_dir() -> PathBuf {
    let d = app_data_root().join("system");
    let _ = fs::create_dir_all(&d);
    d
}

fn active_profile_lock() -> &'static Mutex<String> {
    static P: OnceLock<Mutex<String>> = OnceLock::new();
    P.get_or_init(|| Mutex::new("main".to_string()))
}

pub fn set_active_profile_id(id: &str) {
    if let Ok(mut g) = active_profile_lock().lock() {
        *g = if id.trim().is_empty() { "main".to_string() } else { id.trim().to_string() };
    }
}

pub fn saves_dir() -> PathBuf {
    let pid = active_profile_lock().lock().map(|g| g.clone()).unwrap_or_else(|_| "main".into());
    let d = if pid == "main" {
        app_data_root().join("saves")
    } else {
        app_data_root().join("saves_profiles").join(&pid)
    };
    let _ = fs::create_dir_all(&d);
    d
}

#[derive(Default, Serialize, Deserialize)]
struct CorePrefs {
    /// sys_id -> preferred core_id ("bundled" or catalog core id)
    active: HashMap<String, String>,
}

fn prefs_path() -> PathBuf {
    app_data_root().join("core_prefs.json")
}

fn load_prefs() -> CorePrefs {
    fs::read_to_string(prefs_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_prefs(p: &CorePrefs) {
    if let Ok(s) = serde_json::to_string_pretty(p) {
        let _ = fs::write(prefs_path(), s);
    }
}

pub fn find_spec(core_id: &str) -> Option<&'static CoreSpec> {
    CORE_CATALOG.iter().find(|c| c.id == core_id)
}

fn find_exe_recursive(dir: &Path, hint: &str, depth: usize) -> Option<PathBuf> {
    if depth > 4 { return None; }
    let rd = fs::read_dir(dir).ok()?;
    let mut subdirs = Vec::new();
    for e in rd.flatten() {
        let p = e.path();
        if p.is_file() {
            let name = e.file_name().to_string_lossy().to_lowercase();
            if name.ends_with(".exe") && name.contains(hint) && !name.contains("unins") {
                return Some(p);
            }
        } else if p.is_dir() {
            subdirs.push(p);
        }
    }
    for sd in subdirs {
        if let Some(found) = find_exe_recursive(&sd, hint, depth + 1) {
            return Some(found);
        }
    }
    None
}

pub fn installed_path(spec: &CoreSpec) -> Option<PathBuf> {
    match spec.kind {
        CoreKind::Libretro => {
            let p = cores_dir().join(spec.dll_name);
            if p.is_file() { Some(p) } else { None }
        }
        CoreKind::Standalone => {
            let d = cores_dir().join(spec.id);
            if !d.is_dir() { return None; }
            find_exe_recursive(&d, spec.exe_hint, 0)
        }
    }
}

#[allow(dead_code)]
pub fn is_installed(core_id: &str) -> bool {
    find_spec(core_id).and_then(installed_path).is_some()
}

/// Systems that ship with a bundled non-GPL core out of the box
pub fn has_bundled_core(sys_id: &str) -> bool {
    !matches!(sys_id, "gc" | "3ds" | "psp" | "dc" | "sat" | "switch" | "wiiu" | "x360" | "vita" | "ps3" | "ps4" | "xbox")
}

/// Resolve which core should run for `sys_id`:
/// Returns `None` => use bundled built-in non-GPL core.
/// Returns `Some((spec, path))` => use downloaded Libretro DLL or Standalone binary.
pub fn resolve_active_runtime_core(sys_id: &str) -> Option<(&'static CoreSpec, PathBuf)> {
    let prefs = load_prefs();
    if let Some(pref_id) = prefs.active.get(sys_id) {
        if pref_id == "bundled" && has_bundled_core(sys_id) {
            return None;
        }
        if let Some(spec) = find_spec(pref_id) {
            if let Some(path) = installed_path(spec) {
                return Some((spec, path));
            }
        }
    }
    // Multi-core fallback rule: always default to bundled non-GPL core if one exists!
    if has_bundled_core(sys_id) {
        return None;
    }
    // For runtime-only systems (e.g. gc, psp, 3ds, dc, sat, switch, wiiu, x360, vita, ps3, ps4, xbox),
    // pick the first installed catalog core supporting this system.
    for spec in CORE_CATALOG {
        if spec.systems.contains(&sys_id) {
            if let Some(path) = installed_path(spec) {
                return Some((spec, path));
            }
        }
    }
    None
}

/// Returns the default recommended core to download for a runtime-only system
pub fn recommended_core_for_sys(sys_id: &str) -> Option<&'static CoreSpec> {
    CORE_CATALOG.iter().find(|c| c.systems.contains(&sys_id) && !c.is_upgrade)
        .or_else(|| CORE_CATALOG.iter().find(|c| c.systems.contains(&sys_id)))
}

#[derive(Serialize)]
pub struct CoreStatusItem {
    pub id: String,
    pub name: String,
    pub systems: Vec<String>,
    pub bucket: String,
    pub license: String,
    pub kind: String,
    pub is_upgrade: bool,
    pub installed: bool,
    pub active_systems: Vec<String>,
    pub note: String,
}

pub fn catalog_status() -> Vec<CoreStatusItem> {
    let prefs = load_prefs();
    CORE_CATALOG.iter().map(|c| {
        let inst = installed_path(c).is_some();
        let mut active_systems = Vec::new();
        if inst {
            for &s in c.systems {
                if let Some((act, _)) = resolve_active_runtime_core(s) {
                    if act.id == c.id {
                        active_systems.push(s.to_string());
                    }
                } else if prefs.active.get(s).map(|v| v == c.id).unwrap_or(false) {
                    active_systems.push(s.to_string());
                }
            }
        }
        CoreStatusItem {
            id: c.id.to_string(),
            name: c.name.to_string(),
            systems: c.systems.iter().map(|s| s.to_string()).collect(),
            bucket: c.bucket.to_string(),
            license: c.license.to_string(),
            kind: match c.kind { CoreKind::Libretro => "libretro", CoreKind::Standalone => "standalone" }.to_string(),
            is_upgrade: c.is_upgrade,
            installed: inst,
            active_systems,
            note: c.note.to_string(),
        }
    }).collect()
}

pub fn set_active_core(sys_id: &str, core_id: &str) -> Result<(), String> {
    if core_id != "bundled" {
        let spec = find_spec(core_id).ok_or_else(|| format!("unknown core {core_id}"))?;
        if !spec.systems.contains(&sys_id) {
            return Err(format!("{} does not support {}", spec.name, sys_id));
        }
        if installed_path(spec).is_none() {
            return Err(format!("{} is not downloaded yet", spec.name));
        }
    } else if !has_bundled_core(sys_id) {
        return Err(format!("{sys_id} requires a runtime core"));
    }
    let mut prefs = load_prefs();
    prefs.active.insert(sys_id.to_string(), core_id.to_string());
    save_prefs(&prefs);
    Ok(())
}

pub fn remove_core(core_id: &str) -> Result<(), String> {
    let spec = find_spec(core_id).ok_or_else(|| format!("unknown core {core_id}"))?;
    match spec.kind {
        CoreKind::Libretro => {
            let p = cores_dir().join(spec.dll_name);
            if p.is_file() {
                fs::remove_file(&p).map_err(|e| format!("failed to remove core: {e}"))?;
            }
        }
        CoreKind::Standalone => {
            let d = cores_dir().join(spec.id);
            if d.is_dir() {
                fs::remove_dir_all(&d).map_err(|e| format!("failed to remove core dir: {e}"))?;
            }
        }
    }
    let mut prefs = load_prefs();
    prefs.active.retain(|_, v| v != core_id);
    save_prefs(&prefs);
    Ok(())
}

fn http_get_json(url: &str) -> Result<serde_json::Value, String> {
    let resp = ureq::get(url)
        .set("User-Agent", "Omnis/0.4 (Windows)")
        .call()
        .map_err(|e| format!("network error fetching {url}: {e}"))?;
    resp.into_json::<serde_json::Value>()
        .map_err(|e| format!("invalid JSON from {url}: {e}"))
}

fn http_download_to_file(url: &str, dst: &Path, core_id: &str, stage: &str) -> Result<u64, String> {
    let resp = ureq::get(url)
        .set("User-Agent", "Omnis/0.4 (Windows)")
        .call()
        .map_err(|e| format!("download failed ({url}): {e}"))?;
    let total: u64 = resp.header("Content-Length").and_then(|s| s.parse().ok()).unwrap_or(0);
    let mut reader = resp.into_reader();
    let mut out = File::create(dst).map_err(|e| format!("failed to create {}: {e}", dst.display()))?;
    let mut buf = [0u8; 65536];
    let mut done: u64 = 0;
    set_dl_progress(true, core_id, stage, 0, total);
    loop {
        let n = reader.read(&mut buf).map_err(|e| format!("read error: {e}"))?;
        if n == 0 { break; }
        out.write_all(&buf[..n]).map_err(|e| format!("write error: {e}"))?;
        done += n as u64;
        set_dl_progress(true, core_id, stage, done, total);
    }
    Ok(done)
}

fn extract_zip(zip_path: &Path, dst_dir: &Path) -> Result<(), String> {
    let f = File::open(zip_path).map_err(|e| format!("failed to open zip: {e}"))?;
    let mut arch = zip::ZipArchive::new(f).map_err(|e| format!("invalid zip archive: {e}"))?;
    fs::create_dir_all(dst_dir).map_err(|e| e.to_string())?;
    for i in 0..arch.len() {
        let mut entry = arch.by_index(i).map_err(|e| e.to_string())?;
        let Some(rel) = entry.enclosed_name().map(|p| p.to_path_buf()) else { continue };
        let out_path = dst_dir.join(rel);
        if entry.is_dir() {
            let _ = fs::create_dir_all(&out_path);
        } else {
            if let Some(parent) = out_path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let mut out = File::create(&out_path).map_err(|e| format!("extract {}: {e}", out_path.display()))?;
            io::copy(&mut entry, &mut out).map_err(|e| format!("extract copy: {e}"))?;
        }
    }
    Ok(())
}

fn resolve_download_url(source: CoreSource) -> Result<(String, String), String> {
    match source {
        CoreSource::BuildbotZip(file) => Ok((format!("{BB}{file}"), file.to_string())),
        CoreSource::GitHubRelease { repo, match_sub, avoid_sub } => {
            let api = format!("https://api.github.com/repos/{repo}/releases?per_page=3");
            let json = http_get_json(&api)?;
            let releases = json.as_array().ok_or_else(|| format!("no releases found for {repo}"))?;
            for rel in releases {
                if let Some(assets) = rel["assets"].as_array() {
                    for a in assets {
                        let name = a["name"].as_str().unwrap_or("");
                        let low = name.to_lowercase();
                        if low.contains(&match_sub.to_lowercase())
                            && (avoid_sub.is_empty() || !low.contains(&avoid_sub.to_lowercase()))
                        {
                            if let Some(url) = a["browser_download_url"].as_str() {
                                return Ok((url.to_string(), name.to_string()));
                            }
                        }
                    }
                }
            }
            Err(format!("no Windows x64 release asset matching '{match_sub}' found in {repo}"))
        }
        CoreSource::ForgejoRelease { api_url, match_sub, avoid_sub } => {
            let json = http_get_json(api_url)?;
            let releases = json.as_array().ok_or_else(|| "no Forgejo releases found".to_string())?;
            for rel in releases {
                if let Some(assets) = rel["assets"].as_array() {
                    for a in assets {
                        let name = a["name"].as_str().unwrap_or("");
                        let low = name.to_lowercase();
                        if low.contains(&match_sub.to_lowercase())
                            && (avoid_sub.is_empty() || !low.contains(&avoid_sub.to_lowercase()))
                        {
                            if let Some(url) = a["browser_download_url"].as_str() {
                                return Ok((url.to_string(), name.to_string()));
                            }
                        }
                    }
                }
            }
            Err(format!("no Windows x64 release asset matching '{match_sub}' found"))
        }
    }
}

pub fn download_core(core_id: &str) -> Result<PathBuf, String> {
    let spec = find_spec(core_id).ok_or_else(|| format!("unknown core '{core_id}'"))?;
    set_dl_progress(true, core_id, "Resolving release...", 0, 0);
    let (url, fname) = match resolve_download_url(spec.source) {
        Ok(v) => v,
        Err(e) => { set_dl_progress(false, core_id, "", 0, 0); return Err(e); }
    };
    let tmp_path = app_data_root().join(format!("_dl_{core_id}_{fname}"));
    let _ = fs::remove_file(&tmp_path);
    if let Err(e) = http_download_to_file(&url, &tmp_path, core_id, "Downloading") {
        set_dl_progress(false, core_id, "", 0, 0);
        return Err(e);
    }

    set_dl_progress(true, core_id, "Extracting...", 0, 0);
    let low = fname.to_lowercase();
    match spec.kind {
        CoreKind::Libretro => {
            if low.ends_with(".zip") {
                if let Err(e) = extract_zip(&tmp_path, &cores_dir()) {
                    set_dl_progress(false, core_id, "", 0, 0);
                    return Err(e);
                }
            } else if low.ends_with(".dll") {
                fs::copy(&tmp_path, cores_dir().join(spec.dll_name)).map_err(|e| e.to_string())?;
            }
            let _ = fs::remove_file(&tmp_path);

            // Download & extract required system assets (e.g. Dolphin Sys, PPSSPP assets)
            if let Some((asset_url, sub)) = spec.asset_zip {
                let asset_tmp = app_data_root().join(format!("_asset_{core_id}.zip"));
                if http_download_to_file(asset_url, &asset_tmp, core_id, "Downloading assets").is_ok() {
                    set_dl_progress(true, core_id, "Extracting assets...", 0, 0);
                    let target_sys = system_dir();
                    let _ = extract_zip(&asset_tmp, &target_sys);
                    let sub_dir = target_sys.join(sub);
                    let _ = fs::create_dir_all(&sub_dir);
                    let _ = fs::remove_file(&asset_tmp);
                }
            }
        }
        CoreKind::Standalone => {
            let dest = cores_dir().join(spec.id);
            let _ = fs::remove_dir_all(&dest);
            fs::create_dir_all(&dest).map_err(|e| e.to_string())?;
            if low.ends_with(".zip") {
                if let Err(e) = extract_zip(&tmp_path, &dest) {
                    set_dl_progress(false, core_id, "", 0, 0);
                    return Err(e);
                }
            } else if low.ends_with(".7z") {
                let status = Command::new("tar")
                    .args(["-xf", &tmp_path.to_string_lossy(), "-C", &dest.to_string_lossy()])
                    .status()
                    .map_err(|e| { set_dl_progress(false, core_id, "", 0, 0); format!("failed to run Windows tar.exe for .7z: {e}") })?;
                if !status.success() {
                    let _ = fs::remove_file(&tmp_path);
                    set_dl_progress(false, core_id, "", 0, 0);
                    return Err("failed to extract .7z archive (tar exited non-zero)".to_string());
                }
            } else if low.ends_with(".exe") {
                let dst_exe = dest.join(&fname);
                fs::copy(&tmp_path, &dst_exe).map_err(|e| e.to_string())?;
            }
            let _ = fs::remove_file(&tmp_path);
        }
    }

    set_dl_progress(false, core_id, "Done", 0, 0);

    let final_path = installed_path(spec)
        .ok_or_else(|| format!("{} downloaded, but expected binary was not found after extraction", spec.name))?;

    // For runtime-only systems, auto-activate the downloaded core; for multi-core systems with a
    // bundled non-GPL core, keep bundled default until user opts in (or allow explicit activation).
    let mut prefs = load_prefs();
    for &s in spec.systems {
        if !has_bundled_core(s) {
            prefs.active.insert(s.to_string(), spec.id.to_string());
        }
    }
    save_prefs(&prefs);
    Ok(final_path)
}

pub fn launch_standalone(core_id: &str, rom_path: &str) -> Result<(), String> {
    let spec = find_spec(core_id).ok_or_else(|| format!("unknown core '{core_id}'"))?;
    let exe = installed_path(spec).ok_or_else(|| format!("{} is not installed", spec.name))?;
    let mut cmd = Command::new(&exe);
    if let Some(dir) = exe.parent() {
        cmd.current_dir(dir);
    }
    match spec.cli_mode {
        "cemu" => { cmd.args(["-g", rom_path]); }
        "rpcs3" => { cmd.args(["--no-gui", rom_path]); }
        "xemu" => { cmd.args(["-dvd_path", rom_path]); }
        "vita3k" => { cmd.args(["-r", rom_path]); }
        _ => { cmd.arg(rom_path); }
    }
    cmd.spawn().map_err(|e| format!("failed to launch {}: {e}", spec.name))?;
    Ok(())
}

/// Quick helper to read first few bytes if needed for inspection
#[allow(dead_code)]
pub fn read_head(path: &Path, n: usize) -> Vec<u8> {
    let mut buf = vec![0u8; n];
    if let Ok(mut f) = File::open(path) {
        if let Ok(rd) = f.read(&mut buf) {
            buf.truncate(rd);
            return buf;
        }
    }
    Vec::new()
}

pub fn rom_cache_dir() -> PathBuf {
    let d = app_data_root().join("cache").join("roms");
    let _ = fs::create_dir_all(&d);
    d
}

pub fn peek_zip_rom_ext(zip_path: &str, known_exts: &[&str]) -> Option<String> {
    let f = File::open(zip_path).ok()?;
    let mut arc = zip::ZipArchive::new(f).ok()?;
    for i in 0..arc.len().min(64) {
        let entry = arc.by_index(i).ok()?;
        if entry.is_dir() { continue; }
        let name = entry.name().to_lowercase();
        if let Some(dot) = name.rfind('.') {
            let ext = &name[dot..];
            if known_exts.contains(&ext) {
                return Some(ext.to_string());
            }
        }
    }
    None
}

pub fn extract_zipped_rom_bytes(zip_path: &str, known_exts: &[&str]) -> Result<Vec<u8>, String> {
    let f = File::open(zip_path).map_err(|e| e.to_string())?;
    let mut arc = zip::ZipArchive::new(f).map_err(|e| e.to_string())?;
    for i in 0..arc.len() {
        let mut entry = arc.by_index(i).map_err(|e| e.to_string())?;
        if entry.is_dir() { continue; }
        let name = entry.name().to_lowercase();
        if let Some(dot) = name.rfind('.') {
            let ext = &name[dot..];
            if known_exts.contains(&ext) {
                let mut buf = Vec::new();
                entry.read_to_end(&mut buf).map_err(|e| e.to_string())?;
                return Ok(buf);
            }
        }
    }
    Err("no supported ROM found inside zip archive".to_string())
}

pub fn peek_archive_rom_ext(archive_path: &str, known_exts: &[&str]) -> Option<String> {
    let lower_p = archive_path.to_lowercase();
    if lower_p.ends_with(".zip") {
        return peek_zip_rom_ext(archive_path, known_exts);
    }
    if lower_p.ends_with(".7z") {
        // Windows 11 built-in tar.exe supports listing .7z via libarchive
        let out = Command::new("tar.exe").args(["-tf", archive_path]).output().ok()?;
        if !out.status.success() { return None; }
        let listing = String::from_utf8_lossy(&out.stdout);
        for line in listing.lines() {
            let low = line.trim().to_lowercase();
            if let Some(dot) = low.rfind('.') {
                let ext = &low[dot..];
                if known_exts.contains(&ext) {
                    return Some(ext.to_string());
                }
            }
        }
    }
    None
}

pub fn resolve_zipped_rom(rom_path: &str, sys: &str, known_exts: &[&str]) -> Result<String, String> {
    let low_p = rom_path.to_lowercase();
    if sys == "neogeo" || (!low_p.ends_with(".zip") && !low_p.ends_with(".7z")) {
        return Ok(rom_path.to_string());
    }
    let meta = fs::metadata(rom_path).map_err(|e| e.to_string())?;
    let mtime = meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
    let mut h: u64 = 14695981039346656037;
    for b in rom_path.as_bytes() { h ^= *b as u64; h = h.wrapping_mul(1099511628211); }
    h ^= mtime;
    let out_dir = rom_cache_dir().join(format!("{:016x}", h));
    let _ = fs::create_dir_all(&out_dir);

    if low_p.ends_with(".7z") {
        // Check if already extracted
        if let Ok(rd) = fs::read_dir(&out_dir) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_file() {
                    let ln = p.to_string_lossy().to_lowercase();
                    if let Some(dot) = ln.rfind('.') {
                        if known_exts.contains(&&ln[dot..]) {
                            return Ok(p.to_string_lossy().into_owned());
                        }
                    }
                }
            }
        }
        let st = Command::new("tar.exe")
            .args(["-xf", rom_path, "-C", &out_dir.to_string_lossy()])
            .status()
            .map_err(|e| format!("failed to extract .7z archive: {e}"))?;
        if !st.success() {
            return Err("tar.exe failed to extract .7z archive".to_string());
        }
        fn find_first_rom(dir: &Path, known_exts: &[&str]) -> Option<PathBuf> {
            let rd = fs::read_dir(dir).ok()?;
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    if let Some(f) = find_first_rom(&p, known_exts) { return Some(f); }
                } else {
                    let ln = p.to_string_lossy().to_lowercase();
                    if let Some(dot) = ln.rfind('.') {
                        if known_exts.contains(&&ln[dot..]) { return Some(p); }
                    }
                }
            }
            None
        }
        return find_first_rom(&out_dir, known_exts)
            .map(|p| p.to_string_lossy().into_owned())
            .ok_or_else(|| "no supported ROM found inside .7z archive".to_string());
    }

    let f = File::open(rom_path).map_err(|e| e.to_string())?;
    let mut arc = zip::ZipArchive::new(f).map_err(|e| e.to_string())?;
    for i in 0..arc.len() {
        let mut entry = arc.by_index(i).map_err(|e| e.to_string())?;
        if entry.is_dir() { continue; }
        let raw_name = entry.name().to_string();
        let lower = raw_name.to_lowercase();
        if let Some(dot) = lower.rfind('.') {
            let ext = &lower[dot..];
            if known_exts.contains(&ext) {
                let fname = Path::new(&raw_name).file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| format!("rom{ext}"));
                let dst = out_dir.join(fname);
                if !dst.is_file() || fs::metadata(&dst).map(|m| m.len()).unwrap_or(0) != entry.size() {
                    let mut out = File::create(&dst).map_err(|e| e.to_string())?;
                    io::copy(&mut entry, &mut out).map_err(|e| e.to_string())?;
                }
                return Ok(dst.to_string_lossy().into_owned());
            }
        }
    }
    Err("no supported ROM found inside zip archive".to_string())
}

pub fn screenshots_dir() -> PathBuf {
    if is_portable() {
        let d = app_data_root().join("screenshots");
        let _ = fs::create_dir_all(&d);
        return d;
    }
    let home = std::env::var("USERPROFILE").unwrap_or_default();
    let d = Path::new(&home).join("Documents").join("Omnis").join("screenshots");
    let _ = fs::create_dir_all(&d);
    d
}

#[derive(Serialize)]
pub struct BiosStatusItem {
    pub sys: String,
    pub code: String,
    pub name: String,
    pub expected: String,
    pub found: bool,
    pub path: String,
}

pub fn bios_folder_path() -> PathBuf {
    if is_portable() {
        let d = app_data_root().join("bios");
        let _ = fs::create_dir_all(&d);
        return d;
    }
    let home = std::env::var("USERPROFILE").unwrap_or_default();
    let d = Path::new(&home).join("Documents").join("Omnis").join("bios");
    let _ = fs::create_dir_all(&d);
    d
}

pub fn bios_status_list() -> Vec<BiosStatusItem> {
    const SPECS: &[(&str, &str, &str, &str)] = &[
        ("ps1",      "PS1",    "PlayStation 1",        "scph5501.bin / scph1001.bin"),
        ("mcd",      "SEGACD", "Sega CD / Mega CD",    "bios_CD_U.bin / us_scd1_9210.bin"),
        ("sat",      "SATURN", "Sega Saturn",          "sega_101.bin / mpr-17933.bin"),
        ("neogeo",   "NEOGEO", "SNK Neo Geo AES",      "aes.zip / neogeo.zip"),
        ("ngp",      "NGP",    "Neo Geo Pocket/Color", "ngpc.rom / ngp.rom"),
        ("lynx",     "LYNX",   "Atari Lynx",           "lynxboot.img"),
        ("a52",      "A5200",  "Atari 5200",           "5200.rom"),
        ("a78",      "A7800",  "Atari 7800",           "7800.rom"),
        ("cv",       "COLECO", "ColecoVision",         "coleco.rom"),
        ("msx",      "MSX",    "MSX / MSX2",           "msx.rom"),
        ("o2",       "O2",     "Odyssey 2",            "o2rom.bin"),
        ("c64",      "C64",    "Commodore 64",         "c64.rom / kernal.rom"),
        ("cpc",      "CPC",    "Amstrad CPC",          "cpc6128.rom"),
        ("vic20",    "VIC20",  "Commodore VIC-20",     "vic20.rom"),
        ("pokemini", "PMINI",  "Pokémon Mini",         "bios.min"),
    ];
    SPECS.iter().map(|(sys, code, name, expected)| {
        let p = crate::native_core::auto_find_bios(sys, None);
        BiosStatusItem {
            sys: (*sys).to_string(),
            code: (*code).to_string(),
            name: (*name).to_string(),
            expected: (*expected).to_string(),
            found: p.is_some(),
            path: p.unwrap_or_default(),
        }
    }).collect()
}

pub fn open_bios_folder() -> Result<String, String> {
    let dir = bios_folder_path();
    let s = dir.to_string_lossy().into_owned();
    Command::new("explorer.exe").arg(&s).spawn().map_err(|e| e.to_string())?;
    Ok(s)
}

pub fn open_saves_folder() -> Result<String, String> {
    let dir = saves_dir();
    let s = dir.to_string_lossy().into_owned();
    Command::new("explorer.exe").arg(&s).spawn().map_err(|e| e.to_string())?;
    Ok(s)
}

pub fn open_screenshots_folder() -> Result<String, String> {
    let dir = screenshots_dir();
    let s = dir.to_string_lossy().into_owned();
    Command::new("explorer.exe").arg(&s).spawn().map_err(|e| e.to_string())?;
    Ok(s)
}

pub fn clips_dir() -> PathBuf {
    if is_portable() {
        let d = app_data_root().join("clips");
        let _ = fs::create_dir_all(&d);
        return d;
    }
    let home = std::env::var("USERPROFILE").unwrap_or_default();
    let d = Path::new(&home).join("Documents").join("Omnis").join("clips");
    let _ = fs::create_dir_all(&d);
    d
}

pub fn open_clips_folder() -> Result<String, String> {
    let dir = clips_dir();
    let s = dir.to_string_lossy().into_owned();
    Command::new("explorer.exe").arg(&s).spawn().map_err(|e| e.to_string())?;
    Ok(s)
}

fn dir_stats_recursive(dir: &Path) -> (usize, u64) {
    let mut files = 0usize;
    let mut bytes = 0u64;
    if let Ok(rd) = fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                let (f, b) = dir_stats_recursive(&p);
                files += f;
                bytes += b;
            } else if let Ok(m) = p.metadata() {
                files += 1;
                bytes += m.len();
            }
        }
    }
    (files, bytes)
}

pub fn cache_stats() -> (usize, u64) {
    dir_stats_recursive(&rom_cache_dir())
}

pub fn clear_temp_cache() -> Result<(usize, u64), String> {
    let dir = rom_cache_dir();
    let (files, bytes) = dir_stats_recursive(&dir);
    if let Ok(rd) = fs::read_dir(&dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                let _ = fs::remove_dir_all(&p);
            } else {
                let _ = fs::remove_file(&p);
            }
        }
    }
    Ok((files, bytes))
}

pub fn backup_all_saves(dest_zip: &Path) -> Result<(usize, u64), String> {
    let dir = saves_dir();
    let out_file = File::create(dest_zip).map_err(|e| e.to_string())?;
    let mut zw = zip::ZipWriter::new(out_file);
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    let mut count = 0usize;
    let mut total_bytes = 0u64;
    if let Ok(rd) = fs::read_dir(&dir) {
        for entry in rd.flatten() {
            let p = entry.path();
            if !p.is_file() { continue; }
            let name = entry.file_name().to_string_lossy().into_owned();
            if let Ok(mut f) = File::open(&p) {
                zw.start_file(&name, opts).map_err(|e| e.to_string())?;
                let n = io::copy(&mut f, &mut zw).map_err(|e| e.to_string())?;
                count += 1;
                total_bytes += n;
            }
        }
    }
    zw.finish().map_err(|e| e.to_string())?;
    Ok((count, total_bytes))
}

pub fn restore_saves_backup(src_zip: &Path) -> Result<(usize, u64), String> {
    let dir = saves_dir();
    let f = File::open(src_zip).map_err(|e| e.to_string())?;
    let mut arc = zip::ZipArchive::new(f).map_err(|e| e.to_string())?;
    let mut count = 0usize;
    let mut total_bytes = 0u64;
    for i in 0..arc.len() {
        let mut entry = arc.by_index(i).map_err(|e| e.to_string())?;
        if entry.is_dir() { continue; }
        let Some(fname) = Path::new(entry.name()).file_name() else { continue; };
        let fname_s = fname.to_string_lossy();
        if fname_s.contains("..") || fname_s.contains('/') || fname_s.contains('\\') { continue; }
        let dst = dir.join(&*fname_s);
        let mut out = File::create(&dst).map_err(|e| e.to_string())?;
        let n = io::copy(&mut entry, &mut out).map_err(|e| e.to_string())?;
        count += 1;
        total_bytes += n;
    }
    Ok((count, total_bytes))
}

pub fn is_known_bios_filename(fname_lower: &str) -> bool {
    const KNOWN: &[&str] = &[
        "scph5501.bin", "scph1001.bin", "scph5500.bin", "scph5502.bin", "scph7001.bin", "psxonpsp660.bin", "ps1_rom.bin",
        "5200.rom", "atari5200.rom", "5200.bin",
        "coleco.rom", "colecovision.rom", "coleco.bin",
        "msx.rom", "cbios_main_msx1.rom", "msx1.rom", "msx2.rom",
        "aes.zip", "neogeo.zip",
        "ngpc.rom", "ngp.rom", "ngpc_bios.rom", "ngp_bios.rom",
        "lynxboot.img", "lynx.rom",
        "o2rom.bin", "c52.bin", "g7400.bin", "jopac.bin",
        "bios_cd_u.bin", "us_scd1_9210.bin", "us_scd2_9306.bin", "bios_cd_e.bin", "bios_cd_j.bin",
        "sega_101.bin", "mpr-17933.bin", "saturn_bios.bin",
        "c64.rom", "kernal.rom", "kernal",
        "7800.rom", "7800 bios (u).rom", "a7800.rom",
        "bios.min", "pokemini.rom",
        "cpc6128.rom", "cpc464.rom", "cpc_os.rom",
        "vic20.rom", "vic20_kernal.rom",
    ];
    KNOWN.contains(&fname_lower)
}

pub fn import_bios_file(src: &Path) -> Result<String, String> {
    let fname = src.file_name().ok_or_else(|| "invalid BIOS filename".to_string())?;
    let dst = bios_folder_path().join(fname);
    fs::copy(src, &dst).map_err(|e| e.to_string())?;
    Ok(dst.to_string_lossy().into_owned())
}

pub fn install_texture_pack(sys: &str, zip_path: &Path) -> Result<(usize, String), String> {
    let base = match sys {
        "gc" => system_dir().join("dolphin-emu").join("Load").join("Textures"),
        "psp" => system_dir().join("PPSSPP").join("PSP").join("TEXTURES"),
        _ => return Err("HD Texture Packs are supported for GameCube/Wii (Dolphin) and PSP (PPSSPP)".into()),
    };
    fs::create_dir_all(&base).map_err(|e| e.to_string())?;
    let f = File::open(zip_path).map_err(|e| e.to_string())?;
    let mut arc = zip::ZipArchive::new(f).map_err(|e| e.to_string())?;
    let mut count = 0usize;
    for i in 0..arc.len() {
        let mut entry = arc.by_index(i).map_err(|e| e.to_string())?;
        if entry.is_dir() { continue; }
        let Some(rel) = entry.enclosed_name().map(|p| p.to_path_buf()) else { continue; };
        let dst = base.join(&rel);
        if let Some(parent) = dst.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let mut out = File::create(&dst).map_err(|e| e.to_string())?;
        io::copy(&mut entry, &mut out).map_err(|e| e.to_string())?;
        count += 1;
    }
    Ok((count, base.to_string_lossy().into_owned()))
}

pub fn download_and_run_update() -> Result<String, String> {
    let url = "https://api.github.com/repos/Recoi1/omnis/releases/latest";
    let v: serde_json::Value = ureq::get(url)
        .set("User-Agent", "Omnis-Updater/1.4")
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("failed to contact GitHub: {e}"))?
        .into_json()
        .map_err(|e| e.to_string())?;
    let assets = v["assets"].as_array().ok_or_else(|| "no release assets found".to_string())?;
    let asset = assets
        .iter()
        .find(|a| a["name"].as_str().map(|n| n.to_lowercase().ends_with("-setup.exe")).unwrap_or(false))
        .ok_or_else(|| "no Windows installer found in latest release".to_string())?;
    let dl_url = asset["browser_download_url"].as_str().ok_or_else(|| "missing installer URL".to_string())?;
    let fname = asset["name"].as_str().unwrap_or("Omnis-Update-setup.exe");
    let dst = std::env::temp_dir().join(fname);
    set_dl_progress(true, "omnis_update", "Downloading Omnis update…", 0, 0);
    let resp = ureq::get(dl_url)
        .set("User-Agent", "Omnis-Updater/1.4")
        .call()
        .map_err(|e| { set_dl_progress(false, "", "", 0, 0); format!("download error: {e}") })?;
    let total = resp.header("Content-Length").and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
    let mut reader = resp.into_reader();
    let mut out = File::create(&dst).map_err(|e| { set_dl_progress(false, "", "", 0, 0); e.to_string() })?;
    let mut buf = [0u8; 65536];
    let mut done = 0u64;
    loop {
        let n = reader.read(&mut buf).map_err(|e| { set_dl_progress(false, "", "", 0, 0); e.to_string() })?;
        if n == 0 { break; }
        out.write_all(&buf[..n]).map_err(|e| { set_dl_progress(false, "", "", 0, 0); e.to_string() })?;
        done += n as u64;
        set_dl_progress(true, "omnis_update", "Downloading Omnis update…", done, total);
    }
    drop(out);
    set_dl_progress(false, "", "", 0, 0);
    Command::new(&dst).spawn().map_err(|e| format!("failed to launch installer: {e}"))?;
    Ok(dst.to_string_lossy().into_owned())
}

fn parse_semver_tuple(v: &str) -> (u32, u32, u32) {
    let clean = v.trim().trim_start_matches(['v', 'V']);
    let mut it = clean.split('.');
    let a = it.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let b = it.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let c = it.next().and_then(|s| s.split('-').next()).and_then(|s| s.parse().ok()).unwrap_or(0);
    (a, b, c)
}

pub fn check_github_updates(current_version: &str) -> serde_json::Value {
    let url = "https://api.github.com/repos/Recoi1/omnis/releases/latest";
    let resp = ureq::get(url)
        .set("User-Agent", "Omnis-Updater/1.3")
        .set("Accept", "application/vnd.github+json")
        .call();
    match resp {
        Ok(r) => match r.into_json::<serde_json::Value>() {
            Ok(v) => {
                let tag = v["tag_name"].as_str().unwrap_or("").to_string();
                let html_url = v["html_url"].as_str().unwrap_or("https://github.com/Recoi1/omnis/releases").to_string();
                let name = v["name"].as_str().unwrap_or(&tag).to_string();
                let cur_t = parse_semver_tuple(current_version);
                let lat_t = parse_semver_tuple(&tag);
                let newer = !tag.is_empty() && lat_t > cur_t;
                serde_json::json!({
                    "ok": true,
                    "current": current_version,
                    "latest": if tag.is_empty() { current_version.to_string() } else { tag },
                    "name": name,
                    "update_available": newer,
                    "url": html_url,
                })
            }
            Err(e) => serde_json::json!({ "ok": false, "current": current_version, "error": e.to_string() }),
        },
        Err(e) => serde_json::json!({ "ok": false, "current": current_version, "error": e.to_string() }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_download_and_libretro_host_renders_frames() {
        // 1. Real live download of SameBoy (MIT, 134 KB) from Libretro Buildbot into AppData\Omnis\cores
        let dll_path = download_core("sameboy").expect("download sameboy from buildbot");
        assert!(dll_path.is_file(), "sameboy_libretro.dll missing after download");

        // 2. Activate SameBoy for gb, create minimal valid 32KB Game Boy ROM, boot through native_core -> omnis_load_libretro!
        set_active_core("gb", "sameboy").expect("activate sameboy");
        let rom_path = app_data_root().join("_test_sameboy.gb");
        let mut rom = vec![0u8; 32768];
        // Nintendo logo header @ 0x104..0x133
        let logo: [u8; 48] = [
            0xCE,0xED,0x66,0x66,0xCC,0x0D,0x00,0x0B,0x03,0x73,0x00,0x83,0x00,0x0C,0x00,0x0D,
            0x00,0x08,0x11,0x1F,0x88,0x89,0x00,0x0E,0xDC,0xCC,0x6E,0xE6,0xDD,0xDD,0xD9,0x99,
            0xBB,0xBB,0x67,0x63,0x6E,0x0E,0xEC,0xCC,0xDD,0xDC,0x99,0x9F,0xBB,0xB9,0x33,0x3E,
        ];
        rom[0x104..0x134].copy_from_slice(&logo);
        // Header checksum at 0x14D
        let mut chk: u8 = 0;
        for b in &rom[0x134..0x14D] { chk = chk.wrapping_sub(*b).wrapping_sub(1); }
        rom[0x14D] = chk;
        // Entry @ 0x100: NOP; JP 0x0150
        rom[0x100] = 0x00; rom[0x101] = 0xC3; rom[0x102] = 0x50; rom[0x103] = 0x01;
        // Program @ 0x150: turn on LCD with striped tiles + BGP palette and spin
        let prog: [u8; 20] = [
            0x3E, 0xE4, 0xE0, 0x47,       // LD A,0xE4; LDH ($47),A (BGP)
            0x21, 0x00, 0x80,             // LD HL,0x8000
            0x3E, 0xAA, 0x22, 0x3E, 0x55, 0x22, // write striped pixels into tile 0
            0x3E, 0x91, 0xE0, 0x40,       // LD A,0x91; LDH ($40),A (LCDC on)
            0x18, 0xFE, 0x00,             // JR $
        ];
        rom[0x150..0x150 + prog.len()].copy_from_slice(&prog);
        fs::write(&rom_path, &rom).expect("write test gb rom");

        let sr = crate::native_core::load("gb".to_string(), rom_path.to_string_lossy().into_owned(), None, 1, false, false, 0)
            .expect("load sameboy through omnis_load_libretro");
        assert!(sr >= 22050, "unexpected sample rate {sr}");

        let mut non_empty = 0usize;
        let mut colors = std::collections::HashSet::new();
        let mut last_w = 0u32;
        let mut last_h = 0u32;
        let mut total_aud = 0u32;
        for _ in 0..20 {
            let pkt = crate::native_core::step(0, 0, 0, 0, 0, 0, 0, 0.0, 0.0, false).expect("step sameboy");
            let w = u32::from_le_bytes(pkt[0..4].try_into().unwrap());
            let h = u32::from_le_bytes(pkt[4..8].try_into().unwrap());
            let af = u32::from_le_bytes(pkt[8..12].try_into().unwrap());
            last_w = w; last_h = h; total_aud += af;
            let fb = &pkt[16..16 + (w * h * 4) as usize];
            let mut lit = 0usize;
            for px in fb.chunks_exact(4) {
                let rgb = ((px[0] as u32) << 16) | ((px[1] as u32) << 8) | (px[2] as u32);
                colors.insert(rgb);
                if rgb != 0 { lit += 1; }
            }
            if lit > 0 { non_empty += 1; }
        }
        let _ = crate::native_core::unload();
        let _ = fs::remove_file(&rom_path);
        let _ = remove_core("sameboy");

        println!("PASS libretro_host(sameboy) res={}x{} nonEmpty={}/20 colors={} audio={} sr={}",
            last_w, last_h, non_empty, colors.len(), total_aud, sr);
        assert_eq!((last_w, last_h), (160, 144));
        assert!(non_empty >= 10, "expected real frames from SameBoy, got {non_empty}");
        assert!(colors.len() >= 2, "expected multiple shades, got {}", colors.len());
    }
}
