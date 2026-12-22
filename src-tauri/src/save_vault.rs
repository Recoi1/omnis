/*
 * Omnis Branching Save Vault & Auto-Checkpoints ("Git for Game Saves")
 *
 * Unlimited named save checkpoints per game stored cleanly under:
 *   %APPDATA%\Omnis\vault\<rom_key>\<checkpoint_id>.{state,thumb,json}
 *
 * Features:
 *   - Unlimited named checkpoints with notes, tags, timestamps, and thumbnails
 *   - Rolling Auto-Checkpoints (keeps last 12 automatic checkpoints so you never softlock)
 *   - 1-click Restore into Slot 7 & live load
 *   - 1-click Clone Branch (duplicate a checkpoint under a new branch name)
 */
use crate::core_manager;
use crate::rom_hash;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Serialize, Deserialize)]
pub struct VaultCheckpoint {
    pub id: String,
    pub label: String,
    pub note: String,
    pub auto: bool,
    pub created_epoch: u64,
    pub bytes: u64,
    pub thumb_data_url: String,
}

fn now_epoch() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn rom_vault_dir(rom_path: &str) -> PathBuf {
    let key = format!("{:08x}", rom_hash::crc32_bytes(rom_path.to_lowercase().as_bytes()));
    let d = core_manager::app_data_root().join("vault").join(key);
    let _ = fs::create_dir_all(&d);
    d
}

pub fn save_checkpoint(
    rom_path: &str,
    label: &str,
    note: &str,
    auto: bool,
    state_bytes: &[u8],
    thumb_data_url: Option<&str>,
) -> Result<VaultCheckpoint, String> {
    if state_bytes.is_empty() {
        return Err("save state is empty".into());
    }
    let dir = rom_vault_dir(rom_path);
    let ts = now_epoch();
    let millis = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.subsec_millis()).unwrap_or(0);
    let id = format!("{}_{}_{:03}", if auto { "auto" } else { "cp" }, ts, millis);

    fs::write(dir.join(format!("{id}.state")), state_bytes).map_err(|e| e.to_string())?;
    let meta = VaultCheckpoint {
        id: id.clone(),
        label: if label.trim().is_empty() {
            if auto { "Auto-Checkpoint".into() } else { "Named Checkpoint".into() }
        } else {
            label.trim().to_string()
        },
        note: note.trim().to_string(),
        auto,
        created_epoch: ts,
        bytes: state_bytes.len() as u64,
        thumb_data_url: thumb_data_url.unwrap_or("").to_string(),
    };
    let json = serde_json::to_string_pretty(&meta).map_err(|e| e.to_string())?;
    fs::write(dir.join(format!("{id}.json")), json).map_err(|e| e.to_string())?;

    // Prune rolling auto-checkpoints beyond 12
    if auto {
        let mut autos: Vec<VaultCheckpoint> = list_checkpoints(rom_path).into_iter().filter(|c| c.auto).collect();
        if autos.len() > 12 {
            for old in autos.drain(12..) {
                let _ = delete_checkpoint(rom_path, &old.id);
            }
        }
    }
    Ok(meta)
}

pub fn list_checkpoints(rom_path: &str) -> Vec<VaultCheckpoint> {
    let dir = rom_vault_dir(rom_path);
    let mut out = Vec::new();
    let Ok(rd) = fs::read_dir(&dir) else { return out };
    for e in rd.flatten() {
        let p = e.path();
        if p.extension().and_then(|s| s.to_str()) != Some("json") { continue; }
        if let Ok(txt) = fs::read_to_string(&p) {
            if let Ok(cp) = serde_json::from_str::<VaultCheckpoint>(&txt) {
                if dir.join(format!("{}.state", cp.id)).is_file() {
                    out.push(cp);
                }
            }
        }
    }
    out.sort_by(|a, b| b.created_epoch.cmp(&a.created_epoch).then_with(|| b.id.cmp(&a.id)));
    out
}

pub fn restore_checkpoint_to_slot(rom_path: &str, id: &str, slot: u8) -> Result<(), String> {
    if id.contains("..") || id.contains('/') || id.contains('\\') {
        return Err("invalid checkpoint id".into());
    }
    let src = rom_vault_dir(rom_path).join(format!("{id}.state"));
    if !src.is_file() {
        return Err("checkpoint state not found".into());
    }
    let dst = core_manager::save_path_for_rom(rom_path, &format!("state{slot}"));
    fs::copy(&src, &dst).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn clone_checkpoint(rom_path: &str, id: &str, new_label: &str) -> Result<VaultCheckpoint, String> {
    let dir = rom_vault_dir(rom_path);
    let state = fs::read(dir.join(format!("{id}.state"))).map_err(|e| e.to_string())?;
    let orig: VaultCheckpoint = fs::read_to_string(dir.join(format!("{id}.json")))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .ok_or_else(|| "checkpoint metadata not found".to_string())?;
    let lbl = if new_label.trim().is_empty() {
        format!("{} (Branch)", orig.label)
    } else {
        new_label.trim().to_string()
    };
    save_checkpoint(rom_path, &lbl, &orig.note, false, &state, Some(&orig.thumb_data_url))
}

pub fn delete_checkpoint(rom_path: &str, id: &str) -> bool {
    if id.contains("..") || id.contains('/') || id.contains('\\') { return false; }
    let dir = rom_vault_dir(rom_path);
    let a = fs::remove_file(dir.join(format!("{id}.state"))).is_ok();
    let b = fs::remove_file(dir.join(format!("{id}.json"))).is_ok();
    a || b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_lists_clones_and_deletes_checkpoints() {
        let rom = "C:\\__omnis_vault_unit_test__.gbc";
        let cp = save_checkpoint(rom, "Before Elite Four", "Lv 55 team", false, &[1, 2, 3, 4], None).unwrap();
        let br = clone_checkpoint(rom, &cp.id, "Shiny Hunt Branch").unwrap();
        let all = list_checkpoints(rom);
        assert!(all.len() >= 2);
        assert!(delete_checkpoint(rom, &cp.id));
        assert!(delete_checkpoint(rom, &br.id));
    }
}
