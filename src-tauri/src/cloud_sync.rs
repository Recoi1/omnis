/*
 * Omnis Built-In Cloud Save Sync (Zero-Server, Multi-Device)
 *
 * Syncs battery saves (.sav/.srm/.rtc/.mcd/.mcr/.ps2/etc.), optional save states,
 * and Omnis per-game settings JSON across PCs / handhelds (ROG Ally, Legion Go, laptops):
 *   - Provider 1: Synced Folder (OneDrive, Google Drive, Dropbox, Syncthing, NAS)
 *   - Provider 2: GitHub Private Repo via REST Contents API (auto-creates private repo)
 *
 * Safety & Conflict Protection:
 *   - Pure-Rust SHA-256 content comparison (zero external crates)
 *   - Tracks last-synced hash per file in sync_state.json
 *   - Before overwriting ANY different local file, saves a timestamped snapshot in
 *     %APPDATA%\Omnis\sync_snapshots\ so a save can NEVER be lost
 *   - 1-click Snapshot Rollback restores any prior version immediately
 */
use crate::core_manager;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Serialize, Deserialize)]
pub struct CloudSyncConfig {
    pub enabled: bool,
    pub provider: String, // "folder" | "github"
    pub folder_path: String,
    pub gh_token: String,
    pub gh_repo: String,   // e.g. "username/omnis-cloud-saves"
    pub gh_branch: String, // default "main"
    pub include_states: bool,
    pub auto_sync: bool,
    pub last_sync_epoch: u64,
    pub last_summary: String,
}

impl Default for CloudSyncConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            provider: "folder".to_string(),
            folder_path: String::new(),
            gh_token: String::new(),
            gh_repo: String::new(),
            gh_branch: "main".to_string(),
            include_states: false,
            auto_sync: true,
            last_sync_epoch: 0,
            last_summary: "Never synced".to_string(),
        }
    }
}

#[derive(Clone, Serialize)]
pub struct CloudSyncConfigView {
    pub enabled: bool,
    pub provider: String,
    pub folder_path: String,
    pub has_token: bool,
    pub gh_repo: String,
    pub gh_branch: String,
    pub include_states: bool,
    pub auto_sync: bool,
    pub last_sync_epoch: u64,
    pub last_summary: String,
}

#[derive(Clone, Deserialize)]
pub struct CloudSyncConfigInput {
    pub enabled: bool,
    pub provider: String,
    pub folder_path: String,
    pub gh_token: Option<String>, // None or empty => keep existing token
    pub gh_repo: String,
    pub gh_branch: String,
    pub include_states: bool,
    pub auto_sync: bool,
}

#[derive(Clone, Default, Serialize, Deserialize)]
struct SyncState {
    /// relative filename -> last synced sha256 hex
    hashes: HashMap<String, String>,
}

#[derive(Clone, Serialize)]
pub struct SyncReport {
    pub ok: bool,
    pub pushed: usize,
    pub pulled: usize,
    pub unchanged: usize,
    pub conflicts: usize,
    pub snapshots_saved: usize,
    pub settings_pulled: Option<String>,
    pub summary: String,
    pub errors: Vec<String>,
}

#[derive(Clone, Serialize)]
pub struct SyncSnapshot {
    pub id: String,
    pub original_name: String,
    pub created_epoch: u64,
    pub bytes: u64,
}

fn now_epoch() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn config_path() -> PathBuf {
    core_manager::app_data_root().join("cloud_sync.json")
}

fn sync_state_path() -> PathBuf {
    core_manager::app_data_root().join("cloud_sync_state.json")
}

pub fn snapshots_dir() -> PathBuf {
    let d = core_manager::app_data_root().join("sync_snapshots");
    let _ = fs::create_dir_all(&d);
    d
}

pub fn load_config() -> CloudSyncConfig {
    fs::read_to_string(config_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn write_config(cfg: &CloudSyncConfig) -> Result<(), String> {
    let s = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(config_path(), s).map_err(|e| e.to_string())
}

fn load_sync_state() -> SyncState {
    fs::read_to_string(sync_state_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_sync_state(st: &SyncState) {
    if let Ok(s) = serde_json::to_string_pretty(st) {
        let _ = fs::write(sync_state_path(), s);
    }
}

pub fn get_config_view() -> CloudSyncConfigView {
    let c = load_config();
    CloudSyncConfigView {
        enabled: c.enabled,
        provider: c.provider,
        folder_path: c.folder_path,
        has_token: !c.gh_token.trim().is_empty(),
        gh_repo: c.gh_repo,
        gh_branch: if c.gh_branch.is_empty() { "main".into() } else { c.gh_branch },
        include_states: c.include_states,
        auto_sync: c.auto_sync,
        last_sync_epoch: c.last_sync_epoch,
        last_summary: c.last_summary,
    }
}

pub fn update_config(input: CloudSyncConfigInput) -> Result<CloudSyncConfigView, String> {
    let mut cur = load_config();
    cur.enabled = input.enabled;
    cur.provider = if input.provider == "github" { "github".into() } else { "folder".into() };
    cur.folder_path = input.folder_path.trim().to_string();
    if let Some(tok) = input.gh_token {
        if !tok.trim().is_empty() {
            cur.gh_token = tok.trim().to_string();
        }
    }
    cur.gh_repo = input.gh_repo.trim().to_string();
    cur.gh_branch = if input.gh_branch.trim().is_empty() {
        "main".to_string()
    } else {
        input.gh_branch.trim().to_string()
    };
    cur.include_states = input.include_states;
    cur.auto_sync = input.auto_sync;
    write_config(&cur)?;
    Ok(get_config_view())
}

/* ---------- Pure-Rust SHA-256 ---------- */
const K256: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

fn sha256_hex(data: &[u8]) -> String {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
        0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut padded = Vec::with_capacity(((data.len() + 9 + 63) / 64) * 64);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while padded.len() % 64 != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in padded.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[i * 4], chunk[i * 4 + 1], chunk[i * 4 + 2], chunk[i * 4 + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K256[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    let mut out = String::with_capacity(64);
    for word in h {
        out.push_str(&format!("{word:08x}"));
    }
    out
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

fn b64_decode(s: &str) -> Result<Vec<u8>, String> {
    let mut val = 0u32;
    let mut bits = 0i32;
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    for ch in s.bytes() {
        if ch.is_ascii_whitespace() || ch == b'=' {
            continue;
        }
        let d = match ch {
            b'A'..=b'Z' => (ch - b'A') as u32,
            b'a'..=b'z' => (ch - b'a' + 26) as u32,
            b'0'..=b'9' => (ch - b'0' + 52) as u32,
            b'+' => 62,
            b'/' => 63,
            _ => return Err("invalid base64 byte".into()),
        };
        val = (val << 6) | d;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((val >> bits) & 0xFF) as u8);
        }
    }
    Ok(out)
}

fn file_mtime_secs(p: &Path) -> u64 {
    fs::metadata(p)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn should_sync_filename(name: &str, include_states: bool) -> bool {
    let low = name.to_lowercase();
    if low.ends_with(".bak") || low.ends_with(".tmp") || low.ends_with(".png") {
        return false;
    }
    if low.contains(".state") {
        return include_states;
    }
    true
}

fn save_snapshot(original_name: &str, bytes: &[u8]) -> Option<String> {
    let ts = now_epoch();
    let safe = original_name.replace(['\\', '/', ':'], "_");
    let snap_name = format!("{ts}__{safe}");
    let path = snapshots_dir().join(&snap_name);
    if fs::write(&path, bytes).is_ok() {
        Some(snap_name)
    } else {
        None
    }
}

pub fn list_snapshots() -> Vec<SyncSnapshot> {
    let mut out = Vec::new();
    let Ok(rd) = fs::read_dir(snapshots_dir()) else { return out };
    for e in rd.flatten() {
        let p = e.path();
        if !p.is_file() { continue; }
        let fname = e.file_name().to_string_lossy().into_owned();
        let (ts, orig) = match fname.split_once("__") {
            Some((a, b)) => (a.parse::<u64>().unwrap_or(0), b.to_string()),
            None => (file_mtime_secs(&p), fname.clone()),
        };
        let bytes = fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
        out.push(SyncSnapshot {
            id: fname,
            original_name: orig,
            created_epoch: ts,
            bytes,
        });
    }
    out.sort_by(|a, b| b.created_epoch.cmp(&a.created_epoch));
    out
}

pub fn restore_snapshot(snapshot_id: &str) -> Result<String, String> {
    if snapshot_id.contains("..") || snapshot_id.contains('/') || snapshot_id.contains('\\') {
        return Err("invalid snapshot id".into());
    }
    let src = snapshots_dir().join(snapshot_id);
    if !src.is_file() {
        return Err("snapshot not found".into());
    }
    let orig_name = snapshot_id
        .split_once("__")
        .map(|(_, b)| b)
        .unwrap_or(snapshot_id);
    let dst = core_manager::saves_dir().join(orig_name);
    if dst.is_file() {
        if let Ok(cur) = fs::read(&dst) {
            let _ = save_snapshot(orig_name, &cur);
        }
    }
    fs::copy(&src, &dst).map_err(|e| e.to_string())?;
    Ok(dst.to_string_lossy().into_owned())
}

fn collect_local_saves(saves_root: &Path, include_states: bool) -> HashMap<String, PathBuf> {
    let mut map = HashMap::new();
    let Ok(rd) = fs::read_dir(saves_root) else { return map };
    for e in rd.flatten() {
        let p = e.path();
        if !p.is_file() { continue; }
        let fname = e.file_name().to_string_lossy().into_owned();
        if !should_sync_filename(&fname, include_states) { continue; }
        let sz = fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
        if sz == 0 || sz > 24 * 1024 * 1024 { continue; }
        map.insert(fname, p);
    }
    map
}

fn sync_with_folder(
    local_root: &Path,
    remote_root: &Path,
    direction: &str,
    include_states: bool,
    settings_json: Option<&str>,
    st: &mut SyncState,
) -> SyncReport {
    let remote_saves = remote_root.join("saves");
    if let Err(e) = fs::create_dir_all(&remote_saves) {
        return SyncReport {
            ok: false,
            pushed: 0,
            pulled: 0,
            unchanged: 0,
            conflicts: 0,
            snapshots_saved: 0,
            settings_pulled: None,
            summary: format!("Cannot access cloud folder: {e}"),
            errors: vec![e.to_string()],
        };
    }

    let local_files = collect_local_saves(local_root, include_states);
    let remote_files = collect_local_saves(&remote_saves, include_states);

    let mut all_names: Vec<String> = local_files
        .keys()
        .chain(remote_files.keys())
        .cloned()
        .collect();
    all_names.sort();
    all_names.dedup();

    let mut rep = SyncReport {
        ok: true,
        pushed: 0,
        pulled: 0,
        unchanged: 0,
        conflicts: 0,
        snapshots_saved: 0,
        settings_pulled: None,
        summary: String::new(),
        errors: Vec::new(),
    };

    for name in all_names {
        let lp = local_files.get(&name);
        let rp = remote_files.get(&name);
        let last_hash = st.hashes.get(&name).cloned();

        match (lp, rp) {
            (Some(lpath), None) => {
                if direction == "pull" { continue; }
                match fs::read(lpath) {
                    Ok(bytes) => {
                        let dst = remote_saves.join(&name);
                        if let Err(e) = fs::write(&dst, &bytes) {
                            rep.errors.push(format!("push {name}: {e}"));
                        } else {
                            st.hashes.insert(name, sha256_hex(&bytes));
                            rep.pushed += 1;
                        }
                    }
                    Err(e) => rep.errors.push(format!("read {name}: {e}")),
                }
            }
            (None, Some(rpath)) => {
                if direction == "push" { continue; }
                match fs::read(rpath) {
                    Ok(bytes) => {
                        let dst = local_root.join(&name);
                        if let Err(e) = fs::write(&dst, &bytes) {
                            rep.errors.push(format!("pull {name}: {e}"));
                        } else {
                            st.hashes.insert(name, sha256_hex(&bytes));
                            rep.pulled += 1;
                        }
                    }
                    Err(e) => rep.errors.push(format!("read remote {name}: {e}")),
                }
            }
            (Some(lpath), Some(rpath)) => {
                let (Ok(lb), Ok(rb)) = (fs::read(lpath), fs::read(rpath)) else { continue };
                let lh = sha256_hex(&lb);
                let rh = sha256_hex(&rb);
                if lh == rh {
                    st.hashes.insert(name, lh);
                    rep.unchanged += 1;
                    continue;
                }
                let l_changed = last_hash.as_deref() != Some(lh.as_str());
                let r_changed = last_hash.as_deref() != Some(rh.as_str());

                let choose_push = match direction {
                    "push" => true,
                    "pull" => false,
                    _ => {
                        if l_changed && !r_changed {
                            true
                        } else if r_changed && !l_changed {
                            false
                        } else {
                            // True 2-way conflict: newer mtime wins, losing side is preserved as snapshot!
                            rep.conflicts += 1;
                            file_mtime_secs(lpath) >= file_mtime_secs(rpath)
                        }
                    }
                };

                if choose_push {
                    if save_snapshot(&format!("cloud__{name}"), &rb).is_some() {
                        rep.snapshots_saved += 1;
                    }
                    if let Err(e) = fs::write(rpath, &lb) {
                        rep.errors.push(format!("push {name}: {e}"));
                    } else {
                        st.hashes.insert(name, lh);
                        rep.pushed += 1;
                    }
                } else {
                    if save_snapshot(&name, &lb).is_some() {
                        rep.snapshots_saved += 1;
                    }
                    if let Err(e) = fs::write(lpath, &rb) {
                        rep.errors.push(format!("pull {name}: {e}"));
                    } else {
                        st.hashes.insert(name, rh);
                        rep.pulled += 1;
                    }
                }
            }
            (None, None) => {}
        }
    }

    // Also sync per-game settings JSON
    let remote_settings = remote_root.join("omnis_settings.json");
    if direction == "pull" {
        if let Ok(txt) = fs::read_to_string(&remote_settings) {
            rep.settings_pulled = Some(txt);
        }
    } else if let Some(sj) = settings_json {
        if !sj.trim().is_empty() {
            let _ = fs::write(&remote_settings, sj);
        }
    }

    rep.ok = rep.errors.is_empty();
    rep.summary = format!(
        "Synced via Folder: ↑{} pushed · ↓{} pulled · {} up-to-date{}",
        rep.pushed,
        rep.pulled,
        rep.unchanged,
        if rep.conflicts > 0 { format!(" · {} conflict(s) safely snapshotted", rep.conflicts) } else { String::new() }
    );
    rep
}

fn gh_ensure_repo(token: &str, repo: &str) -> Result<(), String> {
    let check_url = format!("https://api.github.com/repos/{repo}");
    let auth = format!("Bearer {token}");
    match ureq::get(&check_url)
        .set("Authorization", &auth)
        .set("User-Agent", "Omnis-CloudSync/3.0")
        .set("Accept", "application/vnd.github+json")
        .call()
    {
        Ok(_) => Ok(()),
        Err(ureq::Error::Status(404, _)) => {
            let repo_name = repo.split('/').nth(1).unwrap_or(repo);
            let body = serde_json::json!({
                "name": repo_name,
                "private": true,
                "auto_init": true,
                "description": "Omnis Cloud Save Sync (auto-created private save vault)"
            });
            ureq::post("https://api.github.com/user/repos")
                .set("Authorization", &auth)
                .set("User-Agent", "Omnis-CloudSync/3.0")
                .set("Accept", "application/vnd.github+json")
                .send_json(body)
                .map_err(|e| format!("failed to auto-create private repo {repo}: {e}"))?;
            Ok(())
        }
        Err(e) => Err(format!("GitHub API error: {e}")),
    }
}

fn sync_with_github(
    local_root: &Path,
    cfg: &CloudSyncConfig,
    direction: &str,
    settings_json: Option<&str>,
    st: &mut SyncState,
) -> SyncReport {
    if cfg.gh_token.trim().is_empty() || !cfg.gh_repo.contains('/') {
        return SyncReport {
            ok: false,
            pushed: 0,
            pulled: 0,
            unchanged: 0,
            conflicts: 0,
            snapshots_saved: 0,
            settings_pulled: None,
            summary: "Set GitHub token and repo (owner/repo) first.".into(),
            errors: vec!["missing GitHub credentials".into()],
        };
    }
    if let Err(e) = gh_ensure_repo(&cfg.gh_token, &cfg.gh_repo) {
        return SyncReport {
            ok: false,
            pushed: 0,
            pulled: 0,
            unchanged: 0,
            conflicts: 0,
            snapshots_saved: 0,
            settings_pulled: None,
            summary: e.clone(),
            errors: vec![e],
        };
    }

    let auth = format!("Bearer {}", cfg.gh_token);
    let branch = if cfg.gh_branch.is_empty() { "main" } else { &cfg.gh_branch };
    let list_url = format!(
        "https://api.github.com/repos/{}/contents/saves?ref={}",
        cfg.gh_repo, branch
    );

    // Fetch remote saves listing: filename -> (git_sha, download_url)
    let mut remote_map: HashMap<String, (String, String)> = HashMap::new();
    if let Ok(resp) = ureq::get(&list_url)
        .set("Authorization", &auth)
        .set("User-Agent", "Omnis-CloudSync/3.0")
        .set("Accept", "application/vnd.github+json")
        .call()
    {
        if let Ok(v) = resp.into_json::<serde_json::Value>() {
            if let Some(arr) = v.as_array() {
                for item in arr {
                    if let (Some(n), Some(sha)) = (item["name"].as_str(), item["sha"].as_str()) {
                        let dl = item["download_url"].as_str().unwrap_or("").to_string();
                        if should_sync_filename(n, cfg.include_states) {
                            remote_map.insert(n.to_string(), (sha.to_string(), dl));
                        }
                    }
                }
            }
        }
    }

    let local_files = collect_local_saves(local_root, cfg.include_states);
    let mut all_names: Vec<String> = local_files.keys().chain(remote_map.keys()).cloned().collect();
    all_names.sort();
    all_names.dedup();

    let mut rep = SyncReport {
        ok: true,
        pushed: 0,
        pulled: 0,
        unchanged: 0,
        conflicts: 0,
        snapshots_saved: 0,
        settings_pulled: None,
        summary: String::new(),
        errors: Vec::new(),
    };

    for name in all_names {
        let lp = local_files.get(&name);
        let rm = remote_map.get(&name);
        let put_url = format!(
            "https://api.github.com/repos/{}/contents/saves/{}",
            cfg.gh_repo,
            name.replace(' ', "%20")
        );

        let fetch_remote_bytes = |item_url: &str| -> Result<Vec<u8>, String> {
            let r = ureq::get(item_url)
                .set("Authorization", &auth)
                .set("User-Agent", "Omnis-CloudSync/3.0")
                .set("Accept", "application/vnd.github+json")
                .call()
                .map_err(|e| e.to_string())?;
            let j: serde_json::Value = r.into_json().map_err(|e| e.to_string())?;
            let b64 = j["content"].as_str().ok_or_else(|| "missing content".to_string())?;
            b64_decode(b64)
        };

        let push_file = |bytes: &[u8], sha_opt: Option<&str>| -> Result<(), String> {
            let mut body = serde_json::json!({
                "message": format!("Omnis cloud sync: {name}"),
                "content": b64_encode(bytes),
                "branch": branch,
            });
            if let Some(sha) = sha_opt {
                body["sha"] = serde_json::Value::String(sha.to_string());
            }
            ureq::put(&put_url)
                .set("Authorization", &auth)
                .set("User-Agent", "Omnis-CloudSync/3.0")
                .set("Accept", "application/vnd.github+json")
                .send_json(body)
                .map_err(|e| e.to_string())?;
            Ok(())
        };

        match (lp, rm) {
            (Some(lpath), None) => {
                if direction == "pull" { continue; }
                if let Ok(lb) = fs::read(lpath) {
                    match push_file(&lb, None) {
                        Ok(_) => {
                            st.hashes.insert(name, sha256_hex(&lb));
                            rep.pushed += 1;
                        }
                        Err(e) => rep.errors.push(format!("push {name}: {e}")),
                    }
                }
            }
            (None, Some(_)) => {
                if direction == "push" { continue; }
                match fetch_remote_bytes(&format!("{put_url}?ref={branch}")) {
                    Ok(rb) => {
                        let dst = local_root.join(&name);
                        if fs::write(&dst, &rb).is_ok() {
                            st.hashes.insert(name, sha256_hex(&rb));
                            rep.pulled += 1;
                        }
                    }
                    Err(e) => rep.errors.push(format!("pull {name}: {e}")),
                }
            }
            (Some(lpath), Some((git_sha, _))) => {
                let Ok(lb) = fs::read(lpath) else { continue };
                let lh = sha256_hex(&lb);
                let last_h = st.hashes.get(&name).cloned();
                if direction == "push" {
                    if last_h.as_deref() == Some(lh.as_str()) {
                        rep.unchanged += 1;
                        continue;
                    }
                    match push_file(&lb, Some(git_sha)) {
                        Ok(_) => {
                            st.hashes.insert(name, lh);
                            rep.pushed += 1;
                        }
                        Err(e) => rep.errors.push(format!("push {name}: {e}")),
                    }
                } else {
                    match fetch_remote_bytes(&format!("{put_url}?ref={branch}")) {
                        Ok(rb) => {
                            let rh = sha256_hex(&rb);
                            if lh == rh {
                                st.hashes.insert(name, lh);
                                rep.unchanged += 1;
                            } else if direction == "pull" || last_h.as_deref() == Some(lh.as_str()) {
                                if save_snapshot(&name, &lb).is_some() {
                                    rep.snapshots_saved += 1;
                                }
                                if fs::write(lpath, &rb).is_ok() {
                                    st.hashes.insert(name, rh);
                                    rep.pulled += 1;
                                }
                            } else {
                                // Local changed; push local and snapshot remote for safety
                                if last_h.as_deref() != Some(rh.as_str()) {
                                    rep.conflicts += 1;
                                }
                                if save_snapshot(&format!("cloud__{name}"), &rb).is_some() {
                                    rep.snapshots_saved += 1;
                                }
                                match push_file(&lb, Some(git_sha)) {
                                    Ok(_) => {
                                        st.hashes.insert(name, lh);
                                        rep.pushed += 1;
                                    }
                                    Err(e) => rep.errors.push(format!("push {name}: {e}")),
                                }
                            }
                        }
                        Err(e) => rep.errors.push(format!("check {name}: {e}")),
                    }
                }
            }
            (None, None) => {}
        }
    }

    // Settings JSON sync on GitHub
    let set_url = format!("https://api.github.com/repos/{}/contents/omnis_settings.json", cfg.gh_repo);
    if direction == "pull" {
        if let Ok(r) = ureq::get(&format!("{set_url}?ref={branch}"))
            .set("Authorization", &auth)
            .set("User-Agent", "Omnis-CloudSync/3.0")
            .call()
        {
            if let Ok(j) = r.into_json::<serde_json::Value>() {
                if let Some(b64) = j["content"].as_str() {
                    if let Ok(bytes) = b64_decode(b64) {
                        if let Ok(txt) = String::from_utf8(bytes) {
                            rep.settings_pulled = Some(txt);
                        }
                    }
                }
            }
        }
    } else if let Some(sj) = settings_json {
        if !sj.trim().is_empty() {
            let existing_sha = ureq::get(&format!("{set_url}?ref={branch}"))
                .set("Authorization", &auth)
                .set("User-Agent", "Omnis-CloudSync/3.0")
                .call()
                .ok()
                .and_then(|r| r.into_json::<serde_json::Value>().ok())
                .and_then(|j| j["sha"].as_str().map(|s| s.to_string()));
            let mut body = serde_json::json!({
                "message": "Omnis settings sync",
                "content": b64_encode(sj.as_bytes()),
                "branch": branch,
            });
            if let Some(sha) = existing_sha {
                body["sha"] = serde_json::Value::String(sha);
            }
            let _ = ureq::put(&set_url)
                .set("Authorization", &auth)
                .set("User-Agent", "Omnis-CloudSync/3.0")
                .send_json(body);
        }
    }

    rep.ok = rep.errors.is_empty();
    rep.summary = format!(
        "Synced via GitHub ({}): ↑{} pushed · ↓{} pulled · {} up-to-date{}",
        cfg.gh_repo,
        rep.pushed,
        rep.pulled,
        rep.unchanged,
        if rep.conflicts > 0 { format!(" · {} conflict(s) snapshotted", rep.conflicts) } else { String::new() }
    );
    rep
}

pub fn sync_now(direction: &str, settings_json: Option<String>) -> SyncReport {
    let mut cfg = load_config();
    if !cfg.enabled {
        return SyncReport {
            ok: false,
            pushed: 0,
            pulled: 0,
            unchanged: 0,
            conflicts: 0,
            snapshots_saved: 0,
            settings_pulled: None,
            summary: "Cloud Sync is disabled.".into(),
            errors: vec!["disabled".into()],
        };
    }

    let mut st = load_sync_state();
    let local_root = core_manager::saves_dir();

    let rep = if cfg.provider == "github" {
        sync_with_github(&local_root, &cfg, direction, settings_json.as_deref(), &mut st)
    } else {
        if cfg.folder_path.trim().is_empty() {
            return SyncReport {
                ok: false,
                pushed: 0,
                pulled: 0,
                unchanged: 0,
                conflicts: 0,
                snapshots_saved: 0,
                settings_pulled: None,
                summary: "Choose a cloud folder (OneDrive / Google Drive / Dropbox / Syncthing) first.".into(),
                errors: vec!["missing folder path".into()],
            };
        }
        sync_with_folder(
            &local_root,
            Path::new(&cfg.folder_path),
            direction,
            cfg.include_states,
            settings_json.as_deref(),
            &mut st,
        )
    };

    save_sync_state(&st);
    cfg.last_sync_epoch = now_epoch();
    cfg.last_summary = rep.summary.clone();
    let _ = write_config(&cfg);
    rep
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_matches_standard_vector() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn folder_sync_handles_push_pull_and_conflict_snapshot() {
        let base = std::env::temp_dir().join("omnis_cloud_sync_test");
        let _ = fs::remove_dir_all(&base);
        let local = base.join("local");
        let cloud = base.join("cloud");
        fs::create_dir_all(&local).unwrap();
        fs::create_dir_all(cloud.join("saves")).unwrap();

        fs::write(local.join("Pokemon.sav"), b"save_v1_local").unwrap();
        fs::write(cloud.join("saves").join("Zelda.sav"), b"save_v1_remote").unwrap();

        let mut st = SyncState::default();
        let r1 = sync_with_folder(&local, &cloud, "auto", false, Some("{\"k\":1}"), &mut st);
        assert!(r1.ok);
        assert_eq!(r1.pushed, 1);
        assert_eq!(r1.pulled, 1);
        assert!(local.join("Zelda.sav").is_file());
        assert!(cloud.join("saves").join("Pokemon.sav").is_file());

        // Second sync with no changes => unchanged == 2
        let r2 = sync_with_folder(&local, &cloud, "auto", false, None, &mut st);
        assert_eq!(r2.unchanged, 2);
        assert_eq!(r2.pushed, 0);
        assert_eq!(r2.pulled, 0);

        // Simulate 2-way conflict on Pokemon.sav
        fs::write(local.join("Pokemon.sav"), b"save_v2_local_diverged").unwrap();
        fs::write(cloud.join("saves").join("Pokemon.sav"), b"save_v2_cloud_diverged").unwrap();
        let r3 = sync_with_folder(&local, &cloud, "auto", false, None, &mut st);
        assert_eq!(r3.conflicts, 1);
        assert!(r3.snapshots_saved >= 1);

        let _ = fs::remove_dir_all(&base);
    }
}
