/*
 * Omnis Deterministic Input Replay & Ghost Racing (`.omnis-ghost`)
 *
 * Compact Run-Length Encoded (RLE) frame-by-frame input recordings + split timestamps:
 *   - Tiny ~2-10 KB `.omnis-ghost` files you can share on Discord
 *   - Replay verified runs deterministically directly on the live core
 *   - Race a friend's Ghost with live split delta timing (`-0.42s ahead / +0.18s behind`)
 */
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq, Debug)]
pub struct GhostRun {
    pub buttons: u32,
    pub lx: i16,
    pub ly: i16,
    pub frames: u32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct GhostFile {
    pub version: u32,
    pub title: String,
    pub author: String,
    pub game_name: String,
    pub sys: String,
    pub total_frames: u64,
    pub total_ms: u64,
    pub splits_ms: Vec<u64>,
    pub runs: Vec<GhostRun>,
}

pub fn save_ghost(dest: &Path, ghost: &GhostFile) -> Result<u64, String> {
    let json = serde_json::to_string(ghost).map_err(|e| e.to_string())?;
    fs::write(dest, json.as_bytes()).map_err(|e| e.to_string())?;
    Ok(json.len() as u64)
}

pub fn load_ghost(src: &Path) -> Result<GhostFile, String> {
    let txt = fs::read_to_string(src).map_err(|e| e.to_string())?;
    serde_json::from_str(&txt).map_err(|e| format!("invalid .omnis-ghost file: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ghost_file_roundtrip() {
        let p = std::env::temp_dir().join("omnis_test.omnis-ghost");
        let g = GhostFile {
            version: 1,
            title: "Green Hill 1 WR".into(),
            author: "Jester".into(),
            game_name: "Sonic the Hedgehog".into(),
            sys: "gen".into(),
            total_frames: 1200,
            total_ms: 20000,
            splits_ms: vec![10000, 20000],
            runs: vec![GhostRun { buttons: 8, lx: 0, ly: 0, frames: 600 }],
        };
        assert!(save_ghost(&p, &g).unwrap() > 40);
        let back = load_ghost(&p).unwrap();
        assert_eq!(back.title, "Green Hill 1 WR");
        assert_eq!(back.runs[0].frames, 600);
        let _ = fs::remove_file(&p);
    }
}
