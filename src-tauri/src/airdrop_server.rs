/*
 * Omnis Home Wi-Fi "AirDrop" Portal (PC <-> iPhone Delta / Android / Steam Deck)
 *
 * PIN-protected LAN HTTP server (default port 55439):
 *   - GET  /               -> Clean mobile web portal listing your Omnis library
 *   - GET  /dl/rom/<idx>   -> Streams the exact ROM file straight to iPhone / Android / handheld
 *   - GET  /dl/sav/<idx>   -> Downloads your latest Omnis `.sav` battery file for that game
 *   - POST /ul/sav/<idx>   -> Uploads an updated `.sav` from iPhone Delta / Android back into
 *                             Omnis's saves folder (automatically creates `.pre-airdrop.bak`!)
 */
use crate::core_manager;
use crate::netplay::detect_lan_ip;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::Duration;

#[derive(Clone, Serialize, Deserialize)]
pub struct AirDropGame {
    pub title: String,
    pub path: String,
    pub sys: String,
}

struct AirDropState {
    active: bool,
    port: u16,
    url: String,
    pin: String,
    games: Vec<AirDropGame>,
    transfers: u64,
    gen_id: u64,
}

impl Default for AirDropState {
    fn default() -> Self {
        Self {
            active: false,
            port: 55439,
            url: String::new(),
            pin: String::new(),
            games: Vec::new(),
            transfers: 0,
            gen_id: 0,
        }
    }
}

fn state() -> &'static Arc<Mutex<AirDropState>> {
    static S: OnceLock<Arc<Mutex<AirDropState>>> = OnceLock::new();
    S.get_or_init(|| Arc::new(Mutex::new(AirDropState::default())))
}

fn gen_pin() -> String {
    let n = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(5511);
    format!("{:04}", (n % 9000) + 1000)
}

fn find_save_for_rom(rom_path: &str) -> Option<std::path::PathBuf> {
    for ext in ["sav", "srm", "eep", "sra", "mcr"] {
        let p = core_manager::save_path_for_rom(rom_path, ext);
        if p.is_file() { return Some(p); }
    }
    None
}

fn esc_html(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn build_portal_html(games: &[AirDropGame], pin: &str) -> String {
    let mut rows = String::new();
    for (idx, g) in games.iter().enumerate() {
        let has_sav = find_save_for_rom(&g.path).is_some();
        let sz = fs::metadata(&g.path).map(|m| m.len()).unwrap_or(0);
        let sz_s = if sz >= 1048576 {
            format!("{:.1} MB", sz as f64 / 1048576.0)
        } else {
            format!("{} KB", sz / 1024)
        };
        rows.push_str(&format!(
            "<div class=\"row\" data-q=\"{}\">\
               <div><span class=\"sys\">{}</span><strong>{}</strong><div class=\"sub\">{}</div></div>\
               <div class=\"acts\">\
                 <a class=\"btn pri\" href=\"/dl/rom/{idx}?pin={pin}\">ROM</a>\
                 {}\
                 <label class=\"btn\">Push .sav<input type=\"file\" hidden onchange=\"upSav({idx},this)\"></label>\
               </div>\
             </div>",
            esc_html(&format!("{} {}", g.title, g.sys).to_lowercase()),
            esc_html(&g.sys.to_uppercase()),
            esc_html(&g.title),
            sz_s,
            if has_sav {
                format!("<a class=\"btn\" href=\"/dl/sav/{idx}?pin={pin}\">.sav</a>")
            } else {
                String::new()
            }
        ));
    }

    format!(
        r#"<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Omnis Wi-Fi AirDrop</title>
<style>
*{{box-sizing:border-box;}}body{{margin:0;background:#0a0407;color:#f5e6ea;font-family:system-ui,-apple-system,sans-serif;padding:14px;}}
h1{{margin:0 0 4px;font-size:18px;letter-spacing:.12em;color:#ff2a55;}}
.sub{{font-size:12px;color:#b996a0;}}
input[type=text]{{width:100%;margin:12px 0;padding:10px 12px;border-radius:8px;border:1px solid #4d1322;background:#14070c;color:#fff;font-size:14px;}}
.row{{display:flex;align-items:center;justify-content:space-between;gap:10px;padding:10px;margin-bottom:8px;background:#16080d;border:1px solid #3a111d;border-radius:8px;flex-wrap:wrap;}}
.sys{{font-size:10px;font-weight:800;padding:2px 6px;border-radius:4px;background:#dc143c;color:#fff;margin-right:6px;}}
.acts{{display:flex;gap:6px;}}
.btn{{display:inline-block;padding:7px 11px;border-radius:6px;background:#240c15;border:1px solid #6b1a2e;color:#fff;text-decoration:none;font-size:12px;font-weight:700;cursor:pointer;}}
.btn.pri{{background:#dc143c;border-color:#ff5b7c;}}
#toast{{position:fixed;bottom:16px;left:50%;transform:translateX(-50%);background:#dc143c;color:#fff;padding:10px 16px;border-radius:99px;font-size:13px;font-weight:700;display:none;}}
</style></head><body>
<h1>OMNIS WI-FI AIRDROP</h1>
<div class="sub">Download ROMs &amp; saves straight to iPhone (Delta), Android, or Steam Deck — or push updated .sav files back to your PC.</div>
<input type="text" id="q" placeholder="Filter games…" oninput="filt()">
<div id="list">{rows}</div>
<div id="toast"></div>
<script>
const pin = "{pin}";
function filt(){{const q=(document.getElementById("q").value||"").toLowerCase();document.querySelectorAll(".row").forEach(r=>r.style.display=!q||r.dataset.q.includes(q)?"":"none");}}
async function upSav(idx, inp){{
  const f = inp.files && inp.files[0]; if (!f) return;
  const buf = await f.arrayBuffer();
  const r = await fetch("/ul/sav/"+idx+"?pin="+pin, {{method:"POST", body:buf}});
  const t = document.getElementById("toast");
  t.textContent = r.ok ? "Save synced to Omnis PC!" : "Upload failed";
  t.style.display = "block"; setTimeout(()=>t.style.display="none", 2600);
}}
</script></body></html>"#
    )
}

fn query_pin(path: &str) -> &str {
    path.split_once("pin=").map(|(_, p)| p.split('&').next().unwrap_or("")).unwrap_or("")
}

fn handle(mut stream: TcpStream, gen_id: u64) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut buf = vec![0u8; 8192];
    let Ok(n) = stream.read(&mut buf) else { return };
    if n == 0 { return; }
    buf.truncate(n);
    let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { return };
    let head = String::from_utf8_lossy(&buf[..end]).into_owned();
    let mut lines = head.lines();
    let Some(first) = lines.next() else { return };
    let mut parts = first.split_whitespace();
    let method = parts.next().unwrap_or("");
    let full_path = parts.next().unwrap_or("/");
    let route = full_path.split('?').next().unwrap_or("/");
    let mut clen = 0usize;
    for l in lines {
        if let Some((k, v)) = l.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                clen = v.trim().parse().unwrap_or(0);
            }
        }
    }

    let (pin, games) = {
        let g = state().lock().unwrap();
        if !g.active || g.gen_id != gen_id { return; }
        (g.pin.clone(), g.games.clone())
    };
    if !pin.is_empty() && query_pin(full_path) != pin {
        let _ = stream.write_all(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 11\r\nConnection: close\r\n\r\nInvalid PIN");
        return;
    }

    if method == "GET" && route == "/" {
        let html = build_portal_html(&games, &pin);
        let hdr = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            html.len()
        );
        let _ = stream.write_all(hdr.as_bytes());
        let _ = stream.write_all(html.as_bytes());
        return;
    }

    if method == "GET" && route.starts_with("/dl/rom/") {
        if let Ok(idx) = route["/dl/rom/".len()..].parse::<usize>() {
            if let Some(g) = games.get(idx) {
                let p = Path::new(&g.path);
                if let Ok(mut f) = fs::File::open(p) {
                    let sz = fs::metadata(p).map(|m| m.len()).unwrap_or(0);
                    let fname = p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "game.rom".into());
                    let hdr = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Disposition: attachment; filename=\"{}\"\r\nContent-Length: {sz}\r\nConnection: close\r\n\r\n",
                        fname.replace('"', "")
                    );
                    if stream.write_all(hdr.as_bytes()).is_ok() {
                        let _ = std::io::copy(&mut f, &mut stream);
                        state().lock().unwrap().transfers += 1;
                    }
                    return;
                }
            }
        }
    }

    if method == "GET" && route.starts_with("/dl/sav/") {
        if let Ok(idx) = route["/dl/sav/".len()..].parse::<usize>() {
            if let Some(g) = games.get(idx) {
                if let Some(sp) = find_save_for_rom(&g.path) {
                    if let Ok(bytes) = fs::read(&sp) {
                        let fname = sp.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "save.sav".into());
                        let hdr = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Disposition: attachment; filename=\"{}\"\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            fname.replace('"', ""), bytes.len()
                        );
                        let _ = stream.write_all(hdr.as_bytes());
                        let _ = stream.write_all(&bytes);
                        state().lock().unwrap().transfers += 1;
                        return;
                    }
                }
            }
        }
    }

    if method == "POST" && route.starts_with("/ul/sav/") {
        if let Ok(idx) = route["/ul/sav/".len()..].parse::<usize>() {
            if let Some(g) = games.get(idx) {
                if clen > 0 && clen <= 8 * 1024 * 1024 {
                    let mut body = buf[(end + 4)..].to_vec();
                    while body.len() < clen {
                        let mut tmp = [0u8; 4096];
                        match stream.read(&mut tmp) {
                            Ok(0) | Err(_) => break,
                            Ok(r) => body.extend_from_slice(&tmp[..r]),
                        }
                    }
                    body.truncate(clen);
                    let dst = core_manager::save_path_for_rom(&g.path, "sav");
                    if dst.is_file() {
                        let _ = fs::copy(&dst, dst.with_extension("sav.pre-airdrop.bak"));
                    }
                    if fs::write(&dst, &body).is_ok() {
                        state().lock().unwrap().transfers += 1;
                        let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nOK");
                        return;
                    }
                }
            }
        }
    }

    let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 9\r\nConnection: close\r\n\r\nNot Found");
}

pub fn start(port: u16, games: Vec<AirDropGame>) -> Result<serde_json::Value, String> {
    stop();
    let bind_port = if port == 0 { 55439 } else { port };
    let listener = TcpListener::bind(("0.0.0.0", bind_port))
        .map_err(|e| format!("AirDrop port {bind_port} busy: {e}"))?;
    let actual_port = listener.local_addr().map(|a| a.port()).unwrap_or(bind_port);
    let _ = listener.set_nonblocking(true);
    let ip = detect_lan_ip();
    let pin = gen_pin();
    let url = format!("http://{ip}:{actual_port}/?pin={pin}");

    let gen = {
        let mut g = state().lock().unwrap();
        g.gen_id += 1;
        g.active = true;
        g.port = actual_port;
        g.url = url.clone();
        g.pin = pin.clone();
        g.games = games;
        g.transfers = 0;
        g.gen_id
    };

    thread::Builder::new()
        .name("omnis-airdrop".into())
        .spawn(move || loop {
            {
                let g = state().lock().unwrap();
                if !g.active || g.gen_id != gen { break; }
            }
            match listener.accept() {
                Ok((s, _)) => {
                    let _ = s.set_nonblocking(false);
                    thread::spawn(move || handle(s, gen));
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => thread::sleep(Duration::from_millis(50)),
                Err(_) => break,
            }
        })
        .ok();

    Ok(serde_json::json!({ "ok": true, "url": url, "pin": pin, "port": actual_port }))
}

pub fn stop() {
    let mut g = state().lock().unwrap();
    g.gen_id += 1;
    g.active = false;
}

pub fn status() -> serde_json::Value {
    let g = state().lock().unwrap();
    serde_json::json!({
        "active": g.active,
        "url": g.url,
        "pin": g.pin,
        "games": g.games.len(),
        "transfers": g.transfers,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn airdrop_serves_rom_download_with_pin_protection() {
        let p = std::env::temp_dir().join("omnis_airdrop_test.gb");
        fs::write(&p, b"OMNIS_ROM_PAYLOAD_12345").unwrap();
        let info = start(0, vec![AirDropGame {
            title: "Test GB".into(),
            path: p.to_string_lossy().into_owned(),
            sys: "gb".into(),
        }]).expect("start airdrop");
        let port = info["port"].as_u64().unwrap() as u16;
        let pin = info["pin"].as_str().unwrap().to_string();

        // Missing PIN rejected
        assert!(ureq::get(&format!("http://127.0.0.1:{port}/dl/rom/0")).call().is_err());

        // Valid PIN streams exact ROM bytes
        let mut body = Vec::new();
        ureq::get(&format!("http://127.0.0.1:{port}/dl/rom/0?pin={pin}"))
            .call().unwrap().into_reader().read_to_end(&mut body).unwrap();
        assert_eq!(body, b"OMNIS_ROM_PAYLOAD_12345");

        stop();
        let _ = fs::remove_file(&p);
    }
}
