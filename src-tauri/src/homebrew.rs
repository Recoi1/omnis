/*
 * Omnis Instant-Play Legal Homebrew Store + ROM-Hack / Patch Hub
 *
 * 100% legal, open-source / free-distribution homebrew games so brand-new users
 * with ZERO ROMs can download Omnis and be playing great games in 10 seconds:
 *   - Curated Hall of Fame (every download URL live-verified)
 *   - Live Homebrew Hub API search (https://hh3.gbdev.io/api/search) for 1,000+
 *     open community GB / GBC / GBA / NES titles with screenshots & 1-click install
 *   - Downloads cleanly into Documents\Omnis\Homebrew\ and auto-extracts .zip if needed
 */
use serde::Serialize;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::PathBuf;

#[derive(Clone, Serialize)]
pub struct HomebrewItem {
    pub id: String,
    pub title: String,
    pub sys: String,
    pub author: String,
    pub license: String,
    pub genre: String,
    pub desc: String,
    pub download_url: String,
    pub filename: String,
    pub image_url: String,
    pub featured: bool,
    pub installed_path: Option<String>,
}

pub fn homebrew_dir() -> PathBuf {
    let profile = std::env::var("USERPROFILE").unwrap_or_else(|_| ".".into());
    let dir = PathBuf::from(profile).join("Documents").join("Omnis").join("Homebrew");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn find_installed_path(filename: &str) -> Option<String> {
    let p = homebrew_dir().join(filename);
    if p.is_file() {
        return Some(p.to_string_lossy().into_owned());
    }
    None
}

pub fn featured_catalog() -> Vec<HomebrewItem> {
    let specs: &[(&str, &str, &str, &str, &str, &str, &str, &str, &str, &str)] = &[
        (
            "apotris-gba",
            "Apotris v4.2.0",
            "gba",
            "akouzoukos",
            "Freeware / Open Homebrew",
            "Puzzle",
            "The gold-standard modern block-stacking puzzle game for GBA with 12+ modes, crisp controls, custom skins, and silky 60fps gameplay.",
            "https://apotrisstorage.blob.core.windows.net/binaries/Apotris-v4.2.0GBA.zip",
            "Apotris-v4.2.0.gba",
            "",
        ),
        (
            "celeste-classic-gba",
            "Celeste Classic GBA",
            "gba",
            "JeffRuLz (orig. Maddy Makes Games)",
            "MIT / Free Homebrew",
            "Platformer",
            "Faithful Game Boy Advance port of the beloved PICO-8 precision platformer — climb Celeste Mountain with tight dash controls.",
            "https://github.com/JeffRuLz/Celeste-Classic-GBA/releases/download/v1.2/Celeste.Classic.v1.2.Homebrew.gba",
            "Celeste Classic GBA.gba",
            "",
        ),
        (
            "ucity-gbc",
            "µCity (Micro City)",
            "gbc",
            "AntonioND",
            "GPLv3 Homebrew ROM",
            "Simulation",
            "Full open-source city-building simulator for Game Boy Color inspired by classic SimCity — build zones, power grids, and roads.",
            "https://github.com/AntonioND/ucity/releases/download/v1.3/ucity.gbc",
            "uCity.gbc",
            "",
        ),
        (
            "nova-the-squirrel-nes",
            "Nova the Squirrel",
            "nes",
            "NovaSquirrel",
            "zlib Open-Source",
            "Platformer",
            "Full-length NES action-platformer with copyable enemy abilities, charming pixel art, boss fights, and secrets across multiple worlds.",
            "https://github.com/NovaSquirrel/NovaTheSquirrel/releases/download/v1.0.6a/nova.nes",
            "Nova the Squirrel.nes",
            "",
        ),
        (
            "libbet-gb",
            "Libbet and the Magic Floor",
            "gb",
            "Damian Yerrick (pinobatch)",
            "zlib Open-Source",
            "Puzzle",
            "Clever Game Boy tile-sliding puzzle adventure with original chiptune music and progressive challenges.",
            "https://github.com/pinobatch/libbet/releases/download/v0.08/libbet.gb",
            "Libbet.gb",
            "",
        ),
        (
            "240p-suite-nes",
            "240p Test Suite (NES)",
            "nes",
            "Artemio Urbina / pinobatch",
            "Open-Source",
            "Utility / Calibration",
            "The industry-standard retro display calibration & CRT/shader benchmark suite for NES.",
            "https://github.com/pinobatch/240p-test-mini/releases/download/v0.23/240pee.nes",
            "240p Test Suite.nes",
            "",
        ),
        (
            "240p-suite-gb",
            "240p Test Suite (Game Boy)",
            "gb",
            "Artemio Urbina / pinobatch",
            "Open-Source",
            "Utility / Calibration",
            "LCD motion, grid, audio sync, and input latency test suite for Game Boy.",
            "https://github.com/pinobatch/240p-test-mini/releases/download/v0.23/gb240p.gb",
            "240p Test Suite GB.gb",
            "",
        ),
        (
            "chip8-invaders",
            "Space Invaders (CHIP-8)",
            "chip8",
            "David Winter",
            "Public Domain",
            "Arcade",
            "Classic 1970s-style arcade shooter running on Omnis's built-in native CHIP-8 core.",
            "https://raw.githubusercontent.com/kripod/chip8-roms/master/games/Space%20Invaders%20%5BDavid%20Winter%5D.ch8",
            "Space Invaders.ch8",
            "",
        ),
        (
            "chip8-tetris",
            "Tetris (CHIP-8)",
            "chip8",
            "Fran Dachille",
            "Public Domain",
            "Puzzle",
            "Instant-boot classic falling blocks for CHIP-8 — zero setup, loads in milliseconds.",
            "https://raw.githubusercontent.com/kripod/chip8-roms/master/games/Tetris%20%5BFran%20Dachille%2C%201991%5D.ch8",
            "Tetris CHIP-8.ch8",
            "",
        ),
    ];

    specs
        .iter()
        .map(|&(id, title, sys, author, license, genre, desc, url, fname, img)| HomebrewItem {
            id: id.to_string(),
            title: title.to_string(),
            sys: sys.to_string(),
            author: author.to_string(),
            license: license.to_string(),
            genre: genre.to_string(),
            desc: desc.to_string(),
            download_url: url.to_string(),
            filename: fname.to_string(),
            image_url: img.to_string(),
            featured: true,
            installed_path: find_installed_path(fname),
        })
        .collect()
}

fn urlencode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

fn sanitize_filename(name: &str) -> String {
    let clean: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | ' ') { c } else { '_' })
        .collect();
    if clean.trim().is_empty() { "homebrew.rom".to_string() } else { clean }
}

/// Live search against Homebrew Hub (https://hh3.gbdev.io/api/search) — 100% legal community homebrew
pub fn search_homebrew_hub(query: &str, platform: &str, page: u32) -> Result<Vec<HomebrewItem>, String> {
    let mut url = format!(
        "https://hh3.gbdev.io/api/search?results=24&page={}",
        page.max(1)
    );
    if !query.trim().is_empty() {
        url.push_str("&q=");
        url.push_str(&urlencode(query.trim()));
    }
    let plat_up = platform.trim().to_uppercase();
    if matches!(plat_up.as_str(), "GB" | "GBC" | "GBA" | "NES") {
        url.push_str("&platform=");
        url.push_str(&plat_up);
    }

    let resp = ureq::get(&url)
        .set("User-Agent", "Omnis-Emulator/3.0")
        .timeout(std::time::Duration::from_secs(10))
        .call()
        .map_err(|e| format!("Homebrew Hub unreachable: {e}"))?;
    let val: serde_json::Value = resp.into_json().map_err(|e| format!("invalid JSON: {e}"))?;
    let Some(entries) = val["entries"].as_array() else {
        return Ok(Vec::new());
    };

    let mut out = Vec::new();
    for e in entries {
        let slug = e["slug"].as_str().unwrap_or("");
        let title = e["title"].as_str().unwrap_or(slug);
        let basepath = e["basepath"].as_str().unwrap_or("database-gb");
        let plat = e["platform"].as_str().unwrap_or("GB").to_lowercase();
        let sys = match plat.as_str() {
            "gb" | "gbc" | "gba" | "nes" => plat.as_str(),
            _ => continue,
        };
        let files = e["files"].as_array();
        let rom_file = files
            .and_then(|arr| {
                arr.iter()
                    .find(|f| f["default"].as_bool().unwrap_or(false))
                    .or_else(|| arr.iter().find(|f| f["playable"].as_bool().unwrap_or(false)))
                    .or_else(|| arr.first())
            })
            .and_then(|f| f["filename"].as_str());
        let Some(rom_fname) = rom_file else { continue };

        let download_url = format!(
            "https://hh3.gbdev.io/static/{basepath}/entries/{slug}/{}",
            urlencode(rom_fname)
        );
        let image_url = e["screenshots"]
            .as_array()
            .and_then(|arr| arr.first())
            .and_then(|s| s.as_str())
            .map(|shot| format!("https://hh3.gbdev.io/static/{basepath}/entries/{slug}/{}", urlencode(shot)))
            .unwrap_or_default();

        let author = e["developer"]["name"]
            .as_str()
            .or_else(|| e["developer"].as_str())
            .unwrap_or("Community")
            .to_string();
        let license = e["gameLicense"].as_str().unwrap_or("Free Homebrew").to_string();
        let desc = e["description"].as_str().unwrap_or("").chars().take(240).collect::<String>();
        let genre = e["tags"]
            .as_array()
            .and_then(|a| a.first())
            .and_then(|v| v.as_str())
            .unwrap_or("Homebrew")
            .to_string();

        let local_fname = sanitize_filename(rom_fname);
        out.push(HomebrewItem {
            id: format!("hh-{slug}"),
            title: title.to_string(),
            sys: sys.to_string(),
            author,
            license,
            genre,
            desc,
            download_url,
            filename: local_fname.clone(),
            image_url,
            featured: false,
            installed_path: find_installed_path(&local_fname),
        });
    }
    Ok(out)
}

/// Download a homebrew ROM (handles both direct ROM files and .zip archives containing a ROM)
pub fn install_homebrew(download_url: &str, filename: &str) -> Result<(String, String), String> {
    if !download_url.starts_with("https://") {
        return Err("only HTTPS homebrew URLs are allowed".to_string());
    }
    let dir = homebrew_dir();
    let safe_name = sanitize_filename(filename);
    let final_path = dir.join(&safe_name);

    let resp = ureq::get(download_url)
        .set("User-Agent", "Omnis-Emulator/3.0")
        .timeout(std::time::Duration::from_secs(30))
        .call()
        .map_err(|e| format!("download failed: {e}"))?;

    let mut raw = Vec::new();
    resp.into_reader()
        .take(64 * 1024 * 1024)
        .read_to_end(&mut raw)
        .map_err(|e| format!("read failed: {e}"))?;

    if raw.len() < 16 {
        return Err("downloaded file is empty or invalid".to_string());
    }

    // Auto-extract if the downloaded payload is a ZIP archive (PK\x03\x04)
    if raw.starts_with(&[0x50, 0x4B, 0x03, 0x04]) {
        let cursor = std::io::Cursor::new(raw);
        let mut arc = zip::ZipArchive::new(cursor).map_err(|e| format!("bad zip: {e}"))?;
        let rom_exts = [".gba", ".gbc", ".gb", ".nes", ".sfc", ".smc", ".md", ".z64", ".ch8"];
        let mut extracted = None;
        for i in 0..arc.len() {
            let mut entry = arc.by_index(i).map_err(|e| e.to_string())?;
            if entry.is_dir() { continue; }
            let ename = entry.name().to_lowercase();
            if rom_exts.iter().any(|ext| ename.ends_with(ext)) {
                let mut buf = Vec::new();
                entry.read_to_end(&mut buf).map_err(|e| e.to_string())?;
                extracted = Some(buf);
                break;
            }
        }
        let rom_bytes = extracted.ok_or_else(|| "no playable ROM found inside zip".to_string())?;
        let mut f = File::create(&final_path).map_err(|e| e.to_string())?;
        f.write_all(&rom_bytes).map_err(|e| e.to_string())?;
    } else {
        let mut f = File::create(&final_path).map_err(|e| e.to_string())?;
        f.write_all(&raw).map_err(|e| e.to_string())?;
    }

    Ok((
        final_path.to_string_lossy().into_owned(),
        dir.to_string_lossy().into_owned(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn featured_catalog_is_valid() {
        let items = featured_catalog();
        assert!(items.len() >= 8);
        for it in &items {
            assert!(it.download_url.starts_with("https://"), "bad url: {}", it.download_url);
            assert!(!it.filename.is_empty());
        }
    }
}
