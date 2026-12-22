/*
 * Omnis Native PC Recomp & Decomp Hub (+ "PC Port Available!" Detector)
 *
 * Bridges emulation and native PC static recompilations / decompilations in one launcher:
 *   - Curated registry of flagship open-source PC recomps & decomps (Zelda64Recomp,
 *     Ship of Harkinian, 2Ship2Harkinian, StarFox64Recomp, Goemon64Recomp, SpaghettiKart,
 *     SM64CoopDX, Sonic Unleashed Recompiled, OpenGOAL, Perfect Dark PC, Starship, DevilutionX)
 *   - Auto-scans common Windows folders to find installed native PC recomp executables
 *   - Lets users add ANY native PC recomp / port .exe and launch directly inside Omnis
 *   - Smart ROM Detector: badges any matching ROM in your Omnis library with
 *     "PC Recomp Available" + direct link to its official GitHub project
 */
use crate::core_manager;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Serialize, Deserialize)]
pub struct RecompEntry {
    pub id: String,
    pub name: String,
    pub original_game: String,
    pub orig_sys: String,
    pub tagline: String,
    pub github_url: String,
    pub exe_path: String,
    pub installed: bool,
    pub custom: bool,
}

#[derive(Clone, Serialize)]
pub struct RomRecompMatch {
    pub matched: bool,
    pub id: String,
    pub name: String,
    pub tagline: String,
    pub github_url: String,
    pub exe_path: String,
    pub installed: bool,
}

struct KnownRecomp {
    id: &'static str,
    name: &'static str,
    original_game: &'static str,
    orig_sys: &'static str,
    rom_keywords: &'static [&'static str],
    exe_names: &'static [&'static str],
    tagline: &'static str,
    github_url: &'static str,
}

const KNOWN_RECOMPS: &[KnownRecomp] = &[
    KnownRecomp {
        id: "soh",
        name: "Ship of Harkinian",
        original_game: "The Legend of Zelda: Ocarina of Time",
        orig_sys: "n64",
        rom_keywords: &["ocarina", "time"],
        exe_names: &["soh.exe"],
        tagline: "Native PC Decomp · 4K, 120+ FPS, Free Camera, Built-in Randomizer",
        github_url: "https://github.com/HarbourMasters/Shipwright",
    },
    KnownRecomp {
        id: "zelda64recomp",
        name: "Zelda 64: Recompiled",
        original_game: "The Legend of Zelda: Majora's Mask",
        orig_sys: "n64",
        rom_keywords: &["majora", "mask"],
        exe_names: &["zelda64recompiled.exe"],
        tagline: "N64 Static Recomp + RT64 · Ray-Traced Lighting, 4K, High-FPS, Mod Loader",
        github_url: "https://github.com/Zelda64Recomp/Zelda64Recomp",
    },
    KnownRecomp {
        id: "2s2h",
        name: "2Ship2Harkinian",
        original_game: "The Legend of Zelda: Majora's Mask",
        orig_sys: "n64",
        rom_keywords: &["majora", "mask"],
        exe_names: &["2s2h.exe"],
        tagline: "Native PC Decomp · Widescreen, 60+ FPS, Twin-Stick Camera & Enhancements",
        github_url: "https://github.com/HarbourMasters/2ship2harkinian",
    },
    KnownRecomp {
        id: "starfox64recomp",
        name: "Star Fox 64: Recompiled",
        original_game: "Star Fox 64",
        orig_sys: "n64",
        rom_keywords: &["star", "fox", "64"],
        exe_names: &["starfox64recompiled.exe", "starship.exe"],
        tagline: "N64 Static Recomp + RT64 · 4K Widescreen, 120+ FPS, Dual-Analog Aim",
        github_url: "https://github.com/sonicdcer/StarFox64Recomp",
    },
    KnownRecomp {
        id: "goemon64recomp",
        name: "Goemon 64: Recompiled",
        original_game: "Mystical Ninja Starring Goemon",
        orig_sys: "n64",
        rom_keywords: &["mystical", "ninja"],
        exe_names: &["goemon64recompiled.exe"],
        tagline: "N64 Static Recomp + RT64 · Widescreen 4K/120fps Native Windows Port",
        github_url: "https://github.com/klorfmorf/Goemon64Recomp",
    },
    KnownRecomp {
        id: "spaghettikart",
        name: "SpaghettiKart",
        original_game: "Mario Kart 64",
        orig_sys: "n64",
        rom_keywords: &["mario", "kart", "64"],
        exe_names: &["spaghettikart.exe", "spaghettify.exe"],
        tagline: "Native PC Decomp · 60+ FPS, Ultrawide, Custom Tracks & Online Support",
        github_url: "https://github.com/HarbourMasters/SpaghettiKart",
    },
    KnownRecomp {
        id: "sm64coopdx",
        name: "sm64coopdx / SM64 PC",
        original_game: "Super Mario 64",
        orig_sys: "n64",
        rom_keywords: &["mario", "64"],
        exe_names: &["sm64coopdx.exe", "sm64.us.f3dex2e.exe", "sm64ex.exe"],
        tagline: "Native PC Port · 60+ FPS, Full Online Co-op, Lua Mods & HD Models",
        github_url: "https://github.com/coop-deluxe/sm64coopdx",
    },
    KnownRecomp {
        id: "perfectdark",
        name: "Perfect Dark PC",
        original_game: "Perfect Dark",
        orig_sys: "n64",
        rom_keywords: &["perfect", "dark"],
        exe_names: &["pd.x86_64.exe", "perfectdark.exe"],
        tagline: "Native PC Decomp · Mouse + Keyboard Aim, 120+ FPS, Widescreen",
        github_url: "https://github.com/fgsfdsfgs/perfect_dark",
    },
    KnownRecomp {
        id: "unleashedrecomp",
        name: "Unleashed Recompiled",
        original_game: "Sonic Unleashed",
        orig_sys: "x360",
        rom_keywords: &["sonic", "unleashed"],
        exe_names: &["unleashedrecomp.exe"],
        tagline: "Xbox 360 Static Recomp (XenonRecomp) · 4K, High-FPS, Ultrawide & Mods",
        github_url: "https://github.com/hedge-dev/UnleashedRecomp",
    },
    KnownRecomp {
        id: "opengoal",
        name: "OpenGOAL (Jak Trilogy)",
        original_game: "Jak and Daxter: The Precursor Legacy / Jak II",
        orig_sys: "ps2",
        rom_keywords: &["jak", "daxter"],
        exe_names: &["gk.exe", "opengoal-launcher.exe"],
        tagline: "Native x86-64 GOAL Compiler · 4K/120+ FPS, Zero Emulation Overhead",
        github_url: "https://github.com/open-goal/jak-project",
    },
    KnownRecomp {
        id: "devilutionx",
        name: "DevilutionX",
        original_game: "Diablo",
        orig_sys: "ps1",
        rom_keywords: &["diablo"],
        exe_names: &["devilutionx.exe"],
        tagline: "Native PC Engine Rebuild · High-Res, Controller Support, Stash & Co-op",
        github_url: "https://github.com/diasurgical/devilutionX",
    },
];

#[derive(Default, Serialize, Deserialize)]
struct RecompStore {
    /// known_id -> user-selected or discovered exe path
    overrides: std::collections::HashMap<String, String>,
    /// user-added custom PC recomp / port entries
    custom: Vec<RecompEntry>,
}

fn store_path() -> PathBuf {
    core_manager::app_data_root().join("recomp_hub.json")
}

fn load_store() -> RecompStore {
    fs::read_to_string(store_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_store(st: &RecompStore) {
    if let Ok(s) = serde_json::to_string_pretty(st) {
        let _ = fs::write(store_path(), s);
    }
}

fn search_roots() -> Vec<PathBuf> {
    let profile = std::env::var("USERPROFILE").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("."));
    let local = std::env::var("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(|_| profile.join("AppData\\Local"));
    let candidates = vec![
        PathBuf::from("D:\\Roms-Recomps"),
        PathBuf::from("C:\\Roms-Recomps"),
        PathBuf::from("D:\\Recomps"),
        PathBuf::from("C:\\Recomps"),
        PathBuf::from("C:\\Games"),
        PathBuf::from("D:\\Games"),
        profile.join("Desktop"),
        profile.join("Downloads"),
        profile.join("Documents"),
        local.join("OpenGOAL-Launcher"),
    ];
    candidates.into_iter().filter(|p| p.is_dir()).collect()
}

fn scan_exes_recursive(dir: &Path, depth: usize, targets: &HashSet<&'static str>, found: &mut std::collections::HashMap<String, PathBuf>) {
    if depth > 3 || !dir.is_dir() { return; }
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_file() {
            let low = e.file_name().to_string_lossy().to_lowercase();
            if targets.contains(low.as_str()) {
                found.entry(low).or_insert(p);
            }
        } else if p.is_dir() {
            let dname = e.file_name().to_string_lossy().to_lowercase();
            if matches!(dname.as_str(), "windows" | "node_modules" | ".git" | "target" | "$recycle.bin") {
                continue;
            }
            scan_exes_recursive(&p, depth + 1, targets, found);
        }
    }
}

pub fn list_recomps(auto_scan: bool) -> Vec<RecompEntry> {
    let mut st = load_store();
    let mut discovered: std::collections::HashMap<String, PathBuf> = std::collections::HashMap::new();

    if auto_scan {
        let mut target_names: HashSet<&'static str> = HashSet::new();
        for kr in KNOWN_RECOMPS {
            for &en in kr.exe_names {
                target_names.insert(en);
            }
        }
        for root in search_roots() {
            scan_exes_recursive(&root, 0, &target_names, &mut discovered);
        }
        let mut changed = false;
        for kr in KNOWN_RECOMPS {
            let already_valid = st
                .overrides
                .get(kr.id)
                .map(|p| Path::new(p).is_file())
                .unwrap_or(false);
            if !already_valid {
                for &en in kr.exe_names {
                    if let Some(p) = discovered.get(en) {
                        st.overrides.insert(kr.id.to_string(), p.to_string_lossy().into_owned());
                        changed = true;
                        break;
                    }
                }
            }
        }
        if changed {
            save_store(&st);
        }
    }

    let mut out = Vec::new();
    for kr in KNOWN_RECOMPS {
        let exe = st.overrides.get(kr.id).cloned().unwrap_or_default();
        let installed = !exe.is_empty() && Path::new(&exe).is_file();
        out.push(RecompEntry {
            id: kr.id.to_string(),
            name: kr.name.to_string(),
            original_game: kr.original_game.to_string(),
            orig_sys: kr.orig_sys.to_string(),
            tagline: kr.tagline.to_string(),
            github_url: kr.github_url.to_string(),
            exe_path: if installed { exe } else { String::new() },
            installed,
            custom: false,
        });
    }

    for mut c in st.custom {
        c.installed = !c.exe_path.is_empty() && Path::new(&c.exe_path).is_file();
        out.push(c);
    }

    out
}

pub fn set_recomp_exe(id: &str, exe_path: &str) -> Result<RecompEntry, String> {
    if !Path::new(exe_path).is_file() {
        return Err("selected executable does not exist".into());
    }
    let mut st = load_store();
    if let Some(kr) = KNOWN_RECOMPS.iter().find(|k| k.id == id) {
        st.overrides.insert(id.to_string(), exe_path.to_string());
        save_store(&st);
        return Ok(RecompEntry {
            id: kr.id.to_string(),
            name: kr.name.to_string(),
            original_game: kr.original_game.to_string(),
            orig_sys: kr.orig_sys.to_string(),
            tagline: kr.tagline.to_string(),
            github_url: kr.github_url.to_string(),
            exe_path: exe_path.to_string(),
            installed: true,
            custom: false,
        });
    }
    Err("unknown recomp id".into())
}

pub fn add_custom_recomp(name: &str, exe_path: &str, orig_sys: &str) -> Result<RecompEntry, String> {
    if !Path::new(exe_path).is_file() {
        return Err("selected executable does not exist".into());
    }
    let mut st = load_store();
    let id = format!(
        "custom-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0)
    );
    let entry = RecompEntry {
        id: id.clone(),
        name: name.trim().to_string(),
        original_game: name.trim().to_string(),
        orig_sys: if orig_sys.trim().is_empty() { "pc".into() } else { orig_sys.to_lowercase() },
        tagline: "Custom Native PC Recomp / Port".into(),
        github_url: String::new(),
        exe_path: exe_path.to_string(),
        installed: true,
        custom: true,
    };
    st.custom.push(entry.clone());
    save_store(&st);
    Ok(entry)
}

pub fn remove_custom_recomp(id: &str) -> bool {
    let mut st = load_store();
    let before = st.custom.len();
    st.custom.retain(|c| c.id != id);
    if st.custom.len() != before {
        save_store(&st);
        return true;
    }
    if st.overrides.remove(id).is_some() {
        save_store(&st);
        return true;
    }
    false
}

pub fn launch_recomp(exe_path: &str) -> Result<(), String> {
    let p = Path::new(exe_path);
    if !p.is_file() {
        return Err("executable not found".into());
    }
    let mut cmd = Command::new(p);
    if let Some(dir) = p.parent() {
        cmd.current_dir(dir);
    }
    cmd.spawn().map_err(|e| format!("failed to launch: {e}"))?;
    Ok(())
}

/// Check whether a ROM in the user's Omnis library has a known Native PC Recomp / Decomp!
pub fn match_rom_to_recomp(title: &str, sys: &str) -> RomRecompMatch {
    let norm: String = title
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { ' ' })
        .collect();
    let st = load_store();

    for kr in KNOWN_RECOMPS {
        if kr.orig_sys != sys {
            continue;
        }
        if kr.rom_keywords.iter().all(|kw| norm.contains(kw)) {
            let exe = st.overrides.get(kr.id).cloned().unwrap_or_default();
            let installed = !exe.is_empty() && Path::new(&exe).is_file();
            return RomRecompMatch {
                matched: true,
                id: kr.id.to_string(),
                name: kr.name.to_string(),
                tagline: kr.tagline.to_string(),
                github_url: kr.github_url.to_string(),
                exe_path: if installed { exe } else { String::new() },
                installed,
            };
        }
    }

    RomRecompMatch {
        matched: false,
        id: String::new(),
        name: String::new(),
        tagline: String::new(),
        github_url: String::new(),
        exe_path: String::new(),
        installed: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_majora_and_oot_and_unleashed() {
        let mm = match_rom_to_recomp("Legend of Zelda, The - Majora's Mask (USA).z64", "n64");
        assert!(mm.matched);
        assert_eq!(mm.id, "zelda64recomp");

        let oot = match_rom_to_recomp("Legend of Zelda, The - Ocarina of Time (USA).z64", "n64");
        assert!(oot.matched);
        assert_eq!(oot.id, "soh");

        let sonic = match_rom_to_recomp("Sonic Unleashed (USA).xex", "x360");
        assert!(sonic.matched);
        assert_eq!(sonic.id, "unleashedrecomp");

        let none = match_rom_to_recomp("Pokemon Crystal", "gbc");
        assert!(!none.matched);
    }
}
