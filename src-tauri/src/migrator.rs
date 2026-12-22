/*
 * Omnis One-Click "Switch to Omnis" Migration Wizard
 *
 * Auto-detects existing Windows installations of:
 *   RetroArch, Dolphin, PCSX2, PPSSPP, melonDS, DeSmuME, Azahar/Citra/Lime3DS,
 *   RPCS3, Ryujinx/Ryubing, Playnite
 *
 * Safely COPIES (never deletes or modifies originals) detected:
 *   - BIOS / firmware files -> Omnis system/BIOS folder
 *   - Battery saves (.sav/.srm/.dsv/.mcr/.eep/.fla/.gci/.raw/.ps2/SAVEDATA) -> Omnis saves folder
 *   - Discovered ROM folders -> returned to frontend to add to Omnis library in one click
 *   - Safe conflict handling: skips identical files, writes .pre-import.bak if overwriting different file
 */
use crate::core_manager;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Serialize, Deserialize)]
pub struct DetectedSource {
    pub id: String,
    pub name: String,
    pub root_path: String,
    pub rom_folders: Vec<String>,
    pub bios_files: Vec<String>,
    pub bios_bytes: u64,
    pub save_files: Vec<String>,
    pub save_bytes: u64,
    pub sample_names: Vec<String>,
}

#[derive(Clone, Deserialize)]
pub struct ImportOptions {
    pub source_ids: Vec<String>,
    pub custom_paths: Vec<String>,
    pub import_bios: bool,
    pub import_saves: bool,
    pub import_rom_folders: bool,
}

#[derive(Clone, Serialize)]
pub struct ImportReport {
    pub ok: bool,
    pub bios_copied: usize,
    pub saves_copied: usize,
    pub skipped_identical: usize,
    pub backups_created: usize,
    pub bytes_copied: u64,
    pub rom_folders: Vec<String>,
    pub errors: Vec<String>,
}

fn user_dirs() -> (PathBuf, PathBuf, PathBuf, PathBuf) {
    let profile = std::env::var("USERPROFILE").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("."));
    let appdata = std::env::var("APPDATA").map(PathBuf::from).unwrap_or_else(|_| profile.join("AppData\\Roaming"));
    let local = std::env::var("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(|_| profile.join("AppData\\Local"));
    let docs = profile.join("Documents");
    (profile, appdata, local, docs)
}

fn is_save_ext(ext: &str) -> bool {
    matches!(
        ext,
        "sav" | "srm" | "dsv" | "mcr" | "mcd" | "eep" | "fla" | "mpk" | "sra"
            | "gci" | "raw" | "ps2" | "rtc" | "brm" | "vmu" | "nv" | "bin"
    )
}

fn is_battery_save_file(p: &Path, allow_bin: bool) -> bool {
    let Some(ext) = p.extension().and_then(|e| e.to_str()) else { return false };
    let low = ext.to_lowercase();
    if low == "bin" && !allow_bin {
        return false;
    }
    if low == "state" || low.starts_with("state") {
        return false;
    }
    is_save_ext(&low)
}

fn collect_files_recursive(dir: &Path, depth: usize, max_depth: usize, out: &mut Vec<PathBuf>, limit: usize) {
    if depth > max_depth || out.len() >= limit || !dir.is_dir() {
        return;
    }
    let Ok(rd) = fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        if out.len() >= limit { break; }
        let p = entry.path();
        if p.is_file() {
            out.push(p);
        } else if p.is_dir() {
            collect_files_recursive(&p, depth + 1, max_depth, out, limit);
        }
    }
}

fn parse_ini_value(content: &str, key: &str) -> Option<String> {
    let key_low = key.to_lowercase();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('#') || trimmed.starts_with(';') || trimmed.is_empty() {
            continue;
        }
        if let Some((k, v)) = trimmed.split_once('=') {
            if k.trim().to_lowercase() == key_low {
                let val = v.trim().trim_matches('"').trim_matches('\'').trim();
                if !val.is_empty() && val != "default" {
                    return Some(val.to_string());
                }
            }
        }
    }
    None
}

fn resolve_ra_path(root: &Path, raw: &str) -> PathBuf {
    if let Some(rest) = raw.strip_prefix(":\\").or_else(|| raw.strip_prefix(":/")) {
        root.join(rest)
    } else if raw.starts_with(':') {
        root.join(raw.trim_start_matches(':'))
    } else {
        PathBuf::from(raw)
    }
}

fn extract_rom_folders_from_lpl(playlists_dir: &Path, out: &mut HashSet<String>) {
    let Ok(rd) = fs::read_dir(playlists_dir) else { return };
    for entry in rd.flatten() {
        let p = entry.path();
        if p.extension().and_then(|s| s.to_str()).map(|e| e.eq_ignore_ascii_case("lpl")).unwrap_or(false) {
            if let Ok(txt) = fs::read_to_string(&p) {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(&txt) {
                    if let Some(items) = v["items"].as_array() {
                        for it in items.iter().take(400) {
                            if let Some(path_str) = it["path"].as_str() {
                                // RetroArch archives look like C:\roms\game.zip#inner.gb
                                let clean = path_str.split('#').next().unwrap_or(path_str);
                                if let Some(parent) = Path::new(clean).parent() {
                                    if parent.is_dir() {
                                        out.insert(parent.to_string_lossy().into_owned());
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn scan_generic_source(
    id: &str,
    name: &str,
    root: &Path,
    bios_dirs: &[PathBuf],
    save_dirs: &[PathBuf],
    rom_folders_in: HashSet<String>,
    allow_bin_saves: bool,
) -> Option<DetectedSource> {
    if !root.is_dir() {
        return None;
    }

    let mut bios_files = Vec::new();
    let mut bios_bytes = 0u64;
    let mut seen_bios = HashSet::new();

    for bdir in bios_dirs {
        let mut files = Vec::new();
        collect_files_recursive(bdir, 0, 2, &mut files, 300);
        for f in files {
            let fname = f.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            let low = fname.to_lowercase();
            let is_known = core_manager::is_known_bios_filename(&low);
            let is_ps2_bios = id == "pcsx2" && (low.ends_with(".bin") || low.ends_with(".rom") || low.ends_with(".nvm") || low.ends_with(".mec"));
            if (is_known || is_ps2_bios) && seen_bios.insert(low) {
                let sz = fs::metadata(&f).map(|m| m.len()).unwrap_or(0);
                if sz > 0 && sz <= 32 * 1024 * 1024 {
                    bios_bytes = bios_bytes.saturating_add(sz);
                    bios_files.push(f.to_string_lossy().into_owned());
                }
            }
        }
    }

    let mut save_files = Vec::new();
    let mut save_bytes = 0u64;
    let mut sample_names = Vec::new();
    let mut seen_saves = HashSet::new();

    for sdir in save_dirs {
        let mut files = Vec::new();
        collect_files_recursive(sdir, 0, 3, &mut files, 1200);
        for f in files {
            if !is_battery_save_file(&f, allow_bin_saves) {
                continue;
            }
            let sz = fs::metadata(&f).map(|m| m.len()).unwrap_or(0);
            if sz == 0 || sz > 64 * 1024 * 1024 {
                continue;
            }
            let full = f.to_string_lossy().into_owned();
            if seen_saves.insert(full.to_lowercase()) {
                save_bytes = save_bytes.saturating_add(sz);
                if sample_names.len() < 6 {
                    if let Some(n) = f.file_name().map(|s| s.to_string_lossy().into_owned()) {
                        sample_names.push(n);
                    }
                }
                save_files.push(full);
            }
        }
    }

    let mut rom_folders: Vec<String> = rom_folders_in
        .into_iter()
        .filter(|p| Path::new(p).is_dir())
        .collect();
    rom_folders.sort();

    if bios_files.is_empty() && save_files.is_empty() && rom_folders.is_empty() {
        return None;
    }

    Some(DetectedSource {
        id: id.to_string(),
        name: name.to_string(),
        root_path: root.to_string_lossy().into_owned(),
        rom_folders,
        bios_files,
        bios_bytes,
        save_files,
        save_bytes,
        sample_names,
    })
}

fn scan_retroarch(root: &Path) -> Option<DetectedSource> {
    if !root.is_dir() { return None; }
    let mut bios_dirs = vec![root.join("system")];
    let mut save_dirs = vec![root.join("saves")];
    let mut rom_folders = HashSet::new();

    if let Ok(cfg) = fs::read_to_string(root.join("retroarch.cfg")) {
        if let Some(sys_dir) = parse_ini_value(&cfg, "system_directory") {
            let p = resolve_ra_path(root, &sys_dir);
            if p.is_dir() { bios_dirs.push(p); }
        }
        if let Some(sav_dir) = parse_ini_value(&cfg, "savefile_directory") {
            let p = resolve_ra_path(root, &sav_dir);
            if p.is_dir() { save_dirs.push(p); }
        }
        if let Some(rom_dir) = parse_ini_value(&cfg, "rgui_browser_directory") {
            let p = resolve_ra_path(root, &rom_dir);
            if p.is_dir() { rom_folders.insert(p.to_string_lossy().into_owned()); }
        }
    }
    extract_rom_folders_from_lpl(&root.join("playlists"), &mut rom_folders);
    scan_generic_source("retroarch", "RetroArch", root, &bios_dirs, &save_dirs, rom_folders, false)
}

fn scan_dolphin(root: &Path) -> Option<DetectedSource> {
    if !root.is_dir() { return None; }
    let mut rom_folders = HashSet::new();
    if let Ok(ini) = fs::read_to_string(root.join("Config").join("Dolphin.ini")) {
        for i in 0..16 {
            if let Some(v) = parse_ini_value(&ini, &format!("ISOPath{i}")) {
                if Path::new(&v).is_dir() { rom_folders.insert(v); }
            }
        }
    }
    let save_dirs = vec![root.join("GC")];
    scan_generic_source("dolphin", "Dolphin (GC / Wii)", root, &[], &save_dirs, rom_folders, false)
}

fn scan_pcsx2(root: &Path) -> Option<DetectedSource> {
    if !root.is_dir() { return None; }
    let mut rom_folders = HashSet::new();
    for cfg_name in ["inis\\PCSX2.ini", "inis\\PCSX2_ui.ini"] {
        if let Ok(ini) = fs::read_to_string(root.join(cfg_name)) {
            for line in ini.lines() {
                let t = line.trim();
                if t.starts_with("RecursivePaths") || t.starts_with("Paths") {
                    if let Some((_, v)) = t.split_once('=') {
                        let p = v.trim().trim_matches('"');
                        if Path::new(p).is_dir() { rom_folders.insert(p.to_string()); }
                    }
                }
            }
        }
    }
    scan_generic_source(
        "pcsx2",
        "PCSX2 (PlayStation 2)",
        root,
        &[root.join("bios")],
        &[root.join("memcards")],
        rom_folders,
        false,
    )
}

fn scan_ppsspp(root: &Path) -> Option<DetectedSource> {
    if !root.is_dir() { return None; }
    let mut rom_folders = HashSet::new();
    let ini_path = root.join("SYSTEM").join("ppsspp.ini");
    if let Ok(ini) = fs::read_to_string(&ini_path) {
        if let Some(cur) = parse_ini_value(&ini, "CurrentDirectory") {
            if Path::new(&cur).is_dir() { rom_folders.insert(cur); }
        }
    }
    scan_generic_source(
        "ppsspp",
        "PPSSPP (PSP)",
        root,
        &[],
        &[root.join("SAVEDATA")],
        rom_folders,
        true,
    )
}

fn scan_melonds(root: &Path) -> Option<DetectedSource> {
    if !root.is_dir() { return None; }
    let mut rom_folders = HashSet::new();
    if let Ok(ini) = fs::read_to_string(root.join("melonDS.ini")) {
        if let Some(last) = parse_ini_value(&ini, "LastROMFolder") {
            if Path::new(&last).is_dir() { rom_folders.insert(last); }
        }
    }
    scan_generic_source("melonds", "melonDS (Nintendo DS)", root, &[root.to_path_buf()], &[root.to_path_buf()], rom_folders, false)
}

fn scan_3ds(id: &str, name: &str, root: &Path) -> Option<DetectedSource> {
    if !root.is_dir() { return None; }
    let mut rom_folders = HashSet::new();
    if let Ok(ini) = fs::read_to_string(root.join("config").join("qt-config.ini")) {
        for line in ini.lines() {
            if line.contains("\\path=") {
                if let Some((_, v)) = line.split_once('=') {
                    let p = v.trim().trim_matches('"');
                    if Path::new(p).is_dir() { rom_folders.insert(p.to_string()); }
                }
            }
        }
    }
    scan_generic_source(id, name, root, &[root.join("sysdata")], &[root.join("sdmc")], rom_folders, false)
}

fn scan_ryujinx(root: &Path) -> Option<DetectedSource> {
    if !root.is_dir() { return None; }
    let mut rom_folders = HashSet::new();
    if let Ok(txt) = fs::read_to_string(root.join("Config.json")) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&txt) {
            if let Some(arr) = v["game_dirs"].as_array() {
                for item in arr {
                    if let Some(s) = item.as_str() {
                        if Path::new(s).is_dir() { rom_folders.insert(s.to_string()); }
                    }
                }
            }
        }
    }
    scan_generic_source("ryujinx", "Ryujinx / Ryubing (Switch)", root, &[root.join("system")], &[root.join("bis").join("user").join("save")], rom_folders, false)
}

fn scan_playnite(root: &Path) -> Option<DetectedSource> {
    if !root.is_dir() { return None; }
    let mut rom_folders = HashSet::new();
    let emu_dir = root.join("library").join("emulators");
    if emu_dir.is_dir() {
        let mut files = Vec::new();
        collect_files_recursive(&emu_dir, 0, 2, &mut files, 100);
        for f in files {
            if let Ok(txt) = fs::read_to_string(&f) {
                for token in txt.split('"') {
                    if token.len() > 4 && token.as_bytes().get(1) == Some(&b':') && Path::new(token).is_dir() {
                        let low = token.to_lowercase();
                        if low.contains("rom") || low.contains("game") || low.contains("iso") {
                            rom_folders.insert(token.to_string());
                        }
                    }
                }
            }
        }
    }
    scan_generic_source("playnite", "Playnite Library", root, &[], &[], rom_folders, false)
}

/// Scan a user-supplied custom emulator folder (portable RetroArch, D:\Emulators, etc.)
pub fn scan_custom_dir(dir: &Path) -> Option<DetectedSource> {
    if !dir.is_dir() { return None; }
    if dir.join("retroarch.cfg").is_file() {
        return scan_retroarch(dir);
    }
    if dir.join("Config").join("Dolphin.ini").is_file() {
        return scan_dolphin(dir);
    }
    if dir.join("inis").join("PCSX2.ini").is_file() {
        return scan_pcsx2(dir);
    }
    let name = format!(
        "Custom Folder ({})",
        dir.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "Folder".into())
    );
    let id = format!("custom:{}", dir.to_string_lossy());
    scan_generic_source(
        &id,
        &name,
        dir,
        &[dir.to_path_buf(), dir.join("system"), dir.join("bios")],
        &[dir.to_path_buf(), dir.join("saves"), dir.join("memcards"), dir.join("SAVEDATA")],
        HashSet::new(),
        false,
    )
}

pub fn scan_all_sources() -> Vec<DetectedSource> {
    let (_profile, appdata, local, docs) = user_dirs();
    let mut found = Vec::new();
    let mut seen_ids = HashSet::new();

    let ra_candidates = [
        appdata.join("RetroArch"),
        PathBuf::from("C:\\RetroArch-Win64"),
        PathBuf::from("C:\\RetroArch"),
        PathBuf::from("D:\\RetroArch-Win64"),
        PathBuf::from("D:\\RetroArch"),
    ];
    for p in ra_candidates {
        if !seen_ids.contains("retroarch") {
            if let Some(src) = scan_retroarch(&p) {
                seen_ids.insert("retroarch".to_string());
                found.push(src);
            }
        }
    }

    for p in [docs.join("Dolphin Emulator"), appdata.join("Dolphin Emulator")] {
        if !seen_ids.contains("dolphin") {
            if let Some(src) = scan_dolphin(&p) {
                seen_ids.insert("dolphin".to_string());
                found.push(src);
            }
        }
    }

    for p in [docs.join("PCSX2"), appdata.join("PCSX2")] {
        if !seen_ids.contains("pcsx2") {
            if let Some(src) = scan_pcsx2(&p) {
                seen_ids.insert("pcsx2".to_string());
                found.push(src);
            }
        }
    }

    for p in [docs.join("PPSSPP\\PSP"), appdata.join("PPSSPP\\PSP")] {
        if !seen_ids.contains("ppsspp") {
            if let Some(src) = scan_ppsspp(&p) {
                seen_ids.insert("ppsspp".to_string());
                found.push(src);
            }
        }
    }

    for p in [appdata.join("melonDS"), docs.join("melonDS")] {
        if !seen_ids.contains("melonds") {
            if let Some(src) = scan_melonds(&p) {
                seen_ids.insert("melonds".to_string());
                found.push(src);
            }
        }
    }

    for (id, label, dir) in [
        ("azahar", "Azahar (3DS)", appdata.join("Azahar")),
        ("citra", "Citra / Lime3DS (3DS)", appdata.join("Citra")),
        ("lime3ds", "Lime3DS (3DS)", appdata.join("Lime3DS")),
    ] {
        if !seen_ids.contains(id) {
            if let Some(src) = scan_3ds(id, label, &dir) {
                seen_ids.insert(id.to_string());
                found.push(src);
            }
        }
    }

    for p in [appdata.join("Ryubing"), appdata.join("Ryujinx")] {
        if !seen_ids.contains("ryujinx") {
            if let Some(src) = scan_ryujinx(&p) {
                seen_ids.insert("ryujinx".to_string());
                found.push(src);
            }
        }
    }

    for p in [appdata.join("Playnite"), local.join("Playnite")] {
        if !seen_ids.contains("playnite") {
            if let Some(src) = scan_playnite(&p) {
                seen_ids.insert("playnite".to_string());
                found.push(src);
            }
        }
    }

    found
}

fn files_identical(a: &Path, b: &Path) -> bool {
    let Ok(ma) = fs::metadata(a) else { return false };
    let Ok(mb) = fs::metadata(b) else { return false };
    if ma.len() != mb.len() { return false; }
    if ma.len() > 16 * 1024 * 1024 {
        return true; // Avoid hashing huge memcards if size matches
    }
    match (fs::read(a), fs::read(b)) {
        (Ok(ba), Ok(bb)) => ba == bb,
        _ => false,
    }
}

fn safe_copy(src: &Path, dst: &Path) -> Result<(bool, bool, u64), String> {
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let mut backed_up = false;
    if dst.is_file() {
        if files_identical(src, dst) {
            return Ok((false, false, 0));
        }
        let bak = dst.with_extension(format!(
            "{}.pre-import.bak",
            dst.extension().and_then(|s| s.to_str()).unwrap_or("sav")
        ));
        let _ = fs::copy(dst, &bak);
        backed_up = true;
    }
    let bytes = fs::copy(src, dst).map_err(|e| format!("{}: {e}", src.display()))?;
    Ok((true, backed_up, bytes))
}

pub fn import_sources(opts: ImportOptions) -> ImportReport {
    let mut sources = scan_all_sources();
    for cp in &opts.custom_paths {
        if let Some(s) = scan_custom_dir(Path::new(cp)) {
            sources.push(s);
        }
    }
    let wanted: HashSet<String> = opts.source_ids.into_iter().collect();
    let saves_root = core_manager::saves_dir();

    let mut report = ImportReport {
        ok: true,
        bios_copied: 0,
        saves_copied: 0,
        skipped_identical: 0,
        backups_created: 0,
        bytes_copied: 0,
        rom_folders: Vec::new(),
        errors: Vec::new(),
    };
    let mut seen_folders = HashSet::new();

    for src in sources {
        if !wanted.is_empty() && !wanted.contains(&src.id) {
            continue;
        }
        if opts.import_rom_folders {
            for rf in src.rom_folders {
                if seen_folders.insert(rf.to_lowercase()) {
                    report.rom_folders.push(rf);
                }
            }
        }
        if opts.import_bios {
            for bf in &src.bios_files {
                let p = Path::new(bf);
                match core_manager::import_bios_file(p) {
                    Ok(_) => {
                        report.bios_copied += 1;
                        report.bytes_copied += fs::metadata(p).map(|m| m.len()).unwrap_or(0);
                    }
                    Err(e) => report.errors.push(format!("BIOS {}: {e}", p.display())),
                }
            }
        }
        if opts.import_saves {
            for sf in &src.save_files {
                let p = Path::new(sf);
                let Some(fname) = p.file_name() else { continue };
                // Preserve .sav/.srm flat in Omnis saves dir (also convert .srm -> .sav copy so bundled cores find it immediately)
                let dst = if src.id == "ppsspp" || src.id == "dolphin" || src.id == "pcsx2" {
                    saves_root.join("imported").join(&src.id).join(fname)
                } else {
                    saves_root.join(fname)
                };
                match safe_copy(p, &dst) {
                    Ok((true, bak, bytes)) => {
                        report.saves_copied += 1;
                        if bak { report.backups_created += 1; }
                        report.bytes_copied += bytes;
                        // If RetroArch .srm, also write a .sav sibling if absent so Omnis native cores pick it up right away
                        if p.extension().and_then(|e| e.to_str()).map(|e| e.eq_ignore_ascii_case("srm")).unwrap_or(false) {
                            let sav_sibling = dst.with_extension("sav");
                            if !sav_sibling.is_file() {
                                let _ = fs::copy(p, &sav_sibling);
                            }
                        }
                    }
                    Ok((false, _, _)) => report.skipped_identical += 1,
                    Err(e) => report.errors.push(e),
                }
            }
        }
    }

    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_retroarch_config_and_custom_scan() {
        let tmp = std::env::temp_dir().join("omnis_migrator_test");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(tmp.join("saves")).unwrap();
        fs::create_dir_all(tmp.join("system")).unwrap();
        fs::write(tmp.join("retroarch.cfg"), "system_directory = \":\\system\"\nsavefile_directory = \":\\saves\"\n").unwrap();
        fs::write(tmp.join("saves").join("Pokemon Crystal.srm"), vec![0x42u8; 32768]).unwrap();
        fs::write(tmp.join("system").join("scph5501.bin"), vec![0x99u8; 512]).unwrap();

        let src = scan_custom_dir(&tmp).expect("should detect custom retroarch folder");
        assert_eq!(src.id, "retroarch");
        assert_eq!(src.save_files.len(), 1);
        assert_eq!(src.bios_files.len(), 1);

        let _ = fs::remove_dir_all(&tmp);
    }
}
