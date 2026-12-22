/*
 * Omnis One-Click Handheld SD Card & Flashcart Exporter
 *
 * Exports selected games (ROMs + compatible battery saves + box art images) into the
 * EXACT directory structure required by popular retro handhelds & flashcarts:
 *   - Miyoo Mini / OnionOS       (Roms/<SYS>/, Roms/<SYS>/Imgs/<name>.png, Saves/CurrentProfile/saves/)
 *   - Anbernic / GarlicOS & MuOS (Roms/<SYS>/, Roms/<SYS>/Imgs/<name>.png, Saves/CurrentProfile/saves/)
 *   - Steam Deck / Retroid ES-DE (ROMs/<sys>/, downloaded_media/<sys>/covers/<name>.png, saves/<sys>/)
 *   - Analogue Pocket (openFPGA) (Assets/<core>/common/, Saves/<core>/common/)
 *   - EverDrive / EZ-Flash       (/<SYS>/, /SAVES/<name>.sav)
 */
use crate::core_manager;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Clone, Deserialize)]
pub struct ExportGameItem {
    pub name: String,
    pub path: String,
    pub sys: String,
    pub image_url: Option<String>,
}

#[derive(Clone, Deserialize)]
pub struct HandheldExportRequest {
    pub preset: String, // "onion" | "garlic" | "esde" | "pocket" | "everdrive"
    pub dest_root: String,
    pub include_saves: bool,
    pub include_art: bool,
    pub games: Vec<ExportGameItem>,
}

#[derive(Clone, Serialize)]
pub struct HandheldExportReport {
    pub ok: bool,
    pub roms_copied: usize,
    pub saves_copied: usize,
    pub art_saved: usize,
    pub bytes_copied: u64,
    pub dest_root: String,
    pub errors: Vec<String>,
}

fn sys_folder_for_preset(preset: &str, sys: &str) -> &'static str {
    match preset {
        "onion" | "garlic" => match sys {
            "gb" => "GB",
            "gbc" => "GBC",
            "gba" => "GBA",
            "nes" => "FC",
            "snes" => "SFC",
            "gen" => "MD",
            "mcd" => "SEGACD",
            "pce" => "PCE",
            "ps1" => "PS",
            "nds" => "NDS",
            "n64" => "N64",
            "ws" => "WS",
            "ngp" => "NGP",
            "neogeo" => "NEOGEO",
            "lynx" => "LYNX",
            "a26" => "ATARI",
            _ => "MISC",
        },
        "esde" => match sys {
            "gb" => "gb",
            "gbc" => "gbc",
            "gba" => "gba",
            "nes" => "nes",
            "snes" => "snes",
            "gen" => "megadrive",
            "mcd" => "segacd",
            "pce" => "pcengine",
            "ps1" => "psx",
            "ps2" => "ps2",
            "psp" => "psp",
            "gc" => "gc",
            "nds" => "nds",
            "3ds" => "n3ds",
            "n64" => "n64",
            "dc" => "dreamcast",
            "sat" => "saturn",
            "ws" => "wonderswancolor",
            "ngp" => "ngpc",
            _ => "retro",
        },
        "pocket" => match sys {
            "gb" => "gb",
            "gbc" => "gbc",
            "gba" => "gba",
            "nes" => "nes",
            "snes" => "snes",
            "gen" => "genesis",
            "pce" => "pce",
            "ws" => "wonderswan",
            "ngp" => "ngp",
            _ => "other",
        },
        _ => match sys {
            "gb" => "GB",
            "gbc" => "GBC",
            "gba" => "GBA",
            "nes" => "NES",
            "snes" => "SNES",
            "gen" => "GENESIS",
            "n64" => "N64",
            "pce" => "PCE",
            _ => "ROMS",
        },
    }
}

fn find_battery_save(rom_path: &str) -> Option<PathBuf> {
    for ext in ["sav", "srm", "eep", "sra", "mcr"] {
        let p = core_manager::save_path_for_rom(rom_path, ext);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

fn save_art_to_file(url: &str, dest: &Path) -> bool {
    if dest.is_file() || !url.starts_with("https://") {
        return dest.is_file();
    }
    if let Ok(resp) = ureq::get(url)
        .set("User-Agent", "Omnis-Exporter/3.0")
        .timeout(Duration::from_secs(8))
        .call()
    {
        let mut buf = Vec::new();
        if resp.into_reader().take(4 * 1024 * 1024).read_to_end(&mut buf).is_ok() && buf.len() > 64 {
            if let Some(p) = dest.parent() {
                let _ = fs::create_dir_all(p);
            }
            return fs::write(dest, &buf).is_ok();
        }
    }
    false
}

pub fn export_to_handheld(req: HandheldExportRequest) -> HandheldExportReport {
    let root = PathBuf::from(&req.dest_root);
    let mut rep = HandheldExportReport {
        ok: true,
        roms_copied: 0,
        saves_copied: 0,
        art_saved: 0,
        bytes_copied: 0,
        dest_root: req.dest_root.clone(),
        errors: Vec::new(),
    };

    if !root.is_dir() {
        if let Err(e) = fs::create_dir_all(&root) {
            rep.ok = false;
            rep.errors.push(format!("cannot create destination folder: {e}"));
            return rep;
        }
    }

    for g in &req.games {
        let src = Path::new(&g.path);
        if !src.is_file() { continue; }
        let Some(fname) = src.file_name().map(|s| s.to_string_lossy().into_owned()) else { continue };
        let stem = src.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| g.name.clone());
        let sf = sys_folder_for_preset(&req.preset, &g.sys);

        let (rom_dir, save_dir, save_ext, art_path) = match req.preset.as_str() {
            "onion" | "garlic" => (
                root.join("Roms").join(sf),
                root.join("Saves").join("CurrentProfile").join("saves"),
                "srm",
                root.join("Roms").join(sf).join("Imgs").join(format!("{stem}.png")),
            ),
            "esde" => (
                root.join("ROMs").join(sf),
                root.join("saves").join(sf),
                "srm",
                root.join("downloaded_media").join(sf).join("covers").join(format!("{stem}.png")),
            ),
            "pocket" => (
                root.join("Assets").join(sf).join("common"),
                root.join("Saves").join(sf).join("common"),
                "sav",
                root.join("Assets").join(sf).join("common").join(format!("{stem}.png")),
            ),
            _ => (
                root.join(sf),
                root.join("SAVES"),
                "sav",
                root.join(sf).join(format!("{stem}.png")),
            ),
        };

        let _ = fs::create_dir_all(&rom_dir);
        let dst_rom = rom_dir.join(&fname);
        match fs::copy(src, &dst_rom) {
            Ok(bytes) => {
                rep.roms_copied += 1;
                rep.bytes_copied = rep.bytes_copied.saturating_add(bytes);
            }
            Err(e) => {
                rep.errors.push(format!("{fname}: {e}"));
                continue;
            }
        }

        if req.include_saves {
            if let Some(sav_src) = find_battery_save(&g.path) {
                let _ = fs::create_dir_all(&save_dir);
                let dst_sav = save_dir.join(format!("{stem}.{save_ext}"));
                if let Ok(bytes) = fs::copy(&sav_src, &dst_sav) {
                    rep.saves_copied += 1;
                    rep.bytes_copied = rep.bytes_copied.saturating_add(bytes);
                }
            }
        }

        if req.include_art {
            if let Some(ref url) = g.image_url {
                if save_art_to_file(url, &art_path) {
                    rep.art_saved += 1;
                }
            }
        }
    }

    rep.ok = rep.errors.is_empty();
    rep
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exports_onion_and_pocket_layouts_cleanly() {
        let base = std::env::temp_dir().join("omnis_handheld_export_test");
        let _ = fs::remove_dir_all(&base);
        let src_dir = base.join("src");
        let sd_onion = base.join("sd_onion");
        let sd_pocket = base.join("sd_pocket");
        fs::create_dir_all(&src_dir).unwrap();
        let rom = src_dir.join("Pokemon Crystal.gbc");
        fs::write(&rom, vec![0xAAu8; 4096]).unwrap();

        let item = ExportGameItem {
            name: "Pokemon Crystal".into(),
            path: rom.to_string_lossy().into_owned(),
            sys: "gbc".into(),
            image_url: None,
        };

        let r1 = export_to_handheld(HandheldExportRequest {
            preset: "onion".into(),
            dest_root: sd_onion.to_string_lossy().into_owned(),
            include_saves: false,
            include_art: false,
            games: vec![item.clone()],
        });
        assert!(r1.ok && r1.roms_copied == 1);
        assert!(sd_onion.join("Roms").join("GBC").join("Pokemon Crystal.gbc").is_file());

        let r2 = export_to_handheld(HandheldExportRequest {
            preset: "pocket".into(),
            dest_root: sd_pocket.to_string_lossy().into_owned(),
            include_saves: false,
            include_art: false,
            games: vec![item],
        });
        assert!(r2.ok && r2.roms_copied == 1);
        assert!(sd_pocket.join("Assets").join("gbc").join("common").join("Pokemon Crystal.gbc").is_file());

        let _ = fs::remove_dir_all(&base);
    }
}
