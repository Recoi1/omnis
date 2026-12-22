/*
 * Omnis Universal Save Converter (Pure Rust)
 *
 * Seamless cross-platform battery save conversion between:
 *   - Omnis / Delta iOS / Analogue Pocket / EverDrive / mGBA / SkyEmu / melonDS (Raw `.sav`)
 *   - RetroArch SRAM (`.srm`)
 *   - DeSmuME Nintendo DS (`.dsv` <-> raw `.sav`, strips/appends the 122-byte DeSmuME footer)
 *   - Nintendo 64 Endian Byte-Swap (32-bit word swap & 16-bit halfword swap for `.eep`/`.sra`/`.mpk`)
 *   - PlayStation 1 Memory Cards (`.mcr` <-> `.srm`)
 */
use crate::rom_hash;
use serde::Serialize;
use std::fs;
use std::path::Path;

const DESMUME_FOOTER_MAGIC: &[u8] = b"|<--Snip above here to create a raw sav by excluding this DeSmuME savedata footer:";
const DESMUME_FOOTER_TAIL: &[u8] = b"|-DESMUME SAVE-|";

#[derive(Clone, Serialize)]
pub struct SaveInspection {
    pub ok: bool,
    pub path: String,
    pub filename: String,
    pub bytes: usize,
    pub crc32: String,
    pub detected_format: String,
    pub has_desmume_footer: bool,
    pub hex_preview: String,
    pub error: String,
}

#[derive(Clone, Serialize)]
pub struct ConvertResult {
    pub ok: bool,
    pub out_path: String,
    pub in_bytes: usize,
    pub out_bytes: usize,
    pub summary: String,
    pub error: String,
}

fn find_desmume_footer(data: &[u8]) -> Option<usize> {
    if data.len() < 122 { return None; }
    let start = data.len().saturating_sub(256);
    data[start..]
        .windows(DESMUME_FOOTER_MAGIC.len())
        .position(|w| w == DESMUME_FOOTER_MAGIC)
        .map(|pos| start + pos)
}

fn build_desmume_footer(raw_len: usize) -> Vec<u8> {
    let mut f = Vec::with_capacity(122);
    f.extend_from_slice(DESMUME_FOOTER_MAGIC);
    // Standard 122-byte DeSmuME footer structure
    let size32 = raw_len as u32;
    f.extend_from_slice(&size32.to_le_bytes()); // savedata size
    f.extend_from_slice(&size32.to_le_bytes()); // padded size
    f.extend_from_slice(&0u32.to_le_bytes());   // type
    f.extend_from_slice(&0u32.to_le_bytes());   // addr size
    f.extend_from_slice(&0u32.to_le_bytes());   // size shift
    f.extend_from_slice(&0u32.to_le_bytes());   // version
    f.extend_from_slice(DESMUME_FOOTER_TAIL);
    f
}

fn swap32(data: &[u8]) -> Vec<u8> {
    let mut out = data.to_vec();
    for chunk in out.chunks_exact_mut(4) {
        chunk.reverse();
    }
    out
}

fn swap16(data: &[u8]) -> Vec<u8> {
    let mut out = data.to_vec();
    for chunk in out.chunks_exact_mut(2) {
        chunk.swap(0, 1);
    }
    out
}

pub fn inspect_save(path: &Path) -> SaveInspection {
    let fname = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let bytes = match fs::read(path) {
        Ok(b) if !b.is_empty() => b,
        Ok(_) => {
            return SaveInspection {
                ok: false, path: path.to_string_lossy().into_owned(), filename: fname,
                bytes: 0, crc32: String::new(), detected_format: String::new(),
                has_desmume_footer: false, hex_preview: String::new(), error: "file is empty".into(),
            }
        }
        Err(e) => {
            return SaveInspection {
                ok: false, path: path.to_string_lossy().into_owned(), filename: fname,
                bytes: 0, crc32: String::new(), detected_format: String::new(),
                has_desmume_footer: false, hex_preview: String::new(), error: e.to_string(),
            }
        }
    };

    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
    let has_dsv = find_desmume_footer(&bytes).is_some();
    let detected = if has_dsv {
        "DeSmuME Nintendo DS (.dsv with footer)"
    } else if ext == "srm" {
        "RetroArch SRAM (.srm)"
    } else if ext == "mcr" && bytes.len() == 131072 {
        "PlayStation 1 Memory Card (.mcr, 128 KB)"
    } else if matches!(ext.as_str(), "eep" | "sra" | "mpk" | "fla") {
        "Nintendo 64 Save (.eep / .sra / .mpk)"
    } else {
        "Raw Battery Save (.sav — Omnis / Delta / Analogue Pocket / EverDrive)"
    };

    let crc = format!("{:08X}", rom_hash::crc32_bytes(&bytes));
    let hex_preview = bytes
        .iter()
        .take(64)
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .chunks(16)
        .map(|row| row.join(" "))
        .collect::<Vec<_>>()
        .join("\n");

    SaveInspection {
        ok: true,
        path: path.to_string_lossy().into_owned(),
        filename: fname,
        bytes: bytes.len(),
        crc32: crc,
        detected_format: detected.into(),
        has_desmume_footer: has_dsv,
        hex_preview,
        error: String::new(),
    }
}

/// Convert save file into target format:
///   "raw_sav"   -> strip DeSmuME footer if present, write `.sav`
///   "retroarch" -> strip DeSmuME footer if present, write `.srm`
///   "desmume"   -> ensure DeSmuME footer is appended, write `.dsv`
///   "n64_swap32"-> 32-bit endian byte swap (Project64 <-> Mupen64Plus/ares)
///   "n64_swap16"-> 16-bit halfword byte swap
///   "ps1_mcr"   -> PlayStation 1 `.mcr` (128 KB pad/copy)
pub fn convert_save(src_path: &Path, dest_path: &Path, target_mode: &str) -> ConvertResult {
    let raw = match fs::read(src_path) {
        Ok(b) if !b.is_empty() => b,
        Ok(_) => return ConvertResult { ok: false, out_path: String::new(), in_bytes: 0, out_bytes: 0, summary: String::new(), error: "input file is empty".into() },
        Err(e) => return ConvertResult { ok: false, out_path: String::new(), in_bytes: 0, out_bytes: 0, summary: String::new(), error: e.to_string() },
    };
    let in_len = raw.len();

    // Strip DeSmuME footer first whenever present
    let stripped = match find_desmume_footer(&raw) {
        Some(idx) => raw[..idx].to_vec(),
        None => raw.clone(),
    };

    let (out_bytes, summary) = match target_mode {
        "raw_sav" => (
            stripped,
            "Converted to Raw .sav (compatible with Omnis, Delta iOS, Analogue Pocket, EverDrive, melonDS & mGBA)".to_string(),
        ),
        "retroarch" => (
            stripped,
            "Converted to RetroArch .srm format".to_string(),
        ),
        "desmume" => {
            let mut dsv = stripped.clone();
            dsv.extend_from_slice(&build_desmume_footer(stripped.len()));
            (dsv, "Converted to DeSmuME .dsv (appended 122-byte footer)".to_string())
        }
        "n64_swap32" => (
            swap32(&stripped),
            "Applied 32-bit N64 endian byte-swap (ABCD <-> DCBA)".to_string(),
        ),
        "n64_swap16" => (
            swap16(&stripped),
            "Applied 16-bit halfword byte-swap (ABCD <-> BADC)".to_string(),
        ),
        "ps1_mcr" => {
            let mut mcr = stripped;
            if mcr.len() < 131072 { mcr.resize(131072, 0); }
            (mcr, "Converted to 128 KB PlayStation 1 Memory Card (.mcr)".to_string())
        }
        other => {
            return ConvertResult {
                ok: false, out_path: String::new(), in_bytes: in_len, out_bytes: 0,
                summary: String::new(), error: format!("unknown target mode '{other}'"),
            }
        }
    };

    if let Err(e) = fs::write(dest_path, &out_bytes) {
        return ConvertResult {
            ok: false, out_path: String::new(), in_bytes: in_len, out_bytes: 0,
            summary: String::new(), error: e.to_string(),
        };
    }

    ConvertResult {
        ok: true,
        out_path: dest_path.to_string_lossy().into_owned(),
        in_bytes: in_len,
        out_bytes: out_bytes.len(),
        summary,
        error: String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_sav_to_desmume_dsv_and_back_and_n64_swap() {
        let dir = std::env::temp_dir().join("omnis_save_conv_test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        let orig = vec![0x11u8, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88];
        let f_sav = dir.join("game.sav");
        let f_dsv = dir.join("game.dsv");
        let f_back = dir.join("game_raw.sav");
        let f_swap = dir.join("game_swapped.sra");
        fs::write(&f_sav, &orig).unwrap();

        let r1 = convert_save(&f_sav, &f_dsv, "desmume");
        assert!(r1.ok && r1.out_bytes > orig.len());
        let insp = inspect_save(&f_dsv);
        assert!(insp.ok && insp.has_desmume_footer);

        let r2 = convert_save(&f_dsv, &f_back, "raw_sav");
        assert!(r2.ok && fs::read(&f_back).unwrap() == orig);

        let r3 = convert_save(&f_sav, &f_swap, "n64_swap32");
        assert!(r3.ok && fs::read(&f_swap).unwrap() == vec![0x44, 0x33, 0x22, 0x11, 0x88, 0x77, 0x66, 0x55]);

        let _ = fs::remove_dir_all(&dir);
    }
}
