/*
 * Omnis One-Hotkey Live Screen Translator (F7)
 *
 * Play untranslated Japanese / Korean / Chinese / European games in real time:
 *   1. Captures the live emulator canvas frame PNG (full frame or cropped dialogue region)
 *   2. Runs built-in Windows 10/11 WinRT OCR (Windows.Media.Ocr.OcrEngine) with zero
 *      external installs & zero console flash (CREATE_NO_WINDOW)
 *   3. Translates text via:
 *      - Built-in fast cached HTTPS translator (zero API key setup!)
 *      - OR optional user-configured OpenAI-compatible / local Ollama / DeepL endpoint
 *        (also supports direct Vision LLM translation if the Windows OCR pack isn't installed)
 */
use crate::core_manager;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Clone, Serialize, Deserialize)]
pub struct TranslatorConfig {
    pub source_lang: String, // "ja" | "ko" | "zh-CN" | "es" | "fr" | "de" | "auto"
    pub target_lang: String, // "en" default
    pub auto_pause: bool,
    pub provider: String,    // "free" | "openai"
    pub api_url: String,     // e.g. http://localhost:11434/v1/chat/completions
    pub api_key: String,
    pub api_model: String,   // e.g. llama3.2-vision or gpt-4o-mini
}

impl Default for TranslatorConfig {
    fn default() -> Self {
        Self {
            source_lang: "ja".into(),
            target_lang: "en".into(),
            auto_pause: true,
            provider: "free".into(),
            api_url: String::new(),
            api_key: String::new(),
            api_model: String::new(),
        }
    }
}

#[derive(Clone, Serialize)]
pub struct TranslateResult {
    pub ok: bool,
    pub original: String,
    pub translated: String,
    pub ocr_lang: String,
    pub cached: bool,
    pub elapsed_ms: u64,
    pub error: String,
}

fn cache() -> &'static Mutex<HashMap<String, String>> {
    static C: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
    C.get_or_init(|| Mutex::new(HashMap::new()))
}

fn config_path() -> PathBuf {
    core_manager::app_data_root().join("translator.json")
}

pub fn load_config() -> TranslatorConfig {
    fs::read_to_string(config_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_config(cfg: TranslatorConfig) -> Result<TranslatorConfig, String> {
    let s = serde_json::to_string_pretty(&cfg).map_err(|e| e.to_string())?;
    fs::write(config_path(), s).map_err(|e| e.to_string())?;
    Ok(cfg)
}

fn b64_decode(s: &str) -> Result<Vec<u8>, String> {
    let mut val = 0u32;
    let mut bits = 0i32;
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    for ch in s.bytes() {
        if ch.is_ascii_whitespace() || ch == b'=' { continue; }
        let d = match ch {
            b'A'..=b'Z' => (ch - b'A') as u32,
            b'a'..=b'z' => (ch - b'a' + 26) as u32,
            b'0'..=b'9' => (ch - b'0' + 52) as u32,
            b'+' => 62,
            b'/' => 63,
            _ => return Err("invalid base64".into()),
        };
        val = (val << 6) | d;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((val >> bits) & 0xFF) as u8);
        }
    }
    Ok(out)
}

fn urlencode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

/// List Windows WinRT OCR languages installed on this PC
pub fn list_ocr_languages() -> Vec<String> {
    let ps = r#"
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$null = [Windows.Media.Ocr.OcrEngine, Windows.Foundation, ContentType=WindowsRuntime]
[Windows.Media.Ocr.OcrEngine]::AvailableRecognizerLanguages | ForEach-Object { $_.LanguageTag }
"#;
    let Ok(out) = Command::new("powershell.exe")
        .creation_flags(CREATE_NO_WINDOW)
        .args(["-NoProfile", "-NonInteractive", "-Command", ps])
        .output()
    else {
        return Vec::new();
    };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

/// Run built-in Windows WinRT OCR on a PNG file (zero extra software, zero window popup)
pub fn run_windows_ocr(png_path: &Path, lang_hint: &str) -> Result<(String, String), String> {
    let ps_script = r#"
param([string]$ImgPath, [string]$LangHint)
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$null = [Windows.Storage.StorageFile, Windows.Storage, ContentType=WindowsRuntime]
$null = [Windows.Storage.FileAccessMode, Windows.Storage, ContentType=WindowsRuntime]
$null = [Windows.Graphics.Imaging.BitmapDecoder, Windows.Graphics.Imaging, ContentType=WindowsRuntime]
$null = [Windows.Graphics.Imaging.SoftwareBitmap, Windows.Graphics.Imaging, ContentType=WindowsRuntime]
$null = [Windows.Media.Ocr.OcrEngine, Windows.Foundation, ContentType=WindowsRuntime]
$null = [Windows.Globalization.Language, Windows.Globalization, ContentType=WindowsRuntime]

$asTaskGeneric = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object {
    $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1'
})[0]

function Await-WinRT($op, $resultType) {
    $task = $asTaskGeneric.MakeGenericMethod($resultType).Invoke($null, @($op))
    $task.Wait()
    return $task.Result
}

$langs = @([Windows.Media.Ocr.OcrEngine]::AvailableRecognizerLanguages)
if ($langs.Count -eq 0) {
    Write-Output "ERR::NO_OCR_LANGS"
    exit 0
}

$chosen = $null
if ($LangHint -and $LangHint -ne 'auto') {
    $prefix = ($LangHint.ToLower() -split '-')[0]
    $chosen = $langs | Where-Object { $_.LanguageTag.ToLower() -eq $LangHint.ToLower() -or $_.LanguageTag.ToLower().StartsWith($prefix) } | Select-Object -First 1
}
if (-not $chosen) {
    $chosen = [Windows.Media.Ocr.OcrEngine]::TryCreateFromUserProfileLanguages().RecognizerLanguage
}
if (-not $chosen) { $chosen = $langs[0] }

$engine = [Windows.Media.Ocr.OcrEngine]::TryCreateFromLanguage($chosen)
$file = Await-WinRT ([Windows.Storage.StorageFile]::GetFileFromPathAsync($ImgPath)) ([Windows.Storage.StorageFile])
$stream = Await-WinRT ($file.OpenAsync([Windows.Storage.FileAccessMode]::Read)) ([Windows.Storage.Streams.IRandomAccessStream])
$decoder = Await-WinRT ([Windows.Graphics.Imaging.BitmapDecoder]::CreateAsync($stream)) ([Windows.Graphics.Imaging.BitmapDecoder])
$bmp = Await-WinRT ($decoder.GetSoftwareBitmapAsync()) ([Windows.Graphics.Imaging.SoftwareBitmap])
$res = Await-WinRT ($engine.RecognizeAsync($bmp)) ([Windows.Media.Ocr.OcrResult])
$stream.Dispose()
Write-Output ("LANG::" + $chosen.LanguageTag)
Write-Output ("TEXT::" + ($res.Text -replace "`r?`n", " "))
"#;

    let script_path = core_manager::app_data_root().join("cache").join("omnis_ocr.ps1");
    if let Some(p) = script_path.parent() {
        let _ = fs::create_dir_all(p);
    }
    fs::write(&script_path, ps_script).map_err(|e| e.to_string())?;

    let out = Command::new("powershell.exe")
        .creation_flags(CREATE_NO_WINDOW)
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
            &script_path.to_string_lossy(),
            "-ImgPath",
            &png_path.to_string_lossy(),
            "-LangHint",
            lang_hint,
        ])
        .output()
        .map_err(|e| format!("Windows OCR failed to start: {e}"))?;

    let stdout = String::from_utf8_lossy(&out.stdout);
    let mut lang_used = String::new();
    let mut text = String::new();
    for line in stdout.lines() {
        if let Some(rest) = line.strip_prefix("ERR::") {
            return Err(format!("Windows OCR unavailable ({rest}). Install a Windows language pack or configure an OpenAI/Ollama Vision endpoint."));
        }
        if let Some(rest) = line.strip_prefix("LANG::") {
            lang_used = rest.trim().to_string();
        }
        if let Some(rest) = line.strip_prefix("TEXT::") {
            text = rest.trim().to_string();
        }
    }

    if !out.status.success() && text.is_empty() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!("Windows OCR error: {}", err.trim()));
    }

    Ok((text, lang_used))
}

fn translate_text_free(text: &str, src: &str, dst: &str) -> Result<String, String> {
    let sl = if src.is_empty() { "auto" } else { src };
    let tl = if dst.is_empty() { "en" } else { dst };

    // Primary: Google Translate public GTX endpoint (fast, supports JP/KR/ZH/EU, zero key)
    let url = format!(
        "https://translate.googleapis.com/translate_a/single?client=gtx&sl={}&tl={}&dt=t&q={}",
        urlencode(sl),
        urlencode(tl),
        urlencode(text)
    );
    if let Ok(resp) = ureq::get(&url)
        .set("User-Agent", "Omnis-Translator/3.0")
        .timeout(Duration::from_secs(8))
        .call()
    {
        if let Ok(v) = resp.into_json::<serde_json::Value>() {
            if let Some(arr) = v[0].as_array() {
                let mut joined = String::new();
                for seg in arr {
                    if let Some(part) = seg[0].as_str() {
                        joined.push_str(part);
                    }
                }
                if !joined.trim().is_empty() {
                    return Ok(joined.trim().to_string());
                }
            }
        }
    }

    // Fallback: MyMemory free translation API
    let pair = format!("{}|{}", if sl == "auto" { "ja" } else { sl }, tl);
    let mm_url = format!(
        "https://api.mymemory.translated.net/get?q={}&langpair={}",
        urlencode(text),
        urlencode(&pair)
    );
    let resp = ureq::get(&mm_url)
        .set("User-Agent", "Omnis-Translator/3.0")
        .timeout(Duration::from_secs(8))
        .call()
        .map_err(|e| format!("translation request failed: {e}"))?;
    let v: serde_json::Value = resp.into_json().map_err(|e| e.to_string())?;
    if let Some(tr) = v["responseData"]["translatedText"].as_str() {
        if !tr.trim().is_empty() {
            return Ok(tr.trim().to_string());
        }
    }
    Err("translation service returned empty output".into())
}

fn translate_via_openai_vision(b64_png: &str, cfg: &TranslatorConfig) -> Result<(String, String), String> {
    if cfg.api_url.trim().is_empty() {
        return Err("Custom API URL is empty".into());
    }
    let model = if cfg.api_model.trim().is_empty() { "gpt-4o-mini" } else { cfg.api_model.trim() };
    let prompt = format!(
        "Read any in-game dialogue or UI text in this screenshot (source language hint: {}) and translate it cleanly into {}. Reply ONLY with JSON: {{\"original\":\"...\",\"translated\":\"...\"}}",
        cfg.source_lang, cfg.target_lang
    );
    let body = serde_json::json!({
        "model": model,
        "messages": [{
            "role": "user",
            "content": [
                { "type": "text", "text": prompt },
                { "type": "image_url", "image_url": { "url": format!("data:image/png;base64,{b64_png}") } }
            ]
        }],
        "max_tokens": 300
    });
    let mut req = ureq::post(cfg.api_url.trim())
        .set("Content-Type", "application/json")
        .timeout(Duration::from_secs(20));
    if !cfg.api_key.trim().is_empty() {
        req = req.set("Authorization", &format!("Bearer {}", cfg.api_key.trim()));
    }
    let resp = req.send_json(body).map_err(|e| format!("Custom AI endpoint failed: {e}"))?;
    let v: serde_json::Value = resp.into_json().map_err(|e| e.to_string())?;
    let content = v["choices"][0]["message"]["content"].as_str().unwrap_or("").trim();
    if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(content) {
        let orig = parsed["original"].as_str().unwrap_or("").to_string();
        let tr = parsed["translated"].as_str().unwrap_or(content).to_string();
        return Ok((orig, tr));
    }
    Ok((String::new(), content.to_string()))
}

pub fn translate_frame(data_url: &str, source_override: Option<String>) -> TranslateResult {
    let t0 = Instant::now();
    let cfg = load_config();
    let src_lang = source_override.unwrap_or_else(|| cfg.source_lang.clone());

    let b64 = data_url
        .split_once("base64,")
        .map(|(_, b)| b)
        .unwrap_or(data_url)
        .trim();

    if cfg.provider == "openai" && !cfg.api_url.trim().is_empty() {
        return match translate_via_openai_vision(b64, &cfg) {
            Ok((orig, tr)) => TranslateResult {
                ok: true,
                original: orig,
                translated: tr,
                ocr_lang: "vision-ai".into(),
                cached: false,
                elapsed_ms: t0.elapsed().as_millis() as u64,
                error: String::new(),
            },
            Err(e) => TranslateResult {
                ok: false,
                original: String::new(),
                translated: String::new(),
                ocr_lang: "vision-ai".into(),
                cached: false,
                elapsed_ms: t0.elapsed().as_millis() as u64,
                error: e,
            },
        };
    }

    let png_bytes = match b64_decode(b64) {
        Ok(b) if b.len() > 32 => b,
        _ => {
            return TranslateResult {
                ok: false,
                original: String::new(),
                translated: String::new(),
                ocr_lang: String::new(),
                cached: false,
                elapsed_ms: t0.elapsed().as_millis() as u64,
                error: "invalid frame image data".into(),
            }
        }
    };

    let tmp_png = core_manager::app_data_root().join("cache").join("ocr_frame.png");
    if let Some(p) = tmp_png.parent() {
        let _ = fs::create_dir_all(p);
    }
    if let Err(e) = fs::write(&tmp_png, &png_bytes) {
        return TranslateResult {
            ok: false,
            original: String::new(),
            translated: String::new(),
            ocr_lang: String::new(),
            cached: false,
            elapsed_ms: t0.elapsed().as_millis() as u64,
            error: e.to_string(),
        };
    }

    let (ocr_text, ocr_lang) = match run_windows_ocr(&tmp_png, &src_lang) {
        Ok(r) => r,
        Err(e) => {
            return TranslateResult {
                ok: false,
                original: String::new(),
                translated: String::new(),
                ocr_lang: String::new(),
                cached: false,
                elapsed_ms: t0.elapsed().as_millis() as u64,
                error: e,
            }
        }
    };

    if ocr_text.trim().is_empty() {
        return TranslateResult {
            ok: true,
            original: String::new(),
            translated: "(No readable text detected in this frame — try when a dialogue box is visible.)".into(),
            ocr_lang,
            cached: false,
            elapsed_ms: t0.elapsed().as_millis() as u64,
            error: String::new(),
        };
    }

    let cache_key = format!("{}|{}|{}", src_lang, cfg.target_lang, ocr_text);
    if let Ok(c) = cache().lock() {
        if let Some(hit) = c.get(&cache_key) {
            return TranslateResult {
                ok: true,
                original: ocr_text,
                translated: hit.clone(),
                ocr_lang,
                cached: true,
                elapsed_ms: t0.elapsed().as_millis() as u64,
                error: String::new(),
            };
        }
    }

    match translate_text_free(&ocr_text, &src_lang, &cfg.target_lang) {
        Ok(tr) => {
            if let Ok(mut c) = cache().lock() {
                if c.len() > 256 { c.clear(); }
                c.insert(cache_key, tr.clone());
            }
            TranslateResult {
                ok: true,
                original: ocr_text,
                translated: tr,
                ocr_lang,
                cached: false,
                elapsed_ms: t0.elapsed().as_millis() as u64,
                error: String::new(),
            }
        }
        Err(e) => TranslateResult {
            ok: false,
            original: ocr_text,
            translated: String::new(),
            ocr_lang,
            cached: false,
            elapsed_ms: t0.elapsed().as_millis() as u64,
            error: e,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_ocr_enumerates_installed_languages() {
        let langs = list_ocr_languages();
        println!("Installed Windows WinRT OCR languages: {:?}", langs);
        assert!(!langs.is_empty(), "Windows 11 should expose at least one WinRT OCR language");
    }
}
