#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod airdrop_server;
mod bios_doctor;
mod challenge;
mod cheat_db;
mod cloud_sync;
mod companion;
mod core_manager;
mod discord_rpc;
mod ghost_replay;
mod guide_hub;
mod handheld_export;
mod homebrew;
mod library_doctor;
mod media_gallery;
mod migrator;
mod native_core;
mod netplay;
mod optimizer;
mod patcher;
mod profiles;
mod ram_scanner;
mod randomizer;
mod recomp_hub;
mod remote_coop;
mod rom_hash;
mod save_converter;
mod save_vault;
mod steam_sync;
mod streamer_hub;
mod translator;
mod v4_audio;
mod v4_devtools;
mod v4_gameplay;
mod v4_hardware;
mod v4_library;
mod v4_qol;
mod v4_social;
mod v4_speedrun;
mod v4_system;
mod vb_core;

use serde::Serialize;
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Mutex, OnceLock};

#[derive(Serialize)]
struct System {
    id: String,
    code: String,
    name: String,
    note: String,
    ready: bool,
    builtin: bool,
    ext: Vec<String>,
}

struct SysCfg {
    id: &'static str,
    code: &'static str,
    name: &'static str,
    ext: &'static [&'static str],
    note: &'static str,
}

const SYSCFGS: &[SysCfg] = &[
    SysCfg { id: "gb",       code: "GB",     name: "Game Boy",               ext: &[".gb"],                                           note: "Built-in native core (ares, ISC; Save States, Rewind & RA)." },
    SysCfg { id: "gbc",      code: "GBC",    name: "Game Boy Color",         ext: &[".gbc"],                                          note: "Built-in native core (ares, ISC; Save States, Rewind & RA)." },
    SysCfg { id: "nes",      code: "NES",    name: "Nintendo (NES)",         ext: &[".nes", ".fds", ".unf"],                          note: "Built-in native core (ares, ISC; Save States & RA)." },
    SysCfg { id: "snes",     code: "SNES",   name: "Super Nintendo",         ext: &[".smc", ".sfc", ".fig", ".swc"],                  note: "Built-in native core (ares, ISC; Save States & RA)." },
    SysCfg { id: "gba",      code: "GBA",    name: "Game Boy Advance",       ext: &[".gba"],                                          note: "Built-in native core (SkyEmu, MIT)." },
    SysCfg { id: "nds",      code: "NDS",    name: "Nintendo DS",            ext: &[".nds"],                                          note: "Built-in native core (SkyEmu, MIT)." },
    SysCfg { id: "n64",      code: "N64",    name: "Nintendo 64",            ext: &[".n64", ".z64", ".v64"],                          note: "Built-in native core (ares, ISC + paraLLEl-RDP)." },
    SysCfg { id: "gen",      code: "SEGA",   name: "Genesis / SMS / GG",     ext: &[".md", ".gen", ".sms", ".gg", ".32x", ".sg"],     note: "Built-in native core (ares, ISC)." },
    SysCfg { id: "mcd",      code: "SEGACD", name: "Sega CD / Mega CD",      ext: &[".mcd"],                                          note: "Built-in native core (ares, ISC)." },
    SysCfg { id: "pce",      code: "PCE",    name: "PC Engine / TG16",       ext: &[".pce", ".sgx"],                                  note: "Built-in native core (ares, ISC)." },
    SysCfg { id: "ps1",      code: "PS1",    name: "PlayStation",            ext: &[".cue", ".chd", ".m3u", ".ccd"],                  note: "Built-in native core (ares, ISC)." },
    SysCfg { id: "ps2",      code: "PS2",    name: "PlayStation 2",          ext: &[".iso", ".cso", ".elf", ".isz"],                  note: "Built-in native core (Play!, BSD-2-Clause; HLE BIOS)." },
    SysCfg { id: "ws",       code: "WS",     name: "WonderSwan / Color",     ext: &[".ws", ".wsc"],                                   note: "Built-in native core (ares, ISC)." },
    SysCfg { id: "pcv2",     code: "PCV2",   name: "Pocket Challenge V2",    ext: &[".pc2", ".pcv2"],                                 note: "Built-in native core (ares, ISC)." },
    SysCfg { id: "ngp",      code: "NGP",    name: "Neo Geo Pocket / Color", ext: &[".ngp", ".ngc"],                                  note: "Built-in native core (ares, ISC)." },
    SysCfg { id: "neogeo",   code: "NEOGEO", name: "SNK Neo Geo AES",        ext: &[".neo"],                                          note: "Built-in native core (ares, ISC)." },
    SysCfg { id: "lynx",     code: "LYNX",   name: "Atari Lynx",             ext: &[".lnx", ".lyx", ".o"],                            note: "Built-in native core (Handy, Zlib)." },
    SysCfg { id: "sv",       code: "SV",     name: "Watara Supervision",     ext: &[".sv"],                                           note: "Built-in native core (Potator, Unlicense)." },
    SysCfg { id: "gw",       code: "G&W",    name: "Game & Watch",           ext: &[".mgw"],                                          note: "Built-in native core (gw-libretro, Zlib)." },
    SysCfg { id: "a26",      code: "A2600",  name: "Atari 2600",             ext: &[".a26"],                                          note: "Built-in native core (ares, ISC)." },
    SysCfg { id: "a52",      code: "A5200",  name: "Atari 5200",             ext: &[".a52"],                                          note: "Built-in native core (ares, ISC)." },
    SysCfg { id: "a78",      code: "A7800",  name: "Atari 7800 ProSystem",   ext: &[".a78"],                                          note: "Built-in native core (muhtari, MIT)." },
    SysCfg { id: "vb",       code: "VB",     name: "Virtual Boy",            ext: &[".vb", ".vboy"],                                  note: "Built-in native core (rustual-boy, MIT/Apache-2.0)." },
    SysCfg { id: "pokemini", code: "PMINI",  name: "Pokémon Mini",           ext: &[".min"],                                          note: "Built-in native core (MiniBread, MIT)." },
    SysCfg { id: "cv",       code: "COLECO", name: "ColecoVision",           ext: &[".col"],                                          note: "Built-in native core (ares, ISC)." },
    SysCfg { id: "o2",       code: "O2",     name: "Odyssey 2 / Videopac",   ext: &[".o2"],                                           note: "Built-in native core (O2EM, Artistic-2.0)." },
    SysCfg { id: "msx",      code: "MSX",    name: "MSX / MSX2",             ext: &[".msx", ".msx2", ".mx1", ".mx2"],                 note: "Built-in native core (ares, ISC)." },
    SysCfg { id: "spec",     code: "ZX",     name: "Sinclair ZX Spectrum",   ext: &[".tzx", ".tap"],                                  note: "Built-in native core (ares, ISC)." },
    SysCfg { id: "c64",      code: "C64",    name: "Commodore 64",           ext: &[".prg", ".c64"],                                  note: "Built-in native core (floooh/chips, Zlib)." },
    SysCfg { id: "vic20",    code: "VIC20",  name: "Commodore VIC-20",       ext: &[".v20"],                                          note: "Built-in native core (floooh/chips, Zlib)." },
    SysCfg { id: "cpc",      code: "CPC",    name: "Amstrad CPC",            ext: &[".sna", ".cpc", ".dsk"],                          note: "Built-in native core (floooh/chips, Zlib)." },
    SysCfg { id: "sc3000",   code: "SC3000", name: "Sega SC-3000",           ext: &[".sc"],                                           note: "Built-in native core (ares, ISC)." },
    SysCfg { id: "myvision", code: "MYVIS",  name: "Nichibutsu My Vision",   ext: &[".myv"],                                          note: "Built-in native core (ares, ISC)." },
    SysCfg { id: "chip8",    code: "CHIP8",  name: "CHIP-8 / Super-CHIP",    ext: &[".ch8", ".sc8", ".xo8"],                          note: "Built-in native core (Omnis CHIP-8, MIT)." },
    // --- Runtime-Downloadable Modern Consoles (Never Bundled if GPL) ---
    SysCfg { id: "gc",       code: "GC/WII", name: "GameCube / Wii",         ext: &[".gcm", ".gcz", ".rvz", ".wbfs", ".wad"],         note: "Runtime Core Downloader (Dolphin GPLv2+ in-app / Lazuli GPLv3)." },
    SysCfg { id: "3ds",      code: "3DS",    name: "Nintendo 3DS",           ext: &[".3ds", ".cci", ".cxi", ".cia"],                  note: "Runtime Core Downloader (Azahar GPLv2+ in-app)." },
    SysCfg { id: "psp",      code: "PSP",    name: "PlayStation Portable",   ext: &[".pbp", ".prx"],                                  note: "Runtime Core Downloader (PPSSPP GPLv2+ in-app)." },
    SysCfg { id: "dc",       code: "DC",     name: "Sega Dreamcast / NAOMI", ext: &[".cdi", ".gdi"],                                  note: "Runtime Core Downloader (Flycast GPLv2 in-app)." },
    SysCfg { id: "sat",      code: "SATURN", name: "Sega Saturn",            ext: &[".sat"],                                          note: "Runtime Core Downloader (Beetle Saturn GPLv2 in-app)." },
    SysCfg { id: "x360",     code: "X360",   name: "Xbox 360",               ext: &[".xex", ".god"],                                  note: "Permissive Runtime Core (Xenia Canary BSD-3 / Xenia Edge)." },
    SysCfg { id: "wiiu",     code: "WII U",  name: "Nintendo Wii U",         ext: &[".wua", ".wud", ".wux", ".rpx"],                  note: "Permissive Runtime Core (Cemu MPL-2.0)." },
    SysCfg { id: "switch",   code: "SWITCH", name: "Nintendo Switch",        ext: &[".nsp", ".xci", ".nro"],                          note: "Permissive Runtime Core (Ryubing / Ryujinx MIT)." },
    SysCfg { id: "vita",     code: "VITA",   name: "PlayStation Vita",       ext: &[".vpk"],                                          note: "Runtime Core Downloader (Vita3K GPLv2)." },
    SysCfg { id: "ps3",      code: "PS3",    name: "PlayStation 3",          ext: &[".pkg", ".self"],                                 note: "Runtime Core Downloader (RPCS3 GPLv2)." },
    SysCfg { id: "ps4",      code: "PS4",    name: "PlayStation 4",          ext: &[".ps4"],                                          note: "Runtime Core Downloader (shadPS4 GPLv2)." },
    SysCfg { id: "xbox",     code: "XBOX",   name: "Original Xbox",          ext: &[".xiso", ".xbe"],                                 note: "Runtime Core Downloader (xemu GPLv2 / xbased GPLv3)." },
];

#[tauri::command]
fn systems() -> Vec<System> {
    SYSCFGS.iter().map(|c| {
        let bundled = core_manager::has_bundled_core(c.id);
        let ready = bundled || core_manager::resolve_active_runtime_core(c.id).is_some();
        System {
            id: c.id.to_string(),
            code: c.code.to_string(),
            name: c.name.to_string(),
            note: c.note.to_string(),
            ready,
            builtin: bundled,
            ext: c.ext.iter().map(|s| s.to_string()).collect(),
        }
    }).collect()
}

fn sniff_iso_system(path: &str) -> Option<&'static str> {
    use std::io::Read;
    let mut f = std::fs::File::open(path).ok()?;
    let mut buf = vec![0u8; 70 * 1024];
    let n = f.read(&mut buf).ok()?;
    if n >= 32 {
        // Wii disc magic at 0x18 (0x5D1C9EA3), GameCube disc magic at 0x1C (0xC2339F3D)
        if &buf[0x18..0x1C] == &[0x5D, 0x1C, 0x9E, 0xA3] || &buf[0x1C..0x20] == &[0xC2, 0x33, 0x9F, 0x3D] {
            return Some("gc");
        }
    }
    if n >= 0x10014 && &buf[0x10000..0x10014] == b"MICROSOFT*XBOX*MEDIA" {
        return Some("xbox");
    }
    // Check ISO9660 primary volume descriptor (~0x8000) for PSP_GAME
    if n > 0x8400 {
        let hay = &buf[0x8000..n.min(0x10000)];
        if hay.windows(8).any(|w| w == b"PSP_GAME") {
            return Some("psp");
        }
        if hay.windows(12).any(|w| w == b"SEGA SEGAKAT") {
            return Some("dc");
        }
        if hay.windows(12).any(|w| w == b"SEGA SEGASAT") {
            return Some("sat");
        }
    }
    None
}

fn all_known_exts() -> Vec<&'static str> {
    let mut v = Vec::new();
    for c in SYSCFGS {
        for e in c.ext { v.push(*e); }
    }
    v
}

fn detect_sys(path: &str) -> Option<&'static SysCfg> {
    let ext = Path::new(path).extension().and_then(|e| e.to_str()).map(|e| e.to_lowercase()).unwrap_or_default();
    if ext == "iso" {
        if let Some(id) = sniff_iso_system(path) {
            return SYSCFGS.iter().find(|c| c.id == id);
        }
    }
    if ext == "zip" || ext == "7z" {
        let known = all_known_exts();
        if let Some(inner_ext) = core_manager::peek_archive_rom_ext(path, &known) {
            return SYSCFGS.iter().find(|c| c.ext.contains(&inner_ext.as_str()));
        }
        return None;
    }
    let e = format!(".{}", ext);
    SYSCFGS.iter().find(|c| c.ext.contains(&e.as_str()))
}

#[tauri::command]
fn detect(path: String) -> serde_json::Value {
    match detect_sys(&path) {
        Some(c) => serde_json::json!({ "id": c.id }),
        None => serde_json::json!({ "id": null }),
    }
}

#[tauri::command]
fn pick_file() -> Option<String> {
    rfd::FileDialog::new()
        .set_title("Omnis - choose a ROM")
        .add_filter("ROMs / Discs", &["zip", "7z", "gb", "gbc", "nes", "fds", "unf", "smc", "sfc", "fig", "swc", "gba", "nds", "n64", "z64", "v64", "md", "gen", "sms", "gg", "32x", "sg", "sc", "mcd", "pce", "sgx", "cue", "chd", "m3u", "ccd", "iso", "cso", "elf", "isz", "ws", "wsc", "pc2", "pcv2", "ngp", "ngc", "neo", "lnx", "lyx", "o", "sv", "mgw", "a26", "a52", "a78", "vb", "vboy", "min", "col", "o2", "msx", "msx2", "mx1", "mx2", "tzx", "tap", "prg", "c64", "v20", "sna", "cpc", "dsk", "myv", "ch8", "sc8", "xo8", "gcm", "gcz", "rvz", "wbfs", "wad", "3ds", "cci", "cxi", "cia", "pbp", "cdi", "gdi", "sat", "xex", "god", "wua", "wud", "wux", "rpx", "nsp", "xci", "nro", "vpk", "pkg", "self", "ps4", "xiso", "xbe"])
        .pick_file()
        .map(|p| p.to_string_lossy().into_owned())
}

#[tauri::command]
fn read_file_bytes(path: String) -> Result<tauri::ipc::Response, String> {
    let low = path.to_lowercase();
    if low.ends_with(".zip") {
        let known = all_known_exts();
        let bytes = core_manager::extract_zipped_rom_bytes(&path, &known)?;
        return Ok(tauri::ipc::Response::new(bytes));
    }
    if low.ends_with(".7z") {
        let known = all_known_exts();
        let extracted = core_manager::resolve_zipped_rom(&path, "", &known)?;
        let bytes = std::fs::read(&extracted).map_err(|e| e.to_string())?;
        return Ok(tauri::ipc::Response::new(bytes));
    }
    let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
    Ok(tauri::ipc::Response::new(bytes))
}

#[tauri::command]
fn pick_bios() -> Option<String> {
    rfd::FileDialog::new()
        .set_title("Omnis - select BIOS file")
        .add_filter("BIOS images", &["bin", "rom", "zip"])
        .pick_file()
        .map(|p| p.to_string_lossy().into_owned())
}

#[tauri::command]
fn native_load(
    sys: String,
    path: String,
    bios_path: Option<String>,
    patch_path: Option<String>,
    res_scale: Option<i32>,
    widescreen: Option<bool>,
    custom_textures: Option<bool>,
    run_ahead: Option<i32>,
) -> serde_json::Value {
    let known = all_known_exts();
    let resolved_path = match core_manager::resolve_zipped_rom(&path, &sys, &known) {
        Ok(p) => p,
        Err(e) => return serde_json::json!({ "ok": false, "error": e }),
    };
    let (final_path, applied_patch) = match patcher::resolve_patched_rom(
        &resolved_path,
        patch_path.as_deref(),
        &core_manager::rom_cache_dir(),
    ) {
        Ok(pair) => pair,
        Err(e) => return serde_json::json!({ "ok": false, "error": format!("ROM patch error: {e}") }),
    };
    match native_core::load(
        sys,
        final_path,
        bios_path,
        res_scale.unwrap_or(1),
        widescreen.unwrap_or(false),
        custom_textures.unwrap_or(false),
        run_ahead.unwrap_or(0),
    ) {
        Ok(sr) => serde_json::json!({ "ok": true, "sample_rate": sr, "patched": applied_patch }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn native_set_runahead(frames: i32) -> serde_json::Value {
    match native_core::set_runahead(frames) {
        Ok(_) => serde_json::json!({ "ok": true }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn native_step(buttons: u32, lx: i16, ly: i16, rx: Option<i16>, ry: Option<i16>, lt: Option<i16>, rt: Option<i16>, tx: f32, ty: f32, touch_down: bool) -> Result<tauri::ipc::Response, String> {
    let buf = native_core::step(buttons, lx, ly, rx.unwrap_or(0), ry.unwrap_or(0), lt.unwrap_or(0), rt.unwrap_or(0), tx, ty, touch_down)?;
    Ok(tauri::ipc::Response::new(buf))
}

#[tauri::command]
fn native_save_state(rom_path: String, slot: u8) -> serde_json::Value {
    let p = core_manager::save_path_for_rom(&rom_path, &format!("state{slot}"));
    match native_core::save_state(p.to_string_lossy().into_owned()) {
        Ok(_) => serde_json::json!({ "ok": true }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn native_load_state(rom_path: String, slot: u8) -> serde_json::Value {
    let p = core_manager::save_path_for_rom(&rom_path, &format!("state{slot}"));
    match native_core::load_state(p.to_string_lossy().into_owned()) {
        Ok(_) => serde_json::json!({ "ok": true }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn save_game_bytes(rom_path: String, ext: String, data: Vec<u8>) -> serde_json::Value {
    let p = core_manager::save_path_for_rom(&rom_path, &ext);
    match std::fs::write(&p, &data) {
        Ok(_) => serde_json::json!({ "ok": true }),
        Err(e) => serde_json::json!({ "ok": false, "error": e.to_string() }),
    }
}

#[tauri::command]
fn load_game_bytes(rom_path: String, ext: String) -> Result<tauri::ipc::Response, String> {
    let p = core_manager::save_path_for_rom(&rom_path, &ext);
    match std::fs::read(&p) {
        Ok(bytes) => Ok(tauri::ipc::Response::new(bytes)),
        Err(_) => Ok(tauri::ipc::Response::new(Vec::new())),
    }
}

#[tauri::command]
fn save_state_thumb(rom_path: String, slot: u8, data_url: String) -> serde_json::Value {
    let p = core_manager::save_path_for_rom(&rom_path, &format!("state{slot}.thumb"));
    match std::fs::write(&p, data_url.as_bytes()) {
        Ok(_) => serde_json::json!({ "ok": true }),
        Err(e) => serde_json::json!({ "ok": false, "error": e.to_string() }),
    }
}

#[tauri::command]
fn state_meta(rom_path: String) -> serde_json::Value {
    let mut slots = Vec::new();
    for s in 1u8..=3u8 {
        let sp = core_manager::save_path_for_rom(&rom_path, &format!("state{s}"));
        let tp = core_manager::save_path_for_rom(&rom_path, &format!("state{s}.thumb"));
        let exists = sp.is_file();
        let ts = std::fs::metadata(&sp)
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let thumb = if exists { std::fs::read_to_string(&tp).unwrap_or_default() } else { String::new() };
        slots.push(serde_json::json!({ "slot": s, "exists": exists, "ts": ts, "thumb": thumb }));
    }
    serde_json::json!(slots)
}

#[tauri::command]
fn native_disc_info() -> serde_json::Value {
    match native_core::disc_info() {
        Ok((count, index)) => serde_json::json!({ "count": count, "index": index }),
        Err(_) => serde_json::json!({ "count": 0, "index": 0 }),
    }
}

#[tauri::command]
fn native_disc_swap(index: i32) -> serde_json::Value {
    match native_core::disc_swap(index) {
        Ok(_) => serde_json::json!({ "ok": true }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[derive(serde::Deserialize)]
struct CheatEntry {
    enabled: bool,
    code: String,
}

#[tauri::command]
fn native_apply_cheats(cheats: Vec<CheatEntry>) -> serde_json::Value {
    let list: Vec<(bool, String)> = cheats.into_iter().map(|c| (c.enabled, c.code)).collect();
    match native_core::apply_cheats(list) {
        Ok(n) => serde_json::json!({ "ok": true, "applied": n }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn native_rewind() -> serde_json::Value {
    match native_core::rewind_pop() {
        Ok(ok) => serde_json::json!({ "ok": ok }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn save_screenshot(game_name: String, png_bytes: Vec<u8>) -> serde_json::Value {
    let clean: String = game_name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == ' ' { c } else { '_' })
        .take(48)
        .collect();
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let path = core_manager::screenshots_dir().join(format!("{}_{}.png", clean.trim(), ts));
    match std::fs::write(&path, &png_bytes) {
        Ok(_) => serde_json::json!({ "ok": true, "path": path.to_string_lossy() }),
        Err(e) => serde_json::json!({ "ok": false, "error": e.to_string() }),
    }
}

#[tauri::command]
fn ra_tick_ext_ram(data: Vec<u8>) {
    native_core::ra_tick_ext_ram(&data);
}

#[tauri::command]
fn bios_status() -> serde_json::Value {
    serde_json::json!({
        "dir": core_manager::bios_folder_path().to_string_lossy(),
        "items": core_manager::bios_status_list(),
    })
}

#[tauri::command]
fn open_bios_folder() -> serde_json::Value {
    match core_manager::open_bios_folder() {
        Ok(p) => serde_json::json!({ "ok": true, "path": p }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn open_saves_folder() -> serde_json::Value {
    match core_manager::open_saves_folder() {
        Ok(p) => serde_json::json!({ "ok": true, "path": p }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn open_screenshots_folder() -> serde_json::Value {
    match core_manager::open_screenshots_folder() {
        Ok(p) => serde_json::json!({ "ok": true, "path": p }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn backup_all_saves() -> serde_json::Value {
    let Some(dest) = rfd::FileDialog::new()
        .set_title("Export Omnis Saves Backup")
        .set_file_name("Omnis-Saves-Backup.zip")
        .add_filter("ZIP Archive", &["zip"])
        .save_file()
    else {
        return serde_json::json!({ "ok": false, "cancelled": true });
    };
    match core_manager::backup_all_saves(&dest) {
        Ok((count, bytes)) => serde_json::json!({
            "ok": true,
            "count": count,
            "bytes": bytes,
            "path": dest.to_string_lossy(),
        }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

fn base64_encode(data: &[u8]) -> String {
    const TBL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(((data.len() + 2) / 3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let v = (b0 << 16) | (b1 << 8) | b2;
        out.push(TBL[((v >> 18) & 0x3F) as usize] as char);
        out.push(TBL[((v >> 12) & 0x3F) as usize] as char);
        out.push(if chunk.len() > 1 { TBL[((v >> 6) & 0x3F) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { TBL[(v & 0x3F) as usize] as char } else { '=' });
    }
    out
}

#[tauri::command]
fn pick_cover_image() -> serde_json::Value {
    let Some(path) = rfd::FileDialog::new()
        .set_title("Choose Custom Cover Art")
        .add_filter("Images", &["png", "jpg", "jpeg", "webp"])
        .pick_file()
    else {
        return serde_json::json!({ "ok": false, "cancelled": true });
    };
    let bytes = match std::fs::read(&path) {
        Ok(b) if b.len() <= 6 * 1024 * 1024 => b,
        Ok(_) => return serde_json::json!({ "ok": false, "error": "image larger than 6 MB" }),
        Err(e) => return serde_json::json!({ "ok": false, "error": e.to_string() }),
    };
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("png").to_lowercase();
    let mime = match ext.as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        _ => "image/png",
    };
    let data_url = format!("data:{mime};base64,{}", base64_encode(&bytes));
    serde_json::json!({ "ok": true, "data_url": data_url })
}

#[tauri::command]
async fn check_updates() -> serde_json::Value {
    let cur = env!("CARGO_PKG_VERSION").to_string();
    tauri::async_runtime::spawn_blocking(move || core_manager::check_github_updates(&cur))
        .await
        .unwrap_or_else(|_| serde_json::json!({ "ok": false, "error": "update worker error" }))
}

#[tauri::command]
async fn install_latest_update(app: tauri::AppHandle) -> serde_json::Value {
    let res = tauri::async_runtime::spawn_blocking(core_manager::download_and_run_update)
        .await
        .unwrap_or_else(|_| Err("update worker error".into()));
    match res {
        Ok(path) => {
            let app_clone = app.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(450));
                app_clone.exit(0);
            });
            serde_json::json!({ "ok": true, "path": path })
        }
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn restore_all_saves() -> serde_json::Value {
    let Some(src) = rfd::FileDialog::new()
        .set_title("Import Omnis Saves Backup (.zip)")
        .add_filter("ZIP Archive", &["zip"])
        .pick_file()
    else {
        return serde_json::json!({ "ok": false, "cancelled": true });
    };
    match core_manager::restore_saves_backup(&src) {
        Ok((count, bytes)) => serde_json::json!({ "ok": true, "count": count, "bytes": bytes }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn portable_status() -> serde_json::Value {
    serde_json::json!({
        "portable": core_manager::is_portable(),
        "data_dir": core_manager::app_data_root().to_string_lossy(),
    })
}

#[tauri::command]
fn toggle_portable_mode() -> serde_json::Value {
    match core_manager::toggle_portable_mode() {
        Ok(p) => serde_json::json!({
            "ok": true,
            "portable": p,
            "data_dir": core_manager::app_data_root().to_string_lossy(),
        }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn install_texture_pack(sys: String) -> serde_json::Value {
    let Some(zip_path) = rfd::FileDialog::new()
        .set_title("Install HD Texture Pack (.zip)")
        .add_filter("Texture Pack ZIP", &["zip"])
        .pick_file()
    else {
        return serde_json::json!({ "ok": false, "cancelled": true });
    };
    match core_manager::install_texture_pack(&sys, &zip_path) {
        Ok((count, dir)) => serde_json::json!({ "ok": true, "count": count, "dir": dir }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn import_dropped_paths(paths: Vec<String>) -> serde_json::Value {
    let mut results: Vec<serde_json::Value> = Vec::new();
    for raw in paths {
        let p = Path::new(&raw);
        if p.is_dir() {
            results.push(serde_json::json!({ "kind": "folder", "path": raw }));
            continue;
        }
        if !p.is_file() { continue; }
        let fname = p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let lower = fname.to_lowercase();
        if lower.ends_with(".omnis-challenge") {
            results.push(serde_json::json!({ "kind": "challenge", "path": raw }));
            continue;
        }
        if core_manager::is_known_bios_filename(&lower) {
            match core_manager::import_bios_file(p) {
                Ok(dest) => results.push(serde_json::json!({ "kind": "bios", "name": fname, "dest": dest })),
                Err(e) => results.push(serde_json::json!({ "kind": "error", "name": fname, "error": e })),
            }
            continue;
        }
        if let Some(sys) = detect_sys(&raw).map(|c| c.id) {
            let mut name = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            if name.to_lowercase().ends_with(".nkit") {
                name.truncate(name.len() - 5);
            }
            results.push(serde_json::json!({
                "kind": "rom",
                "game": { "name": name, "path": raw, "sys": sys }
            }));
        } else {
            results.push(serde_json::json!({ "kind": "unknown", "name": fname }));
        }
    }
    serde_json::json!({ "items": results })
}

#[tauri::command]
fn netplay_host(port: Option<u16>) -> serde_json::Value {
    match netplay::host(port.unwrap_or(55435)) {
        Ok(v) => v,
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn netplay_join(addr: String, spectator: Option<bool>) -> serde_json::Value {
    match netplay::join_with_mode(&addr, spectator.unwrap_or(false)) {
        Ok(v) => v,
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn netplay_send_chat(text: String) -> serde_json::Value {
    match netplay::send_chat(&text) {
        Ok(_) => serde_json::json!({ "ok": true }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn netplay_poll_chat() -> Vec<netplay::ChatLine> {
    netplay::poll_chat()
}

/* ---------- Wave 1: Migration Wizard, Auto-Optimizer, Homebrew Store ---------- */
#[tauri::command]
async fn migrator_scan() -> Vec<migrator::DetectedSource> {
    tauri::async_runtime::spawn_blocking(migrator::scan_all_sources)
        .await
        .unwrap_or_default()
}

#[tauri::command]
fn migrator_pick_custom() -> Option<migrator::DetectedSource> {
    let dir = rfd::FileDialog::new()
        .set_title("Choose Existing Emulator Folder (RetroArch, Dolphin, PCSX2, etc.)")
        .pick_folder()?;
    migrator::scan_custom_dir(&dir)
}

#[tauri::command]
async fn migrator_import(opts: migrator::ImportOptions) -> migrator::ImportReport {
    tauri::async_runtime::spawn_blocking(move || migrator::import_sources(opts))
        .await
        .unwrap_or_else(|_| migrator::ImportReport {
            ok: false,
            bios_copied: 0,
            saves_copied: 0,
            skipped_identical: 0,
            backups_created: 0,
            bytes_copied: 0,
            rom_folders: Vec::new(),
            errors: vec!["migration worker error".into()],
        })
}

#[tauri::command]
fn optimizer_profile(title: String, sys: String) -> optimizer::GameProfile {
    optimizer::recommend_profile(&title, &sys)
}

#[tauri::command]
fn homebrew_featured() -> Vec<homebrew::HomebrewItem> {
    homebrew::featured_catalog()
}

#[tauri::command]
async fn homebrew_search(query: String, platform: String, page: Option<u32>) -> serde_json::Value {
    tauri::async_runtime::spawn_blocking(move || {
        match homebrew::search_homebrew_hub(&query, &platform, page.unwrap_or(1)) {
            Ok(items) => serde_json::json!({ "ok": true, "items": items }),
            Err(e) => serde_json::json!({ "ok": false, "error": e, "items": [] }),
        }
    })
    .await
    .unwrap_or_else(|_| serde_json::json!({ "ok": false, "error": "search worker error", "items": [] }))
}

#[tauri::command]
async fn homebrew_install(download_url: String, filename: String) -> serde_json::Value {
    tauri::async_runtime::spawn_blocking(move || {
        match homebrew::install_homebrew(&download_url, &filename) {
            Ok((rom_path, folder)) => serde_json::json!({ "ok": true, "path": rom_path, "folder": folder }),
            Err(e) => serde_json::json!({ "ok": false, "error": e }),
        }
    })
    .await
    .unwrap_or_else(|_| serde_json::json!({ "ok": false, "error": "download worker error" }))
}

/* ---------- Wave 2: Built-In Cloud Save Sync & Native PC Recomp Hub ---------- */
#[tauri::command]
fn cloud_sync_get_config() -> cloud_sync::CloudSyncConfigView {
    cloud_sync::get_config_view()
}

#[tauri::command]
fn cloud_sync_save_config(cfg: cloud_sync::CloudSyncConfigInput) -> serde_json::Value {
    match cloud_sync::update_config(cfg) {
        Ok(v) => serde_json::json!({ "ok": true, "config": v }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn cloud_sync_pick_folder() -> Option<String> {
    rfd::FileDialog::new()
        .set_title("Choose Cloud Sync Folder (OneDrive, Google Drive, Dropbox, Syncthing, NAS)")
        .pick_folder()
        .map(|p| p.to_string_lossy().into_owned())
}

#[tauri::command]
async fn cloud_sync_run(direction: String, settings_json: Option<String>) -> cloud_sync::SyncReport {
    tauri::async_runtime::spawn_blocking(move || cloud_sync::sync_now(&direction, settings_json))
        .await
        .unwrap_or_else(|_| cloud_sync::SyncReport {
            ok: false,
            pushed: 0,
            pulled: 0,
            unchanged: 0,
            conflicts: 0,
            snapshots_saved: 0,
            settings_pulled: None,
            summary: "Cloud sync worker error".into(),
            errors: vec!["worker error".into()],
        })
}

#[tauri::command]
fn cloud_sync_snapshots() -> Vec<cloud_sync::SyncSnapshot> {
    cloud_sync::list_snapshots()
}

#[tauri::command]
fn cloud_sync_restore_snapshot(snapshot_id: String) -> serde_json::Value {
    match cloud_sync::restore_snapshot(&snapshot_id) {
        Ok(p) => serde_json::json!({ "ok": true, "path": p }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
async fn recomp_list(auto_scan: Option<bool>) -> Vec<recomp_hub::RecompEntry> {
    let scan = auto_scan.unwrap_or(false);
    tauri::async_runtime::spawn_blocking(move || recomp_hub::list_recomps(scan))
        .await
        .unwrap_or_default()
}

#[tauri::command]
fn recomp_pick_exe(id: String) -> serde_json::Value {
    let Some(p) = rfd::FileDialog::new()
        .set_title("Select Native PC Recomp / Decomp Executable (.exe)")
        .add_filter("Windows Executable", &["exe"])
        .pick_file()
    else {
        return serde_json::json!({ "ok": false, "cancelled": true });
    };
    match recomp_hub::set_recomp_exe(&id, &p.to_string_lossy()) {
        Ok(entry) => serde_json::json!({ "ok": true, "entry": entry }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn recomp_add_custom(name: String, orig_sys: String) -> serde_json::Value {
    let Some(p) = rfd::FileDialog::new()
        .set_title("Select Native PC Recomp / Port Executable (.exe)")
        .add_filter("Windows Executable", &["exe"])
        .pick_file()
    else {
        return serde_json::json!({ "ok": false, "cancelled": true });
    };
    let final_name = if name.trim().is_empty() {
        p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "PC Recomp".into())
    } else {
        name
    };
    match recomp_hub::add_custom_recomp(&final_name, &p.to_string_lossy(), &orig_sys) {
        Ok(entry) => serde_json::json!({ "ok": true, "entry": entry }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn recomp_remove(id: String) -> serde_json::Value {
    serde_json::json!({ "ok": recomp_hub::remove_custom_recomp(&id) })
}

#[tauri::command]
fn recomp_launch(exe_path: String) -> serde_json::Value {
    match recomp_hub::launch_recomp(&exe_path) {
        Ok(_) => serde_json::json!({ "ok": true }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn recomp_match_rom(title: String, sys: String) -> recomp_hub::RomRecompMatch {
    recomp_hub::match_rom_to_recomp(&title, &sys)
}

#[tauri::command]
fn open_external_url(url: String) -> serde_json::Value {
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return serde_json::json!({ "ok": false, "error": "invalid url" });
    }
    match std::process::Command::new("cmd").args(["/C", "start", "", &url]).spawn() {
        Ok(_) => serde_json::json!({ "ok": true }),
        Err(e) => serde_json::json!({ "ok": false, "error": e.to_string() }),
    }
}

/* ---------- Wave 3: One-Hotkey Live Screen Translator (F7) ---------- */
#[tauri::command]
fn translator_get_config() -> translator::TranslatorConfig {
    translator::load_config()
}

#[tauri::command]
fn translator_save_config(cfg: translator::TranslatorConfig) -> serde_json::Value {
    match translator::save_config(cfg) {
        Ok(c) => serde_json::json!({ "ok": true, "config": c }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
async fn translator_ocr_languages() -> Vec<String> {
    tauri::async_runtime::spawn_blocking(translator::list_ocr_languages)
        .await
        .unwrap_or_default()
}

#[tauri::command]
async fn translator_translate_frame(data_url: String, source_lang: Option<String>) -> translator::TranslateResult {
    tauri::async_runtime::spawn_blocking(move || translator::translate_frame(&data_url, source_lang))
        .await
        .unwrap_or_else(|_| translator::TranslateResult {
            ok: false,
            original: String::new(),
            translated: String::new(),
            ocr_lang: String::new(),
            cached: false,
            elapsed_ms: 0,
            error: "translator worker error".into(),
        })
}

/* ---------- Wave 4: Browser Remote Co-Op, Library Doctor, Guide/Manuals, Challenges ---------- */
#[tauri::command]
fn remote_coop_start(port: Option<u16>) -> serde_json::Value {
    match remote_coop::start(port.unwrap_or(55436)) {
        Ok(v) => v,
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn remote_coop_stop() -> serde_json::Value {
    remote_coop::stop();
    serde_json::json!({ "ok": true })
}

#[tauri::command]
fn remote_coop_status() -> serde_json::Value {
    remote_coop::status()
}

#[tauri::command]
fn remote_coop_push_frame(data_url: String) {
    remote_coop::push_jpeg_base64(&data_url);
}

#[tauri::command]
async fn doctor_scan(folders: Vec<String>) -> library_doctor::DoctorReport {
    tauri::async_runtime::spawn_blocking(move || library_doctor::scan_folders(&folders))
        .await
        .unwrap_or_else(|_| library_doctor::DoctorReport {
            scanned_files: 0,
            total_bytes: 0,
            exact_dupes: Vec::new(),
            region_dupes: Vec::new(),
            compressible_roms: Vec::new(),
            est_reclaim_dupes: 0,
            est_reclaim_compress: 0,
            has_chdman: false,
        })
}

#[tauri::command]
async fn doctor_quarantine(paths: Vec<String>) -> library_doctor::ActionReport {
    tauri::async_runtime::spawn_blocking(move || library_doctor::quarantine_files(&paths))
        .await
        .unwrap_or_else(|_| library_doctor::ActionReport {
            ok: false,
            processed: 0,
            bytes_saved: 0,
            quarantine_dir: String::new(),
            errors: vec!["worker error".into()],
        })
}

#[tauri::command]
async fn doctor_compress_zip(paths: Vec<String>) -> library_doctor::ActionReport {
    tauri::async_runtime::spawn_blocking(move || library_doctor::compress_roms_to_zip(&paths))
        .await
        .unwrap_or_else(|_| library_doctor::ActionReport {
            ok: false,
            processed: 0,
            bytes_saved: 0,
            quarantine_dir: String::new(),
            errors: vec!["worker error".into()],
        })
}

#[tauri::command]
fn guide_pick_manual() -> Option<String> {
    rfd::FileDialog::new()
        .set_title("Attach Game Manual (.pdf)")
        .add_filter("PDF Manual", &["pdf"])
        .pick_file()
        .map(|p| p.to_string_lossy().into_owned())
}

#[tauri::command]
fn guide_load_manual(rom_path: String, custom_pdf: Option<String>) -> guide_hub::ManualLoadResult {
    guide_hub::load_manual_pdf(&rom_path, custom_pdf.as_deref())
}

#[tauri::command]
async fn guide_ask_hint(
    game_title: String,
    sys: String,
    question: String,
    level: u8,
    screenshot_data_url: Option<String>,
) -> guide_hub::HintResult {
    tauri::async_runtime::spawn_blocking(move || {
        guide_hub::ask_spoiler_free_hint(&game_title, &sys, &question, level, screenshot_data_url)
    })
    .await
    .unwrap_or_else(|_| guide_hub::HintResult {
        ok: false,
        level,
        text: String::new(),
        error: "hint worker error".into(),
    })
}

#[tauri::command]
fn challenge_export(
    rom_path: String,
    manifest: challenge::ChallengeManifest,
    thumb_data_url: Option<String>,
) -> serde_json::Value {
    let default_name = format!(
        "{}.omnis-challenge",
        manifest
            .title
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
            .collect::<String>()
    );
    let Some(dest) = rfd::FileDialog::new()
        .set_title("Export Shareable .omnis-challenge")
        .set_file_name(&default_name)
        .add_filter("Omnis Challenge", &["omnis-challenge"])
        .save_file()
    else {
        return serde_json::json!({ "ok": false, "cancelled": true });
    };
    // Save live state to temp slot 8 first, then package its bytes
    let tmp_state_path = core_manager::save_path_for_rom(&rom_path, "state8");
    if let Err(e) = native_core::save_state(tmp_state_path.to_string_lossy().into_owned()) {
        return serde_json::json!({ "ok": false, "error": format!("core save state failed: {e}") });
    }
    let state_bytes = match std::fs::read(&tmp_state_path) {
        Ok(b) if !b.is_empty() => b,
        _ => return serde_json::json!({ "ok": false, "error": "could not read live save state bytes" }),
    };
    match challenge::export_challenge_file(&dest, &manifest, &state_bytes, thumb_data_url.as_deref()) {
        Ok(bytes) => serde_json::json!({ "ok": true, "path": dest.to_string_lossy(), "bytes": bytes }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn challenge_pick_file() -> Option<String> {
    rfd::FileDialog::new()
        .set_title("Import .omnis-challenge File")
        .add_filter("Omnis Challenge", &["omnis-challenge"])
        .pick_file()
        .map(|p| p.to_string_lossy().into_owned())
}

#[tauri::command]
fn challenge_import(path: String) -> serde_json::Value {
    match challenge::import_challenge_file(Path::new(&path)) {
        Ok(loaded) => serde_json::to_value(loaded).unwrap_or_else(|_| serde_json::json!({ "ok": false })),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn challenge_stage_slot(rom_path: String, temp_state_path: String, slot: u8) -> serde_json::Value {
    match challenge::stage_challenge_into_slot(&rom_path, &temp_state_path, slot) {
        Ok(_) => serde_json::json!({ "ok": true }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

/* ---------- Wave 5: Phone Companion, Save Converter, Media Gallery, Handheld Exporter ---------- */
#[tauri::command]
fn companion_start(port: Option<u16>) -> serde_json::Value {
    match companion::start(port.unwrap_or(55437)) {
        Ok(v) => v,
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn companion_stop() -> serde_json::Value {
    companion::stop();
    serde_json::json!({ "ok": true })
}

#[tauri::command]
fn companion_status() -> serde_json::Value {
    companion::status()
}

#[tauri::command]
fn companion_update_state(snapshot_json: String) {
    companion::update_state(snapshot_json);
}

#[tauri::command]
fn companion_poll_commands() -> Vec<serde_json::Value> {
    companion::poll_commands()
}

#[tauri::command]
fn save_conv_pick_input() -> Option<String> {
    rfd::FileDialog::new()
        .set_title("Choose Save File to Inspect / Convert")
        .add_filter("Save Files", &["sav", "srm", "dsv", "eep", "sra", "mpk", "fla", "mcr", "mcd"])
        .pick_file()
        .map(|p| p.to_string_lossy().into_owned())
}

#[tauri::command]
fn save_conv_inspect(path: String) -> save_converter::SaveInspection {
    save_converter::inspect_save(Path::new(&path))
}

#[tauri::command]
fn save_conv_convert(src_path: String, target_mode: String) -> save_converter::ConvertResult {
    let src = Path::new(&src_path);
    let stem = src.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "converted".into());
    let ext = match target_mode.as_str() {
        "retroarch" => "srm",
        "desmume" => "dsv",
        "ps1_mcr" => "mcr",
        "n64_swap32" | "n64_swap16" => src.extension().and_then(|s| s.to_str()).unwrap_or("sra"),
        _ => "sav",
    };
    let Some(dest) = rfd::FileDialog::new()
        .set_title("Save Converted Battery File")
        .set_file_name(&format!("{stem}_converted.{ext}"))
        .save_file()
    else {
        return save_converter::ConvertResult {
            ok: false, out_path: String::new(), in_bytes: 0, out_bytes: 0,
            summary: String::new(), error: "cancelled".into(),
        };
    };
    save_converter::convert_save(src, &dest, &target_mode)
}

#[tauri::command]
fn media_list() -> Vec<media_gallery::MediaItem> {
    media_gallery::list_media()
}

#[tauri::command]
fn media_read_data_url(path: String) -> serde_json::Value {
    match media_gallery::read_media_data_url(&path) {
        Ok(url) => serde_json::json!({ "ok": true, "data_url": url }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn media_delete(path: String) -> serde_json::Value {
    match media_gallery::delete_media(&path) {
        Ok(_) => serde_json::json!({ "ok": true }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn media_save_gamer_card(data_url: String) -> serde_json::Value {
    match media_gallery::save_gamer_card(&data_url) {
        Ok(p) => serde_json::json!({ "ok": true, "path": p }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn handheld_pick_dest() -> Option<String> {
    rfd::FileDialog::new()
        .set_title("Choose Target Handheld SD Card / Folder")
        .pick_folder()
        .map(|p| p.to_string_lossy().into_owned())
}

#[tauri::command]
async fn handheld_export(req: handheld_export::HandheldExportRequest) -> handheld_export::HandheldExportReport {
    let dest = req.dest_root.clone();
    tauri::async_runtime::spawn_blocking(move || handheld_export::export_to_handheld(req))
        .await
        .unwrap_or_else(|_| handheld_export::HandheldExportReport {
            ok: false, roms_copied: 0, saves_copied: 0, art_saved: 0, bytes_copied: 0,
            dest_root: dest, errors: vec!["export worker error".into()],
        })
}

/* ---------- Wave 6 (17 Features): Cheats DB, OBS/Twitch, Vault, BIOS Doctor, Randomizer,
 * Steam Sync, Wi-Fi AirDrop, Ghost Replay, Multi-User Profiles, IPS/BPS Patch Creator ---------- */
#[tauri::command]
async fn cheat_db_fetch(game_name: String, sys: String) -> cheat_db::CheatFetchResult {
    tauri::async_runtime::spawn_blocking(move || cheat_db::fetch_verified_cheats(&game_name, &sys))
        .await
        .unwrap_or_else(|_| cheat_db::CheatFetchResult {
            ok: false, matched_file: String::new(), cheats: Vec::new(), error: "worker error".into(),
        })
}

#[tauri::command]
fn streamer_obs_start(port: Option<u16>) -> serde_json::Value {
    match streamer_hub::obs_start(port.unwrap_or(55438)) {
        Ok(v) => v,
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn streamer_obs_stop() -> serde_json::Value {
    streamer_hub::obs_stop();
    serde_json::json!({ "ok": true })
}

#[tauri::command]
fn streamer_obs_update(json: String) {
    streamer_hub::obs_update_state(json);
}

#[tauri::command]
fn streamer_twitch_connect(channel: String, mode: String, cooldown_sec: Option<u64>) -> serde_json::Value {
    match streamer_hub::twitch_connect(&channel, &mode, cooldown_sec.unwrap_or(12)) {
        Ok(v) => v,
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn streamer_twitch_disconnect() -> serde_json::Value {
    streamer_hub::twitch_disconnect();
    serde_json::json!({ "ok": true })
}

#[tauri::command]
fn streamer_twitch_poll() -> Vec<streamer_hub::TwitchEvent> {
    streamer_hub::twitch_poll()
}

#[tauri::command]
fn streamer_status() -> serde_json::Value {
    streamer_hub::status()
}

#[tauri::command]
fn vault_list(rom_path: String) -> Vec<save_vault::VaultCheckpoint> {
    save_vault::list_checkpoints(&rom_path)
}

#[tauri::command]
fn vault_create(rom_path: String, label: String, note: String, auto: bool, thumb_data_url: Option<String>) -> serde_json::Value {
    let tmp = core_manager::save_path_for_rom(&rom_path, "state7");
    if let Err(e) = native_core::save_state(tmp.to_string_lossy().into_owned()) {
        return serde_json::json!({ "ok": false, "error": format!("core save state failed: {e}") });
    }
    let Ok(bytes) = std::fs::read(&tmp) else {
        return serde_json::json!({ "ok": false, "error": "failed reading checkpoint bytes" });
    };
    match save_vault::save_checkpoint(&rom_path, &label, &note, auto, &bytes, thumb_data_url.as_deref()) {
        Ok(cp) => serde_json::json!({ "ok": true, "checkpoint": cp }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn vault_restore(rom_path: String, id: String) -> serde_json::Value {
    if let Err(e) = save_vault::restore_checkpoint_to_slot(&rom_path, &id, 7) {
        return serde_json::json!({ "ok": false, "error": e });
    }
    let slot_p = core_manager::save_path_for_rom(&rom_path, "state7");
    match native_core::load_state(slot_p.to_string_lossy().into_owned()) {
        Ok(_) => serde_json::json!({ "ok": true }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn vault_clone(rom_path: String, id: String, new_label: String) -> serde_json::Value {
    match save_vault::clone_checkpoint(&rom_path, &id, &new_label) {
        Ok(cp) => serde_json::json!({ "ok": true, "checkpoint": cp }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn vault_delete(rom_path: String, id: String) -> serde_json::Value {
    serde_json::json!({ "ok": save_vault::delete_checkpoint(&rom_path, &id) })
}

#[tauri::command]
async fn bios_doctor_check() -> Vec<bios_doctor::BiosCheckItem> {
    tauri::async_runtime::spawn_blocking(bios_doctor::check_all_bios).await.unwrap_or_default()
}

#[tauri::command]
async fn bios_doctor_auto_import() -> serde_json::Value {
    let Some(dir) = rfd::FileDialog::new()
        .set_title("Choose Messy BIOS Folder (Auto-Identifies & Renames by MD5 Hash)")
        .pick_folder()
    else {
        return serde_json::json!({ "ok": false, "cancelled": true });
    };
    let rep = tauri::async_runtime::spawn_blocking(move || bios_doctor::auto_import_folder(&dir))
        .await
        .unwrap_or(bios_doctor::BiosAutoImportReport { ok: false, scanned: 0, installed: Vec::new(), errors: vec!["worker error".into()] });
    serde_json::to_value(rep).unwrap_or_else(|_| serde_json::json!({ "ok": false }))
}

#[tauri::command]
fn randomizer_new_seed() -> String {
    randomizer::generate_seed_code()
}

#[tauri::command]
async fn randomizer_run(rom_path: String, sys: String, mode: String, seed: Option<String>) -> randomizer::RandomizeResult {
    tauri::async_runtime::spawn_blocking(move || randomizer::randomize_rom(&rom_path, &sys, &mode, seed))
        .await
        .unwrap_or_else(|_| randomizer::RandomizeResult {
            ok: false, seed_code: String::new(), out_path: String::new(), out_folder: String::new(),
            sys: String::new(), mutations_applied: 0, summary: String::new(), error: "worker error".into(),
        })
}

#[tauri::command]
fn steam_detect_users() -> Vec<steam_sync::SteamUserDir> {
    steam_sync::detect_steam_users()
}

#[tauri::command]
async fn steam_sync_library(config_dir: String, games: Vec<steam_sync::SteamSyncGame>) -> steam_sync::SteamSyncReport {
    tauri::async_runtime::spawn_blocking(move || steam_sync::sync_games_to_steam(&config_dir, &games))
        .await
        .unwrap_or_else(|_| steam_sync::SteamSyncReport {
            ok: false, added: 0, art_saved: 0, shortcuts_path: String::new(),
            backup_path: String::new(), error: "worker error".into(),
        })
}

#[tauri::command]
fn airdrop_start(port: Option<u16>, games: Vec<airdrop_server::AirDropGame>) -> serde_json::Value {
    match airdrop_server::start(port.unwrap_or(55439), games) {
        Ok(v) => v,
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn airdrop_stop() -> serde_json::Value {
    airdrop_server::stop();
    serde_json::json!({ "ok": true })
}

#[tauri::command]
fn airdrop_status() -> serde_json::Value {
    airdrop_server::status()
}

#[tauri::command]
fn ghost_save(ghost: ghost_replay::GhostFile) -> serde_json::Value {
    let fname = format!("{}.omnis-ghost", ghost.title.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect::<String>());
    let Some(dest) = rfd::FileDialog::new()
        .set_title("Save .omnis-ghost Input Replay")
        .set_file_name(&fname)
        .add_filter("Omnis Ghost", &["omnis-ghost"])
        .save_file()
    else {
        return serde_json::json!({ "ok": false, "cancelled": true });
    };
    match ghost_replay::save_ghost(&dest, &ghost) {
        Ok(bytes) => serde_json::json!({ "ok": true, "path": dest.to_string_lossy(), "bytes": bytes }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn ghost_load() -> serde_json::Value {
    let Some(src) = rfd::FileDialog::new()
        .set_title("Load .omnis-ghost Replay / Race File")
        .add_filter("Omnis Ghost", &["omnis-ghost"])
        .pick_file()
    else {
        return serde_json::json!({ "ok": false, "cancelled": true });
    };
    match ghost_replay::load_ghost(&src) {
        Ok(g) => serde_json::json!({ "ok": true, "ghost": g }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn profiles_get() -> profiles::ProfileStore {
    profiles::load_store()
}

#[tauri::command]
fn profiles_switch(id: String) -> serde_json::Value {
    match profiles::set_active(&id) {
        Ok(st) => serde_json::json!({ "ok": true, "store": st }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn profiles_create(name: String, color: String) -> serde_json::Value {
    match profiles::create_profile(&name, &color) {
        Ok(st) => serde_json::json!({ "ok": true, "store": st }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn profiles_delete(id: String) -> serde_json::Value {
    match profiles::delete_profile(&id) {
        Ok(st) => serde_json::json!({ "ok": true, "store": st }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn patch_creator_build(orig_path: String, mod_path: String, format: String) -> serde_json::Value {
    let ext = if format == "ips" { "ips" } else { "bps" };
    let Some(dest) = rfd::FileDialog::new()
        .set_title("Save Created Patch File")
        .set_file_name(&format!("omnis_hack.{ext}"))
        .add_filter("ROM Patch", &[ext])
        .save_file()
    else {
        return serde_json::json!({ "ok": false, "cancelled": true });
    };
    let (Ok(orig), Ok(modi)) = (std::fs::read(&orig_path), std::fs::read(&mod_path)) else {
        return serde_json::json!({ "ok": false, "error": "could not read original or modified ROM file" });
    };
    let built = if ext == "ips" {
        patcher::create_ips_patch(&orig, &modi)
    } else {
        patcher::create_bps_patch(&orig, &modi)
    };
    match built {
        Ok(bytes) => match std::fs::write(&dest, &bytes) {
            Ok(_) => serde_json::json!({ "ok": true, "path": dest.to_string_lossy(), "bytes": bytes.len() }),
            Err(e) => serde_json::json!({ "ok": false, "error": e.to_string() }),
        },
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn multi_art_urls(name: String, sys: String) -> serde_json::Value {
    let folder = match sys.as_str() {
        "gb" => "Nintendo_-_Game_Boy",
        "gbc" => "Nintendo_-_Game_Boy_Color",
        "gba" => "Nintendo_-_Game_Boy_Advance",
        "nes" => "Nintendo_-_Nintendo_Entertainment_System",
        "snes" => "Nintendo_-_Super_Nintendo_Entertainment_System",
        "n64" => "Nintendo_-_Nintendo_64",
        "nds" => "Nintendo_-_Nintendo_DS",
        "gc" => "Nintendo_-_GameCube",
        "gen" => "Sega_-_Mega_Drive_-_Genesis",
        "ps1" => "Sony_-_PlayStation",
        "ps2" => "Sony_-_PlayStation_2",
        "psp" => "Sony_-_PlayStation_Portable",
        "dc" => "Sega_-_Dreamcast",
        "sat" => "Sega_-_Saturn",
        _ => return serde_json::json!({ "boxart": "", "title": "", "snap": "" }),
    };
    let clean = name.replace('&', "_").replace('*', "_").replace('/', "_").replace(':', "_");
    let enc = urlencode(&format!("{clean}.png"));
    let base = format!("https://raw.githubusercontent.com/libretro-thumbnails/{folder}/master");
    serde_json::json!({
        "boxart": format!("{base}/Named_Boxarts/{enc}"),
        "title": format!("{base}/Named_Titles/{enc}"),
        "snap": format!("{base}/Named_Snaps/{enc}"),
    })
}

#[tauri::command]
fn save_ost_audio(game_name: String, data: Vec<u8>) -> serde_json::Value {
    let profile = std::env::var("USERPROFILE").unwrap_or_else(|_| ".".into());
    let dir = std::path::PathBuf::from(profile).join("Documents").join("Omnis").join("soundtracks");
    let _ = std::fs::create_dir_all(&dir);
    let safe: String = game_name.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).take(40).collect();
    let ts = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let dst = dir.join(format!("{safe}_{ts}.webm"));
    match std::fs::write(&dst, &data) {
        Ok(_) => serde_json::json!({ "ok": true, "path": dst.to_string_lossy() }),
        Err(e) => serde_json::json!({ "ok": false, "error": e.to_string() }),
    }
}

#[tauri::command]
fn netplay_disconnect() -> serde_json::Value {
    netplay::disconnect();
    serde_json::json!({ "ok": true })
}

#[tauri::command]
fn netplay_sync() -> serde_json::Value {
    serde_json::json!({ "ok": netplay::request_sync() })
}

#[tauri::command]
fn netplay_status() -> serde_json::Value {
    netplay::status()
}

#[tauri::command]
fn pick_patch_file() -> Option<String> {
    rfd::FileDialog::new()
        .set_title("Select Soft-Patch File (.bps, .ips, .ups)")
        .add_filter("ROM Patches", &["bps", "ips", "ups"])
        .pick_file()
        .map(|p| p.to_string_lossy().into_owned())
}

#[tauri::command]
async fn rom_hashes(path: String) -> serde_json::Value {
    tauri::async_runtime::spawn_blocking(move || match rom_hash::hash_file(Path::new(&path)) {
        Ok(v) => v,
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    })
    .await
    .unwrap_or_else(|_| serde_json::json!({ "ok": false, "error": "hash worker error" }))
}

#[tauri::command]
fn save_video_clip(game_name: String, webm_bytes: Vec<u8>) -> serde_json::Value {
    let clean: String = game_name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == ' ' { c } else { '_' })
        .take(48)
        .collect();
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let path = core_manager::clips_dir().join(format!("{}_{}.webm", clean.trim(), ts));
    match std::fs::write(&path, &webm_bytes) {
        Ok(_) => serde_json::json!({ "ok": true, "path": path.to_string_lossy(), "bytes": webm_bytes.len() }),
        Err(e) => serde_json::json!({ "ok": false, "error": e.to_string() }),
    }
}

#[tauri::command]
fn open_clips_folder() -> serde_json::Value {
    match core_manager::open_clips_folder() {
        Ok(p) => serde_json::json!({ "ok": true, "path": p }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn cache_stats() -> serde_json::Value {
    let (files, bytes) = core_manager::cache_stats();
    serde_json::json!({ "files": files, "bytes": bytes })
}

#[tauri::command]
fn clear_temp_cache() -> serde_json::Value {
    match core_manager::clear_temp_cache() {
        Ok((files, bytes)) => serde_json::json!({ "ok": true, "files": files, "bytes": bytes }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
async fn discord_set_presence(enabled: bool, game: Option<String>, system: Option<String>) -> serde_json::Value {
    let ok = tauri::async_runtime::spawn_blocking(move || {
        discord_rpc::set_presence(enabled, game.as_deref(), system.as_deref())
    })
    .await
    .unwrap_or(false);
    serde_json::json!({ "ok": ok })
}

#[tauri::command]
fn get_launch_rom() -> Option<Game> {
    use std::sync::atomic::{AtomicBool, Ordering};
    static CONSUMED: AtomicBool = AtomicBool::new(false);
    if CONSUMED.swap(true, Ordering::SeqCst) {
        return None;
    }
    for arg in std::env::args().skip(1) {
        if arg.starts_with('-') { continue; }
        let p = Path::new(&arg);
        if p.is_file() {
            if let Some(sys) = detect_sys(&arg).map(|c| c.id) {
                let mut name = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                if name.to_lowercase().ends_with(".nkit") {
                    name.truncate(name.len() - 5);
                }
                return Some(Game { name, path: arg, sys: sys.to_string() });
            }
        }
    }
    None
}

#[tauri::command]
fn create_desktop_shortcut(game_name: String, rom_path: String) -> serde_json::Value {
    let Ok(exe) = std::env::current_exe() else {
        return serde_json::json!({ "ok": false, "error": "cannot resolve omnis.exe path" });
    };
    let home = std::env::var("USERPROFILE").unwrap_or_default();
    let desktop = Path::new(&home).join("Desktop");
    if !desktop.is_dir() {
        return serde_json::json!({ "ok": false, "error": "Desktop folder not found" });
    }
    let clean: String = game_name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == ' ' { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let title = if clean.is_empty() { "Omnis Game".to_string() } else { clean };
    let lnk = desktop.join(format!("{title}.lnk"));
    let esc_ps = |s: &str| s.replace('\'', "''");
    let script = format!(
        "$ws = New-Object -ComObject WScript.Shell; $sc = $ws.CreateShortcut('{}'); $sc.TargetPath = '{}'; $sc.Arguments = '\"{}\"'; $sc.WorkingDirectory = '{}'; $sc.IconLocation = '{},0'; $sc.Save()",
        esc_ps(&lnk.to_string_lossy()),
        esc_ps(&exe.to_string_lossy()),
        esc_ps(&rom_path),
        esc_ps(&exe.parent().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default()),
        esc_ps(&exe.to_string_lossy()),
    );
    match std::process::Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
        .output()
    {
        Ok(o) if o.status.success() => serde_json::json!({ "ok": true, "path": lnk.to_string_lossy() }),
        Ok(o) => serde_json::json!({ "ok": false, "error": String::from_utf8_lossy(&o.stderr).trim().to_string() }),
        Err(e) => serde_json::json!({ "ok": false, "error": e.to_string() }),
    }
}

#[tauri::command]
fn get_diagnostics() -> serde_json::Value {
    let ver = env!("CARGO_PKG_VERSION");
    let portable = core_manager::is_portable();
    let data_dir = core_manager::app_data_root().to_string_lossy().into_owned();
    let catalog = core_manager::catalog_status();
    let installed: Vec<String> = catalog.iter().filter(|c| c.installed).map(|c| format!("{} ({})", c.name, c.license)).collect();
    let bios = core_manager::bios_status_list();
    let bios_ok = bios.iter().filter(|b| b.found).count();
    let (cfiles, cbytes) = core_manager::cache_stats();
    let pads = native_core::pad_list();
    let pad_count = pads.as_array().map(|a| a.len()).unwrap_or(0);
    let np = netplay::status();

    let report = format!(
        "Omnis Diagnostics\n=================\nVersion: v{ver}\nOS: {} ({})\nPortable Mode: {}\nData Dir: {data_dir}\nBundled Systems: 34 (100% Native Non-GPL)\nInstalled Runtime Cores ({}): {}\nBIOS Found: {bios_ok}/{}\nConnected Controllers: {pad_count}\nTemp ROM Cache: {cfiles} files ({:.1} MB)\nNetplay: {} (connected={})\n",
        std::env::consts::OS,
        std::env::consts::ARCH,
        if portable { "Enabled" } else { "Disabled" },
        installed.len(),
        if installed.is_empty() { "None".to_string() } else { installed.join(", ") },
        bios.len(),
        (cbytes as f64) / (1024.0 * 1024.0),
        np["role"].as_str().unwrap_or("off"),
        np["connected"].as_bool().unwrap_or(false),
    );
    serde_json::json!({ "ok": true, "report": report })
}

#[tauri::command]
fn ram_scan_first(mode: String, value: Option<u8>) -> serde_json::Value {
    match ram_scanner::scan_first(&mode, value) {
        Ok(v) => v,
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn ram_scan_next(mode: String, value: Option<u8>) -> serde_json::Value {
    match ram_scanner::scan_next(&mode, value) {
        Ok(v) => v,
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn ram_scan_reset() -> serde_json::Value {
    ram_scanner::reset_scan();
    serde_json::json!({ "ok": true })
}

#[tauri::command]
fn ram_poke(offset: u32, val: u8) -> serde_json::Value {
    match ram_scanner::poke(offset, val) {
        Ok(_) => serde_json::json!({ "ok": true }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn ram_heatmap() -> Result<tauri::ipc::Response, String> {
    let buf = ram_scanner::heatmap_packet()?;
    Ok(tauri::ipc::Response::new(buf))
}

#[tauri::command]
fn native_reset() -> serde_json::Value {
    match native_core::reset() {
        Ok(_) => serde_json::json!({ "ok": true }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn native_unload() -> serde_json::Value {
    match native_core::unload() {
        Ok(_) => serde_json::json!({ "ok": true }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn gamepad_poll(index: Option<i32>) -> serde_json::Value {
    native_core::pad_poll(index.unwrap_or(-1))
}

#[tauri::command]
fn gamepad_list() -> serde_json::Value {
    native_core::pad_list()
}

#[tauri::command]
async fn ra_login(username: String, password: Option<String>, token: Option<String>) -> serde_json::Value {
    tauri::async_runtime::spawn_blocking(move || native_core::ra_login(username, password, token))
        .await
        .unwrap_or_else(|_| serde_json::json!({ "ok": false, "error": "worker error" }))
}

#[tauri::command]
fn ra_logout() -> serde_json::Value {
    native_core::ra_logout()
}

#[tauri::command]
fn ra_set_options(hardcore: bool, encore: bool) -> serde_json::Value {
    native_core::ra_set_options(hardcore, encore)
}

#[tauri::command]
async fn ra_load_game(sys: String, path: String, use_ext_ram: bool) -> serde_json::Value {
    tauri::async_runtime::spawn_blocking(move || native_core::ra_load_game(sys, path, use_ext_ram))
        .await
        .unwrap_or_else(|_| serde_json::json!({ "ok": false, "loaded": false, "error": "worker error" }))
}

#[tauri::command]
fn ra_unload_game() -> serde_json::Value {
    native_core::ra_unload_game()
}

#[tauri::command]
fn ra_poll_state() -> serde_json::Value {
    native_core::ra_poll_state()
}

#[tauri::command]
fn ra_get_achievements() -> serde_json::Value {
    native_core::ra_get_achievements()
}

#[derive(Serialize)]
struct Game {
    name: String,
    path: String,
    sys: String,
}

fn walk(dir: &Path, out: &mut Vec<Game>) {
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else if let Some(x) = p.extension().and_then(|s| s.to_str()) {
                let dotext = format!(".{}", x.to_lowercase());
                if dotext == ".md" {
                    let stem_l = p.file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
                    let sz = p.metadata().map(|m| m.len()).unwrap_or(0);
                    if sz < 16384 || matches!(stem_l.as_str(), "readme" | "license" | "changelog" | "contributing" | "history" | "notes") {
                        continue;
                    }
                }
                let p_str = p.to_string_lossy().into_owned();
                if let Some(sys) = detect_sys(&p_str).map(|c| c.id) {
                    let mut name = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                    if name.to_lowercase().ends_with(".nkit") {
                        name.truncate(name.len() - 5);
                    }
                    out.push(Game { name, path: p_str, sys: sys.to_string() });
                }
            }
        }
    }
}

#[tauri::command]
fn scan_folder(path: String) -> Vec<Game> {
    let mut out = Vec::new();
    walk(Path::new(&path), &mut out);
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

#[tauri::command]
fn pick_folder() -> Option<String> {
    rfd::FileDialog::new().set_title("Add a game folder")
        .pick_folder().map(|p| p.to_string_lossy().into_owned())
}

#[tauri::command]
fn quit(app: tauri::AppHandle) { app.exit(0); }

/* ================= METADATA & BOX ART SCRAPER ================= */

#[derive(Serialize, Debug, Clone)]
struct Lookup {
    title: String,
    desc: String,
    image: String,
}

fn urlencode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 3);
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

fn urlencode_path_segment(s: &str) -> String {
    urlencode(s)
}

fn get_json(url: &str) -> Option<serde_json::Value> {
    ureq::get(url)
        .set("User-Agent", "Omnis/0.2 (https://github.com/Recoi1/omnis; desktop emulator metadata)")
        .call()
        .ok()?
        .into_json()
        .ok()
}

/// Strip parenthetical `(USA)` and bracketed `[!]` ROM tags and clean whitespace.
fn strip_rom_tags(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut paren = 0usize;
    let mut brack = 0usize;
    for ch in raw.chars() {
        match ch {
            '(' => paren += 1,
            ')' => paren = paren.saturating_sub(1),
            '[' => brack += 1,
            ']' => brack = brack.saturating_sub(1),
            _ if paren == 0 && brack == 0 => out.push(ch),
            _ => {}
        }
    }
    // Strip leading numeric scene prefixes like "0434 - "
    let trimmed = out.trim();
    let trimmed = if let Some(idx) = trimmed.find(" - ") {
        let prefix = &trimmed[..idx];
        if !prefix.is_empty() && prefix.chars().all(|c| c.is_ascii_digit()) {
            trimmed[idx + 3..].trim()
        } else {
            trimmed
        }
    } else {
        trimmed
    };
    trimmed.replace('_', " ").split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Normalize text into lowercase alphanumeric tokens (folding accents like é -> e).
fn tokenize(s: &str) -> Vec<String> {
    let folded: String = s
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'á' | 'à' | 'â' | 'ä' => 'a',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ñ' => 'n',
            c if c.is_ascii_alphanumeric() => c,
            _ => ' ',
        })
        .collect();
    folded.split_whitespace().map(|w| w.to_string()).collect()
}

fn libretro_repos(sys: &str) -> &'static [&'static str] {
    match sys {
        "gbc"  => &["Nintendo_-_Game_Boy_Color", "Nintendo_-_Game_Boy"],
        "gb"   => &["Nintendo_-_Game_Boy", "Nintendo_-_Game_Boy_Color"],
        "gba"  => &["Nintendo_-_Game_Boy_Advance"],
        "nes"  => &["Nintendo_-_Nintendo_Entertainment_System"],
        "snes" => &["Nintendo_-_Super_Nintendo_Entertainment_System"],
        "n64"  => &["Nintendo_-_Nintendo_64"],
        "nds"  => &["Nintendo_-_Nintendo_DS"],
        "3ds"  => &["Nintendo_-_Nintendo_3DS"],
        "gen"  => &["Sega_-_Mega_Drive_-_Genesis", "Sega_-_Master_System_-_Mark_III", "Sega_-_Game_Gear"],
        "pce"  => &["NEC_-_PC_Engine_-_TurboGrafx_16"],
        "ps1"    => &["Sony_-_PlayStation"],
        "ws"     => &["Bandai_-_WonderSwan_Color", "Bandai_-_WonderSwan"],
        "ngp"    => &["SNK_-_Neo_Geo_Pocket_Color", "SNK_-_Neo_Geo_Pocket"],
        "neogeo" => &["SNK_-_Neo_Geo"],
        "a26"    => &["Atari_-_2600"],
        "a52"    => &["Atari_-_5200"],
        "a78"    => &["Atari_-_7800"],
        "vb"     => &["Nintendo_-_Virtual_Boy"],
        "pokemini" => &["Nintendo_-_Pokemon_Mini"],
        "cv"       => &["Coleco_-_ColecoVision"],
        "msx"      => &["Microsoft_-_MSX2", "Microsoft_-_MSX"],
        "lynx"     => &["Atari_-_Lynx"],
        "sv"       => &["Watara_-_Supervision"],
        "gw"       => &["Handheld_Electronic_Game"],
        "o2"       => &["Magnavox_-_Odyssey2"],
        "spec"     => &["Sinclair_-_ZX_Spectrum"],
        "sc3000"   => &["Sega_-_SG-1000"],
        "mcd"      => &["Sega_-_Mega-CD_-_Sega_CD"],
        "c64"      => &["Commodore_-_64"],
        "vic20"    => &["Commodore_-_VIC-20"],
        "cpc"      => &["Amstrad_-_CPC"],
        "switch"   => &["Nintendo_-_Switch"],
        "wiiu"     => &["Nintendo_-_Wii_U"],
        "dc"       => &["Sega_-_Dreamcast"],
        "sat"      => &["Sega_-_Saturn"],
        "psp"  => &["Sony_-_PlayStation_Portable"],
        "ps2"  => &["Sony_-_PlayStation_2"],
        "gc"   => &["Nintendo_-_GameCube", "Nintendo_-_Wii"],
        "ps3"  => &["Sony_-_PlayStation_3"],
        "ps4"  => &["Sony_-_PlayStation_4"],
        "xbox" => &["Microsoft_-_Xbox"],
        "x360" => &["Microsoft_-_Xbox_360"],
        "vita" => &["Sony_-_PlayStation_Vita"],
        _      => &[],
    }
}

fn boxart_cache() -> &'static Mutex<HashMap<String, Vec<String>>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Vec<String>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn fetch_libretro_boxart_list(repo: &str) -> Vec<String> {
    if let Ok(guard) = boxart_cache().lock() {
        if let Some(list) = guard.get(repo) {
            return list.clone();
        }
    }
    let url = format!("https://api.github.com/repos/libretro-thumbnails/{}/git/trees/master?recursive=1", repo);
    let mut files = Vec::new();
    if let Some(json) = get_json(&url) {
        if let Some(arr) = json["tree"].as_array() {
            for item in arr {
                if let Some(p) = item["path"].as_str() {
                    if let Some(fname) = p.strip_prefix("Named_Boxarts/") {
                        if fname.ends_with(".png") {
                            files.push(fname.to_string());
                        }
                    }
                }
            }
        }
    }
    if let Ok(mut guard) = boxart_cache().lock() {
        guard.insert(repo.to_string(), files.clone());
    }
    files
}

/// Resolve raw.githubusercontent.com URL and follow libretro git-symlink text stubs if needed.
fn resolve_libretro_image_url(repo: &str, filename: &str) -> Option<String> {
    let mut current = filename.to_string();
    for _ in 0..3 {
        let url = format!(
            "https://raw.githubusercontent.com/libretro-thumbnails/{}/master/Named_Boxarts/{}",
            repo,
            urlencode_path_segment(&current)
        );
        let resp = ureq::get(&url)
            .set("User-Agent", "Omnis/0.2")
            .call()
            .ok()?;
        let ct = resp.content_type().to_lowercase();
        if ct.starts_with("image/") {
            return Some(url);
        }
        // Git symlink stub: body contains target filename (e.g. "Pokemon - Crystal Version (USA, Europe) (Rev 1).png")
        let body = resp.into_string().ok()?;
        let target = body.trim().trim_start_matches("./");
        if target.ends_with(".png") && !target.contains('\n') && target != current {
            current = target.to_string();
            continue;
        }
        return None;
    }
    None
}

fn find_libretro_boxart(raw_name: &str, sys: &str) -> Option<String> {
    let raw_lower = raw_name.trim().to_lowercase();
    let clean = strip_rom_tags(raw_name);
    let q_tokens: Vec<String> = tokenize(&clean)
        .into_iter()
        .filter(|t| t != "the" && t != "version")
        .collect();
    if q_tokens.is_empty() {
        return None;
    }

    let mut best: Option<(i32, String, String)> = None; // (score, repo, filename)

    for (repo_idx, repo) in libretro_repos(sys).iter().enumerate() {
        let list = fetch_libretro_boxart_list(repo);
        let repo_bonus: i32 = if repo_idx == 0 { 25 } else { 0 };

        for fname in &list {
            let stem = fname.strip_suffix(".png").unwrap_or(fname);
            let stem_lower = stem.to_lowercase();

            // Exact filename match (fastest win)
            if stem_lower == raw_lower {
                if let Some(url) = resolve_libretro_image_url(repo, fname) {
                    return Some(url);
                }
            }

            let cand_clean = strip_rom_tags(stem);
            let c_tokens: Vec<String> = tokenize(&cand_clean)
                .into_iter()
                .filter(|t| t != "the" && t != "version")
                .collect();
            if c_tokens.is_empty() {
                continue;
            }

            let matched = q_tokens.iter().filter(|qt| c_tokens.contains(qt)).count();
            if matched < q_tokens.len() {
                continue; // Require all core query words to appear in candidate title
            }

            let extra_words = c_tokens.len().saturating_sub(q_tokens.len()) as i32;
            let mut score: i32 = 500 + repo_bonus - extra_words * 45;

            if c_tokens == q_tokens {
                score += 200;
            }
            if stem.contains("(USA, Europe)") || stem.contains("(USA)") || stem.contains("(World)") {
                score += 40;
            } else if stem.contains("(Europe)") {
                score += 20;
            } else if stem.contains("(Japan)") {
                score -= 15;
            }
            if stem.contains("(Beta") || stem.contains("(Proto") || stem.contains("(Demo")
                || stem.contains("(Virtual Console)") || stem.contains("(Unl)")
            {
                score -= 80;
            }

            if best.as_ref().map(|b| score > b.0).unwrap_or(true) {
                best = Some((score, (*repo).to_string(), fname.clone()));
            }
        }
    }

    if let Some((score, repo, fname)) = best {
        if score >= 350 {
            return resolve_libretro_image_url(&repo, &fname);
        }
    }
    None
}

fn system_hint(sys: &str) -> &'static str {
    match sys {
        "gb" => "Game Boy", "gbc" => "Game Boy Color", "gba" => "Game Boy Advance",
        "nes" => "Nintendo Entertainment System", "snes" => "Super Nintendo",
        "n64" => "Nintendo 64", "nds" => "Nintendo DS", "3ds" => "Nintendo 3DS",
        "gen" => "Sega Genesis", "pce" => "TurboGrafx-16",
        "ps1" => "PlayStation", "ps2" => "PlayStation 2", "psp" => "PlayStation Portable",
        "ps3" => "PlayStation 3", "ps4" => "PlayStation 4", "gc" => "GameCube", "xbox" => "Xbox", "x360" => "Xbox 360",
        "vita" => "PlayStation Vita", "lynx" => "Atari Lynx", "sv" => "Watara Supervision",
        "gw" => "Game & Watch", "o2" => "Magnavox Odyssey 2", "chip8" => "CHIP-8",
        "spec" => "ZX Spectrum", "sc3000" => "Sega SC-3000", "myvision" => "My Vision",
        "pcv2" => "Pocket Challenge V2", "mcd" => "Sega CD", "c64" => "Commodore 64",
        "a78" => "Atari 7800", "vb" => "Virtual Boy", "pokemini" => "Pokemon Mini",
        "cpc" => "Amstrad CPC", "vic20" => "Commodore VIC-20",
        "switch" => "Nintendo Switch", "wiiu" => "Wii U", "dc" => "Dreamcast", "sat" => "Sega Saturn",
        _ => "",
    }
}

fn is_console_or_meta_page(title_lower: &str) -> bool {
    const BLOCKED: &[&str] = &[
        "game boy", "game boy color", "game boy advance", "game boy pocket",
        "nintendo entertainment system", "super nintendo entertainment system",
        "nintendo 64", "nintendo ds", "nintendo 3ds", "gamecube", "wii",
        "sega genesis", "mega drive", "master system", "game gear",
        "turbografx-16", "pc engine", "playstation", "playstation 2",
        "playstation 3", "playstation portable", "playstation vita",
        "xbox", "xbox 360", "nintendo", "sega", "sony",
    ];
    if BLOCKED.contains(&title_lower) {
        return true;
    }
    title_lower.starts_with("list of ")
        || title_lower.starts_with("category:")
        || title_lower.starts_with("characters of ")
        || title_lower.starts_with("music of ")
}

fn clean_wiki_query(raw_name: &str) -> String {
    let stripped = strip_rom_tags(raw_name)
        .replace(" - ", " ")
        .replace("Version", "")
        .replace("version", "");
    let words: Vec<String> = stripped
        .split_whitespace()
        .map(|w| {
            if w.eq_ignore_ascii_case("pokemon") {
                "Pokémon".to_string()
            } else {
                w.to_string()
            }
        })
        .collect();
    words.join(" ")
}

fn lookup_wikipedia(raw_name: &str, sys: &str) -> (String, String, String) {
    let clean = clean_wiki_query(raw_name);
    let hint = system_hint(sys);
    let q_tokens: Vec<String> = tokenize(&clean)
        .into_iter()
        .filter(|t| t != "the" && t != "of" && t != "and")
        .collect();

    let search_q = format!("{} video game", clean);
    let search_url = format!(
        "https://en.wikipedia.org/w/api.php?action=query&list=search&srlimit=8&srsearch={}&format=json&utf8=1",
        urlencode(&search_q)
    );
    let Some(s) = get_json(&search_url) else {
        return (clean, String::new(), String::new());
    };
    let Some(results) = s["query"]["search"].as_array() else {
        return (clean, String::new(), String::new());
    };

    let hint_lower = hint.to_lowercase();
    let mut best_title: Option<(i32, String)> = None;

    for (idx, item) in results.iter().enumerate() {
        let Some(title) = item["title"].as_str() else { continue };
        let title_lower = title.to_lowercase();
        if is_console_or_meta_page(&title_lower) {
            continue;
        }
        let snippet = item["snippet"].as_str().unwrap_or("").to_lowercase();
        let t_tokens = tokenize(title);

        let mut score: i32 = (8 - idx as i32) * 4;
        let mut matched = 0usize;
        for qt in &q_tokens {
            if t_tokens.contains(qt) {
                score += 40;
                matched += 1;
            } else if snippet.contains(qt.as_str()) {
                score += 8;
            }
        }
        if matched == q_tokens.len() && !q_tokens.is_empty() {
            score += 60;
        }
        if t_tokens == q_tokens {
            score += 50;
        }
        // Heavily penalize generic franchise / series pages when looking for a specific game
        if title_lower.contains("(video game series)")
            || title_lower.contains("(franchise)")
            || title_lower.contains("(series)")
            || (q_tokens.len() >= 2 && matched < 2)
        {
            score -= 90;
        }
        if title_lower.contains("(video game)") {
            score += 20;
        }
        if !hint_lower.is_empty() && snippet.contains(&hint_lower) {
            score += 18;
        }

        if best_title.as_ref().map(|b| score > b.0).unwrap_or(true) {
            best_title = Some((score, title.to_string()));
        }
    }

    let Some((_, title)) = best_title else {
        return (clean, String::new(), String::new());
    };

    let page_url = format!(
        "https://en.wikipedia.org/w/api.php?action=query&titles={}&prop=extracts|pageimages&exintro=1&explaintext=1&exsentences=2&pithumbsize=500&pilicense=any&redirects=1&format=json&utf8=1",
        urlencode(&title)
    );
    let mut desc = String::new();
    let mut img = String::new();
    let mut resolved_title = title.clone();

    if let Some(v) = get_json(&page_url) {
        if let Some(pg) = v["query"]["pages"].as_object().and_then(|o| o.values().next()) {
            if let Some(t) = pg["title"].as_str() {
                resolved_title = t.to_string();
            }
            if let Some(x) = pg["extract"].as_str() {
                desc = x.trim().to_string();
            }
            if let Some(src) = pg["thumbnail"]["source"].as_str() {
                // Skip generic SVG franchise logos when possible
                if !src.to_lowercase().contains(".svg") {
                    img = src.to_string();
                }
            }
        }
    }

    (resolved_title, desc, img)
}

#[tauri::command]
fn lookup(name: String, sys: String) -> Lookup {
    let libretro_img = find_libretro_boxart(&name, &sys);
    let (wiki_title, wiki_desc, wiki_img) = lookup_wikipedia(&name, &sys);

    let title = if !wiki_title.is_empty() {
        wiki_title
    } else {
        strip_rom_tags(&name)
    };
    let image = libretro_img.unwrap_or(wiki_img);

    Lookup {
        title,
        desc: wiki_desc,
        image,
    }
}

#[tauri::command]
fn cores_catalog() -> Vec<core_manager::CoreStatusItem> {
    core_manager::catalog_status()
}

#[tauri::command]
async fn core_download(core_id: String) -> serde_json::Value {
    tauri::async_runtime::spawn_blocking(move || match core_manager::download_core(&core_id) {
        Ok(p) => serde_json::json!({ "ok": true, "path": p.to_string_lossy() }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    })
    .await
    .unwrap_or_else(|_| serde_json::json!({ "ok": false, "error": "download worker error" }))
}

#[tauri::command]
fn core_remove(core_id: String) -> serde_json::Value {
    match core_manager::remove_core(&core_id) {
        Ok(_) => serde_json::json!({ "ok": true }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn core_set_active(sys_id: String, core_id: String) -> serde_json::Value {
    match core_manager::set_active_core(&sys_id, &core_id) {
        Ok(_) => serde_json::json!({ "ok": true }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn core_resolve(sys_id: String) -> serde_json::Value {
    if let Some((spec, _)) = core_manager::resolve_active_runtime_core(&sys_id) {
        let mode = match spec.kind {
            core_manager::CoreKind::Libretro => "libretro",
            core_manager::CoreKind::Standalone => "standalone",
        };
        return serde_json::json!({
            "mode": mode,
            "core_id": spec.id,
            "core_name": spec.name,
            "license": spec.license,
            "bucket": spec.bucket,
        });
    }
    if core_manager::has_bundled_core(&sys_id) {
        return serde_json::json!({ "mode": "bundled" });
    }
    if let Some(rec) = core_manager::recommended_core_for_sys(&sys_id) {
        return serde_json::json!({
            "mode": "missing",
            "core_id": rec.id,
            "core_name": rec.name,
            "license": rec.license,
            "bucket": rec.bucket,
            "note": rec.note,
        });
    }
    serde_json::json!({ "mode": "unsupported" })
}

#[tauri::command]
fn core_download_progress() -> core_manager::DownloadProgress {
    core_manager::get_download_progress()
}

#[tauri::command]
fn core_launch_standalone(core_id: String, path: String) -> serde_json::Value {
    match core_manager::launch_standalone(&core_id, &path) {
        Ok(_) => serde_json::json!({ "ok": true }),
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
    }
}

// ── Omnis v4.0 ("The Omnis 100") Tauri Command Surface ───────────────────────
#[tauri::command] fn v4_rollback_configure(enabled: bool, max_frames: usize, input_delay: usize) -> serde_json::Value { v4_gameplay::rollback_configure(enabled, max_frames, input_delay) }
#[tauri::command] fn v4_rollback_status() -> serde_json::Value { v4_gameplay::rollback_status() }
#[tauri::command] fn v4_ai_upscaler_status() -> serde_json::Value { v4_gameplay::ai_upscaler_status() }
#[tauri::command] fn v4_ai_upscale_folder(folder: String, scale: u8) -> serde_json::Value {
    match v4_gameplay::ai_upscale_folder(&folder, scale) { Ok(v) => v, Err(e) => serde_json::json!({"ok": false, "error": e}) }
}
#[tauri::command] fn v4_enhancement_patches(game_name: String, sys: String) -> Vec<v4_gameplay::EnhancementPatch> { v4_gameplay::enhancement_patches_for(&game_name, &sys) }
#[tauri::command] fn v4_multibox_spawn(rom_path: String, count: u8) -> serde_json::Value {
    match v4_gameplay::multibox_spawn(&rom_path, count) { Ok(v) => v, Err(e) => serde_json::json!({"ok": false, "error": e}) }
}
#[tauri::command] fn v4_link_cable_start(port: u16) -> serde_json::Value {
    match v4_gameplay::link_cable_start(port) { Ok(v) => v, Err(e) => serde_json::json!({"ok": false, "error": e}) }
}
#[tauri::command] fn v4_link_cable_stop() -> serde_json::Value { v4_gameplay::link_cable_stop() }
#[tauri::command] fn v4_link_cable_status() -> serde_json::Value { v4_gameplay::link_cable_status() }
#[tauri::command] fn v4_peripherals_get() -> v4_gameplay::PeripheralState { v4_gameplay::peripherals_get() }
#[tauri::command] fn v4_peripherals_set(state: v4_gameplay::PeripheralState) -> v4_gameplay::PeripheralState { v4_gameplay::peripherals_set(state) }
#[tauri::command] fn v4_quick_resume_list() -> Vec<v4_gameplay::QuickResumeEntry> { v4_gameplay::quick_resume_list() }
#[tauri::command] fn v4_quick_resume_save(game_name: String, rom_path: String, sys: String, thumb_data_url: String) -> serde_json::Value {
    match v4_gameplay::quick_resume_save(&game_name, &rom_path, &sys, &thumb_data_url) { Ok(e) => serde_json::json!({"ok": true, "entry": e}), Err(e) => serde_json::json!({"ok": false, "error": e}) }
}
#[tauri::command] fn v4_quick_resume_delete(slot: u8) -> Vec<v4_gameplay::QuickResumeEntry> { v4_gameplay::quick_resume_delete(slot) }

#[tauri::command] fn v4_export_livesplit(profile: v4_speedrun::SplitProfile) -> serde_json::Value {
    let xml = v4_speedrun::export_livesplit_lss(&profile);
    if let Some(dest) = rfd::FileDialog::new().set_title("Export LiveSplit (.lss)").set_file_name("omnis_splits.lss").add_filter("LiveSplit", &["lss"]).save_file() {
        match std::fs::write(&dest, &xml) {
            Ok(_) => serde_json::json!({"ok": true, "path": dest.to_string_lossy()}),
            Err(e) => serde_json::json!({"ok": false, "error": e.to_string()}),
        }
    } else {
        serde_json::json!({"ok": true, "xml": xml, "cancelled": true})
    }
}
#[tauri::command] fn v4_eval_autosplit(ram_offset: u32, expected_val: u8) -> serde_json::Value { v4_speedrun::evaluate_autosplit(ram_offset, expected_val) }
#[tauri::command] fn v4_tas_save(project: v4_speedrun::TasProject) -> serde_json::Value {
    match v4_speedrun::tas_save(&project) { Ok(p) => serde_json::json!({"ok": true, "path": p}), Err(e) => serde_json::json!({"ok": false, "error": e}) }
}
#[tauri::command] fn v4_tas_list() -> Vec<String> { v4_speedrun::tas_list() }
#[tauri::command] fn v4_tas_load(filename: String) -> serde_json::Value {
    match v4_speedrun::tas_load(&filename) { Ok(p) => serde_json::json!({"ok": true, "project": p}), Err(e) => serde_json::json!({"ok": false, "error": e}) }
}
#[tauri::command] fn v4_read_watches(watches: Vec<v4_speedrun::WatchSpec>) -> serde_json::Value { v4_speedrun::read_watches(&watches) }
#[tauri::command] fn v4_pokemon_party(sys: String) -> serde_json::Value { v4_speedrun::live_pokemon_party(&sys) }
#[tauri::command] fn v4_nuzlocke_load(game_name: String) -> v4_speedrun::NuzlockeRun { v4_speedrun::nuzlocke_load(&game_name) }
#[tauri::command] fn v4_nuzlocke_save(run: v4_speedrun::NuzlockeRun) -> serde_json::Value {
    match v4_speedrun::nuzlocke_save(&run) { Ok(r) => serde_json::json!({"ok": true, "run": r}), Err(e) => serde_json::json!({"ok": false, "error": e}) }
}
#[tauri::command] fn v4_daily_challenges() -> serde_json::Value { v4_speedrun::daily_challenges() }
#[tauri::command] fn v4_rng_predict(seed: u32, steps: usize, profile: String) -> serde_json::Value { v4_speedrun::rng_predict_lcg(seed, steps, &profile) }

#[tauri::command] fn v4_hltb_lookup(title: String, sys: String) -> v4_library::HltbEntry { v4_library::hltb_lookup(&title, &sys) }
#[tauri::command] fn v4_history_timeline() -> serde_json::Value { v4_library::history_timeline() }
#[tauri::command] fn v4_group_multidisc(folder: String) -> serde_json::Value {
    match v4_library::group_multidisc_and_generate_m3u(&folder) { Ok(v) => v, Err(e) => serde_json::json!({"ok": false, "error": e}) }
}
#[tauri::command] fn v4_romhack_catalog() -> serde_json::Value { v4_library::romhack_catalog() }
#[tauri::command] fn v4_log_play_session(game_name: String, sys: String, minutes: u32) -> serde_json::Value { v4_library::log_play_session(&game_name, &sys, minutes) }
#[tauri::command] fn v4_wrapped_and_heatmap() -> serde_json::Value { v4_library::wrapped_and_heatmap() }

#[tauri::command] fn v4_lobby_announce(room: v4_social::LobbyRoom) -> serde_json::Value { v4_social::lobby_announce(room) }
#[tauri::command] fn v4_lobby_list() -> Vec<v4_social::LobbyRoom> { v4_social::lobby_list() }
#[tauri::command] fn v4_hotseat_pass(active_player: u8) -> serde_json::Value { v4_social::hotseat_pass(active_player) }
#[tauri::command] fn v4_hotseat_status() -> u8 { v4_social::hotseat_status() }
#[tauri::command] fn v4_watch_party_start(port: u16) -> serde_json::Value {
    match v4_social::watch_party_start(port) { Ok(v) => v, Err(e) => serde_json::json!({"ok": false, "error": e}) }
}
#[tauri::command] fn v4_watch_party_stop() -> serde_json::Value { v4_social::watch_party_stop() }
#[tauri::command] fn v4_watch_party_push(jpg: Vec<u8>) -> Vec<String> { v4_social::watch_party_push_frame(jpg) }
#[tauri::command] fn v4_community_layouts() -> serde_json::Value { v4_social::community_controller_layouts() }
#[tauri::command] fn v4_tournament_create(title: String, game: String, players: Vec<String>) -> v4_social::Tournament { v4_social::tournament_create(&title, &game, players) }
#[tauri::command] fn v4_tournament_report(match_id: usize, winner: String) -> serde_json::Value {
    match v4_social::tournament_report_winner(match_id, &winner) { Ok(t) => serde_json::json!({"ok": true, "tournament": t}), Err(e) => serde_json::json!({"ok": false, "error": e}) }
}

#[tauri::command] fn v4_hw_get() -> v4_hardware::HardwareInputConfig { v4_hardware::hardware_get_config() }
#[tauri::command] fn v4_hw_set(cfg: v4_hardware::HardwareInputConfig) -> v4_hardware::HardwareInputConfig { v4_hardware::hardware_set_config(cfg) }
#[tauri::command] fn v4_pad_battery(index: u32) -> serde_json::Value { v4_hardware::poll_controller_battery(index) }
#[tauri::command] fn v4_rgb_push(r: u8, g: u8, b: u8) -> serde_json::Value { v4_hardware::rgb_sync_push_color(r, g, b) }
#[tauri::command] fn v4_voice_parse(transcript: String) -> serde_json::Value { v4_hardware::parse_voice_command(&transcript) }

#[tauri::command] fn v4_jukebox_scan(extra_dir: Option<String>) -> Vec<v4_audio::JukeboxTrack> { v4_audio::jukebox_scan(extra_dir.as_deref()) }
#[tauri::command] fn v4_msu1_packs() -> serde_json::Value { v4_audio::msu1_list_packs() }
#[tauri::command] fn v4_export_ringtone(name: String, samples: Vec<i16>, sample_rate: u32, crossfade_ms: u32) -> serde_json::Value {
    match v4_audio::export_seamless_ringtone_wav(&name, &samples, sample_rate, crossfade_ms) { Ok(p) => serde_json::json!({"ok": true, "path": p}), Err(e) => serde_json::json!({"ok": false, "error": e}) }
}

#[tauri::command] fn v4_hex_page(offset: u32, len: u32) -> serde_json::Value { v4_devtools::hex_read_page(offset, len) }
#[tauri::command] fn v4_hex_snap() -> serde_json::Value { v4_devtools::hex_snapshot_capture() }
#[tauri::command] fn v4_hex_diff() -> serde_json::Value { v4_devtools::hex_snapshot_diff() }
#[tauri::command] fn v4_vram_tiles(offset: u32, count: usize) -> serde_json::Value { v4_devtools::vram_tile_preview(offset, count) }
#[tauri::command] fn v4_archipelago_connect(server: String, port: u16, slot_name: String, password: String) -> serde_json::Value { v4_devtools::archipelago_connect(&server, port, &slot_name, &password) }
#[tauri::command] fn v4_archipelago_status() -> v4_devtools::ArchipelagoConfig { v4_devtools::archipelago_status() }
#[tauri::command] fn v4_disassemble(arch: String, offset: u32, len: usize) -> serde_json::Value { v4_devtools::live_disassemble(&arch, offset, len) }
#[tauri::command] fn v4_inspect_save(path: String) -> serde_json::Value {
    match v4_devtools::inspect_and_repair_save(&path) { Ok(v) => v, Err(e) => serde_json::json!({"ok": false, "error": e}) }
}
#[tauri::command] fn v4_ghidra_start(port: u16) -> serde_json::Value {
    match v4_devtools::ghidra_bridge_start(port) { Ok(v) => v, Err(e) => serde_json::json!({"ok": false, "error": e}) }
}
#[tauri::command] fn v4_ghidra_stop() -> serde_json::Value { v4_devtools::ghidra_bridge_stop() }
#[tauri::command] fn v4_verify_dat(rom_paths: Vec<String>) -> serde_json::Value {
    let Some(dat) = rfd::FileDialog::new().set_title("Select No-Intro / Redump .dat XML").add_filter("DAT XML", &["dat", "xml"]).pick_file() else {
        return serde_json::json!({"ok": false, "cancelled": true});
    };
    match v4_devtools::verify_roms_against_dat(&dat.to_string_lossy(), &rom_paths) { Ok(v) => v, Err(e) => serde_json::json!({"ok": false, "error": e}) }
}

#[tauri::command] fn v4_shell_assoc(enable: bool) -> serde_json::Value {
    match v4_system::register_windows_shell_assoc(enable) { Ok(v) => v, Err(e) => serde_json::json!({"ok": false, "error": e}) }
}
#[tauri::command] fn v4_watch_folders(folders: Vec<String>) -> serde_json::Value { v4_system::watch_folders_check_new(&folders) }
#[tauri::command] fn v4_storage_optimize(folder: String) -> serde_json::Value {
    match v4_system::storage_optimize_folder(&folder) { Ok(v) => v, Err(e) => serde_json::json!({"ok": false, "error": e}) }
}
#[tauri::command] fn v4_power_status() -> serde_json::Value { v4_system::system_power_status() }
#[tauri::command] fn v4_backup_capsule_export(passphrase: String) -> serde_json::Value {
    let Some(dest) = rfd::FileDialog::new().set_title("Export Encrypted Omnis Capsule").set_file_name("omnis_full.omnis-backup").add_filter("Omnis Backup", &["omnis-backup"]).save_file() else {
        return serde_json::json!({"ok": false, "cancelled": true});
    };
    match v4_system::backup_capsule_export(&dest.to_string_lossy(), &passphrase) { Ok(v) => v, Err(e) => serde_json::json!({"ok": false, "error": e}) }
}
#[tauri::command] fn v4_backup_capsule_restore(passphrase: String) -> serde_json::Value {
    let Some(src) = rfd::FileDialog::new().set_title("Restore Encrypted Omnis Capsule").add_filter("Omnis Backup", &["omnis-backup"]).pick_file() else {
        return serde_json::json!({"ok": false, "cancelled": true});
    };
    match v4_system::backup_capsule_restore(&src.to_string_lossy(), &passphrase) { Ok(v) => v, Err(e) => serde_json::json!({"ok": false, "error": e}) }
}
#[tauri::command] fn v4_continue_widget(items: Vec<v4_system::ContinueItem>) -> serde_json::Value {
    match v4_system::write_continue_widget_manifest(&items) { Ok(p) => serde_json::json!({"ok": true, "path": p}), Err(e) => serde_json::json!({"ok": false, "error": e}) }
}

#[tauri::command] fn v4_timelapse_add(game_name: String, data_url: String) -> serde_json::Value {
    match v4_qol::timelapse_add_frame(&game_name, &data_url) { Ok(v) => v, Err(e) => serde_json::json!({"ok": false, "error": e}) }
}
#[tauri::command] fn v4_timelapse_list(game_name: String) -> Vec<String> { v4_qol::timelapse_list_frames(&game_name) }
#[tauri::command] fn v4_quest_load(game_name: String) -> v4_qol::QuestPinboard { v4_qol::quest_load(&game_name) }
#[tauri::command] fn v4_quest_save(board: v4_qol::QuestPinboard) -> serde_json::Value {
    match v4_qol::quest_save(&board) { Ok(b) => serde_json::json!({"ok": true, "board": b}), Err(e) => serde_json::json!({"ok": false, "error": e}) }
}
#[tauri::command] fn v4_previously_on(game_name: String) -> serde_json::Value { v4_qol::previously_on_recap(&game_name) }
#[tauri::command] fn v4_world_map_load(game_name: String) -> v4_qol::WorldMapBoard { v4_qol::world_map_load(&game_name) }
#[tauri::command] fn v4_world_map_save(board: v4_qol::WorldMapBoard) -> serde_json::Value {
    match v4_qol::world_map_save(&board) { Ok(b) => serde_json::json!({"ok": true, "board": b}), Err(e) => serde_json::json!({"ok": false, "error": e}) }
}
#[tauri::command] fn v4_safemode_get() -> v4_qol::SafeModeConfig { v4_qol::safemode_get() }
#[tauri::command] fn v4_safemode_set(cfg: v4_qol::SafeModeConfig) -> serde_json::Value {
    match v4_qol::safemode_set(&cfg) { Ok(c) => serde_json::json!({"ok": true, "config": c}), Err(e) => serde_json::json!({"ok": false, "error": e}) }
}
#[tauri::command] fn v4_safemode_verify(pin: String) -> bool { v4_qol::safemode_verify_pin(&pin) }
#[tauri::command] fn v4_i18n_languages() -> serde_json::Value { v4_qol::i18n_languages() }
#[tauri::command] fn v4_theme_packs() -> serde_json::Value { v4_qol::theme_packs_catalog() }
#[tauri::command] fn v4_hardware_museum(sys: String) -> serde_json::Value { v4_qol::hardware_museum_info(&sys) }

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            systems, detect, pick_file, pick_bios, read_file_bytes,
            native_load, native_step, native_reset, native_unload, native_save_state, native_load_state,
            native_disc_info, native_disc_swap, native_apply_cheats, native_rewind, native_set_runahead,
            save_game_bytes, load_game_bytes, save_state_thumb, state_meta, save_screenshot,
            cores_catalog, core_download, core_download_progress, core_remove, core_set_active, core_resolve, core_launch_standalone,
            bios_status, open_bios_folder, open_saves_folder, open_screenshots_folder,
            backup_all_saves, restore_all_saves, portable_status, toggle_portable_mode,
            install_texture_pack, import_dropped_paths, pick_cover_image, check_updates, install_latest_update,
            netplay_host, netplay_join, netplay_disconnect, netplay_sync, netplay_status, netplay_send_chat, netplay_poll_chat,
            migrator_scan, migrator_pick_custom, migrator_import,
            optimizer_profile,
            homebrew_featured, homebrew_search, homebrew_install,
            cloud_sync_get_config, cloud_sync_save_config, cloud_sync_pick_folder, cloud_sync_run, cloud_sync_snapshots, cloud_sync_restore_snapshot,
            recomp_list, recomp_pick_exe, recomp_add_custom, recomp_remove, recomp_launch, recomp_match_rom, open_external_url,
            translator_get_config, translator_save_config, translator_ocr_languages, translator_translate_frame,
            remote_coop_start, remote_coop_stop, remote_coop_status, remote_coop_push_frame,
            doctor_scan, doctor_quarantine, doctor_compress_zip,
            guide_pick_manual, guide_load_manual, guide_ask_hint,
            challenge_export, challenge_pick_file, challenge_import, challenge_stage_slot,
            companion_start, companion_stop, companion_status, companion_update_state, companion_poll_commands,
            save_conv_pick_input, save_conv_inspect, save_conv_convert,
            media_list, media_read_data_url, media_delete, media_save_gamer_card,
            handheld_pick_dest, handheld_export,
            cheat_db_fetch,
            streamer_obs_start, streamer_obs_stop, streamer_obs_update, streamer_twitch_connect, streamer_twitch_disconnect, streamer_twitch_poll, streamer_status,
            vault_list, vault_create, vault_restore, vault_clone, vault_delete,
            bios_doctor_check, bios_doctor_auto_import,
            randomizer_new_seed, randomizer_run,
            steam_detect_users, steam_sync_library,
            airdrop_start, airdrop_stop, airdrop_status,
            ghost_save, ghost_load,
            profiles_get, profiles_switch, profiles_create, profiles_delete,
            patch_creator_build, multi_art_urls, save_ost_audio,
            pick_patch_file, rom_hashes, save_video_clip, open_clips_folder, cache_stats, clear_temp_cache, discord_set_presence,
            get_launch_rom, create_desktop_shortcut, get_diagnostics,
            ram_scan_first, ram_scan_next, ram_scan_reset, ram_poke, ram_heatmap,
            gamepad_poll, gamepad_list,
            ra_login, ra_logout, ra_set_options, ra_load_game, ra_unload_game, ra_poll_state, ra_get_achievements, ra_tick_ext_ram,
            v4_rollback_configure, v4_rollback_status, v4_ai_upscaler_status, v4_ai_upscale_folder, v4_enhancement_patches,
            v4_multibox_spawn, v4_link_cable_start, v4_link_cable_stop, v4_link_cable_status, v4_peripherals_get, v4_peripherals_set,
            v4_quick_resume_list, v4_quick_resume_save, v4_quick_resume_delete,
            v4_export_livesplit, v4_eval_autosplit, v4_tas_save, v4_tas_list, v4_tas_load, v4_read_watches,
            v4_pokemon_party, v4_nuzlocke_load, v4_nuzlocke_save, v4_daily_challenges, v4_rng_predict,
            v4_hltb_lookup, v4_history_timeline, v4_group_multidisc, v4_romhack_catalog, v4_log_play_session, v4_wrapped_and_heatmap,
            v4_lobby_announce, v4_lobby_list, v4_hotseat_pass, v4_hotseat_status, v4_watch_party_start, v4_watch_party_stop,
            v4_watch_party_push, v4_community_layouts, v4_tournament_create, v4_tournament_report,
            v4_hw_get, v4_hw_set, v4_pad_battery, v4_rgb_push, v4_voice_parse,
            v4_jukebox_scan, v4_msu1_packs, v4_export_ringtone,
            v4_hex_page, v4_hex_snap, v4_hex_diff, v4_vram_tiles, v4_archipelago_connect, v4_archipelago_status,
            v4_disassemble, v4_inspect_save, v4_ghidra_start, v4_ghidra_stop, v4_verify_dat,
            v4_shell_assoc, v4_watch_folders, v4_storage_optimize, v4_power_status, v4_backup_capsule_export, v4_backup_capsule_restore, v4_continue_widget,
            v4_timelapse_add, v4_timelapse_list, v4_quest_load, v4_quest_save, v4_previously_on, v4_world_map_load, v4_world_map_save,
            v4_safemode_get, v4_safemode_set, v4_safemode_verify, v4_i18n_languages, v4_theme_packs, v4_hardware_museum,
            pick_folder, scan_folder, quit, lookup
        ])
        .run(tauri::generate_context!())
        .expect("error while running Omnis");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scraper_pokemon_crystal_and_red() {
        let crystal = lookup("Pokemon - Crystal Version (USA)".to_string(), "gbc".to_string());
        println!("CRYSTAL => {:?}", crystal);
        assert!(crystal.title.to_lowercase().contains("crystal"), "bad title: {}", crystal.title);
        assert!(crystal.desc.to_lowercase().contains("crystal"), "bad desc: {}", crystal.desc);
        assert!(!crystal.image.is_empty(), "missing crystal box art");
        assert!(crystal.image.to_lowercase().contains("crystal"), "wrong crystal image: {}", crystal.image);

        let red = lookup("Pokemon Red".to_string(), "gb".to_string());
        println!("RED => {:?}", red);
        assert!(red.title.to_lowercase().contains("red"), "bad title: {}", red.title);
        assert!(red.desc.to_lowercase().contains("red"), "bad desc: {}", red.desc);
        assert!(!red.image.is_empty(), "missing red box art");
        assert!(red.image.to_lowercase().contains("red"), "wrong red image: {}", red.image);

        let smw = lookup("Super Mario World (USA)".to_string(), "snes".to_string());
        println!("SMW => {:?}", smw);
        assert!(smw.title.to_lowercase().contains("super mario world"), "bad title: {}", smw.title);
        assert!(smw.image.to_lowercase().contains("mario"), "wrong smw image: {}", smw.image);
    }
}
