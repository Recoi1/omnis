/*
 * Omnis Streamer & OBS Studio + Zero-OAuth Twitch Chat Plays / Chat Chaos
 *
 * 1. Embedded OBS Browser Source Server (http://127.0.0.1:55438/obs):
 *    Drop ONE transparent browser source into OBS to display an animated Crimson HUD:
 *    Now Playing Cover + Title + System, Live RetroAchievements Progress, Speedrun Splits,
 *    and Live Controller Button Overlay!
 *
 * 2. Zero-OAuth Public Twitch Chat IRC Integration (irc.chat.twitch.tv:6667):
 *    Connects anonymously as `justinfan<id>` (read-only, zero API key / login!) and listens
 *    for viewer commands with cooldown protection:
 *      - Chaos Mode : !mirror, !noir, !acid, !crimson, !turbo, !swap, !normal
 *      - Chat Plays : !up, !down, !left, !right, !a, !b, !x, !y, !start, !select
 */
use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone, serde::Serialize)]
pub struct TwitchEvent {
    pub user: String,
    pub command: String,
    pub kind: String, // "chaos" | "input"
}

struct StreamerState {
    obs_active: bool,
    obs_port: u16,
    obs_url: String,
    obs_json: String,
    obs_gen: u64,

    twitch_active: bool,
    twitch_channel: String,
    twitch_mode: String, // "chaos" | "plays" | "both"
    twitch_cooldown_sec: u64,
    twitch_connected: bool,
    twitch_events_count: u64,
    twitch_queue: VecDeque<TwitchEvent>,
    twitch_gen: u64,
}

impl Default for StreamerState {
    fn default() -> Self {
        Self {
            obs_active: false,
            obs_port: 55438,
            obs_url: String::new(),
            obs_json: "{\"game\":null,\"sys\":\"\",\"cover\":\"\",\"playtime\":\"\",\"ra_text\":\"\",\"split_time\":\"\",\"buttons\":0}".into(),
            obs_gen: 0,
            twitch_active: false,
            twitch_channel: String::new(),
            twitch_mode: "both".into(),
            twitch_cooldown_sec: 12,
            twitch_connected: false,
            twitch_events_count: 0,
            twitch_queue: VecDeque::new(),
            twitch_gen: 0,
        }
    }
}

fn state() -> &'static Arc<Mutex<StreamerState>> {
    static S: OnceLock<Arc<Mutex<StreamerState>>> = OnceLock::new();
    S.get_or_init(|| Arc::new(Mutex::new(StreamerState::default())))
}

const OBS_HTML: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Omnis OBS Overlay</title>
<style>
*{box-sizing:border-box;}
body{margin:0;padding:18px;background:transparent;font-family:'Segoe UI',system-ui,sans-serif;color:#fff;overflow:hidden;}
.hud{display:inline-flex;align-items:center;gap:14px;padding:12px 18px;border-radius:12px;background:rgba(12,4,8,0.88);border:1.5px solid #dc143c;box-shadow:0 8px 28px rgba(0,0,0,0.65),0 0 18px rgba(220,20,60,0.3);}
.cov{width:56px;height:56px;border-radius:6px;object-fit:cover;border:1px solid #ff2a55;background:#1d0810;}
.kicker{font-family:Consolas,monospace;font-size:10px;letter-spacing:.18em;color:#ff3d63;font-weight:800;}
.title{font-size:18px;font-weight:800;line-height:1.15;margin:2px 0;}
.meta{font-size:12px;color:#d6b4be;}
.pad{display:flex;gap:5px;margin-left:10px;padding-left:12px;border-left:1px solid rgba(255,255,255,0.12);}
.k{min-width:26px;height:26px;padding:0 6px;border-radius:6px;display:flex;align-items:center;justify-content:center;font-family:Consolas,monospace;font-size:11px;font-weight:800;background:rgba(255,255,255,0.08);border:1px solid rgba(255,255,255,0.16);color:#aaa;}
.k.on{background:#dc143c;border-color:#ff708d;color:#fff;box-shadow:0 0 10px rgba(255,42,85,0.8);}
</style>
</head>
<body>
<div class="hud" id="hud">
  <img id="cov" class="cov" src="" alt="" hidden>
  <div>
    <div class="kicker" id="kicker">OMNIS · NOW PLAYING</div>
    <div class="title" id="title">Waiting for Game…</div>
    <div class="meta" id="meta">Ready</div>
  </div>
  <div class="pad" id="pad">
    <span class="k" data-b="0">&#9650;</span>
    <span class="k" data-b="1">&#9660;</span>
    <span class="k" data-b="2">&#9664;</span>
    <span class="k" data-b="3">&#9654;</span>
    <span class="k" data-b="6">A</span>
    <span class="k" data-b="7">B</span>
    <span class="k" data-b="8">X</span>
    <span class="k" data-b="9">Y</span>
    <span class="k" data-b="4">ST</span>
  </div>
</div>
<script>
async function tick(){
  try{
    const r = await fetch("/api/obs-state");
    const d = await r.json();
    document.getElementById("kicker").textContent = "OMNIS · " + (d.sys ? d.sys.toUpperCase() : "READY");
    document.getElementById("title").textContent = d.game || "Browsing Library";
    const parts = [];
    if (d.ra_text) parts.push("🏆 " + d.ra_text);
    if (d.split_time) parts.push("⏱ " + d.split_time);
    if (d.playtime) parts.push(d.playtime);
    document.getElementById("meta").textContent = parts.join(" · ") || "All-in-One Native Emulator";
    const cov = document.getElementById("cov");
    if (d.cover) { cov.src = d.cover; cov.hidden = false; } else { cov.hidden = true; }
    const bits = Number(d.buttons) || 0;
    document.querySelectorAll("[data-b]").forEach(el => {
      el.classList.toggle("on", (bits & (1 << Number(el.dataset.b))) !== 0);
    });
  }catch(e){}
}
tick();
setInterval(tick, 120);
</script>
</body>
</html>"#;

fn handle_obs_http(mut stream: TcpStream) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let mut buf = [0u8; 2048];
    let Ok(n) = stream.read(&mut buf) else { return };
    if n == 0 { return; }
    let req = String::from_utf8_lossy(&buf[..n]);
    let route = req.lines().next().and_then(|l| l.split_whitespace().nth(1)).unwrap_or("/");
    if route.starts_with("/api/obs-state") {
        let json = state().lock().unwrap().obs_json.clone();
        let hdr = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nAccess-Control-Allow-Origin: *\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            json.len()
        );
        let _ = stream.write_all(hdr.as_bytes());
        let _ = stream.write_all(json.as_bytes());
    } else {
        let hdr = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            OBS_HTML.len()
        );
        let _ = stream.write_all(hdr.as_bytes());
        let _ = stream.write_all(OBS_HTML.as_bytes());
    }
}

pub fn obs_start(port: u16) -> Result<serde_json::Value, String> {
    obs_stop();
    let bind_port = if port == 0 { 55438 } else { port };
    let listener = TcpListener::bind(("127.0.0.1", bind_port))
        .map_err(|e| format!("OBS overlay port {bind_port} busy: {e}"))?;
    let actual_port = listener.local_addr().map(|a| a.port()).unwrap_or(bind_port);
    let _ = listener.set_nonblocking(true);
    let url = format!("http://127.0.0.1:{actual_port}/obs");

    let gen = {
        let mut g = state().lock().unwrap();
        g.obs_gen += 1;
        g.obs_active = true;
        g.obs_port = actual_port;
        g.obs_url = url.clone();
        g.obs_gen
    };

    thread::Builder::new()
        .name("omnis-obs-http".into())
        .spawn(move || loop {
            {
                let g = state().lock().unwrap();
                if !g.obs_active || g.obs_gen != gen { break; }
            }
            match listener.accept() {
                Ok((s, _)) => {
                    let _ = s.set_nonblocking(false);
                    thread::spawn(move || handle_obs_http(s));
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => thread::sleep(Duration::from_millis(40)),
                Err(_) => break,
            }
        })
        .ok();

    Ok(serde_json::json!({ "ok": true, "url": url, "port": actual_port }))
}

pub fn obs_stop() {
    let mut g = state().lock().unwrap();
    g.obs_gen += 1;
    g.obs_active = false;
}

pub fn obs_update_state(json: String) {
    state().lock().unwrap().obs_json = json;
}

/* ---------- Zero-OAuth Public Twitch Chat IRC Parser ---------- */
pub fn parse_twitch_privmsg(line: &str) -> Option<(String, String)> {
    // Format: :username!username@username.tmi.twitch.tv PRIVMSG #channel :!mirror
    let priv_idx = line.find(" PRIVMSG ")?;
    let user = line
        .strip_prefix(':')
        .and_then(|s| s.split('!').next())
        .unwrap_or("viewer")
        .to_string();
    let after = &line[(priv_idx + 9)..];
    let msg = after.split_once(" :")?.1.trim().to_string();
    Some((user, msg))
}

fn classify_command(msg: &str) -> Option<(&'static str, &'static str)> {
    let first = msg.split_whitespace().next()?.to_lowercase();
    match first.as_str() {
        "!mirror" => Some(("chaos", "mirror")),
        "!noir" => Some(("chaos", "noir")),
        "!acid" => Some(("chaos", "acid")),
        "!crimson" => Some(("chaos", "crimson")),
        "!normal" => Some(("chaos", "normal")),
        "!turbo" => Some(("chaos", "turbo")),
        "!swap" => Some(("chaos", "swap")),
        "!up" | "up" => Some(("input", "up")),
        "!down" | "down" => Some(("input", "down")),
        "!left" | "left" => Some(("input", "left")),
        "!right" | "right" => Some(("input", "right")),
        "!a" | "a" => Some(("input", "a")),
        "!b" | "b" => Some(("input", "b")),
        "!x" => Some(("input", "x")),
        "!y" => Some(("input", "y")),
        "!start" | "start" => Some(("input", "start")),
        "!select" => Some(("input", "select")),
        _ => None,
    }
}

pub fn twitch_connect(channel: &str, mode: &str, cooldown_sec: u64) -> Result<serde_json::Value, String> {
    twitch_disconnect();
    let chan = channel.trim().trim_start_matches('#').to_lowercase();
    if chan.is_empty() || !chan.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err("Enter a valid Twitch channel name (letters, numbers, underscores)".into());
    }
    let m = match mode {
        "chaos" => "chaos",
        "plays" => "plays",
        _ => "both",
    };

    let gen = {
        let mut g = state().lock().unwrap();
        g.twitch_gen += 1;
        g.twitch_active = true;
        g.twitch_channel = chan.clone();
        g.twitch_mode = m.to_string();
        g.twitch_cooldown_sec = cooldown_sec.max(1);
        g.twitch_connected = false;
        g.twitch_events_count = 0;
        g.twitch_queue.clear();
        g.twitch_gen
    };

    let mode_owned = m.to_string();
    let cd = cooldown_sec.max(1);
    let chan_thread = chan.clone();
    thread::Builder::new()
        .name("omnis-twitch-irc".into())
        .spawn(move || {
            let Ok(mut stream) = TcpStream::connect("irc.chat.twitch.tv:6667") else {
                let mut g = state().lock().unwrap();
                if g.twitch_gen == gen { g.twitch_active = false; }
                return;
            };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
            let nick = format!(
                "justinfan{}",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| (d.subsec_nanos() % 89999) + 10000)
                    .unwrap_or(42424)
            );
            let _ = write!(stream, "PASS SCHMOOPIIE\r\nNICK {nick}\r\nJOIN #{chan_thread}\r\n");
            {
                let mut g = state().lock().unwrap();
                if g.twitch_gen == gen { g.twitch_connected = true; }
            }

            let Ok(rx_clone) = stream.try_clone() else { return };
            let mut reader = BufReader::new(rx_clone);
            let mut line = String::new();
            let mut last_chaos = Instant::now() - Duration::from_secs(600);

            loop {
                {
                    let g = state().lock().unwrap();
                    if !g.twitch_active || g.twitch_gen != gen { break; }
                }
                line.clear();
                match reader.read_line(&mut line) {
                    Ok(0) => break,
                    Ok(_) => {
                        let trimmed = line.trim();
                        if trimmed.starts_with("PING ") {
                            let _ = write!(stream, "PONG {}\r\n", &trimmed[5..]);
                            continue;
                        }
                        if let Some((user, msg)) = parse_twitch_privmsg(trimmed) {
                            if let Some((kind, cmd)) = classify_command(&msg) {
                                let allowed = (kind == "chaos" && (mode_owned == "chaos" || mode_owned == "both"))
                                    || (kind == "input" && (mode_owned == "plays" || mode_owned == "both"));
                                if !allowed { continue; }
                                if kind == "chaos" && last_chaos.elapsed() < Duration::from_secs(cd) {
                                    continue;
                                }
                                if kind == "chaos" { last_chaos = Instant::now(); }
                                let mut g = state().lock().unwrap();
                                if g.twitch_gen == gen && g.twitch_queue.len() < 40 {
                                    g.twitch_events_count += 1;
                                    g.twitch_queue.push_back(TwitchEvent {
                                        user,
                                        command: cmd.to_string(),
                                        kind: kind.to_string(),
                                    });
                                }
                            }
                        }
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock || e.kind() == std::io::ErrorKind::TimedOut => continue,
                    Err(_) => break,
                }
            }
            let mut g = state().lock().unwrap();
            if g.twitch_gen == gen { g.twitch_connected = false; }
        })
        .ok();

    Ok(serde_json::json!({ "ok": true, "channel": chan, "mode": m }))
}

pub fn twitch_disconnect() {
    let mut g = state().lock().unwrap();
    g.twitch_gen += 1;
    g.twitch_active = false;
    g.twitch_connected = false;
    g.twitch_queue.clear();
}

pub fn twitch_poll() -> Vec<TwitchEvent> {
    let mut g = state().lock().unwrap();
    g.twitch_queue.drain(..).collect()
}

pub fn status() -> serde_json::Value {
    let g = state().lock().unwrap();
    serde_json::json!({
        "obs_active": g.obs_active,
        "obs_url": g.obs_url,
        "twitch_active": g.twitch_active,
        "twitch_connected": g.twitch_connected,
        "twitch_channel": g.twitch_channel,
        "twitch_mode": g.twitch_mode,
        "twitch_events": g.twitch_events_count,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn obs_http_and_twitch_irc_parser_work() {
        let info = obs_start(0).expect("obs start");
        let port = info["port"].as_u64().unwrap() as u16;
        obs_update_state("{\"game\":\"Super Metroid\",\"sys\":\"snes\",\"buttons\":64}".into());
        let st: serde_json::Value = ureq::get(&format!("http://127.0.0.1:{port}/api/obs-state"))
            .call().unwrap().into_json().unwrap();
        assert_eq!(st["game"], "Super Metroid");
        obs_stop();

        let (u, m) = parse_twitch_privmsg(":jester!jester@jester.tmi.twitch.tv PRIVMSG #omnis :!mirror").unwrap();
        assert_eq!(u, "jester");
        assert_eq!(classify_command(&m), Some(("chaos", "mirror")));
    }
}
