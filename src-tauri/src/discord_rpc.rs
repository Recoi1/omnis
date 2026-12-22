use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

const CLIENT_ID: &str = "1319952710421585920"; // Omnis Rich Presence App ID

struct RpcConn {
    pipe: Option<File>,
    nonce: u64,
}

fn conn() -> &'static Mutex<RpcConn> {
    static C: OnceLock<Mutex<RpcConn>> = OnceLock::new();
    C.get_or_init(|| Mutex::new(RpcConn { pipe: None, nonce: 1 }))
}

fn write_frame(f: &mut File, opcode: u32, payload: &str) -> std::io::Result<()> {
    let bytes = payload.as_bytes();
    let mut hdr = [0u8; 8];
    hdr[0..4].copy_from_slice(&opcode.to_le_bytes());
    hdr[4..8].copy_from_slice(&(bytes.len() as u32).to_le_bytes());
    f.write_all(&hdr)?;
    f.write_all(bytes)?;
    f.flush()
}

fn drain_reply(f: &mut File) {
    let mut hdr = [0u8; 8];
    if f.read_exact(&mut hdr).is_ok() {
        let len = u32::from_le_bytes([hdr[4], hdr[5], hdr[6], hdr[7]]) as usize;
        if len > 0 && len <= 65536 {
            let mut dump = vec![0u8; len];
            let _ = f.read_exact(&mut dump);
        }
    }
}

fn ensure_connected(st: &mut RpcConn) -> bool {
    if st.pipe.is_some() {
        return true;
    }
    for i in 0..10 {
        let path = format!(r"\\.\pipe\discord-ipc-{i}");
        if let Ok(mut f) = OpenOptions::new().read(true).write(true).open(&path) {
            let hs = serde_json::json!({ "v": 1, "client_id": CLIENT_ID }).to_string();
            if write_frame(&mut f, 0, &hs).is_ok() {
                drain_reply(&mut f);
                st.pipe = Some(f);
                return true;
            }
        }
    }
    false
}

pub fn set_presence(enabled: bool, game: Option<&str>, system: Option<&str>) -> bool {
    let mut st = conn().lock().unwrap();
    if !enabled {
        if let Some(mut f) = st.pipe.take() {
            let pid = std::process::id();
            st.nonce += 1;
            let clear = serde_json::json!({
                "cmd": "SET_ACTIVITY",
                "args": { "pid": pid, "activity": null },
                "nonce": st.nonce.to_string(),
            })
            .to_string();
            let _ = write_frame(&mut f, 1, &clear);
        }
        return false;
    }
    if !ensure_connected(&mut st) {
        return false;
    }
    let pid = std::process::id();
    st.nonce += 1;
    let nonce = st.nonce.to_string();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let activity = if let Some(g) = game.filter(|s| !s.trim().is_empty()) {
        let sys_label = system.unwrap_or("Retro Console");
        serde_json::json!({
            "details": format!("Playing {g}"),
            "state": format!("{sys_label} · Omnis"),
            "timestamps": { "start": now },
        })
    } else {
        serde_json::json!({
            "details": "Browsing Library",
            "state": "Omnis All-in-One Emulator",
            "timestamps": { "start": now },
        })
    };

    let msg = serde_json::json!({
        "cmd": "SET_ACTIVITY",
        "args": { "pid": pid, "activity": activity },
        "nonce": nonce,
    })
    .to_string();

    if let Some(ref mut f) = st.pipe {
        if write_frame(f, 1, &msg).is_ok() {
            return true;
        }
        st.pipe = None;
    }
    false
}
