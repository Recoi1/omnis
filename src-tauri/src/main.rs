#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod core_manager;
mod discord_rpc;
mod native_core;
mod netplay;
mod patcher;
mod ram_scanner;
mod rom_hash;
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
fn netplay_join(addr: String) -> serde_json::Value {
    match netplay::join(&addr) {
        Ok(v) => v,
        Err(e) => serde_json::json!({ "ok": false, "error": e }),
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
            netplay_host, netplay_join, netplay_disconnect, netplay_sync, netplay_status,
            pick_patch_file, rom_hashes, save_video_clip, open_clips_folder, cache_stats, clear_temp_cache, discord_set_presence,
            get_launch_rom, create_desktop_shortcut, get_diagnostics,
            ram_scan_first, ram_scan_next, ram_scan_reset, ram_poke, ram_heatmap,
            gamepad_poll, gamepad_list,
            ra_login, ra_logout, ra_set_options, ra_load_game, ra_unload_game, ra_poll_state, ra_get_achievements, ra_tick_ext_ram,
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
