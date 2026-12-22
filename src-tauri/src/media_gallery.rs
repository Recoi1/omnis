/*
 * Omnis Media Gallery & Shareable Gamer Card Storage
 *
 * Lists captured PNG screenshots (Documents\Omnis\screenshots\) and WebM gameplay clips
 * (Documents\Omnis\clips\), streams previews cleanly into the in-app Media Gallery,
 * and saves exported 1200x630 "Omnis Gamer Card" PNGs directly to Documents\Omnis\.
 */
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

#[derive(Clone, Serialize)]
pub struct MediaItem {
    pub kind: String, // "screenshot" | "clip"
    pub name: String,
    pub path: String,
    pub bytes: u64,
    pub modified_epoch: u64,
}

fn docs_omnis_dir() -> PathBuf {
    let profile = std::env::var("USERPROFILE").unwrap_or_else(|_| ".".into());
    let d = PathBuf::from(profile).join("Documents").join("Omnis");
    let _ = fs::create_dir_all(&d);
    d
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

fn scan_dir(dir: &Path, kind: &str, ext_ok: &[&str], out: &mut Vec<MediaItem>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if !p.is_file() { continue; }
        let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
        if !ext_ok.contains(&ext.as_str()) { continue; }
        let meta = fs::metadata(&p).ok();
        let bytes = meta.as_ref().map(|m| m.len()).unwrap_or(0);
        let modified_epoch = meta
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        out.push(MediaItem {
            kind: kind.to_string(),
            name: e.file_name().to_string_lossy().into_owned(),
            path: p.to_string_lossy().into_owned(),
            bytes,
            modified_epoch,
        });
    }
}

pub fn list_media() -> Vec<MediaItem> {
    let root = docs_omnis_dir();
    let mut out = Vec::new();
    scan_dir(&root.join("screenshots"), "screenshot", &["png", "jpg", "jpeg"], &mut out);
    scan_dir(&root.join("clips"), "clip", &["webm", "mp4"], &mut out);
    out.sort_by(|a, b| b.modified_epoch.cmp(&a.modified_epoch));
    out
}

pub fn read_media_data_url(path: &str) -> Result<String, String> {
    let p = Path::new(path);
    let root = docs_omnis_dir();
    if !p.starts_with(&root) {
        return Err("path outside Omnis media folder".into());
    }
    let bytes = fs::read(p).map_err(|e| e.to_string())?;
    if bytes.len() > 48 * 1024 * 1024 {
        return Err("media file too large for inline preview".into());
    }
    let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("png").to_lowercase();
    let mime = match ext.as_str() {
        "webm" => "video/webm",
        "mp4" => "video/mp4",
        "jpg" | "jpeg" => "image/jpeg",
        _ => "image/png",
    };
    Ok(format!("data:{mime};base64,{}", b64_encode(&bytes)))
}

pub fn delete_media(path: &str) -> Result<(), String> {
    let p = Path::new(path);
    let root = docs_omnis_dir();
    if !p.starts_with(&root) {
        return Err("path outside Omnis media folder".into());
    }
    fs::remove_file(p).map_err(|e| e.to_string())
}

pub fn save_gamer_card(data_url: &str) -> Result<String, String> {
    let png = b64_decode(data_url);
    if png.len() < 32 {
        return Err("invalid gamer card image".into());
    }
    let dst = docs_omnis_dir().join("Omnis-Gamer-Card.png");
    fs::write(&dst, &png).map_err(|e| e.to_string())?;
    Ok(dst.to_string_lossy().into_owned())
}
