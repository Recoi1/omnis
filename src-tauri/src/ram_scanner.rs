use std::sync::{Mutex, OnceLock};

struct ScanState {
    base: u32,
    candidates: Vec<(u32, u8)>,
    prev_grid: Vec<u8>,
}

fn state() -> &'static Mutex<ScanState> {
    static S: OnceLock<Mutex<ScanState>> = OnceLock::new();
    S.get_or_init(|| {
        Mutex::new(ScanState {
            base: 0,
            candidates: Vec::new(),
            prev_grid: Vec::new(),
        })
    })
}

fn format_matches(base: u32, ram_size: usize, list: &[(u32, u8)], prevs: Option<&[u8]>) -> serde_json::Value {
    let total = list.len();
    let matches: Vec<serde_json::Value> = list
        .iter()
        .take(80)
        .enumerate()
        .map(|(i, &(off, val))| {
            let addr = base.wrapping_add(off);
            let prev = prevs.and_then(|p| p.get(i).copied()).unwrap_or(val);
            serde_json::json!({
                "offset": off,
                "addr": addr,
                "hex": format!("{addr:06X}"),
                "val": val,
                "prev": prev,
            })
        })
        .collect();
    serde_json::json!({
        "ok": true,
        "count": total,
        "base": base,
        "ram_size": ram_size,
        "matches": matches,
    })
}

pub fn scan_first(mode: &str, value: Option<u8>) -> Result<serde_json::Value, String> {
    let (base, ram) = crate::native_core::ram_dump()?;
    if ram.is_empty() {
        return Err("Active core does not expose scannable RAM".into());
    }
    let mut cands: Vec<(u32, u8)> = Vec::new();
    if mode == "any" {
        let cap = ram.len().min(512 * 1024);
        cands.reserve(cap);
        for (i, &b) in ram[..cap].iter().enumerate() {
            cands.push((i as u32, b));
        }
    } else {
        let target = value.ok_or_else(|| "enter a byte value (0-255)".to_string())?;
        for (i, &b) in ram.iter().enumerate() {
            if b == target {
                cands.push((i as u32, b));
            }
        }
    }
    let res = format_matches(base, ram.len(), &cands, None);
    let mut st = state().lock().unwrap();
    st.base = base;
    st.candidates = cands;
    Ok(res)
}

pub fn scan_next(mode: &str, value: Option<u8>) -> Result<serde_json::Value, String> {
    let (base, ram) = crate::native_core::ram_dump()?;
    if ram.is_empty() {
        return Err("Active core does not expose scannable RAM".into());
    }
    let mut st = state().lock().unwrap();
    if st.candidates.is_empty() {
        drop(st);
        return scan_first(if value.is_some() { "exact" } else { "any" }, value);
    }
    let mut next: Vec<(u32, u8)> = Vec::new();
    let mut prevs: Vec<u8> = Vec::new();
    for &(off, old_v) in &st.candidates {
        let idx = off as usize;
        if idx >= ram.len() { continue; }
        let cur = ram[idx];
        let keep = match mode {
            "exact" => value.map(|v| cur == v).unwrap_or(false),
            "changed" => cur != old_v,
            "unchanged" => cur == old_v,
            "increased" => cur > old_v,
            "decreased" => cur < old_v,
            _ => value.map(|v| cur == v).unwrap_or(cur != old_v),
        };
        if keep {
            if prevs.len() < 80 { prevs.push(old_v); }
            next.push((off, cur));
        }
    }
    st.base = base;
    st.candidates = next;
    Ok(format_matches(base, ram.len(), &st.candidates, Some(&prevs)))
}

pub fn reset_scan() {
    let mut st = state().lock().unwrap();
    st.candidates.clear();
    st.prev_grid.clear();
}

pub fn poke(offset: u32, val: u8) -> Result<(), String> {
    crate::native_core::ram_write(offset, val)
}

pub fn heatmap_packet() -> Result<Vec<u8>, String> {
    const CELLS: usize = 4096; // 64 x 64 matrix
    let (base, ram) = crate::native_core::ram_dump()?;
    if ram.is_empty() {
        return Err("no RAM available".into());
    }
    let stride = ((ram.len() + CELLS - 1) / CELLS).max(1);
    let mut cur_vals = vec![0u8; CELLS];
    for c in 0..CELLS {
        let start = c * stride;
        if start >= ram.len() { break; }
        cur_vals[c] = ram[start];
    }

    let mut st = state().lock().unwrap();
    let mut heat = vec![0u8; CELLS];
    if st.prev_grid.len() == CELLS {
        for c in 0..CELLS {
            let start = c * stride;
            if start >= ram.len() { break; }
            let diff = cur_vals[c].abs_diff(st.prev_grid[c]);
            if diff > 0 {
                heat[c] = diff.saturating_mul(4).max(180);
            }
        }
    }
    st.prev_grid = cur_vals.clone();

    let mut out = Vec::with_capacity(16 + CELLS * 2);
    out.extend_from_slice(&base.to_le_bytes());
    out.extend_from_slice(&(ram.len() as u32).to_le_bytes());
    out.extend_from_slice(&(stride as u32).to_le_bytes());
    out.extend_from_slice(&(CELLS as u32).to_le_bytes());
    out.extend_from_slice(&heat);
    out.extend_from_slice(&cur_vals);
    Ok(out)
}
