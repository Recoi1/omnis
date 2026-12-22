use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::Duration;

const MSG_INPUT: u8 = 1;
const MSG_STATE: u8 = 2;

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

struct Session {
    role: String, // "off" | "host" | "client"
    connected: bool,
    local_addr: String,
    peer_addr: String,
    remote_pad: NetPad,
    pending_state: Option<Vec<u8>>,
    need_sync: bool,
    frames: u64,
    writer: Option<TcpStream>,
    gen_id: u64,
}

impl Default for Session {
    fn default() -> Self {
        Self {
            role: "off".into(),
            connected: false,
            local_addr: String::new(),
            peer_addr: String::new(),
            remote_pad: NetPad::default(),
            pending_state: None,
            need_sync: false,
            frames: 0,
            writer: None,
            gen_id: 0,
        }
    }
}

fn state() -> &'static Arc<Mutex<Session>> {
    static S: OnceLock<Arc<Mutex<Session>>> = OnceLock::new();
    S.get_or_init(|| Arc::new(Mutex::new(Session::default())))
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
    let bind_port = if port == 0 { 55435 } else { port };
    let listener = TcpListener::bind(("0.0.0.0", bind_port))
        .map_err(|e| format!("failed to bind port {bind_port}: {e}"))?;
    let actual_port = listener.local_addr().map(|a| a.port()).unwrap_or(bind_port);
    let _ = listener.set_nonblocking(true);
    let lan_ip = detect_lan_ip();
    let local_addr = format!("{lan_ip}:{actual_port}");

    let gen_id = {
        let mut g = state().lock().unwrap();
        g.gen_id += 1;
        g.role = "host".into();
        g.connected = false;
        g.local_addr = local_addr.clone();
        g.peer_addr.clear();
        g.remote_pad = NetPad::default();
        g.pending_state = None;
        g.need_sync = false;
        g.frames = 0;
        g.writer = None;
        g.gen_id
    };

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
        "port": actual_port,
    }))
}

pub fn join(addr: &str) -> Result<serde_json::Value, String> {
    disconnect();
    let trimmed = addr.trim();
    if trimmed.is_empty() {
        return Err("enter host IP:port (e.g. 192.168.1.10:55435)".into());
    }
    let full = if trimmed.contains(':') { trimmed.to_string() } else { format!("{trimmed}:55435") };
    let sock_addr: std::net::SocketAddr = full
        .parse()
        .map_err(|_| format!("invalid host address '{full}' — use IP:PORT"))?;
    let stream = TcpStream::connect_timeout(&sock_addr, Duration::from_secs(4))
        .map_err(|e| format!("could not connect to {full}: {e}"))?;
    let _ = stream.set_nodelay(true);
    let _ = stream.set_write_timeout(Some(Duration::from_millis(250)));
    let reader = stream.try_clone().map_err(|e| e.to_string())?;

    let gen_id = {
        let mut g = state().lock().unwrap();
        g.gen_id += 1;
        g.role = "client".into();
        g.connected = true;
        g.local_addr = format!("{}:0", detect_lan_ip());
        g.peer_addr = full.clone();
        g.remote_pad = NetPad::default();
        g.pending_state = None;
        g.need_sync = false;
        g.frames = 0;
        g.writer = Some(stream);
        g.gen_id
    };
    spawn_reader(reader, gen_id);

    Ok(serde_json::json!({
        "ok": true,
        "role": "client",
        "peer_addr": full,
    }))
}

pub fn disconnect() {
    let mut g = state().lock().unwrap();
    g.gen_id += 1;
    g.role = "off".into();
    g.connected = false;
    g.peer_addr.clear();
    g.local_addr.clear();
    g.remote_pad = NetPad::default();
    g.pending_state = None;
    g.need_sync = false;
    g.writer = None;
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

pub fn status() -> serde_json::Value {
    let g = state().lock().unwrap();
    serde_json::json!({
        "role": g.role,
        "connected": g.connected,
        "local_addr": g.local_addr,
        "peer_addr": g.peer_addr,
        "frames": g.frames,
    })
}

pub struct StepNetHook {
    pub active: bool,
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

    let encoded = local.encode();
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
            p2_pad: local,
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
    fn loopback_host_client_exchanges_inputs_and_state() {
        let h = host(0).expect("host bind");
        let port = h["port"].as_u64().unwrap() as u16;
        let addr = format!("127.0.0.1:{port}");
        let mut client = TcpStream::connect(&addr).expect("client connect");
        client.set_nodelay(true).unwrap();

        // Wait for host accept
        for _ in 0..30 {
            if status()["connected"].as_bool().unwrap_or(false) { break; }
            thread::sleep(Duration::from_millis(25));
        }
        assert!(status()["connected"].as_bool().unwrap_or(false), "host did not accept client");

        // Client sends P2 input (Start + A = bits 4 & 12)
        let p2 = NetPad { buttons: (1 << 4) | (1 << 12), lx: 1234, ly: -5678, rx: 0, ry: 0 };
        write_packet(&mut client, MSG_INPUT, &p2.encode()).expect("send p2 input");
        thread::sleep(Duration::from_millis(60));

        // Host steps frame, receives P2 input & requests initial state push
        let hook = on_frame_step(NetPad { buttons: 1 << 0, ..Default::default() });
        assert!(hook.active && !hook.is_client);
        assert_eq!(hook.p2_pad.buttons, p2.buttons);
        assert_eq!(hook.p2_pad.lx, 1234);
        assert!(hook.should_push_state);

        // Host sends state snapshot; client reads both Host's input packet and state packet
        let fake_state = b"OMNIS_STATE_V14_OK";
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
