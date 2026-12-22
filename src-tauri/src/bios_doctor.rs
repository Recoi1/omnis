/*
 * Omnis MD5-Smart BIOS Doctor & Auto-Renamer
 *
 * Verifies every required console BIOS against its exact known good MD5 hash:
 *   - Green  "verified" : Present AND exact MD5 match!
 *   - Amber  "mismatch" : Present, but MD5 differs (bad dump or alternate revision)
 *   - Red    "missing"  : Not installed yet
 *
 * Smart Auto-Renamer:
 *   Drop or browse ANY messy folder or .zip full of BIOS files — Omnis hashes EVERY file
 *   by MD5 content (ignoring filenames completely!), recognizes exact console BIOS files,
 *   renames them to the exact required filename, and installs them into %APPDATA%\Omnis\system\!
 */
use crate::core_manager;
use crate::rom_hash;
use serde::Serialize;
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;

#[derive(Clone, Serialize)]
pub struct BiosCheckItem {
    pub sys: String,
    pub label: String,
    pub filename: String,
    pub expected_md5: String,
    pub actual_md5: String,
    pub status: String, // "verified" | "mismatch" | "missing"
    pub required: bool,
}

#[derive(Clone, Serialize)]
pub struct BiosAutoImportReport {
    pub ok: bool,
    pub scanned: usize,
    pub installed: Vec<String>,
    pub errors: Vec<String>,
}

struct KnownBios {
    sys: &'static str,
    label: &'static str,
    filename: &'static str,
    md5s: &'static [&'static str],
    required: bool,
}

const KNOWN_BIOS: &[KnownBios] = &[
    KnownBios { sys: "PS1", label: "PlayStation 1 (USA — SCPH-5501)", filename: "scph5501.bin", md5s: &["490f666e1afb15b7362b406ed1cea246"], required: true },
    KnownBios { sys: "PS1", label: "PlayStation 1 (JPN — SCPH-5500)", filename: "scph5500.bin", md5s: &["8dd7d5296a650fac7319bce665a6a53c"], required: false },
    KnownBios { sys: "PS1", label: "PlayStation 1 (EUR — SCPH-5502)", filename: "scph5502.bin", md5s: &["32736f17079d0b2b7024407c39bd3050"], required: false },
    KnownBios { sys: "GBA", label: "Game Boy Advance Official BIOS", filename: "gba_bios.bin", md5s: &["a860e8c0b6d573d191e4ec7db1b1e4f6"], required: false },
    KnownBios { sys: "NDS", label: "Nintendo DS ARM7 BIOS", filename: "bios7.bin", md5s: &["df692a80a5b1bc90728bc3dfc76cd948"], required: false },
    KnownBios { sys: "NDS", label: "Nintendo DS ARM9 BIOS", filename: "bios9.bin", md5s: &["a392174eb3e572fed6447e956bde4b25"], required: false },
    KnownBios { sys: "NDS", label: "Nintendo DS Firmware", filename: "firmware.bin", md5s: &["e45033d9b0fa6b0de071292bba7c9d13", "145eaef5bd3037cbc247c213bb3da1b3"], required: false },
    KnownBios { sys: "SATURN", label: "Sega Saturn (USA/EUR)", filename: "mpr-17933.bin", md5s: &["3240872c70984b6cbfda1586cab68dbe"], required: true },
    KnownBios { sys: "SATURN", label: "Sega Saturn (JPN)", filename: "sega_101.bin", md5s: &["85ec9ca47d8f6807718151cbcca8b964"], required: false },
    KnownBios { sys: "SEGACD", label: "Sega CD (USA)", filename: "bios_CD_U.bin", md5s: &["2efd74e3232ff260e371b99f84024f7f", "854b9150240a198070150e4566ae1290"], required: true },
    KnownBios { sys: "SEGACD", label: "Sega CD (EUR)", filename: "bios_CD_E.bin", md5s: &["e66fa1dc5820d254611fdcdba0662372"], required: false },
    KnownBios { sys: "SEGACD", label: "Sega CD (JPN)", filename: "bios_CD_J.bin", md5s: &["278a9397d192149e84e820ac621a8edd"], required: false },
    KnownBios { sys: "DC", label: "Sega Dreamcast BIOS", filename: "dc_boot.bin", md5s: &["e10c53c2f8b90bab96ead2d368858623"], required: false },
    KnownBios { sys: "LYNX", label: "Atari Lynx Boot ROM", filename: "lynxboot.img", md5s: &["fcd403db69f54290b51035d82f835e7b"], required: true },
    KnownBios { sys: "PCE", label: "PC Engine Super CD-ROM2", filename: "syscard3.pce", md5s: &["38179df8f4ac870017db21ebcbf53114"], required: false },
    KnownBios { sys: "GB", label: "Game Boy DMG Boot ROM", filename: "dmg_boot.bin", md5s: &["32fbbd84168d3482956eb3c5051637f5"], required: false },
    KnownBios { sys: "GBC", label: "Game Boy Color Boot ROM", filename: "gbc_bios.bin", md5s: &["dbfce9db9deaa2567f6a84fde55f9680"], required: false },
];

fn md5_hex(bytes: &[u8]) -> String {
    let mut m = rom_hash::Md5::new();
    m.update(bytes);
    m.finish_hex()
}

pub fn check_all_bios() -> Vec<BiosCheckItem> {
    let sys_dir = core_manager::system_dir();
    let mut out = Vec::new();
    for kb in KNOWN_BIOS {
        let p = sys_dir.join(kb.filename);
        if p.is_file() {
            let actual = fs::read(&p).map(|b| md5_hex(&b)).unwrap_or_default();
            let ok = kb.md5s.iter().any(|&m| m.eq_ignore_ascii_case(&actual));
            out.push(BiosCheckItem {
                sys: kb.sys.into(),
                label: kb.label.into(),
                filename: kb.filename.into(),
                expected_md5: kb.md5s[0].into(),
                actual_md5: actual,
                status: if ok { "verified".into() } else { "mismatch".into() },
                required: kb.required,
            });
        } else {
            out.push(BiosCheckItem {
                sys: kb.sys.into(),
                label: kb.label.into(),
                filename: kb.filename.into(),
                expected_md5: kb.md5s[0].into(),
                actual_md5: String::new(),
                status: "missing".into(),
                required: kb.required,
            });
        }
    }
    out
}

fn try_install_bytes(bytes: &[u8], installed: &mut Vec<String>) -> bool {
    if bytes.is_empty() || bytes.len() > 8 * 1024 * 1024 { return false; }
    let md5 = md5_hex(bytes);
    for kb in KNOWN_BIOS {
        if kb.md5s.iter().any(|&m| m.eq_ignore_ascii_case(&md5)) {
            let dst = core_manager::system_dir().join(kb.filename);
            if fs::write(&dst, bytes).is_ok() {
                installed.push(format!("{} ({})", kb.filename, kb.sys));
                return true;
            }
        }
    }
    false
}

/// Scan any messy folder (or .zip archives inside it) and auto-identify & rename BIOS files by MD5!
pub fn auto_import_folder(root: &Path) -> BiosAutoImportReport {
    let mut rep = BiosAutoImportReport {
        ok: true,
        scanned: 0,
        installed: Vec::new(),
        errors: Vec::new(),
    };
    fn walk(dir: &Path, depth: usize, rep: &mut BiosAutoImportReport) {
        if depth > 3 || !dir.is_dir() { return; }
        let Ok(rd) = fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, depth + 1, rep);
            } else if p.is_file() {
                let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
                if ext == "zip" {
                    if let Ok(f) = File::open(&p) {
                        if let Ok(mut arc) = zip::ZipArchive::new(f) {
                            for i in 0..arc.len().min(200) {
                                if let Ok(mut entry) = arc.by_index(i) {
                                    if entry.is_dir() || entry.size() > 8 * 1024 * 1024 { continue; }
                                    rep.scanned += 1;
                                    let mut buf = Vec::new();
                                    if entry.read_to_end(&mut buf).is_ok() {
                                        try_install_bytes(&buf, &mut rep.installed);
                                    }
                                }
                            }
                        }
                    }
                } else {
                    let sz = fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
                    if sz > 0 && sz <= 8 * 1024 * 1024 {
                        rep.scanned += 1;
                        if let Ok(bytes) = fs::read(&p) {
                            try_install_bytes(&bytes, &mut rep.installed);
                        }
                    }
                }
            }
        }
    }
    walk(root, 0, &mut rep);
    rep
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_known_bios_list() {
        let list = check_all_bios();
        assert!(list.len() >= 15);
        assert!(list.iter().any(|b| b.filename == "scph5501.bin"));
    }
}
