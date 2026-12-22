/*
 * Omnis Zero-Config Online & LAN Netplay Engine
 *
 * Features:
 *   - Compact Shareable Room Codes (OMN-XXXX-XXXX) encoding IPv4 + Port + Checksum
 *   - Pure-Rust UPnP IGD Automatic Router Port-Forwarding (SSDP M-SEARCH + SOAP AddPortMapping)
 *   - LAN & Direct IP:PORT fallback
 *   - Spectator Mode (watch a friend's session without injecting P2 inputs)
 *   - Built-in Low-Latency In-Game Netplay Chat (MSG_CHAT)
 */
use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream, UdpSocket};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::Duration;

const MSG_INPUT: u8 = 1;
const MSG_STATE: u8 = 2;
const MSG_CHAT: u8 = 3;

const DEFAULT_PORT: u16 = 55435;
const CODE_ALPHABET: &[u8; 32] = b"23456789ABCDEFGHJKMNPQRSTUVWXYZ0";

#[derive(Clone, Copy, Default, Debug)]
pub struct NetPad {
    pub buttons: u32,
    pub lx: i16,
    pub ly: i16,
    pub rx: i16,
    pub ry: i16,
}

impl NetPad {
    fn encode(&self) -> [u8; 12] {
        let mut b = [0u8; 12];
        b[0..4].copy_from_slice(&self.buttons.to_le_bytes());
        b[4..6].copy_from_slice(&self.lx.to_le_bytes());
        b[6..8].copy_from_slice(&self.ly.to_le_bytes());
        b[8..10].copy_from_slice(&self.rx.to_le_bytes());
        b[10..12].copy_from_slice(&self.ry.to_le_bytes());
        b
    }

    fn decode(b: &[u8]) -> Option<Self> {
        if b.len() < 12 { return None; }
        Some(Self {
            buttons: u32::from_le_bytes(b[0..4].try_into().ok()?),
            lx: i16::from_le_bytes(b[4..6].try_into().ok()?),
            ly: i16::from_le_bytes(b[6..8].try_into().ok()?),
            rx: i16::from_le_bytes(b[8..10].try_into().ok()?),
            ry: i16::from_le_bytes(b[10..12].try_into().ok()?),
        })
    }
}

#[derive(Clone, serde::Serialize)]
pub struct ChatLine {
    pub from: String,
    pub text: String,
}

struct Session {
    role: String, // "off" | "host" | "client"
    spectator: bool,
    connected: bool,
    local_addr: String,
    lan_code: String,
    online_addr: String,
    online_code: String,
    upnp_status: String,
    peer_addr: String,
    remote_pad: NetPad,
    pending_state: Option<Vec<u8>>,
    need_sync: bool,
    frames: u64,
    writer: Option<TcpStream>,
    chat_inbox: Vec<ChatLine>,
    gen_id: u64,
}

impl Default for Session {
    fn default() -> Self {
        Self {
            role: "off".into(),
            spectator: false,
            connected: false,
            local_addr: String::new(),
            lan_code: String::new(),
            online_addr: String::new(),
            online_code: String::new(),
            upnp_status: "idle".into(),
            peer_addr: String::new(),
            remote_pad: NetPad::default(),
            pending_state: None,
            need_sync: false,
            frames: 0,
            writer: None,
            chat_inbox: Vec::new(),
            gen_id: 0,
        }
    }
}

fn state() -> &'static Arc<Mutex<Session>> {
    static S: OnceLock<Arc<Mutex<Session>>> = OnceLock::new();
    S.get_or_init(|| Arc::new(Mutex::new(Session::default())))
}

/* ---------- Compact Shareable Room Codes (OMN-XXXX-XXXX) ---------- */
fn code_checksum(bytes: &[u8]) -> u8 {
    let mut c = 0xA5u8;
    for &b in bytes {
        c = c.rotate_left(3) ^ b.wrapping_mul(31);
    }
    c
}

fn base32_encode(bytes: &[u8]) -> String {
    let mut out = String::new();
    let mut acc: u32 = 0;
    let mut bits: i32 = 0;
    for &b in bytes {
        acc = (acc << 8) | (b as u32);
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            out.push(CODE_ALPHABET[((acc >> bits) & 0x1F) as usize] as char);
        }
    }
    if bits > 0 {
        out.push(CODE_ALPHABET[((acc << (5 - bits)) & 0x1F) as usize] as char);
    }
    out
}

fn base32_decode(s: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut acc: u32 = 0;
    let mut bits: i32 = 0;
    for ch in s.bytes() {
        let up = ch.to_ascii_uppercase();
        let norm = match up {
            b'O' => b'0',
            b'I' | b'L' => b'1',
            _ => up,
        };
        let Some(pos) = CODE_ALPHABET.iter().position(|&c| c == norm) else {
            return Err(format!("invalid room code character '{}'", ch as char));
        };
        acc = (acc << 5) | (pos as u32);
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push(((acc >> bits) & 0xFF) as u8);
        }
    }
    Ok(out)
}

pub fn encode_room_code(ip: Ipv4Addr, port: u16) -> String {
    let oct = ip.octets();
    if port == DEFAULT_PORT {
        // 5 bytes (40 bits -> exact 8 chars): OMN-XXXX-XXXX
        let mut raw = [0u8; 5];
        raw[0..4].copy_from_slice(&oct);
        raw[4] = code_checksum(&oct);
        let enc = base32_encode(&raw);
        format!("OMN-{}-{}", &enc[0..4], &enc[4..8])
    } else {
        // 7 bytes (56 bits -> 12 chars): OMN-XXXX-XXXX-XXXX
        let mut raw = [0u8; 7];
        raw[0..4].copy_from_slice(&oct);
        raw[4..6].copy_from_slice(&port.to_be_bytes());
        raw[6] = code_checksum(&raw[0..6]);
        let enc = base32_encode(&raw);
        format!("OMN-{}-{}-{}", &enc[0..4], &enc[4..8], &enc[8..12])
    }
}

pub fn decode_room_code(code: &str) -> Result<String, String> {
    let clean: String = code
        .trim()
        .to_uppercase()
        .strip_prefix("OMN")
        .unwrap_or(code.trim())
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    if clean.len() == 8 {
        let raw = base32_decode(&clean)?;
        if raw.len() < 5 || code_checksum(&raw[0..4]) != raw[4] {
            return Err("invalid or mistyped Room Code".into());
        }
        let ip = Ipv4Addr::new(raw[0], raw[1], raw[2], raw[3]);
        Ok(format!("{ip}:{DEFAULT_PORT}"))
    } else if clean.len() == 12 {
        let raw = base32_decode(&clean)?;
        if raw.len() < 7 || code_checksum(&raw[0..6]) != raw[6] {
            return Err("invalid or mistyped Room Code".into());
        }
        let ip = Ipv4Addr::new(raw[0], raw[1], raw[2], raw[3]);
        let port = u16::from_be_bytes([raw[4], raw[5]]);
        Ok(format!("{ip}:{port}"))
    } else {
        Err("Room Code must look like OMN-XXXX-XXXX".into())
    }
}

/* ---------- Pure-Rust UPnP IGD Automatic Port Forwarding ---------- */
fn extract_xml_tag(xml: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = xml.find(&open)? + open.len();
    let end = xml[start..].find(&close)? + start;
    Some(xml[start..end].trim().to_string())
}

fn try_upnp_forward(lan_ip: &str, port: u16) -> Result<String, String> {
    let sock = UdpSocket::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
    sock.set_read_timeout(Some(Duration::from_millis(1600))).ok();

    let mut location = None;
    for st in [
        "urn:schemas-upnp-org:device:InternetGatewayDevice:1",
        "urn:schemas-upnp-org:service:WANIPConnection:1",
        "urn:schemas-upnp-org:service:WANPPPConnection:1",
    ] {
        let req = format!(
            "M-SEARCH * HTTP/1.1\r\nHOST: 239.255.255.250:1900\r\nMAN: \"ssdp:discover\"\r\nMX: 1\r\nST: {st}\r\n\r\n"
        );
        let _ = sock.send_to(req.as_bytes(), "239.255.255.250:1900");
        let mut buf = [0u8; 2048];
        if let Ok((n, _)) = sock.recv_from(&mut buf) {
            let txt = String::from_utf8_lossy(&buf[..n]);
            for line in txt.lines() {
                if line.to_ascii_lowercase().starts_with("location:") {
                    location = Some(line[9..].trim().to_string());
                    break;
                }
            }
        }
        if location.is_some() { break; }
    }

    let loc = location.ok_or_else(|| "no UPnP router found (LAN mode ready)".to_string())?;
    let desc = ureq::get(&loc)
        .timeout(Duration::from_secs(3))
        .call()
        .map_err(|e| format!("IGD fetch failed: {e}"))?
        .into_string()
        .map_err(|e| e.to_string())?;

    // Locate WANIPConnection or WANPPPConnection service block
    let service_type = if desc.contains("WANIPConnection:1") {
        "urn:schemas-upnp-org:service:WANIPConnection:1"
    } else if desc.contains("WANIPConnection:2") {
        "urn:schemas-upnp-org:service:WANIPConnection:2"
    } else if desc.contains("WANPPPConnection:1") {
        "urn:schemas-upnp-org:service:WANPPPConnection:1"
    } else {
        return Err("UPnP router does not expose WANIPConnection".into());
    };

    let svc_pos = desc.find(service_type).ok_or_else(|| "service not found".to_string())?;
    let after = &desc[svc_pos..];
    let ctrl_rel = extract_xml_tag(after, "controlURL").ok_or_else(|| "missing controlURL".to_string())?;

    let ctrl_url = if ctrl_rel.starts_with("http://") || ctrl_rel.starts_with("https://") {
        ctrl_rel
    } else {
        // Extract scheme://host:port from loc
        let rest = loc.strip_prefix("http://").unwrap_or(&loc);
        let base = rest.split('/').next().unwrap_or(rest);
        let slash = if ctrl_rel.starts_with('/') { "" } else { "/" };
        format!("http://{base}{slash}{ctrl_rel}")
    };

    // Send AddPortMapping SOAP request
    let soap_add = format!(
        "<?xml version=\"1.0\"?>\
         <s:Envelope xmlns:s=\"http://schemas.xmlsoap.org/soap/envelope/\" s:encodingStyle=\"http://schemas.xmlsoap.org/soap/encoding/\">\
         <s:Body><u:AddPortMapping xmlns:u=\"{service_type}\">\
         <NewRemoteHost></NewRemoteHost>\
         <NewExternalPort>{port}</NewExternalPort>\
         <NewProtocol>TCP</NewProtocol>\
         <NewInternalPort>{port}</NewInternalPort>\
         <NewInternalClient>{lan_ip}</NewInternalClient>\
         <NewEnabled>1</NewEnabled>\
         <NewPortMappingDescription>Omnis Netplay</NewPortMappingDescription>\
         <NewLeaseDuration>7200</NewLeaseDuration>\
         </u:AddPortMapping></s:Body></s:Envelope>"
    );
    ureq::post(&ctrl_url)
        .set("Content-Type", "text/xml; charset=\"utf-8\"")
        .set("SOAPACTION", &format!("\"{service_type}#AddPortMapping\""))
        .timeout(Duration::from_secs(3))
        .send_string(&soap_add)
        .map_err(|e| format!("UPnP AddPortMapping rejected: {e}"))?;

    // Query External IP from router (fallback to ipify)
    let soap_ip = format!(
        "<?xml version=\"1.0\"?>\
         <s:Envelope xmlns:s=\"http://schemas.xmlsoap.org/soap/envelope/\" s:encodingStyle=\"http://schemas.xmlsoap.org/soap/encoding/\">\
         <s:Body><u:GetExternalIPAddress xmlns:u=\"{service_type}\"></u:GetExternalIPAddress></s:Body></s:Envelope>"
    );
    if let Ok(r) = ureq::post(&ctrl_url)
        .set("Content-Type", "text/xml; charset=\"utf-8\"")
        .set("SOAPACTION", &format!("\"{service_type}#GetExternalIPAddress\""))
        .timeout(Duration::from_secs(3))
        .send_string(&soap_ip)
    {
        if let Ok(body) = r.into_string() {
            if let Some(ip) = extract_xml_tag(&body, "NewExternalIPAddress") {
                if ip.parse::<Ipv4Addr>().is_ok() {
                    return Ok(ip);
                }
            }
        }
    }

    if let Ok(r) = ureq::get("https://api.ipify.org").timeout(Duration::from_secs(3)).call() {
        if let Ok(ip) = r.into_string() {
            let trimmed = ip.trim().to_string();
            if trimmed.parse::<Ipv4Addr>().is_ok() {
                return Ok(trimmed);
            }
        }
    }

    Err("UPnP mapped port but could not detect public IP".into())
}

pub fn detect_lan_ip() -> String {
    if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
        if sock.connect("8.8.8.8:80").is_ok() {
            if let Ok(addr) = sock.local_addr() {
                return addr.ip().to_string();
            }
        }
    }
    "127.0.0.1".to_string()
}

fn write_packet(stream: &mut TcpStream, msg_type: u8, payload: &[u8]) -> std::io::Result<()> {
    let mut hdr = [0u8; 5];
    hdr[0] = msg_type;
    hdr[1..5].copy_from_slice(&(payload.len() as u32).to_le_bytes());
    stream.write_all(&hdr)?;
    if !payload.is_empty() {
        stream.write_all(payload)?;
    }
    Ok(())
}

fn spawn_reader(mut stream: TcpStream, gen_id: u64) {
    let _ = stream.set_nodelay(true);
    let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));
    let st = Arc::clone(state());
    thread::Builder::new()
        .name("omnis-netplay-rx".into())
        .spawn(move || {
            let mut hdr = [0u8; 5];
            loop {
                {
                    let g = st.lock().unwrap();
                    if g.gen_id != gen_id || g.role == "off" {
                        break;
                    }
                }
                match stream.read_exact(&mut hdr) {
                    Ok(()) => {
                        let mtype = hdr[0];
                        let len = u32::from_le_bytes([hdr[1], hdr[2], hdr[3], hdr[4]]) as usize;
                        if len > 24 * 1024 * 1024 {
                            break;
                        }
                        let mut buf = vec![0u8; len];
                        if len > 0 && stream.read_exact(&mut buf).is_err() {
                            break;
                        }
                        let mut g = st.lock().unwrap();
                        if g.gen_id != gen_id { break; }
                        match mtype {
                            MSG_INPUT => {
                                if let Some(pad) = NetPad::decode(&buf) {
                                    g.remote_pad = pad;
                                    g.frames += 1;
                                }
                            }
                            MSG_STATE => {
                                if !buf.is_empty() {
                                    g.pending_state = Some(buf);
                                }
                            }
                            MSG_CHAT => {
                                if let Ok(txt) = String::from_utf8(buf) {
                                    let trimmed = txt.trim().chars().take(240).collect::<String>();
                                    if !trimmed.is_empty() {
                                        let from = if g.role == "host" { "Peer" } else { "Host" };
                                        g.chat_inbox.push(ChatLine {
                                            from: from.to_string(),
                                            text: trimmed,
                                        });
                                        if g.chat_inbox.len() > 40 {
                                            g.chat_inbox.remove(0);
                                        }
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock || e.kind() == std::io::ErrorKind::TimedOut => {
                        continue;
                    }
                    Err(_) => {
                        let mut g = st.lock().unwrap();
                        if g.gen_id == gen_id {
                            g.connected = false;
                            g.writer = None;
                            g.peer_addr.clear();
                        }
                        break;
                    }
                }
            }
        })
        .ok();
}

pub fn host(port: u16) -> Result<serde_json::Value, String> {
    disconnect();
    let bind_port = if port == 0 { DEFAULT_PORT } else { port };
    let listener = TcpListener::bind(("0.0.0.0", bind_port))
        .map_err(|e| format!("failed to bind port {bind_port}: {e}"))?;
    let actual_port = listener.local_addr().map(|a| a.port()).unwrap_or(bind_port);
    let _ = listener.set_nonblocking(true);
    let lan_ip = detect_lan_ip();
    let local_addr = format!("{lan_ip}:{actual_port}");
    let lan_code = lan_ip
        .parse::<Ipv4Addr>()
        .map(|ip| encode_room_code(ip, actual_port))
        .unwrap_or_default();

    let gen_id = {
        let mut g = state().lock().unwrap();
        g.gen_id += 1;
        g.role = "host".into();
        g.spectator = false;
        g.connected = false;
        g.local_addr = local_addr.clone();
        g.lan_code = lan_code.clone();
        g.online_addr.clear();
        g.online_code.clear();
        g.upnp_status = "mapping".into();
        g.peer_addr.clear();
        g.remote_pad = NetPad::default();
        g.pending_state = None;
        g.need_sync = false;
        g.frames = 0;
        g.writer = None;
        g.chat_inbox.clear();
        g.gen_id
    };

    // Background UPnP automatic port forwarding (never blocks host startup!)
    {
        let st = Arc::clone(state());
        let lan_clone = lan_ip.clone();
        thread::Builder::new()
            .name("omnis-netplay-upnp".into())
            .spawn(move || {
                match try_upnp_forward(&lan_clone, actual_port) {
                    Ok(pub_ip) => {
                        let code = pub_ip
                            .parse::<Ipv4Addr>()
                            .map(|ip| encode_room_code(ip, actual_port))
                            .unwrap_or_default();
                        let mut g = st.lock().unwrap();
                        if g.gen_id == gen_id && g.role == "host" {
                            g.online_addr = format!("{pub_ip}:{actual_port}");
                            g.online_code = code;
                            g.upnp_status = "ready".into();
                        }
                    }
                    Err(msg) => {
                        let mut g = st.lock().unwrap();
                        if g.gen_id == gen_id && g.role == "host" {
                            g.upnp_status = msg;
                        }
                    }
                }
            })
            .ok();
    }

    let st = Arc::clone(state());
    thread::Builder::new()
        .name("omnis-netplay-accept".into())
        .spawn(move || loop {
            {
                let g = st.lock().unwrap();
                if g.gen_id != gen_id || g.role != "host" {
                    break;
                }
            }
            match listener.accept() {
                Ok((stream, addr)) => {
                    let _ = stream.set_nonblocking(false);
                    let _ = stream.set_nodelay(true);
                    let _ = stream.set_write_timeout(Some(Duration::from_millis(250)));
                    if let Ok(reader) = stream.try_clone() {
                        {
                            let mut g = st.lock().unwrap();
                            if g.gen_id != gen_id { break; }
                            g.connected = true;
                            g.peer_addr = addr.to_string();
                            g.writer = Some(stream);
                            g.need_sync = true;
                        }
                        spawn_reader(reader, gen_id);
                    }
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(80));
                }
                Err(_) => break,
            }
        })
        .ok();

    Ok(serde_json::json!({
        "ok": true,
        "role": "host",
        "local_addr": local_addr,
        "lan_code": lan_code,
        "port": actual_port,
        "upnp_status": "mapping",
    }))
}

pub fn join_with_mode(addr_or_code: &str, spectator: bool) -> Result<serde_json::Value, String> {
    disconnect();
    let trimmed = addr_or_code.trim();
    if trimmed.is_empty() {
        return Err("enter a Room Code (OMN-XXXX-XXXX) or host IP:port".into());
    }
    let resolved = if trimmed.to_uppercase().starts_with("OMN-") || trimmed.to_uppercase().starts_with("OMN") {
        decode_room_code(trimmed)?
    } else if trimmed.contains(':') {
        trimmed.to_string()
    } else {
        format!("{trimmed}:{DEFAULT_PORT}")
    };

    let sock_addr: std::net::SocketAddr = resolved
        .parse()
        .map_err(|_| format!("invalid host address '{resolved}' — use Room Code or IP:PORT"))?;
    let stream = TcpStream::connect_timeout(&sock_addr, Duration::from_secs(4))
        .map_err(|e| format!("could not connect to {resolved}: {e}"))?;
    let _ = stream.set_nodelay(true);
    let _ = stream.set_write_timeout(Some(Duration::from_millis(250)));
    let reader = stream.try_clone().map_err(|e| e.to_string())?;

    let gen_id = {
        let mut g = state().lock().unwrap();
        g.gen_id += 1;
        g.role = "client".into();
        g.spectator = spectator;
        g.connected = true;
        g.local_addr = format!("{}:0", detect_lan_ip());
        g.peer_addr = resolved.clone();
        g.remote_pad = NetPad::default();
        g.pending_state = None;
        g.need_sync = false;
        g.frames = 0;
        g.writer = Some(stream);
        g.chat_inbox.clear();
        g.gen_id
    };
    spawn_reader(reader, gen_id);

    Ok(serde_json::json!({
        "ok": true,
        "role": "client",
        "spectator": spectator,
        "peer_addr": resolved,
    }))
}

#[allow(dead_code)]
pub fn join(addr: &str) -> Result<serde_json::Value, String> {
    join_with_mode(addr, false)
}

pub fn disconnect() {
    let mut g = state().lock().unwrap();
    g.gen_id += 1;
    g.role = "off".into();
    g.spectator = false;
    g.connected = false;
    g.peer_addr.clear();
    g.local_addr.clear();
    g.lan_code.clear();
    g.online_addr.clear();
    g.online_code.clear();
    g.upnp_status = "idle".into();
    g.remote_pad = NetPad::default();
    g.pending_state = None;
    g.need_sync = false;
    g.writer = None;
    g.chat_inbox.clear();
}

pub fn request_sync() -> bool {
    let mut g = state().lock().unwrap();
    if g.role == "host" && g.connected {
        g.need_sync = true;
        true
    } else {
        false
    }
}

pub fn send_chat(text: &str) -> Result<(), String> {
    let clean = text.trim();
    if clean.is_empty() { return Ok(()); }
    let mut g = state().lock().unwrap();
    if !g.connected {
        return Err("not connected to a Netplay peer".into());
    }
    if let Some(ref mut w) = g.writer {
        write_packet(w, MSG_CHAT, clean.as_bytes()).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn poll_chat() -> Vec<ChatLine> {
    let mut g = state().lock().unwrap();
    std::mem::take(&mut g.chat_inbox)
}

pub fn status() -> serde_json::Value {
    let g = state().lock().unwrap();
    serde_json::json!({
        "role": g.role,
        "spectator": g.spectator,
        "connected": g.connected,
        "local_addr": g.local_addr,
        "lan_code": g.lan_code,
        "online_addr": g.online_addr,
        "online_code": g.online_code,
        "upnp_status": g.upnp_status,
        "peer_addr": g.peer_addr,
        "frames": g.frames,
    })
}

pub struct StepNetHook {
    pub active: bool,
    #[allow(dead_code)]
    pub is_client: bool,
    pub p1_override: Option<NetPad>,
    pub p2_pad: NetPad,
    pub incoming_state: Option<Vec<u8>>,
    pub should_push_state: bool,
}

pub fn on_frame_step(local: NetPad) -> StepNetHook {
    let mut g = state().lock().unwrap();
    if g.role == "off" || !g.connected {
        return StepNetHook {
            active: false,
            is_client: false,
            p1_override: None,
            p2_pad: NetPad::default(),
            incoming_state: None,
            should_push_state: false,
        };
    }

    let send_pad = if g.spectator { NetPad::default() } else { local };
    let encoded = send_pad.encode();
    if let Some(ref mut w) = g.writer {
        if write_packet(w, MSG_INPUT, &encoded).is_err() {
            g.connected = false;
            g.writer = None;
        }
    }

    let is_client = g.role == "client";
    let should_push = g.role == "host" && g.need_sync;
    if should_push {
        g.need_sync = false;
    }
    let incoming_state = g.pending_state.take();

    if is_client {
        StepNetHook {
            active: true,
            is_client: true,
            p1_override: Some(g.remote_pad),
            p2_pad: send_pad,
            incoming_state,
            should_push_state: false,
        }
    } else {
        StepNetHook {
            active: true,
            is_client: false,
            p1_override: None,
            p2_pad: g.remote_pad,
            incoming_state: None,
            should_push_state: should_push,
        }
    }
}

pub fn send_state_snapshot(bytes: &[u8]) {
    if bytes.is_empty() { return; }
    let mut g = state().lock().unwrap();
    if g.role == "host" && g.connected {
        if let Some(ref mut w) = g.writer {
            if write_packet(w, MSG_STATE, bytes).is_err() {
                g.connected = false;
                g.writer = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn room_code_roundtrip_default_and_custom_port() {
        let c1 = encode_room_code(Ipv4Addr::new(192, 168, 1, 42), DEFAULT_PORT);
        assert!(c1.starts_with("OMN-"));
        assert_eq!(c1.len(), 13); // OMN-XXXX-XXXX
        assert_eq!(decode_room_code(&c1).unwrap(), "192.168.1.42:55435");
        assert_eq!(decode_room_code(&c1.to_lowercase()).unwrap(), "192.168.1.42:55435");

        let c2 = encode_room_code(Ipv4Addr::new(73, 14, 200, 9), 61234);
        assert_eq!(decode_room_code(&c2).unwrap(), "73.14.200.9:61234");
        assert!(decode_room_code("OMN-AAAA-BBBB").is_err());
    }

    #[test]
    fn loopback_host_client_exchanges_inputs_state_and_chat() {
        let h = host(0).expect("host bind");
        let port = h["port"].as_u64().unwrap() as u16;
        let code = encode_room_code(Ipv4Addr::new(127, 0, 0, 1), port);
        assert_eq!(decode_room_code(&code).unwrap(), format!("127.0.0.1:{port}"));

        let mut client = TcpStream::connect(format!("127.0.0.1:{port}")).expect("client connect");
        client.set_nodelay(true).unwrap();

        for _ in 0..30 {
            if status()["connected"].as_bool().unwrap_or(false) { break; }
            thread::sleep(Duration::from_millis(25));
        }
        assert!(status()["connected"].as_bool().unwrap_or(false), "host did not accept client");

        let p2 = NetPad { buttons: (1 << 4) | (1 << 12), lx: 1234, ly: -5678, rx: 0, ry: 0 };
        write_packet(&mut client, MSG_INPUT, &p2.encode()).expect("send p2 input");
        write_packet(&mut client, MSG_CHAT, b"GG let's go!").expect("send chat");
        thread::sleep(Duration::from_millis(80));

        let hook = on_frame_step(NetPad { buttons: 1 << 0, ..Default::default() });
        assert!(hook.active && !hook.is_client);
        assert_eq!(hook.p2_pad.buttons, p2.buttons);
        assert_eq!(hook.p2_pad.lx, 1234);
        assert!(hook.should_push_state);

        let chats = poll_chat();
        assert_eq!(chats.len(), 1);
        assert_eq!(chats[0].text, "GG let's go!");

        let fake_state = b"OMNIS_STATE_V30_OK";
        send_state_snapshot(fake_state);
        client.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        let mut got_input = false;
        let mut got_state = false;
        for _ in 0..2 {
            let mut hdr = [0u8; 5];
            client.read_exact(&mut hdr).expect("read hdr");
            let len = u32::from_le_bytes([hdr[1], hdr[2], hdr[3], hdr[4]]) as usize;
            let mut body = vec![0u8; len];
            client.read_exact(&mut body).expect("read body");
            if hdr[0] == MSG_INPUT {
                let p1 = NetPad::decode(&body).unwrap();
                assert_eq!(p1.buttons, 1 << 0);
                got_input = true;
            } else if hdr[0] == MSG_STATE {
                assert_eq!(body.as_slice(), fake_state);
                got_state = true;
            }
        }
        assert!(got_input && got_state);
        disconnect();
    }
}
