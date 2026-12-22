use std::fs;
use std::path::{Path, PathBuf};

use crate::rom_hash::crc32_bytes;

fn read_bps_varint(data: &[u8], pos: &mut usize) -> Result<usize, String> {
    let mut out: usize = 0;
    let mut shift: usize = 1;
    loop {
        if *pos >= data.len() {
            return Err("unexpected EOF in varint".into());
        }
        let x = data[*pos] as usize;
        *pos += 1;
        out = out.checked_add((x & 0x7F).checked_mul(shift).ok_or("varint overflow")?).ok_or("varint overflow")?;
        if (x & 0x80) != 0 {
            return Ok(out);
        }
        shift = shift.checked_shl(7).ok_or("varint shift overflow")?;
        out = out.checked_add(shift).ok_or("varint overflow")?;
    }
}

pub fn apply_ips(rom: &[u8], patch: &[u8]) -> Result<Vec<u8>, String> {
    if patch.len() < 8 || &patch[0..5] != b"PATCH" {
        return Err("invalid IPS header (missing PATCH)".into());
    }
    let mut out = rom.to_vec();
    let mut pos = 5usize;
    while pos + 3 <= patch.len() {
        if &patch[pos..pos + 3] == b"EOF" {
            pos += 3;
            if pos + 3 == patch.len() {
                let trunc = ((patch[pos] as usize) << 16)
                    | ((patch[pos + 1] as usize) << 8)
                    | (patch[pos + 2] as usize);
                if trunc < out.len() {
                    out.truncate(trunc);
                }
            }
            return Ok(out);
        }
        if pos + 5 > patch.len() {
            return Err("truncated IPS record".into());
        }
        let offset = ((patch[pos] as usize) << 16)
            | ((patch[pos + 1] as usize) << 8)
            | (patch[pos + 2] as usize);
        let size = ((patch[pos + 3] as usize) << 8) | (patch[pos + 4] as usize);
        pos += 5;
        if size == 0 {
            if pos + 3 > patch.len() {
                return Err("truncated IPS RLE record".into());
            }
            let rle_len = ((patch[pos] as usize) << 8) | (patch[pos + 1] as usize);
            let val = patch[pos + 2];
            pos += 3;
            let end = offset.checked_add(rle_len).ok_or("IPS offset overflow")?;
            if end > out.len() {
                out.resize(end, 0);
            }
            for b in &mut out[offset..end] {
                *b = val;
            }
        } else {
            if pos + size > patch.len() {
                return Err("truncated IPS data payload".into());
            }
            let end = offset.checked_add(size).ok_or("IPS offset overflow")?;
            if end > out.len() {
                out.resize(end, 0);
            }
            out[offset..end].copy_from_slice(&patch[pos..pos + size]);
            pos += size;
        }
    }
    Ok(out)
}

pub fn apply_bps(rom: &[u8], patch: &[u8]) -> Result<Vec<u8>, String> {
    if patch.len() < 16 || &patch[0..4] != b"BPS1" {
        return Err("invalid BPS header (missing BPS1)".into());
    }
    let body_end = patch.len() - 12;
    let footer_patch_crc = u32::from_le_bytes(patch[patch.len() - 4..].try_into().unwrap());
    let actual_patch_crc = crc32_bytes(&patch[..patch.len() - 4]);
    if footer_patch_crc != actual_patch_crc {
        return Err("BPS patch checksum mismatch".into());
    }
    let mut pos = 4usize;
    let _src_size = read_bps_varint(patch, &mut pos)?;
    let dst_size = read_bps_varint(patch, &mut pos)?;
    let meta_size = read_bps_varint(patch, &mut pos)?;
    pos = pos.checked_add(meta_size).ok_or("BPS metadata overflow")?;
    if pos > body_end {
        return Err("corrupt BPS metadata".into());
    }
    if dst_size > 256 * 1024 * 1024 {
        return Err("BPS target size exceeds 256 MB safety limit".into());
    }

    let mut out = vec![0u8; dst_size];
    let mut out_off: usize = 0;
    let mut src_rel: isize = 0;
    let mut dst_rel: isize = 0;

    while pos < body_end {
        let data = read_bps_varint(patch, &mut pos)?;
        let cmd = data & 3;
        let len = (data >> 2) + 1;
        match cmd {
            0 => {
                // SourceRead
                for _ in 0..len {
                    let b = if out_off < rom.len() { rom[out_off] } else { 0 };
                    if out_off < out.len() { out[out_off] = b; }
                    out_off += 1;
                }
            }
            1 => {
                // TargetRead
                if pos + len > body_end {
                    return Err("BPS TargetRead out of bounds".into());
                }
                for _ in 0..len {
                    if out_off < out.len() { out[out_off] = patch[pos]; }
                    pos += 1;
                    out_off += 1;
                }
            }
            2 => {
                // SourceCopy
                let rel = read_bps_varint(patch, &mut pos)?;
                let delta = (rel >> 1) as isize;
                src_rel += if (rel & 1) != 0 { -delta } else { delta };
                for _ in 0..len {
                    let b = if src_rel >= 0 && (src_rel as usize) < rom.len() { rom[src_rel as usize] } else { 0 };
                    if out_off < out.len() { out[out_off] = b; }
                    src_rel += 1;
                    out_off += 1;
                }
            }
            3 => {
                // TargetCopy
                let rel = read_bps_varint(patch, &mut pos)?;
                let delta = (rel >> 1) as isize;
                dst_rel += if (rel & 1) != 0 { -delta } else { delta };
                for _ in 0..len {
                    let b = if dst_rel >= 0 && (dst_rel as usize) < out.len() { out[dst_rel as usize] } else { 0 };
                    if out_off < out.len() { out[out_off] = b; }
                    dst_rel += 1;
                    out_off += 1;
                }
            }
            _ => unreachable!(),
        }
    }

    let expected_dst_crc = u32::from_le_bytes(patch[body_end + 4..body_end + 8].try_into().unwrap());
    let actual_dst_crc = crc32_bytes(&out);
    if expected_dst_crc != actual_dst_crc {
        return Err("BPS output CRC32 mismatch (wrong base ROM revision?)".into());
    }
    Ok(out)
}

pub fn apply_ups(rom: &[u8], patch: &[u8]) -> Result<Vec<u8>, String> {
    if patch.len() < 16 || &patch[0..4] != b"UPS1" {
        return Err("invalid UPS header (missing UPS1)".into());
    }
    let body_end = patch.len() - 12;
    let mut pos = 4usize;
    let _src_size = read_bps_varint(patch, &mut pos)?;
    let dst_size = read_bps_varint(patch, &mut pos)?;
    if dst_size > 256 * 1024 * 1024 {
        return Err("UPS target size exceeds 256 MB safety limit".into());
    }
    let mut out = vec![0u8; dst_size];
    let copy_n = rom.len().min(dst_size);
    out[..copy_n].copy_from_slice(&rom[..copy_n]);

    let mut off: usize = 0;
    while pos < body_end {
        let rel = read_bps_varint(patch, &mut pos)?;
        off = off.checked_add(rel).ok_or("UPS offset overflow")?;
        loop {
            if pos >= body_end { break; }
            let xb = patch[pos];
            pos += 1;
            if xb == 0 {
                off += 1;
                break;
            }
            if off < out.len() {
                out[off] ^= xb;
            }
            off += 1;
        }
    }
    Ok(out)
}

pub fn find_sidecar_patch(rom_path: &Path) -> Option<PathBuf> {
    for ext in ["bps", "ips", "ups", "BPS", "IPS", "UPS"] {
        let cand = rom_path.with_extension(ext);
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

pub fn resolve_patched_rom(
    rom_path: &str,
    explicit_patch: Option<&str>,
    cache_dir: &Path,
) -> Result<(String, Option<String>), String> {
    let rom_p = Path::new(rom_path);
    let patch_p = explicit_patch
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .filter(|p| p.is_file())
        .or_else(|| find_sidecar_patch(rom_p));

    let Some(patch_path) = patch_p else {
        return Ok((rom_path.to_string(), None));
    };

    let patch_ext = patch_path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();
    if !matches!(patch_ext.as_str(), "ips" | "bps" | "ups") {
        return Ok((rom_path.to_string(), None));
    }

    let rom_meta = fs::metadata(rom_p).map_err(|e| e.to_string())?;
    let patch_meta = fs::metadata(&patch_path).map_err(|e| e.to_string())?;
    let key_str = format!(
        "{}|{}|{}|{}",
        rom_path,
        rom_meta.len(),
        patch_path.to_string_lossy(),
        patch_meta.len()
    );
    let key_hash = crc32_bytes(key_str.as_bytes());
    let rom_ext = rom_p.extension().and_then(|s| s.to_str()).unwrap_or("bin");
    let _ = fs::create_dir_all(cache_dir);
    let out_path = cache_dir.join(format!("patched_{key_hash:08x}.{rom_ext}"));
    let patch_name = patch_path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();

    if out_path.is_file() {
        return Ok((out_path.to_string_lossy().into_owned(), Some(patch_name)));
    }

    let rom_bytes = fs::read(rom_p).map_err(|e| format!("failed to read ROM for patching: {e}"))?;
    let patch_bytes = fs::read(&patch_path).map_err(|e| format!("failed to read patch file: {e}"))?;
    let patched = match patch_ext.as_str() {
        "ips" => apply_ips(&rom_bytes, &patch_bytes)?,
        "bps" => apply_bps(&rom_bytes, &patch_bytes)?,
        "ups" => apply_ups(&rom_bytes, &patch_bytes)?,
        _ => unreachable!(),
    };
    fs::write(&out_path, &patched).map_err(|e| format!("failed to write patched ROM cache: {e}"))?;
    Ok((out_path.to_string_lossy().into_owned(), Some(patch_name)))
}

fn encode_bps_varint(out: &mut Vec<u8>, mut v: usize) {
    loop {
        let x = (v & 0x7F) as u8;
        v >>= 7;
        if v == 0 {
            out.push(0x80 | x);
            break;
        }
        out.push(x);
        v -= 1;
    }
}

/// Pure-Rust IPS Patch Creator (Replaces Lunar IPS)
pub fn create_ips_patch(orig: &[u8], modified: &[u8]) -> Result<Vec<u8>, String> {
    if modified.len() > 0xFF_FFFE {
        return Err("IPS format supports ROMs up to 16 MB — use BPS for larger ROMs.".into());
    }
    let mut out = b"PATCH".to_vec();
    let mut i = 0usize;
    while i < modified.len() {
        let orig_b = orig.get(i).copied();
        if orig_b == Some(modified[i]) {
            i += 1;
            continue;
        }
        let start = i;
        while i < modified.len() && (i - start) < 0xFFFE {
            // Stop chunk if we see 6+ consecutive matching bytes
            let mut same = 0usize;
            while i + same < modified.len() && orig.get(i + same).copied() == Some(modified[i + same]) && same < 6 {
                same += 1;
            }
            if same >= 6 { break; }
            i += 1;
        }
        let mut offset = start;
        let mut slice = &modified[start..i];
        // Avoid IPS EOF magic 0x454F46 at offset
        if offset == 0x45_4F46 && offset > 0 {
            offset -= 1;
            slice = &modified[offset..i];
        }
        let len = slice.len();
        out.push(((offset >> 16) & 0xFF) as u8);
        out.push(((offset >> 8) & 0xFF) as u8);
        out.push((offset & 0xFF) as u8);
        out.push(((len >> 8) & 0xFF) as u8);
        out.push((len & 0xFF) as u8);
        out.extend_from_slice(slice);
    }
    out.extend_from_slice(b"EOF");
    Ok(out)
}

/// Pure-Rust BPS Patch Creator with full Source/Target/Patch CRC32 verification (Replaces Flips)
pub fn create_bps_patch(orig: &[u8], modified: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = b"BPS1".to_vec();
    encode_bps_varint(&mut out, orig.len());
    encode_bps_varint(&mut out, modified.len());
    encode_bps_varint(&mut out, 0); // metadata len = 0

    let mut pos = 0usize;
    while pos < modified.len() {
        // Count consecutive bytes identical to orig at same position (SourceRead)
        let mut eq = 0usize;
        while pos + eq < modified.len() && orig.get(pos + eq).copied() == Some(modified[pos + eq]) {
            eq += 1;
        }
        if eq > 0 {
            encode_bps_varint(&mut out, ((eq - 1) << 2) | 0);
            pos += eq;
        }
        if pos >= modified.len() { break; }
        // Count consecutive differing bytes (TargetRead)
        let diff_start = pos;
        while pos < modified.len() && orig.get(pos).copied() != Some(modified[pos]) {
            pos += 1;
        }
        let diff_len = pos - diff_start;
        if diff_len > 0 {
            encode_bps_varint(&mut out, ((diff_len - 1) << 2) | 1);
            out.extend_from_slice(&modified[diff_start..pos]);
        }
    }

    out.extend_from_slice(&crc32_bytes(orig).to_le_bytes());
    out.extend_from_slice(&crc32_bytes(modified).to_le_bytes());
    let pcrc = crc32_bytes(&out);
    out.extend_from_slice(&pcrc.to_le_bytes());
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_bps_varint(out: &mut Vec<u8>, mut v: usize) {
        loop {
            let x = (v & 0x7F) as u8;
            v >>= 7;
            if v == 0 {
                out.push(0x80 | x);
                break;
            }
            out.push(x);
            v -= 1;
        }
    }

    #[test]
    fn ips_normal_and_rle_patching() {
        let base = vec![0x10u8; 16];
        let mut ips = b"PATCH".to_vec();
        // Normal record: offset=2, size=3, bytes=[0xAA, 0xBB, 0xCC]
        ips.extend_from_slice(&[0x00, 0x00, 0x02, 0x00, 0x03, 0xAA, 0xBB, 0xCC]);
        // RLE record: offset=8, size=0, rle_len=4, val=0xFF
        ips.extend_from_slice(&[0x00, 0x00, 0x08, 0x00, 0x00, 0x00, 0x04, 0xFF]);
        ips.extend_from_slice(b"EOF");
        let out = apply_ips(&base, &ips).expect("apply ips");
        assert_eq!(&out[2..5], &[0xAA, 0xBB, 0xCC]);
        assert_eq!(&out[8..12], &[0xFF, 0xFF, 0xFF, 0xFF]);
        assert_eq!(out[0], 0x10);
    }

    #[test]
    fn bps_source_read_and_target_read_with_crc() {
        let src = b"HELLO WORLD!".to_vec();
        let expected = b"HELLO OMNIS!".to_vec();
        let mut p = b"BPS1".to_vec();
        write_bps_varint(&mut p, src.len());
        write_bps_varint(&mut p, expected.len());
        write_bps_varint(&mut p, 0); // no metadata
        // SourceRead 6 bytes ("HELLO ") -> cmd=0, len=6 -> ((6-1)<<2)|0 = 20
        write_bps_varint(&mut p, (5 << 2) | 0);
        // TargetRead 5 bytes ("OMNIS") -> cmd=1, len=5 -> ((5-1)<<2)|1 = 17
        write_bps_varint(&mut p, (4 << 2) | 1);
        p.extend_from_slice(b"OMNIS");
        // SourceRead 1 byte ("!") -> cmd=0, len=1 -> 0
        write_bps_varint(&mut p, 0);
        // Footer: src_crc, dst_crc, patch_crc
        p.extend_from_slice(&crc32_bytes(&src).to_le_bytes());
        p.extend_from_slice(&crc32_bytes(&expected).to_le_bytes());
        let pcrc = crc32_bytes(&p);
        p.extend_from_slice(&pcrc.to_le_bytes());

        let out = apply_bps(&src, &p).expect("apply bps");
        assert_eq!(out, expected);
    }

    #[test]
    fn ups_xor_patching() {
        let src = b"AAAA".to_vec();
        let mut p = b"UPS1".to_vec();
        write_bps_varint(&mut p, 4);
        write_bps_varint(&mut p, 4);
        // Skip 1 byte, XOR bytes 1 & 2 with 0x03 ('A'^3='B'), terminator 0
        write_bps_varint(&mut p, 1);
        p.extend_from_slice(&[0x03, 0x03, 0x00]);
        p.extend_from_slice(&[0u8; 12]); // footer
        let out = apply_ups(&src, &p).expect("apply ups");
        assert_eq!(out, b"ABBA");
    }

    #[test]
    fn creates_and_verifies_ips_and_bps_patches() {
        let orig = b"THE QUICK BROWN FOX JUMPS OVER THE LAZY DOG 1234567890".to_vec();
        let modi = b"THE QUICK CRIMSON FOX JUMPS OVER THE OMNIS DOG 1234567890!".to_vec();

        let ips = create_ips_patch(&orig, &modi).expect("create ips");
        assert_eq!(apply_ips(&orig, &ips).expect("apply created ips"), modi);

        let bps = create_bps_patch(&orig, &modi).expect("create bps");
        assert_eq!(apply_bps(&orig, &bps).expect("apply created bps"), modi);
    }
}
