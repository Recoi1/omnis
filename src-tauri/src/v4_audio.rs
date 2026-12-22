//! Omnis v4.0 — Audio & Music Studio
//! Features: #61 Standalone Chiptune & VGM Jukebox Scanner/Header Parser,
//! #63 MSU-1 & Custom Orchestral Soundtrack Pack Manager,
//! #70 Seamless Looping Ringtone / Notification WAV Exporter.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

fn audio_root() -> PathBuf {
    let profile = std::env::var("USERPROFILE").unwrap_or_else(|_| ".".into());
    let p = PathBuf::from(profile).join("Documents").join("Omnis");
    let _ = fs::create_dir_all(p.join("soundtracks"));
    let _ = fs::create_dir_all(p.join("ringtones"));
    let _ = fs::create_dir_all(p.join("msu1"));
    p
}

// ── #61 CHIPTUNE & VGM JUKEBOX SCANNER / HEADER PARSER ───────────────────────
#[derive(Clone, Serialize, Deserialize)]
pub struct JukeboxTrack {
    pub path: String,
    pub filename: String,
    pub format: String,
    pub title: String,
    pub game: String,
    pub artist: String,
    pub size_bytes: u64,
}

fn parse_chiptune_header(path: &Path) -> (String, String, String, String) {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_uppercase();
    let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "Track".into());
    let Ok(bytes) = fs::read(path) else {
        return (ext, stem, String::new(), String::new());
    };
    // SNES SPC700 header ("SNES-SPC700 Sound File Data")
    if bytes.len() >= 0xD2 && bytes.starts_with(b"SNES-SPC700") {
        let title = String::from_utf8_lossy(&bytes[0x2E..0x4E]).trim_matches('\0').trim().to_string();
        let game = String::from_utf8_lossy(&bytes[0x4E..0x6E]).trim_matches('\0').trim().to_string();
        let artist = String::from_utf8_lossy(&bytes[0xB1..0xD1]).trim_matches('\0').trim().to_string();
        return ("SPC".into(), if title.is_empty() { stem } else { title }, game, artist);
    }
    // NES NSF header ("NESM\x1A")
    if bytes.len() >= 0x6E && bytes.starts_with(b"NESM\x1A") {
        let title = String::from_utf8_lossy(&bytes[0x0E..0x2E]).trim_matches('\0').trim().to_string();
        let artist = String::from_utf8_lossy(&bytes[0x2E..0x4E]).trim_matches('\0').trim().to_string();
        return ("NSF".into(), if title.is_empty() { stem } else { title }, "NES Soundtrack".into(), artist);
    }
    // Game Boy GBS header ("GBS")
    if bytes.len() >= 0x50 && bytes.starts_with(b"GBS") {
        let title = String::from_utf8_lossy(&bytes[0x10..0x30]).trim_matches('\0').trim().to_string();
        let artist = String::from_utf8_lossy(&bytes[0x30..0x50]).trim_matches('\0').trim().to_string();
        return ("GBS".into(), if title.is_empty() { stem } else { title }, "Game Boy Soundtrack".into(), artist);
    }
    // VGM header ("Vgm ")
    if bytes.len() >= 0x40 && bytes.starts_with(b"Vgm ") {
        return ("VGM".into(), stem, "Video Game Music".into(), "Chiptune".into());
    }
    (ext, stem, "Omnis Soundtrack".into(), "Recorded OST".into())
}

pub fn jukebox_scan(extra_dir: Option<&str>) -> Vec<JukeboxTrack> {
    let mut dirs = vec![audio_root().join("soundtracks"), audio_root().join("ringtones")];
    if let Some(d) = extra_dir {
        if !d.trim().is_empty() {
            dirs.push(PathBuf::from(d));
        }
    }
    let mut tracks = Vec::new();
    for dir in dirs {
        if let Ok(rd) = fs::read_dir(&dir) {
            for entry in rd.flatten() {
                let p = entry.path();
                if !p.is_file() { continue; }
                let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
                if matches!(ext.as_str(), "spc" | "nsf" | "gbs" | "vgm" | "vgz" | "psf" | "usf" | "wav" | "webm" | "ogg" | "mp3") {
                    let (fmt, title, game, artist) = parse_chiptune_header(&p);
                    let sz = entry.metadata().map(|m| m.len()).unwrap_or(0);
                    tracks.push(JukeboxTrack {
                        path: p.to_string_lossy().into_owned(),
                        filename: p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
                        format: fmt,
                        title,
                        game,
                        artist,
                        size_bytes: sz,
                    });
                }
            }
        }
    }
    tracks
}

// ── #63 MSU-1 & CUSTOM ORCHESTRAL SOUNDTRACK PACKS ───────────────────────────
pub fn msu1_list_packs() -> serde_json::Value {
    let dir = audio_root().join("msu1");
    let mut packs = Vec::new();
    if let Ok(rd) = fs::read_dir(&dir) {
        for entry in rd.flatten() {
            let p = entry.path();
            if p.is_dir() {
                let pcm_count = fs::read_dir(&p)
                    .map(|r| r.flatten().filter(|e| e.path().extension().and_then(|x| x.to_str()).map(|x| x.eq_ignore_ascii_case("pcm") || x.eq_ignore_ascii_case("ogg")).unwrap_or(false)).count())
                    .unwrap_or(0);
                packs.push(serde_json::json!({
                    "name": p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
                    "path": p.to_string_lossy(),
                    "tracks": pcm_count,
                }));
            }
        }
    }
    serde_json::json!({ "ok": true, "msu1_dir": dir.to_string_lossy(), "packs": packs })
}

// ── #70 SEAMLESS LOOPING RINGTONE / NOTIFICATION WAV EXPORTER ────────────────
pub fn export_seamless_ringtone_wav(name: &str, samples_i16: &[i16], sample_rate: u32, crossfade_ms: u32) -> Result<String, String> {
    if samples_i16.len() < 16 {
        return Err("Audio clip too short to export".into());
    }
    let mut pcm = samples_i16.to_vec();
    let xf = ((sample_rate as usize * crossfade_ms as usize) / 1000).min(pcm.len() / 4);
    if xf > 4 {
        let n = pcm.len();
        for i in 0..xf {
            let alpha = i as f32 / xf as f32;
            let head = pcm[i] as f32;
            let tail = pcm[n - xf + i] as f32;
            pcm[i] = (head * alpha + tail * (1.0 - alpha)).clamp(-32768.0, 32767.0) as i16;
        }
        pcm.truncate(n - xf);
    }
    let safe: String = name.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' }).take(40).collect();
    let dst = audio_root().join("ringtones").join(format!("{safe}_loop.wav"));
    let data_len = (pcm.len() * 2) as u32;
    let mut wav = Vec::with_capacity(44 + data_len as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_len).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
    wav.extend_from_slice(&1u16.to_le_bytes()); // mono
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_len.to_le_bytes());
    for s in pcm {
        wav.extend_from_slice(&s.to_le_bytes());
    }
    fs::write(&dst, wav).map_err(|e| e.to_string())?;
    Ok(dst.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_spc_header_and_exports_loop_wav() {
        let tmp = std::env::temp_dir().join("omnis_test_audio.spc");
        let mut hdr = vec![0u8; 0x100];
        hdr[..11].copy_from_slice(b"SNES-SPC700");
        hdr[0x2E..0x3C].copy_from_slice(b"Corridors Time");
        hdr[0x4E..0x5C].copy_from_slice(b"Chrono Trigger");
        hdr[0xB1..0xBE].copy_from_slice(b"Yasunori Mitz");
        fs::write(&tmp, &hdr).unwrap();
        let (fmt, title, game, _artist) = parse_chiptune_header(&tmp);
        assert_eq!(fmt, "SPC");
        assert_eq!(title, "Corridors Time");
        assert_eq!(game, "Chrono Trigger");
        let _ = fs::remove_file(&tmp);

        let wave: Vec<i16> = (0..4000).map(|i| ((i as f32 * 0.1).sin() * 12000.0) as i16).collect();
        let out = export_seamless_ringtone_wav("test_chime", &wave, 44100, 10).unwrap();
        assert!(Path::new(&out).is_file());
        let _ = fs::remove_file(&out);
    }
}
