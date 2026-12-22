/*
 * Omnis Zero-Install Browser Remote Co-Op ("Parsec-Lite" for ALL Systems)
 *
 * Host starts a lightweight pure-Rust HTTP server (default port 55436):
 *   - GET  /play    -> Responsive Crimson HTML5 Player 2 page (live video + Touch Gamepad + USB/BT Gamepad API!)
 *   - GET  /stream  -> Live multipart/x-mixed-replace MJPEG video stream fed from the emulator canvas
 *   - POST /input   -> Low-latency JSON P2 input (buttons bitmask + lx/ly/rx/ry) injected directly into Omnis P2!
 *   - GET  /ping    -> Health & viewer status
 *
 * Friend needs ZERO installs and ZERO ROMs — works on any phone, tablet, or laptop browser
 * across EVERY core (SNES, N64, GameCube, PS2, NDS, Genesis, GBA, etc.)!
 */
use crate::netplay::{detect_lan_ip, NetPad};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

struct CoopState {
    active: bool,
    port: u16,
    local_url: String,
    pin: String,
    viewers: usize,
    frames_sent: u64,
    p2_pad: NetPad,
    last_input: Option<Instant>,
    frame_seq: u64,
    latest_jpeg: Vec<u8>,
    gen_id: u64,
}

impl Default for CoopState {
    fn default() -> Self {
        Self {
            active: false,
            port: 55436,
            local_url: String::new(),
            pin: String::new(),
            viewers: 0,
            frames_sent: 0,
            p2_pad: NetPad::default(),
            last_input: None,
            frame_seq: 0,
            latest_jpeg: Vec::new(),
            gen_id: 0,
        }
    }
}

struct Shared {
    st: Mutex<CoopState>,
    cv: Condvar,
}

fn shared() -> &'static Arc<Shared> {
    static S: OnceLock<Arc<Shared>> = OnceLock::new();
    S.get_or_init(|| {
        Arc::new(Shared {
            st: Mutex::new(CoopState::default()),
            cv: Condvar::new(),
        })
    })
}

fn gen_pin() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(4242);
    format!("{:04}", (nanos % 9000) + 1000)
}

const PLAYER_HTML: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1,maximum-scale=1,user-scalable=no">
<title>Omnis Remote Co-Op (Player 2)</title>
<style>
*{box-sizing:border-box;user-select:none;-webkit-user-select:none;touch-action:none;}
body{margin:0;background:#0a0407;color:#f5e6ea;font-family:system-ui,-apple-system,sans-serif;display:flex;flex-direction:column;height:100vh;overflow:hidden;}
header{display:flex;align-items:center;justify-content:space-between;padding:8px 14px;background:#14070c;border-bottom:1px solid #4d1322;font-size:13px;}
.brand{font-weight:800;letter-spacing:.14em;color:#ff2a55;}
.stat{font-size:12px;color:#b996a0;}
.stage{flex:1;display:flex;align-items:center;justify-content:center;background:#050204;min-height:0;position:relative;}
#vid{max-width:100%;max-height:100%;object-fit:contain;image-rendering:auto;border:1px solid #35101a;}
.pad{display:flex;align-items:center;justify-content:space-between;padding:10px 14px;background:#12060b;border-top:1px solid #3d101c;gap:10px;}
.dpad{display:grid;grid-template-columns:repeat(3,48px);grid-template-rows:repeat(3,44px);gap:4px;}
.abxy{display:grid;grid-template-columns:repeat(3,52px);grid-template-rows:repeat(3,44px);gap:4px;}
.mid{display:flex;flex-direction:column;gap:8px;align-items:center;}
.row{display:flex;gap:8px;}
button.b{background:#230c14;color:#fff;border:1px solid #6b1a2e;border-radius:8px;font-weight:700;font-size:13px;cursor:pointer;}
button.b.on,button.b:active{background:#dc143c;border-color:#ff6b86;transform:scale(.96);}
.sm{padding:8px 14px;font-size:11px;border-radius:99px;}
@media (min-width:900px){.pad{padding:8px 24px;}}
</style>
</head>
<body>
<header>
  <span class="brand">OMNIS REMOTE CO-OP · P2</span>
  <span class="stat" id="st">Connected — Use Touch, Keyboard (Arrows/Z/X/A/S/Enter) or Plugged-in Controller!</span>
</header>
<div class="stage"><img id="vid" src="/stream" alt="Live Omnis Stream"></div>
<div class="pad">
  <div class="dpad">
    <div></div><button class="b" data-bit="0">&#9650;</button><div></div>
    <button class="b" data-bit="2">&#9664;</button><div></div><button class="b" data-bit="3">&#9654;</button>
    <div></div><button class="b" data-bit="1">&#9660;</button><div></div>
  </div>
  <div class="mid">
    <div class="row">
      <button class="b sm" data-bit="10">L</button>
      <button class="b sm" data-bit="11">R</button>
    </div>
    <div class="row">
      <button class="b sm" data-bit="5">SELECT</button>
      <button class="b sm" data-bit="4">START</button>
    </div>
  </div>
  <div class="abxy">
    <div></div><button class="b" data-bit="9">Y</button><div></div>
    <button class="b" data-bit="7">B</button><div></div><button class="b" data-bit="8">X</button>
    <div></div><button class="b" data-bit="6">A</button><div></div>
  </div>
</div>
<script>
const pin = new URLSearchParams(location.search).get("pin") || "";
let touchBits = 0, keyBits = 0, lastSent = "";
const KEY_MAP = {ArrowUp:0,ArrowDown:1,ArrowLeft:2,ArrowRight:3,Enter:4,ShiftRight:5,ShiftLeft:5,KeyZ:6,KeyX:7,KeyA:8,KeyS:9,KeyQ:10,KeyW:11};
document.querySelectorAll("[data-bit]").forEach(btn => {
  const mask = 1 << Number(btn.dataset.bit);
  const on = (e) => { e.preventDefault(); touchBits |= mask; btn.classList.add("on"); };
  const off = (e) => { e.preventDefault(); touchBits &= ~mask; btn.classList.remove("on"); };
  btn.addEventListener("pointerdown", on);
  btn.addEventListener("pointerup", off);
  btn.addEventListener("pointercancel", off);
  btn.addEventListener("pointerleave", off);
});
window.addEventListener("keydown", e => { if (e.code in KEY_MAP) { keyBits |= (1 << KEY_MAP[e.code]); e.preventDefault(); } });
window.addEventListener("keyup", e => { if (e.code in KEY_MAP) { keyBits &= ~(1 << KEY_MAP[e.code]); e.preventDefault(); } });

function pollPad() {
  let bits = touchBits | keyBits, lx = 0, ly = 0, rx = 0, ry = 0;
  const pads = navigator.getGamepads ? navigator.getGamepads() : [];
  for (const p of pads) {
    if (!p) continue;
    const b = p.buttons;
    if (b[12]?.pressed) bits |= (1 << 0);
    if (b[13]?.pressed) bits |= (1 << 1);
    if (b[14]?.pressed) bits |= (1 << 2);
    if (b[15]?.pressed) bits |= (1 << 3);
    if (b[9]?.pressed)  bits |= (1 << 4);
    if (b[8]?.pressed)  bits |= (1 << 5);
    if (b[0]?.pressed)  bits |= (1 << 6);
    if (b[1]?.pressed)  bits |= (1 << 7);
    if (b[2]?.pressed)  bits |= (1 << 8);
    if (b[3]?.pressed)  bits |= (1 << 9);
    if (b[4]?.pressed)  bits |= (1 << 10);
    if (b[5]?.pressed)  bits |= (1 << 11);
    lx = Math.round((p.axes[0] || 0) * 32767);
    ly = Math.round((p.axes[1] || 0) * 32767);
    rx = Math.round((p.axes[2] || 0) * 32767);
    ry = Math.round((p.axes[3] || 0) * 32767);
    document.getElementById("st").textContent = "Gamepad Connected: " + p.id.slice(0, 36);
    break;
  }
  const body = JSON.stringify({pin, buttons: bits, lx, ly, rx, ry});
  if (body !== lastSent) {
    lastSent = body;
    fetch("/input", {method:"POST", headers:{"Content-Type":"application/json"}, body}).catch(()=>{});
  }
}
setInterval(pollPad, 25);
</script>
</body>
</html>"#;

fn parse_http_request(stream: &mut TcpStream) -> Option<(String, String, Vec<u8>)> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
    let mut buf = vec![0u8; 8192];
    let n = stream.read(&mut buf).ok()?;
    if n == 0 { return None; }
    buf.truncate(n);
    let head_end = buf.windows(4).position(|w| w == b"\r\n\r\n")?;
    let header_str = String::from_utf8_lossy(&buf[..head_end]).into_owned();
    let mut lines = header_str.lines();
    let first = lines.next()?;
    let mut parts = first.split_whitespace();
    let method = parts.next()?.to_string();
    let path = parts.next()?.to_string();
    let mut content_len = 0usize;
    for l in lines {
        if let Some((k, v)) = l.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                content_len = v.trim().parse().unwrap_or(0);
            }
        }
    }
    let mut body = buf[(head_end + 4)..].to_vec();
    while body.len() < content_len && body.len() < 64 * 1024 {
        let mut tmp = [0u8; 2048];
        match stream.read(&mut tmp) {
            Ok(0) | Err(_) => break,
            Ok(r) => body.extend_from_slice(&tmp[..r]),
        }
    }
    Some((method, path, body))
}

fn handle_client(mut stream: TcpStream, gen_id: u64) {
    let _ = stream.set_nodelay(true);
    let Some((method, path, body)) = parse_http_request(&mut stream) else { return };

    let route = path.split('?').next().unwrap_or("/");
    match (method.as_str(), route) {
        ("GET", "/") | ("GET", "/play") => {
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                PLAYER_HTML.len()
            );
            let _ = stream.write_all(resp.as_bytes());
            let _ = stream.write_all(PLAYER_HTML.as_bytes());
        }
        ("GET", "/ping") => {
            let st = status();
            let s = st.to_string();
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                s.len(), s
            );
            let _ = stream.write_all(resp.as_bytes());
        }
        ("POST", "/input") => {
            if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&body) {
                let mut g = shared().st.lock().unwrap();
                if g.active && g.gen_id == gen_id {
                    let pin_ok = g.pin.is_empty()
                        || v["pin"].as_str().map(|p| p == g.pin).unwrap_or(true);
                    if pin_ok {
                        g.p2_pad = NetPad {
                            buttons: v["buttons"].as_u64().unwrap_or(0) as u32,
                            lx: v["lx"].as_i64().unwrap_or(0).clamp(-32768, 32767) as i16,
                            ly: v["ly"].as_i64().unwrap_or(0).clamp(-32768, 32767) as i16,
                            rx: v["rx"].as_i64().unwrap_or(0).clamp(-32768, 32767) as i16,
                            ry: v["ry"].as_i64().unwrap_or(0).clamp(-32768, 32767) as i16,
                        };
                        g.last_input = Some(Instant::now());
                    }
                }
            }
            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nOK");
        }
        ("GET", "/stream") => {
            let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
            let hdr = "HTTP/1.1 200 OK\r\nCache-Control: no-cache\r\nPragma: no-cache\r\nContent-Type: multipart/x-mixed-replace; boundary=omnisframe\r\n\r\n";
            if stream.write_all(hdr.as_bytes()).is_err() { return; }
            {
                let mut g = shared().st.lock().unwrap();
                g.viewers += 1;
            }
            let mut last_seq = 0u64;
            loop {
                let frame = {
                    let mut g = shared().st.lock().unwrap();
                    let waited = shared()
                        .cv
                        .wait_timeout_while(g, Duration::from_millis(600), |s| {
                            s.active && s.gen_id == gen_id && s.frame_seq == last_seq
                        })
                        .unwrap();
                    g = waited.0;
                    if !g.active || g.gen_id != gen_id {
                        break;
                    }
                    if g.frame_seq == last_seq || g.latest_jpeg.is_empty() {
                        continue;
                    }
                    last_seq = g.frame_seq;
                    g.frames_sent += 1;
                    g.latest_jpeg.clone()
                };
                let part_hdr = format!(
                    "--omnisframe\r\nContent-Type: image/jpeg\r\nContent-Length: {}\r\n\r\n",
                    frame.len()
                );
                if stream.write_all(part_hdr.as_bytes()).is_err()
                    || stream.write_all(&frame).is_err()
                    || stream.write_all(b"\r\n").is_err()
                {
                    break;
                }
            }
            let mut g = shared().st.lock().unwrap();
            g.viewers = g.viewers.saturating_sub(1);
        }
        _ => {
            let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 9\r\nConnection: close\r\n\r\nNot Found");
        }
    }
}

pub fn start(port: u16) -> Result<serde_json::Value, String> {
    stop();
    let bind_port = if port == 0 { 55436 } else { port };
    let listener = TcpListener::bind(("0.0.0.0", bind_port))
        .map_err(|e| format!("failed to bind Remote Co-Op port {bind_port}: {e}"))?;
    let actual_port = listener.local_addr().map(|a| a.port()).unwrap_or(bind_port);
    let _ = listener.set_nonblocking(true);
    let lan_ip = detect_lan_ip();
    let pin = gen_pin();
    let url = format!("http://{lan_ip}:{actual_port}/play?pin={pin}");

    let gen_id = {
        let mut g = shared().st.lock().unwrap();
        g.gen_id += 1;
        g.active = true;
        g.port = actual_port;
        g.local_url = url.clone();
        g.pin = pin.clone();
        g.viewers = 0;
        g.frames_sent = 0;
        g.p2_pad = NetPad::default();
        g.last_input = None;
        g.frame_seq = 0;
        g.gen_id
    };

    thread::Builder::new()
        .name("omnis-remote-coop".into())
        .spawn(move || loop {
            {
                let g = shared().st.lock().unwrap();
                if !g.active || g.gen_id != gen_id {
                    break;
                }
            }
            match listener.accept() {
                Ok((stream, _)) => {
                    let _ = stream.set_nonblocking(false);
                    thread::spawn(move || handle_client(stream, gen_id));
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(40));
                }
                Err(_) => break,
            }
        })
        .ok();

    Ok(serde_json::json!({
        "ok": true,
        "active": true,
        "port": actual_port,
        "pin": pin,
        "url": url,
    }))
}

pub fn stop() {
    let mut g = shared().st.lock().unwrap();
    g.gen_id += 1;
    g.active = false;
    g.viewers = 0;
    g.p2_pad = NetPad::default();
    g.latest_jpeg.clear();
    shared().cv.notify_all();
}

pub fn push_jpeg_base64(b64_or_data_url: &str) {
    let b64 = b64_or_data_url
        .split_once("base64,")
        .map(|(_, b)| b)
        .unwrap_or(b64_or_data_url);
    let mut val = 0u32;
    let mut bits = 0i32;
    let mut out = Vec::with_capacity(b64.len() * 3 / 4);
    for ch in b64.bytes() {
        if ch.is_ascii_whitespace() || ch == b'=' { continue; }
        let d = match ch {
            b'A'..=b'Z' => (ch - b'A') as u32,
            b'a'..=b'z' => (ch - b'a' + 26) as u32,
            b'0'..=b'9' => (ch - b'0' + 52) as u32,
            b'+' => 62,
            b'/' => 63,
            _ => return,
        };
        val = (val << 6) | d;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((val >> bits) & 0xFF) as u8);
        }
    }
    if out.len() < 16 { return; }
    let mut g = shared().st.lock().unwrap();
    if !g.active { return; }
    g.latest_jpeg = out;
    g.frame_seq += 1;
    shared().cv.notify_all();
}

/// Returns active Remote Co-Op P2 pad if a browser player is connected & sending inputs
pub fn current_p2_pad() -> Option<NetPad> {
    let g = shared().st.lock().unwrap();
    if !g.active { return None; }
    if let Some(t) = g.last_input {
        if t.elapsed() < Duration::from_secs(30) {
            return Some(g.p2_pad);
        }
    }
    None
}

pub fn status() -> serde_json::Value {
    let g = shared().st.lock().unwrap();
    serde_json::json!({
        "active": g.active,
        "port": g.port,
        "url": g.local_url,
        "pin": g.pin,
        "viewers": g.viewers,
        "frames_sent": g.frames_sent,
        "p2_connected": g.last_input.map(|t| t.elapsed() < Duration::from_secs(15)).unwrap_or(false),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn http_remote_coop_serves_player_and_injects_p2_input() {
        let info = start(0).expect("start remote coop");
        let port = info["port"].as_u64().unwrap() as u16;
        let pin = info["pin"].as_str().unwrap().to_string();

        // Fetch HTML page
        let html_resp = ureq::get(&format!("http://127.0.0.1:{port}/play"))
            .call()
            .expect("GET /play")
            .into_string()
            .unwrap();
        assert!(html_resp.contains("OMNIS REMOTE CO-OP"));

        // Send P2 input via POST /input
        ureq::post(&format!("http://127.0.0.1:{port}/input"))
            .send_json(serde_json::json!({
                "pin": pin,
                "buttons": (1 << 6) | (1 << 4),
                "lx": 16000,
                "ly": -8000,
                "rx": 0,
                "ry": 0
            }))
            .expect("POST /input");

        let pad = current_p2_pad().expect("p2 pad should be active");
        assert_eq!(pad.buttons, (1 << 6) | (1 << 4));
        assert_eq!(pad.lx, 16000);
        assert_eq!(pad.ly, -8000);

        stop();
        assert!(current_p2_pad().is_none());
    }
}
