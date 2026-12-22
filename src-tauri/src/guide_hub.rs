/*
 * Omnis In-Game Spoiler-Free Guide, PDF Manual Viewer & AI Hint Companion (F4)
 *
 * Features:
 *   - Auto-detects `<rom_stem>.pdf` beside any ROM or inside `Documents\Omnis\Manuals\`
 *   - Lets user pick any PDF manual and streams it safely as base64 into the in-game PDF viewer
 *   - Progressive 3-level Spoiler-Free AI Hints (Level 1: Gentle Nudge -> Level 2: Clear Hint
 *     -> Level 3: Full Solution) using the user's configured Ollama / OpenAI endpoint
 */
use crate::translator;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Clone, Serialize)]
pub struct ManualLoadResult {
    pub ok: bool,
    pub path: String,
    pub name: String,
    pub data_url: String,
    pub error: String,
}

#[derive(Clone, Serialize)]
pub struct HintResult {
    pub ok: bool,
    pub level: u8,
    pub text: String,
    pub error: String,
}

fn b64_encode(data: &[u8]) -> String {
    const TBL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(((data.len() + 2) / 3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let v = (b0 << 16) | (b1 << 8) | b2;
        out.push(TBL[((v >> 18) & 0x3F) as usize] as char);
        out.push(TBL[((v >> 12) & 0x3F) as usize] as char);
        out.push(if chunk.len() > 1 { TBL[((v >> 6) & 0x3F) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { TBL[(v & 0x3F) as usize] as char } else { '=' });
    }
    out
}

pub fn manuals_dir() -> PathBuf {
    let profile = std::env::var("USERPROFILE").unwrap_or_else(|_| ".".into());
    let d = PathBuf::from(profile).join("Documents").join("Omnis").join("Manuals");
    let _ = fs::create_dir_all(&d);
    d
}

pub fn find_manual_for_rom(rom_path: &str, custom_pdf: Option<&str>) -> Option<PathBuf> {
    if let Some(cp) = custom_pdf {
        let p = Path::new(cp);
        if p.is_file() { return Some(p.to_path_buf()); }
    }
    let rom = Path::new(rom_path);
    let sidecar = rom.with_extension("pdf");
    if sidecar.is_file() { return Some(sidecar); }
    if let Some(stem) = rom.file_stem() {
        let in_docs = manuals_dir().join(format!("{}.pdf", stem.to_string_lossy()));
        if in_docs.is_file() { return Some(in_docs); }
    }
    None
}

pub fn load_manual_pdf(rom_path: &str, custom_pdf: Option<&str>) -> ManualLoadResult {
    let Some(pdf) = find_manual_for_rom(rom_path, custom_pdf) else {
        return ManualLoadResult {
            ok: false,
            path: String::new(),
            name: String::new(),
            data_url: String::new(),
            error: "No PDF manual attached yet. Place a matching .pdf beside your ROM or click Attach PDF Manual.".into(),
        };
    };
    let bytes = match fs::read(&pdf) {
        Ok(b) if b.len() <= 24 * 1024 * 1024 => b,
        Ok(_) => {
            return ManualLoadResult {
                ok: false,
                path: pdf.to_string_lossy().into_owned(),
                name: String::new(),
                data_url: String::new(),
                error: "PDF manual exceeds 24 MB inline limit.".into(),
            }
        }
        Err(e) => {
            return ManualLoadResult {
                ok: false,
                path: pdf.to_string_lossy().into_owned(),
                name: String::new(),
                data_url: String::new(),
                error: e.to_string(),
            }
        }
    };
    let name = pdf.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "Manual.pdf".into());
    ManualLoadResult {
        ok: true,
        path: pdf.to_string_lossy().into_owned(),
        name,
        data_url: format!("data:application/pdf;base64,{}", b64_encode(&bytes)),
        error: String::new(),
    }
}

pub fn ask_spoiler_free_hint(
    game_title: &str,
    sys: &str,
    question: &str,
    level: u8,
    screenshot_data_url: Option<String>,
) -> HintResult {
    let cfg = translator::load_config();
    if cfg.api_url.trim().is_empty() {
        return HintResult {
            ok: false,
            level,
            text: String::new(),
            error: "Configure a local Ollama (http://localhost:11434/v1/chat/completions) or OpenAI endpoint in Translator Settings (F7 -> Gear) to enable AI Hints.".into(),
        };
    }

    let level_desc = match level {
        1 => "Level 1 (Gentle Nudge): Give ONLY a subtle, 1-2 sentence spoiler-free nudge pointing the player in the right direction. Do NOT reveal puzzle answers or story spoilers.",
        2 => "Level 2 (Clear Hint): Give a clear, actionable hint (2-3 sentences) explaining what mechanic, item, or area to use without spoiling future plot.",
        _ => "Level 3 (Full Solution): Give a concise, direct step-by-step solution to get past this exact part.",
    };

    let prompt = format!(
        "You are Omnis's spoiler-free retro gaming companion.\nGame: {game_title} ({sys})\nPlayer asks: {question}\nInstruction: {level_desc}"
    );
    let model = if cfg.api_model.trim().is_empty() { "gpt-4o-mini" } else { cfg.api_model.trim() };

    let content = if let Some(img) = screenshot_data_url.filter(|s| s.starts_with("data:image/")) {
        serde_json::json!([
            { "type": "text", "text": prompt },
            { "type": "image_url", "image_url": { "url": img } }
        ])
    } else {
        serde_json::Value::String(prompt)
    };

    let body = serde_json::json!({
        "model": model,
        "messages": [{ "role": "user", "content": content }],
        "max_tokens": 350
    });

    let mut req = ureq::post(cfg.api_url.trim())
        .set("Content-Type", "application/json")
        .timeout(Duration::from_secs(20));
    if !cfg.api_key.trim().is_empty() {
        req = req.set("Authorization", &format!("Bearer {}", cfg.api_key.trim()));
    }

    match req.send_json(body) {
        Ok(resp) => match resp.into_json::<serde_json::Value>() {
            Ok(v) => {
                let txt = v["choices"][0]["message"]["content"]
                    .as_str()
                    .unwrap_or("")
                    .trim()
                    .to_string();
                HintResult { ok: !txt.is_empty(), level, text: txt, error: String::new() }
            }
            Err(e) => HintResult { ok: false, level, text: String::new(), error: e.to_string() },
        },
        Err(e) => HintResult { ok: false, level, text: String::new(), error: format!("AI request failed: {e}") },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_and_loads_sidecar_pdf_manual() {
        let dir = std::env::temp_dir().join("omnis_guide_test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let rom = dir.join("TestGame.gbc");
        let pdf = dir.join("TestGame.pdf");
        fs::write(&rom, b"ROM").unwrap();
        fs::write(&pdf, b"%PDF-1.4\n%%EOF\n").unwrap();

        let res = load_manual_pdf(&rom.to_string_lossy(), None);
        assert!(res.ok);
        assert!(res.data_url.starts_with("data:application/pdf;base64,"));
        let _ = fs::remove_dir_all(&dir);
    }
}
