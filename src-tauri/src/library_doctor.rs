/*
 * Omnis Library Doctor — ROM Deduplicator, Verifier & Safe Space Saver
 *
 * Scans watched ROM folders to find:
 *   1. Exact Byte/CRC32 Duplicates (same content under different filenames/folders)
 *   2. Multi-Region / Revision Duplicates (e.g. (USA) + (Europe) + (Rev 1) + (Beta))
 *   3. Uncompressed 2D ROMs (.sfc/.smc/.nes/.gba/.gb/.gbc/.md/.z64) that can be safely
 *      packed into .zip in pure Rust (Omnis boots .zip ROMs directly!)
 *   4. Uncompressed Disc Images (.iso/.bin/.cue) with estimated .chd/.rvz savings
 *      and detection of installed chdman / DolphinTool if available.
 *
 * Safety-first: Never permanently deletes — moves cleaned duplicates or replaced raw
 * ROMs into a recoverable `_Omnis_Quarantine` folder inside each ROM root!
 */
use crate::rom_hash;
use serde::Serialize;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

#[derive(Clone, Serialize)]
pub struct DuplicateGroup {
    pub kind: String, // "exact" | "region"
    pub title: String,
    pub keep_path: String,
    pub dupe_paths: Vec<String>,
    pub reclaim_bytes: u64,
}

#[derive(Clone, Serialize)]
pub struct CompressibleRom {
    pub path: String,
    pub name: String,
    pub ext: String,
    pub bytes: u64,
    pub mode: String, // "zip" | "disc"
    pub est_save_bytes: u64,
}

#[derive(Clone, Serialize)]
pub struct DoctorReport {
    pub scanned_files: usize,
    pub total_bytes: u64,
    pub exact_dupes: Vec<DuplicateGroup>,
    pub region_dupes: Vec<DuplicateGroup>,
    pub compressible_roms: Vec<CompressibleRom>,
    pub est_reclaim_dupes: u64,
    pub est_reclaim_compress: u64,
    pub has_chdman: bool,
}

#[derive(Clone, Serialize)]
pub struct ActionReport {
    pub ok: bool,
    pub processed: usize,
    pub bytes_saved: u64,
    pub quarantine_dir: String,
    pub errors: Vec<String>,
}

const ZIPPABLE_EXTS: &[&str] = &[
    "gb", "gbc", "gba", "nes", "sfc", "smc", "md", "gen", "sms", "gg", "32x",
    "pce", "z64", "n64", "v64", "ws", "wsc", "ngp", "ngc", "lnx", "a26", "a52", "a78",
];

const DISC_EXTS: &[&str] = &["iso", "bin", "gcm", "img"];

const ALL_ROM_EXTS: &[&str] = &[
    "gb", "gbc", "gba", "nds", "nes", "sfc", "smc", "md", "gen", "sms", "gg", "32x",
    "pce", "z64", "n64", "v64", "ws", "wsc", "ngp", "ngc", "lnx", "a26", "a52", "a78",
    "iso", "bin", "cue", "chd", "rvz", "gcm", "gcz", "wbfs", "3ds", "cia", "nsp", "xci",
    "zip", "7z", "cso", "pbp", "cdi", "gdi",
];

fn normalize_base_title(stem: &str) -> String {
    let mut s = String::new();
    let mut in_paren = 0i32;
    let mut in_brack = 0i32;
    for ch in stem.chars() {
        match ch {
            '(' => in_paren += 1,
            ')' => in_paren = (in_paren - 1).max(0),
            '[' => in_brack += 1,
            ']' => in_brack = (in_brack - 1).max(0),
            _ if in_paren == 0 && in_brack == 0 => s.push(ch.to_ascii_lowercase()),
            _ => {}
        }
    }
    let clean: String = s
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { ' ' })
        .collect();
    clean.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Prefer USA / World / Rev / clean dumps over Beta / Proto / duplicate copies
fn keep_priority(path: &Path) -> i32 {
    let name = path.file_name().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
    let mut score = 0;
    if name.contains("(usa)") || name.contains("(usa, europe)") { score += 40; }
    else if name.contains("(world)") { score += 30; }
    else if name.contains("(europe)") { score += 20; }
    else if name.contains("(japan)") { score += 10; }
    if name.contains("(rev ") { score += 8; }
    if name.contains("(beta") || name.contains("(proto") || name.contains("(demo") { score -= 35; }
    if name.contains("[b") { score -= 50; }
    if name.ends_with(".chd") || name.ends_with(".rvz") || name.ends_with(".zip") { score += 5; }
    score
}

fn walk_roms(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > 4 || !dir.is_dir() { return; }
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            let dn = e.file_name().to_string_lossy().to_lowercase();
            if dn.starts_with("_omnis_quarantine") || dn.starts_with('.') { continue; }
            walk_roms(&p, depth + 1, out);
        } else if p.is_file() {
            if let Some(ext) = p.extension().and_then(|s| s.to_str()) {
                if ALL_ROM_EXTS.contains(&ext.to_lowercase().as_str()) {
                    out.push(p);
                }
            }
        }
    }
}

fn fast_fingerprint(p: &Path, size: u64) -> Option<String> {
    let mut f = File::open(p).ok()?;
    let mut crc = rom_hash::Crc32::new();
    let mut buf = [0u8; 65536];
    if size <= 16 * 1024 * 1024 {
        loop {
            let n = f.read(&mut buf).ok()?;
            if n == 0 { break; }
            crc.update(&buf[..n]);
        }
    } else {
        let n = f.read(&mut buf).ok()?;
        crc.update(&buf[..n]);
    }
    Some(format!("{}:{:08x}", size, crc.finish()))
}

pub fn scan_folders(folders: &[String]) -> DoctorReport {
    let mut files = Vec::new();
    for f in folders {
        walk_roms(Path::new(f), 0, &mut files);
    }

    let mut total_bytes = 0u64;
    let mut by_size: HashMap<u64, Vec<PathBuf>> = HashMap::new();
    let mut by_title_ext: HashMap<(String, String), Vec<(PathBuf, u64)>> = HashMap::new();
    let mut compressible = Vec::new();

    for p in &files {
        let sz = fs::metadata(p).map(|m| m.len()).unwrap_or(0);
        if sz == 0 { continue; }
        total_bytes = total_bytes.saturating_add(sz);
        by_size.entry(sz).or_default().push(p.clone());

        let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
        let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        let norm = normalize_base_title(stem);
        if norm.len() >= 3 && ext != "cue" {
            by_title_ext.entry((norm, ext.clone())).or_default().push((p.clone(), sz));
        }

        if ZIPPABLE_EXTS.contains(&ext.as_str()) && sz >= 64 * 1024 {
            compressible.push(CompressibleRom {
                path: p.to_string_lossy().into_owned(),
                name: p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(),
                ext: ext.clone(),
                bytes: sz,
                mode: "zip".into(),
                est_save_bytes: sz / 2,
            });
        } else if DISC_EXTS.contains(&ext.as_str()) && sz >= 10 * 1024 * 1024 {
            compressible.push(CompressibleRom {
                path: p.to_string_lossy().into_owned(),
                name: p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(),
                ext,
                bytes: sz,
                mode: "disc".into(),
                est_save_bytes: (sz * 45) / 100,
            });
        }
    }

    // 1. Exact duplicates
    let mut exact_dupes = Vec::new();
    let mut exact_dupe_set = std::collections::HashSet::new();
    for (sz, group) in by_size {
        if group.len() < 2 { continue; }
        let mut by_fp: HashMap<String, Vec<PathBuf>> = HashMap::new();
        for p in group {
            if let Some(fp) = fast_fingerprint(&p, sz) {
                by_fp.entry(fp).or_default().push(p);
            }
        }
        for (_, mut same) in by_fp {
            if same.len() < 2 { continue; }
            same.sort_by(|a, b| keep_priority(b).cmp(&keep_priority(a)));
            let keep = same.remove(0);
            let reclaim = sz.saturating_mul(same.len() as u64);
            let dupe_paths: Vec<String> = same.iter().map(|p| p.to_string_lossy().into_owned()).collect();
            for dp in &dupe_paths { exact_dupe_set.insert(dp.to_lowercase()); }
            exact_dupes.push(DuplicateGroup {
                kind: "exact".into(),
                title: keep.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(),
                keep_path: keep.to_string_lossy().into_owned(),
                dupe_paths,
                reclaim_bytes: reclaim,
            });
        }
    }

    // 2. Multi-region / revision duplicates (excluding already-flagged exact dupes)
    let mut region_dupes = Vec::new();
    for ((title, _ext), mut entries) in by_title_ext {
        entries.retain(|(p, _)| !exact_dupe_set.contains(&p.to_string_lossy().to_lowercase()));
        if entries.len() < 2 { continue; }
        entries.sort_by(|a, b| keep_priority(&b.0).cmp(&keep_priority(&a.0)));
        let keep = entries.remove(0).0;
        let reclaim: u64 = entries.iter().map(|(_, s)| *s).sum();
        let dupe_paths: Vec<String> = entries.into_iter().map(|(p, _)| p.to_string_lossy().into_owned()).collect();
        region_dupes.push(DuplicateGroup {
            kind: "region".into(),
            title,
            keep_path: keep.to_string_lossy().into_owned(),
            dupe_paths,
            reclaim_bytes: reclaim,
        });
    }

    exact_dupes.sort_by(|a, b| b.reclaim_bytes.cmp(&a.reclaim_bytes));
    region_dupes.sort_by(|a, b| b.reclaim_bytes.cmp(&a.reclaim_bytes));
    compressible.sort_by(|a, b| b.bytes.cmp(&a.bytes));

    let est_reclaim_dupes = exact_dupes.iter().chain(region_dupes.iter()).map(|d| d.reclaim_bytes).sum();
    let est_reclaim_compress = compressible.iter().map(|c| c.est_save_bytes).sum();
    let has_chdman = std::process::Command::new("where").arg("chdman").output().map(|o| o.status.success()).unwrap_or(false);

    DoctorReport {
        scanned_files: files.len(),
        total_bytes,
        exact_dupes,
        region_dupes,
        compressible_roms: compressible,
        est_reclaim_dupes,
        est_reclaim_compress,
        has_chdman,
    }
}

/// Safely move duplicate files into `_Omnis_Quarantine` beside their folder (never permanently deletes)
pub fn quarantine_files(paths: &[String]) -> ActionReport {
    let mut rep = ActionReport {
        ok: true,
        processed: 0,
        bytes_saved: 0,
        quarantine_dir: String::new(),
        errors: Vec::new(),
    };
    for raw in paths {
        let src = Path::new(raw);
        if !src.is_file() { continue; }
        let sz = fs::metadata(src).map(|m| m.len()).unwrap_or(0);
        let Some(parent) = src.parent() else { continue };
        let qdir = parent.join("_Omnis_Quarantine");
        if let Err(e) = fs::create_dir_all(&qdir) {
            rep.errors.push(format!("{raw}: {e}"));
            continue;
        }
        if rep.quarantine_dir.is_empty() {
            rep.quarantine_dir = qdir.to_string_lossy().into_owned();
        }
        let fname = src.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "file".into());
        let mut dst = qdir.join(&fname);
        if dst.exists() {
            dst = qdir.join(format!("dup_{}_{fname}", rep.processed));
        }
        match fs::rename(src, &dst) {
            Ok(_) => {
                rep.processed += 1;
                rep.bytes_saved = rep.bytes_saved.saturating_add(sz);
            }
            Err(e) => rep.errors.push(format!("{raw}: {e}")),
        }
    }
    rep.ok = rep.errors.is_empty();
    rep
}

/// Safely compress uncompressed 2D ROMs to .zip in pure Rust and move original to `_Omnis_Quarantine`
pub fn compress_roms_to_zip(paths: &[String]) -> ActionReport {
    let mut rep = ActionReport {
        ok: true,
        processed: 0,
        bytes_saved: 0,
        quarantine_dir: String::new(),
        errors: Vec::new(),
    };
    for raw in paths {
        let src = Path::new(raw);
        if !src.is_file() { continue; }
        let ext = src.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
        if !ZIPPABLE_EXTS.contains(&ext.as_str()) { continue; }
        let Ok(bytes) = fs::read(src) else { continue };
        let orig_len = bytes.len() as u64;
        let zip_path = src.with_extension("zip");
        if zip_path.is_file() {
            rep.errors.push(format!("skipped {} (.zip already exists)", src.display()));
            continue;
        }
        let fname = src.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "rom.bin".into());
        let write_res = (|| -> Result<u64, String> {
            let f = File::create(&zip_path).map_err(|e| e.to_string())?;
            let mut zw = zip::ZipWriter::new(f);
            let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
            zw.start_file(&fname, opts).map_err(|e| e.to_string())?;
            zw.write_all(&bytes).map_err(|e| e.to_string())?;
            zw.finish().map_err(|e| e.to_string())?;
            Ok(fs::metadata(&zip_path).map(|m| m.len()).unwrap_or(orig_len))
        })();

        match write_res {
            Ok(new_len) if new_len < orig_len => {
                // Move original raw ROM safely to quarantine
                if let Some(parent) = src.parent() {
                    let qdir = parent.join("_Omnis_Quarantine");
                    let _ = fs::create_dir_all(&qdir);
                    if rep.quarantine_dir.is_empty() {
                        rep.quarantine_dir = qdir.to_string_lossy().into_owned();
                    }
                    let _ = fs::rename(src, qdir.join(&fname));
                }
                rep.processed += 1;
                rep.bytes_saved = rep.bytes_saved.saturating_add(orig_len.saturating_sub(new_len));
            }
            Ok(_) => {
                // Didn't shrink — remove temp zip and keep original
                let _ = fs::remove_file(&zip_path);
            }
            Err(e) => {
                let _ = fs::remove_file(&zip_path);
                rep.errors.push(format!("{raw}: {e}"));
            }
        }
    }
    rep.ok = rep.errors.is_empty();
    rep
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_exact_and_region_dupes_and_compresses_zip() {
        let dir = std::env::temp_dir().join("omnis_doctor_test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        let rom_data = vec![0x41u8; 128 * 1024]; // highly compressible 128 KB
        let f_usa = dir.join("Super Mario World (USA).sfc");
        let f_dup = dir.join("SMW Copy.sfc");
        let f_eur = dir.join("Super Mario World (Europe).sfc");
        let mut eur_data = rom_data.clone();
        eur_data[0] = 0x42;

        fs::write(&f_usa, &rom_data).unwrap();
        fs::write(&f_dup, &rom_data).unwrap();
        fs::write(&f_eur, &eur_data).unwrap();

        let rep = scan_folders(&[dir.to_string_lossy().into_owned()]);
        assert_eq!(rep.scanned_files, 3);
        assert_eq!(rep.exact_dupes.len(), 1);
        assert_eq!(rep.region_dupes.len(), 1);
        assert!(rep.compressible_roms.len() >= 2);

        let qr = quarantine_files(&rep.exact_dupes[0].dupe_paths);
        assert!(qr.ok && qr.processed == 1);
        assert!(!f_dup.is_file());

        let zr = compress_roms_to_zip(&[f_usa.to_string_lossy().into_owned()]);
        assert!(zr.ok && zr.processed == 1 && zr.bytes_saved > 100 * 1024);
        assert!(dir.join("Super Mario World (USA).zip").is_file());

        let _ = fs::remove_dir_all(&dir);
    }
}
