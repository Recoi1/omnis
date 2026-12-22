/*
 * Omnis One-Click Steam Library Sync (Built-In Steam ROM Manager Replacement)
 *
 * Pure-Rust Valve binary VDF (`shortcuts.vdf`) reader/writer + Steam Grid artwork exporter:
 *   - Auto-detects Steam's `userdata\<id>\config\shortcuts.vdf`
 *   - Always creates `shortcuts.vdf.omnis.bak` before touching anything
 *   - Appends Omnis direct-launch shortcuts (`"omnis.exe" "<rom_path>"`) with tag "Omnis"
 *   - Downloads & writes portrait box art to `config\grid\<appid>p.png` so your games look
 *     native right inside Steam Big Picture & Steam Deck!
 */
use crate::rom_hash;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Read;
use std::path::PathBuf;
use std::time::Duration;

#[derive(Clone, Deserialize)]
pub struct SteamSyncGame {
    pub title: String,
    pub path: String,
    pub sys: String,
    pub image_url: Option<String>,
}

#[derive(Clone, Serialize)]
pub struct SteamUserDir {
    pub user_id: String,
    pub config_dir: String,
    pub shortcuts_exists: bool,
}

#[derive(Clone, Serialize)]
pub struct SteamSyncReport {
    pub ok: bool,
    pub added: usize,
    pub art_saved: usize,
    pub shortcuts_path: String,
    pub backup_path: String,
    pub error: String,
}

fn find_steam_root() -> Option<PathBuf> {
    let candidates = [
        PathBuf::from("C:\\Program Files (x86)\\Steam"),
        PathBuf::from("C:\\Program Files\\Steam"),
        PathBuf::from("D:\\Steam"),
        PathBuf::from("D:\\Program Files (x86)\\Steam"),
    ];
    candidates.into_iter().find(|p| p.join("userdata").is_dir())
}

pub fn detect_steam_users() -> Vec<SteamUserDir> {
    let Some(root) = find_steam_root() else { return Vec::new() };
    let ud = root.join("userdata");
    let mut out = Vec::new();
    let Ok(rd) = fs::read_dir(&ud) else { return out };
    for e in rd.flatten() {
        let p = e.path();
        if !p.is_dir() { continue; }
        let uid = e.file_name().to_string_lossy().into_owned();
        if !uid.chars().all(|c| c.is_ascii_digit()) { continue; }
        let cfg = p.join("config");
        out.push(SteamUserDir {
            user_id: uid,
            config_dir: cfg.to_string_lossy().into_owned(),
            shortcuts_exists: cfg.join("shortcuts.vdf").is_file(),
        });
    }
    out
}

/// Steam non-Steam shortcut AppID formula: (CRC32(exe + appname) | 0x80000000)
pub fn compute_steam_appid(exe: &str, app_name: &str) -> u32 {
    let mut crc = rom_hash::Crc32::new();
    crc.update(exe.as_bytes());
    crc.update(app_name.as_bytes());
    crc.finish() | 0x8000_0000
}

fn push_vdf_str(out: &mut Vec<u8>, key: &str, val: &str) {
    out.push(0x01);
    out.extend_from_slice(key.as_bytes());
    out.push(0x00);
    out.extend_from_slice(val.as_bytes());
    out.push(0x00);
}

fn push_vdf_u32(out: &mut Vec<u8>, key: &str, val: u32) {
    out.push(0x02);
    out.extend_from_slice(key.as_bytes());
    out.push(0x00);
    out.extend_from_slice(&val.to_le_bytes());
}

fn build_shortcut_entry(index: usize, appid: u32, title: &str, exe_quoted: &str, start_dir: &str, rom_path: &str, sys: &str) -> Vec<u8> {
    let mut b = Vec::new();
    b.push(0x00);
    b.extend_from_slice(index.to_string().as_bytes());
    b.push(0x00);
    push_vdf_u32(&mut b, "appid", appid);
    push_vdf_str(&mut b, "AppName", title);
    push_vdf_str(&mut b, "Exe", exe_quoted);
    push_vdf_str(&mut b, "StartDir", start_dir);
    push_vdf_str(&mut b, "icon", "");
    push_vdf_str(&mut b, "ShortcutPath", "");
    push_vdf_str(&mut b, "LaunchOptions", &format!("\"{rom_path}\""));
    push_vdf_u32(&mut b, "IsHidden", 0);
    push_vdf_u32(&mut b, "AllowDesktopConfig", 1);
    push_vdf_u32(&mut b, "AllowOverlay", 1);
    push_vdf_u32(&mut b, "OpenVR", 0);
    push_vdf_u32(&mut b, "Devkit", 0);
    push_vdf_str(&mut b, "DevkitGameID", "");
    push_vdf_u32(&mut b, "DevkitOverrideAppID", 0);
    push_vdf_u32(&mut b, "LastPlayTime", 0);
    // tags map
    b.push(0x00);
    b.extend_from_slice(b"tags\0");
    push_vdf_str(&mut b, "0", "Omnis");
    push_vdf_str(&mut b, "1", &format!("Omnis {}", sys.to_uppercase()));
    b.push(0x08); // end tags
    b.push(0x08); // end entry
    b
}

/// Count existing top-level shortcut entries inside binary shortcuts.vdf
fn count_existing_entries(raw: &[u8]) -> usize {
    let mut count = 0usize;
    for w in raw.windows(8) {
        if w == b"\x01AppName" {
            count += 1;
        }
    }
    count
}

pub fn sync_games_to_steam(config_dir: &str, games: &[SteamSyncGame]) -> SteamSyncReport {
    let cfg = PathBuf::from(config_dir);
    if let Err(e) = fs::create_dir_all(&cfg) {
        return SteamSyncReport {
            ok: false, added: 0, art_saved: 0, shortcuts_path: String::new(),
            backup_path: String::new(), error: e.to_string(),
        };
    }

    let exe_path = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("omnis.exe"));
    let exe_str = exe_path.to_string_lossy().into_owned();
    let exe_quoted = format!("\"{exe_str}\"");
    let start_dir = exe_path
        .parent()
        .map(|p| format!("\"{}\"", p.to_string_lossy()))
        .unwrap_or_else(|| "\".\"".into());

    let vdf_path = cfg.join("shortcuts.vdf");
    let bak_path = cfg.join("shortcuts.vdf.omnis.bak");
    let grid_dir = cfg.join("grid");
    let _ = fs::create_dir_all(&grid_dir);

    let mut data = if vdf_path.is_file() {
        let _ = fs::copy(&vdf_path, &bak_path);
        fs::read(&vdf_path).unwrap_or_default()
    } else {
        Vec::new()
    };

    // Prepare base VDF buffer (strip trailing two 0x08 terminators if appending to existing shortcuts.vdf)
    if data.len() >= 14 && data.starts_with(b"\x00shortcuts\x00") && data.ends_with(&[0x08, 0x08]) {
        data.truncate(data.len() - 2);
    } else {
        data.clear();
        data.push(0x00);
        data.extend_from_slice(b"shortcuts\0");
    }

    let mut next_idx = count_existing_entries(&data);
    let mut added = 0usize;
    let mut art_saved = 0usize;

    for g in games {
        // Avoid duplicating an existing Omnis shortcut pointing at the same ROM path
        let needle = format!("\"{}\"", g.path);
        if data.windows(needle.len()).any(|w| w == needle.as_bytes()) {
            continue;
        }
        let appid = compute_steam_appid(&exe_quoted, &g.title);
        let entry = build_shortcut_entry(next_idx, appid, &g.title, &exe_quoted, &start_dir, &g.path, &g.sys);
        data.extend_from_slice(&entry);
        next_idx += 1;
        added += 1;

        // Save portrait cover art into Steam's grid folder (<appid>p.png)
        if let Some(ref url) = g.image_url {
            if url.starts_with("https://") {
                let art_dst = grid_dir.join(format!("{appid}p.png"));
                if !art_dst.is_file() {
                    if let Ok(r) = ureq::get(url).set("User-Agent", "Omnis-SteamSync/3.0").timeout(Duration::from_secs(7)).call() {
                        let mut buf = Vec::new();
                        if r.into_reader().take(4 * 1024 * 1024).read_to_end(&mut buf).is_ok() && buf.len() > 64 {
                            if fs::write(&art_dst, &buf).is_ok() {
                                art_saved += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    data.push(0x08);
    data.push(0x08);

    if let Err(e) = fs::write(&vdf_path, &data) {
        return SteamSyncReport {
            ok: false, added: 0, art_saved, shortcuts_path: vdf_path.to_string_lossy().into_owned(),
            backup_path: bak_path.to_string_lossy().into_owned(), error: e.to_string(),
        };
    }

    SteamSyncReport {
        ok: true,
        added,
        art_saved,
        shortcuts_path: vdf_path.to_string_lossy().into_owned(),
        backup_path: bak_path.to_string_lossy().into_owned(),
        error: String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_valid_binary_shortcuts_vdf_without_duplicates() {
        let dir = std::env::temp_dir().join("omnis_steam_sync_test");
        let _ = fs::remove_dir_all(&dir);
        let g = vec![SteamSyncGame {
            title: "Pokemon Crystal".into(),
            path: "D:\\ROMs\\Pokemon Crystal.gbc".into(),
            sys: "gbc".into(),
            image_url: None,
        }];
        let r1 = sync_games_to_steam(&dir.to_string_lossy(), &g);
        assert!(r1.ok && r1.added == 1);
        let raw = fs::read(dir.join("shortcuts.vdf")).unwrap();
        assert!(raw.starts_with(b"\x00shortcuts\x00"));
        assert!(raw.ends_with(&[0x08, 0x08]));

        // Second sync skips duplicate
        let r2 = sync_games_to_steam(&dir.to_string_lossy(), &g);
        assert!(r2.ok && r2.added == 0);
        let _ = fs::remove_dir_all(&dir);
    }
}
