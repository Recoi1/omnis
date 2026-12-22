/*
 * Omnis Shareable Challenge Snapshots (`.omnis-challenge`)
 *
 * Package any live Save State + Mutators (Mirror World, Ironman, Speed Escalation,
 * Visual filter) + Speedrun goal + preview screenshot into a single portable ZIP file
 * you can drop in Discord or share with friends.
 *
 * Any Omnis user drags the `.omnis-challenge` file into Omnis -> matches the ROM in
 * their library, arms the challenge mutators, loads the exact Save State into Slot 8,
 * and drops them straight into the challenge!
 */
use crate::core_manager;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;

#[derive(Clone, Serialize, Deserialize)]
pub struct ChallengeManifest {
    pub version: u32,
    pub title: String,
    pub author: String,
    pub description: String,
    pub game_name: String,
    pub sys: String,
    pub rom_crc32: String,
    pub mut_mirror: bool,
    pub mut_escalate: bool,
    pub mut_ironman: bool,
    pub mut_visual: String,
    pub target_time_ms: u64,
}

#[derive(Clone, Serialize)]
pub struct LoadedChallenge {
    pub ok: bool,
    pub manifest: ChallengeManifest,
    pub state_bytes_len: usize,
    pub state_temp_path: String,
    pub thumb_data_url: String,
}

fn b64_encode(data: &[u8]) -> String {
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

fn b64_decode(s: &str) -> Vec<u8> {
    let raw = s.split_once("base64,").map(|(_, b)| b).unwrap_or(s);
    let mut val = 0u32;
    let mut bits = 0i32;
    let mut out = Vec::with_capacity(raw.len() * 3 / 4);
    for ch in raw.bytes() {
        if ch.is_ascii_whitespace() || ch == b'=' { continue; }
        let d = match ch {
            b'A'..=b'Z' => (ch - b'A') as u32,
            b'a'..=b'z' => (ch - b'a' + 26) as u32,
            b'0'..=b'9' => (ch - b'0' + 52) as u32,
            b'+' => 62,
            b'/' => 63,
            _ => continue,
        };
        val = (val << 6) | d;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((val >> bits) & 0xFF) as u8);
        }
    }
    out
}

pub fn export_challenge_file(
    dest_path: &Path,
    manifest: &ChallengeManifest,
    state_bytes: &[u8],
    thumb_data_url: Option<&str>,
) -> Result<u64, String> {
    if state_bytes.is_empty() {
        return Err("save state is empty — start a game that supports save states first".into());
    }
    let f = File::create(dest_path).map_err(|e| e.to_string())?;
    let mut zw = zip::ZipWriter::new(f);
    let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    let m_json = serde_json::to_string_pretty(manifest).map_err(|e| e.to_string())?;
    zw.start_file("manifest.json", opts).map_err(|e| e.to_string())?;
    zw.write_all(m_json.as_bytes()).map_err(|e| e.to_string())?;

    zw.start_file("state.bin", opts).map_err(|e| e.to_string())?;
    zw.write_all(state_bytes).map_err(|e| e.to_string())?;

    if let Some(t) = thumb_data_url {
        let png = b64_decode(t);
        if png.len() > 16 {
            zw.start_file("thumb.png", opts).map_err(|e| e.to_string())?;
            zw.write_all(&png).map_err(|e| e.to_string())?;
        }
    }
    zw.finish().map_err(|e| e.to_string())?;
    Ok(fs::metadata(dest_path).map(|m| m.len()).unwrap_or(0))
}

pub fn import_challenge_file(src_path: &Path) -> Result<LoadedChallenge, String> {
    let f = File::open(src_path).map_err(|e| e.to_string())?;
    let mut arc = zip::ZipArchive::new(f).map_err(|e| format!("invalid .omnis-challenge archive: {e}"))?;

    let manifest: ChallengeManifest = {
        let mut mf = arc.by_name("manifest.json").map_err(|_| "missing manifest.json".to_string())?;
        let mut s = String::new();
        mf.read_to_string(&mut s).map_err(|e| e.to_string())?;
        serde_json::from_str(&s).map_err(|e| format!("bad manifest: {e}"))?
    };

    let state_bytes = {
        let mut sf = arc.by_name("state.bin").map_err(|_| "missing state.bin".to_string())?;
        let mut buf = Vec::new();
        sf.read_to_end(&mut buf).map_err(|e| e.to_string())?;
        buf
    };

    let thumb_data_url = match arc.by_name("thumb.png") {
        Ok(mut tf) => {
            let mut buf = Vec::new();
            if tf.read_to_end(&mut buf).is_ok() && !buf.is_empty() {
                format!("data:image/png;base64,{}", b64_encode(&buf))
            } else {
                String::new()
            }
        }
        Err(_) => String::new(),
    };

    let tmp_state = core_manager::app_data_root().join("cache").join("pending_challenge.state");
    if let Some(p) = tmp_state.parent() {
        let _ = fs::create_dir_all(p);
    }
    fs::write(&tmp_state, &state_bytes).map_err(|e| e.to_string())?;

    Ok(LoadedChallenge {
        ok: true,
        manifest,
        state_bytes_len: state_bytes.len(),
        state_temp_path: tmp_state.to_string_lossy().into_owned(),
        thumb_data_url,
    })
}

/// Copies the staged challenge state directly into Slot 8 for the target ROM so it loads cleanly
pub fn stage_challenge_into_slot(rom_path: &str, temp_state_path: &str, slot: u8) -> Result<(), String> {
    let bytes = fs::read(temp_state_path).map_err(|e| e.to_string())?;
    let dst = core_manager::save_path_for_rom(rom_path, &format!("state{slot}"));
    fs::write(&dst, &bytes).map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_and_import_challenge_roundtrip() {
        let p = std::env::temp_dir().join("omnis_test_boss.omnis-challenge");
        let _ = fs::remove_file(&p);
        let m = ChallengeManifest {
            version: 1,
            title: "Beat Whitney Ironman".into(),
            author: "Jester".into(),
            description: "Mirror World + Ironman vs Miltank!".into(),
            game_name: "Pokemon Crystal".into(),
            sys: "gbc".into(),
            rom_crc32: "DEADBEEF".into(),
            mut_mirror: true,
            mut_escalate: false,
            mut_ironman: true,
            mut_visual: "crimson".into(),
            target_time_ms: 90_000,
        };
        let state = vec![0x5Au8; 4096];
        let sz = export_challenge_file(&p, &m, &state, None).expect("export");
        assert!(sz > 64);

        let loaded = import_challenge_file(&p).expect("import");
        assert!(loaded.ok);
        assert_eq!(loaded.manifest.title, "Beat Whitney Ironman");
        assert!(loaded.manifest.mut_mirror && loaded.manifest.mut_ironman);
        assert_eq!(loaded.state_bytes_len, 4096);
        let _ = fs::remove_file(&p);
    }
}
