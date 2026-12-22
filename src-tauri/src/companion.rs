/*
 * Omnis Phone Companion & Live Second Screen (Zero-Install Web Remote)
 *
 * Pure-Rust embedded HTTP server (default port 55437):
 *   - GET  /           -> Mobile-first Crimson Companion Web App (Couch Remote + Live Second Screen!)
 *   - GET  /api/state  -> Live JSON snapshot of library, active game, playback, RetroAchievements & splits
 *   - POST /api/cmd    -> Queue a remote action (launch, pause, resume, save, load, rewind, shot, vol, quit)
 *
 * Scan the QR code from your phone on the same Wi-Fi (zero app install!) to browse & launch
 * games from the couch OR watch your live Achievements, Splits, and Type Chart on a second screen!
 */
use crate::netplay::detect_lan_ip;
use std::collections::VecDeque;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::Duration;

struct CompanionState {
    active: bool,
    port: u16,
    url: String,
    pin: String,
    snapshot_json: String,
    cmd_queue: VecDeque<serde_json::Value>,
    requests: u64,
    gen_id: u64,
}

impl Default for CompanionState {
    fn default() -> Self {
        Self {
            active: false,
            port: 55437,
            url: String::new(),
            pin: String::new(),
            snapshot_json: "{\"active_game\":null,\"playing\":false,\"volume\":100,\"games\":[],\"achievements\":[],\"splits\":[]}".into(),
            cmd_queue: VecDeque::new(),
            requests: 0,
            gen_id: 0,
        }
    }
}

fn state() -> &'static Arc<Mutex<CompanionState>> {
    static S: OnceLock<Arc<Mutex<CompanionState>>> = OnceLock::new();
    S.get_or_init(|| Arc::new(Mutex::new(CompanionState::default())))
}

fn gen_pin() -> String {
    let n = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(1337);
    format!("{:04}", (n % 9000) + 1000)
}

const COMPANION_HTML: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1,maximum-scale=1">
<title>Omnis Phone Companion</title>
<style>
*{box-sizing:border-box;}
body{margin:0;background:#0a0407;color:#f5e6ea;font-family:system-ui,-apple-system,sans-serif;padding-bottom:68px;}
header{position:sticky;top:0;z-index:10;background:#14070c;border-bottom:1px solid #4d1322;padding:12px 16px;display:flex;align-items:center;justify-content:space-between;}
.brand{font-weight:800;letter-spacing:.16em;color:#ff2a55;font-size:14px;}
.pill{font-size:11px;padding:3px 8px;border-radius:99px;background:#2b0d17;border:1px solid #6b1a2e;color:#ffd0d9;}
main{padding:14px;}
.card{background:#15080d;border:1px solid #3a111d;border-radius:10px;padding:12px;margin-bottom:12px;}
.title{font-size:16px;font-weight:800;margin:0 0 4px;}
.sub{font-size:12px;color:#b996a0;margin:0;}
.grid{display:grid;grid-template-columns:repeat(3,1fr);gap:8px;margin-top:10px;}
button{background:#230c14;color:#fff;border:1px solid #6b1a2e;border-radius:8px;padding:11px 8px;font-weight:700;font-size:12.5px;cursor:pointer;}
button.pri{background:#dc143c;border-color:#ff5b7c;}
button:active{transform:scale(.97);}
input[type=text]{width:100%;padding:10px 12px;border-radius:8px;border:1px solid #4d1322;background:#100509;color:#fff;font-size:14px;margin-bottom:10px;}
input[type=range]{width:100%;accent-color:#dc143c;margin-top:8px;}
.glist{display:flex;flex-direction:column;gap:8px;}
.grow{display:flex;align-items:center;justify-content:space-between;gap:10px;padding:10px;background:#17090f;border:1px solid #33101a;border-radius:8px;}
.sys{font-size:10px;font-weight:800;padding:2px 6px;border-radius:4px;background:#dc143c;color:#fff;margin-right:6px;}
.ach{display:flex;justify-content:space-between;gap:8px;padding:8px;border-radius:6px;background:#12060a;border:1px solid #2b0d16;margin-bottom:6px;font-size:12px;}
.ach.ok{border-color:#d4a63f;background:#1f1608;}
nav{position:fixed;bottom:0;left:0;right:0;display:flex;background:#14070c;border-top:1px solid #4d1322;}
nav button{flex:1;border:none;border-radius:0;background:transparent;padding:14px 8px;font-size:13px;color:#b996a0;}
nav button.on{color:#fff;border-top:2px solid #ff2a55;background:#210912;}
</style>
</head>
<body>
<header>
  <span class="brand">OMNIS COMPANION</span>
  <span class="pill" id="live-pill">CONNECTED</span>
</header>
<main>
  <section id="tab-remote">
    <div class="card" id="now-card">
      <div class="title" id="now-title">Library Idle</div>
      <div class="sub" id="now-sub">Pick a game below to launch on your PC</div>
      <div class="grid">
        <button class="pri" onclick="cmd('toggle_pause')">Pause / Play</button>
        <button onclick="cmd('save_state')">Save State</button>
        <button onclick="cmd('load_state')">Load State</button>
        <button onclick="cmd('rewind')">Rewind</button>
        <button onclick="cmd('screenshot')">Screenshot</button>
        <button onclick="cmd('quit_game')">Quit Game</button>
      </div>
      <div style="margin-top:10px;font-size:12px;color:#b996a0;">Volume: <span id="vol-v">100</span>%</div>
      <input type="range" id="vol-sl" min="0" max="100" value="100" onchange="cmd('volume',{value:Number(this.value)})">
    </div>
    <input type="text" id="q" placeholder="Search your Omnis library…" oninput="renderGames()">
    <div id="glist" class="glist"></div>
  </section>
  <section id="tab-second" hidden>
    <div class="card">
      <div class="title">Live Second Screen</div>
      <div class="sub" id="sec-sub">RetroAchievements &amp; Speedrun Splits sync live while you play.</div>
    </div>
    <div class="card">
      <div class="title" style="font-size:14px;">RetroAchievements</div>
      <div id="ach-list" class="sub">Start a game to see achievements here.</div>
    </div>
    <div class="card">
      <div class="title" style="font-size:14px;">Quick Pokémon Weakness Ref</div>
      <div class="sub">Fire &lt; Water/Ground/Rock · Water &lt; Grass/Electric · Grass &lt; Fire/Ice/Flying/Poison/Bug · Dragon &lt; Ice/Dragon/Fairy · Ghost &lt; Ghost/Dark · Steel &lt; Fire/Fighting/Ground</div>
    </div>
  </section>
</main>
<nav>
  <button id="nb-remote" class="on" onclick="sw('remote')">Couch Remote</button>
  <button id="nb-second" onclick="sw('second')">Second Screen</button>
</nav>
<script>
const pin = new URLSearchParams(location.search).get("pin") || "";
let S = {games:[], achievements:[], active_game:null, playing:false, volume:100};
function sw(t){
  document.getElementById("tab-remote").hidden = t!=="remote";
  document.getElementById("tab-second").hidden = t!=="second";
  document.getElementById("nb-remote").classList.toggle("on", t==="remote");
  document.getElementById("nb-second").classList.toggle("on", t==="second");
}
async function cmd(action, extra){
  await fetch("/api/cmd",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(Object.assign({pin,action},extra||{}))}).catch(()=>{});
}
function renderGames(){
  const q = (document.getElementById("q").value||"").toLowerCase();
  const list = (S.games||[]).filter(g => !q || (g.title||"").toLowerCase().includes(q) || (g.sys||"").toLowerCase().includes(q)).slice(0, 60);
  document.getElementById("glist").innerHTML = list.map(g =>
    `<div class="grow"><div><span class="sys">${(g.sys||"").toUpperCase()}</span><strong>${(g.title||"").replace(/</g,"&lt;")}</strong></div><button class="pri" style="padding:7px 12px;" onclick="cmd('launch',{path:${JSON.stringify(g.path)}})">Play</button></div>`
  ).join("") || '<div class="sub">No games found.</div>';
}
async function poll(){
  try{
    const r = await fetch("/api/state");
    S = await r.json();
    document.getElementById("live-pill").textContent = S.active_game ? (S.playing ? "PLAYING" : "PAUSED") : "LIBRARY";
    document.getElementById("now-title").textContent = S.active_game ? S.active_game.title : "Library Idle";
    document.getElementById("now-sub").textContent = S.active_game ? ((S.active_game.sys||"").toUpperCase() + (S.playing ? " · Running on PC" : " · Paused")) : "Tap Play on any game below to launch on your PC";
    document.getElementById("vol-v").textContent = S.volume ?? 100;
    document.getElementById("vol-sl").value = S.volume ?? 100;
    renderGames();
    const achs = S.achievements || [];
    document.getElementById("ach-list").innerHTML = achs.length
      ? achs.slice(0, 40).map(a => `<div class="ach${a.unlocked?" ok":""}"><div><strong>${(a.title||"").replace(/</g,"&lt;")}</strong><div class="sub">${(a.desc||"").replace(/</g,"&lt;")}</div></div><span>${a.unlocked?"&#9733;":""} ${a.points||0}p</span></div>`).join("")
      : '<div class="sub">No active RetroAchievements for this session.</div>';
  }catch(e){}
}
poll();
setInterval(poll, 1600);
</script>
</body>
</html>"#;

fn parse_http(stream: &mut TcpStream) -> Option<(String, String, Vec<u8>)> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
    let mut buf = vec![0u8; 8192];
    let n = stream.read(&mut buf).ok()?;
    if n == 0 { return None; }
    buf.truncate(n);
    let end = buf.windows(4).position(|w| w == b"\r\n\r\n")?;
    let head = String::from_utf8_lossy(&buf[..end]).into_owned();
    let mut lines = head.lines();
    let first = lines.next()?;
    let mut parts = first.split_whitespace();
    let method = parts.next()?.to_string();
    let path = parts.next()?.to_string();
    let mut clen = 0usize;
    for l in lines {
        if let Some((k, v)) = l.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                clen = v.trim().parse().unwrap_or(0);
            }
        }
    }
    let mut body = buf[(end + 4)..].to_vec();
    while body.len() < clen && body.len() < 32 * 1024 {
        let mut tmp = [0u8; 2048];
        match stream.read(&mut tmp) {
            Ok(0) | Err(_) => break,
            Ok(r) => body.extend_from_slice(&tmp[..r]),
        }
    }
    Some((method, path, body))
}

fn handle(mut stream: TcpStream, gen_id: u64) {
    let Some((method, path, body)) = parse_http(&mut stream) else { return };
    let route = path.split('?').next().unwrap_or("/");
    match (method.as_str(), route) {
        ("GET", "/") => {
            if let Ok(mut g) = state().lock() { g.requests += 1; }
            let hdr = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                COMPANION_HTML.len()
            );
            let _ = stream.write_all(hdr.as_bytes());
            let _ = stream.write_all(COMPANION_HTML.as_bytes());
        }
        ("GET", "/api/state") => {
            let snap = {
                let mut g = state().lock().unwrap();
                g.requests += 1;
                g.snapshot_json.clone()
            };
            let hdr = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                snap.len()
            );
            let _ = stream.write_all(hdr.as_bytes());
            let _ = stream.write_all(snap.as_bytes());
        }
        ("POST", "/api/cmd") => {
            if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&body) {
                let mut g = state().lock().unwrap();
                if g.active && g.gen_id == gen_id {
                    let pin_ok = g.pin.is_empty() || v["pin"].as_str().map(|p| p == g.pin).unwrap_or(true);
                    if pin_ok && g.cmd_queue.len() < 32 {
                        g.cmd_queue.push_back(v);
                    }
                }
            }
            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nOK");
        }
        _ => {
            let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 9\r\nConnection: close\r\n\r\nNot Found");
        }
    }
}

pub fn start(port: u16) -> Result<serde_json::Value, String> {
    stop();
    let bind_port = if port == 0 { 55437 } else { port };
    let listener = TcpListener::bind(("0.0.0.0", bind_port))
        .map_err(|e| format!("failed to bind Companion port {bind_port}: {e}"))?;
    let actual_port = listener.local_addr().map(|a| a.port()).unwrap_or(bind_port);
    let _ = listener.set_nonblocking(true);
    let ip = detect_lan_ip();
    let pin = gen_pin();
    let url = format!("http://{ip}:{actual_port}/?pin={pin}");

    let gen_id = {
        let mut g = state().lock().unwrap();
        g.gen_id += 1;
        g.active = true;
        g.port = actual_port;
        g.url = url.clone();
        g.pin = pin.clone();
        g.requests = 0;
        g.cmd_queue.clear();
        g.gen_id
    };

    thread::Builder::new()
        .name("omnis-companion".into())
        .spawn(move || loop {
            {
                let g = state().lock().unwrap();
                if !g.active || g.gen_id != gen_id { break; }
            }
            match listener.accept() {
                Ok((stream, _)) => {
                    let _ = stream.set_nonblocking(false);
                    thread::spawn(move || handle(stream, gen_id));
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(50));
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
    let mut g = state().lock().unwrap();
    g.gen_id += 1;
    g.active = false;
    g.cmd_queue.clear();
}

pub fn update_state(snapshot_json: String) {
    let mut g = state().lock().unwrap();
    g.snapshot_json = snapshot_json;
}

pub fn poll_commands() -> Vec<serde_json::Value> {
    let mut g = state().lock().unwrap();
    g.cmd_queue.drain(..).collect()
}

pub fn status() -> serde_json::Value {
    let g = state().lock().unwrap();
    serde_json::json!({
        "active": g.active,
        "port": g.port,
        "url": g.url,
        "pin": g.pin,
        "requests": g.requests,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn companion_serves_state_and_queues_remote_commands() {
        let info = start(0).expect("start companion");
        let port = info["port"].as_u64().unwrap() as u16;
        let pin = info["pin"].as_str().unwrap().to_string();

        update_state("{\"active_game\":{\"title\":\"Pokemon Crystal\",\"sys\":\"gbc\"},\"playing\":true}".into());
        let st: serde_json::Value = ureq::get(&format!("http://127.0.0.1:{port}/api/state"))
            .call().unwrap().into_json().unwrap();
        assert_eq!(st["active_game"]["title"], "Pokemon Crystal");

        ureq::post(&format!("http://127.0.0.1:{port}/api/cmd"))
            .send_json(serde_json::json!({"pin": pin, "action": "save_state"}))
            .unwrap();
        let cmds = poll_commands();
        assert_eq!(cmds.len(), 1);
        assert_eq!(cmds[0]["action"], "save_state");
        stop();
    }
}
