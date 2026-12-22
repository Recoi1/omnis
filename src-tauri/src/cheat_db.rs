/*
 * Omnis 1-Click Verified Cheat Database Fetcher (libretro-database)
 *
 * Queries the open community `libretro/libretro-database` GitHub repo to find and parse
 * verified `.cht` files for GB, GBC, GBA, NES, SNES, N64, Genesis, PS1, NDS, and PSP
 * into one-click toggleable Omnis cheats — zero manual hex typing!
 */
use serde::Serialize;
use std::collections::HashMap;
use std::time::Duration;

#[derive(Clone, Serialize)]
pub struct FetchedCheat {
    pub name: String,
    pub code: String,
}

#[derive(Clone, Serialize)]
pub struct CheatFetchResult {
    pub ok: bool,
    pub matched_file: String,
    pub cheats: Vec<FetchedCheat>,
    pub error: String,
}

fn libretro_cht_folder(sys: &str) -> Option<&'static str> {
    match sys {
        "gb" => Some("Nintendo - Game Boy"),
        "gbc" => Some("Nintendo - Game Boy Color"),
        "gba" => Some("Nintendo - Game Boy Advance"),
        "nes" => Some("Nintendo - Nintendo Entertainment System"),
        "snes" => Some("Nintendo - Super Nintendo Entertainment System"),
        "n64" => Some("Nintendo - Nintendo 64"),
        "nds" => Some("Nintendo - Nintendo DS"),
        "gen" => Some("Sega - Mega Drive - Genesis"),
        "ps1" => Some("Sony - PlayStation"),
        "psp" => Some("Sony - PlayStation Portable"),
        "pce" => Some("NEC - PC Engine - TurboGrafx 16"),
        "sat" => Some("Sega - Saturn"),
        "dc" => Some("Sega - Dreamcast"),
        _ => None,
    }
}

fn urlencode_path(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => out.push(b as char),
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

fn tokenize(s: &str) -> Vec<String> {
    s.to_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|t| t.len() >= 2 && !matches!(*t, "usa" | "eur" | "jpn" | "rev" | "the" | "and" | "version" | "cht"))
        .map(|t| t.to_string())
        .collect()
}

/// Parse RetroArch `.cht` text into clean Omnis cheats
pub fn parse_cht_text(content: &str) -> Vec<FetchedCheat> {
    let mut descs: HashMap<usize, String> = HashMap::new();
    let mut codes: HashMap<usize, String> = HashMap::new();
    let mut max_idx = 0usize;

    for line in content.lines() {
        let t = line.trim();
        if !t.starts_with("cheat") { continue; }
        let Some((k, v)) = t.split_once('=') else { continue };
        let k = k.trim();
        let val = v.trim().trim_matches('"').trim();
        if let Some(rest) = k.strip_prefix("cheat") {
            if let Some((num_s, field)) = rest.split_once('_') {
                if let Ok(idx) = num_s.parse::<usize>() {
                    max_idx = max_idx.max(idx + 1);
                    if field == "desc" {
                        descs.insert(idx, val.to_string());
                    } else if field == "code" {
                        codes.insert(idx, val.replace('+', " "));
                    }
                }
            }
        }
    }

    let mut out = Vec::new();
    for i in 0..max_idx.min(250) {
        if let Some(code) = codes.get(&i) {
            if code.is_empty() { continue; }
            let name = descs
                .get(&i)
                .cloned()
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| format!("Cheat #{}", i + 1));
            out.push(FetchedCheat {
                name,
                code: code.clone(),
            });
        }
    }
    out
}

pub fn fetch_verified_cheats(game_name: &str, sys: &str) -> CheatFetchResult {
    let Some(folder) = libretro_cht_folder(sys) else {
        return CheatFetchResult {
            ok: false,
            matched_file: String::new(),
            cheats: Vec::new(),
            error: format!("No cheat database folder mapped for '{sys}'"),
        };
    };

    // 1. Try exact raw file match first (super fast, avoids GitHub API rate limits!)
    let clean_stem = game_name
        .trim()
        .trim_end_matches(".zip")
        .trim_end_matches(".7z");
    let raw_candidates = [
        format!("{clean_stem}.cht"),
        format!("{clean_stem} (USA).cht"),
        format!("{clean_stem} (USA, Europe).cht"),
    ];
    for cand in &raw_candidates {
        let url = format!(
            "https://raw.githubusercontent.com/libretro/libretro-database/master/cht/{}/{}",
            urlencode_path(folder),
            urlencode_path(cand)
        );
        if let Ok(resp) = ureq::get(&url)
            .set("User-Agent", "Omnis-CheatDB/3.0")
            .timeout(Duration::from_secs(7))
            .call()
        {
            if let Ok(txt) = resp.into_string() {
                let parsed = parse_cht_text(&txt);
                if !parsed.is_empty() {
                    return CheatFetchResult {
                        ok: true,
                        matched_file: cand.clone(),
                        cheats: parsed,
                        error: String::new(),
                    };
                }
            }
        }
    }

    // 2. Fuzzy search GitHub tree for the system folder
    let q_tokens = tokenize(game_name);
    if q_tokens.is_empty() {
        return CheatFetchResult {
            ok: false, matched_file: String::new(), cheats: Vec::new(),
            error: "Could not derive search terms from game title".into(),
        };
    }

    let api_url = format!(
        "https://api.github.com/repos/libretro/libretro-database/contents/cht/{}",
        urlencode_path(folder)
    );
    let resp = match ureq::get(&api_url)
        .set("User-Agent", "Omnis-CheatDB/3.0")
        .timeout(Duration::from_secs(10))
        .call()
    {
        Ok(r) => r,
        Err(e) => {
            return CheatFetchResult {
                ok: false, matched_file: String::new(), cheats: Vec::new(),
                error: format!("Could not query libretro-database: {e}"),
            }
        }
    };

    let Ok(val) = resp.into_json::<serde_json::Value>() else {
        return CheatFetchResult {
            ok: false, matched_file: String::new(), cheats: Vec::new(),
            error: "Invalid directory response from cheat database".into(),
        };
    };
    let Some(arr) = val.as_array() else {
        return CheatFetchResult {
            ok: false, matched_file: String::new(), cheats: Vec::new(),
            error: "Unexpected cheat database format".into(),
        };
    };

    let mut best: Option<(i32, String, String)> = None;
    for entry in arr {
        let Some(fname) = entry["name"].as_str() else { continue };
        if !fname.ends_with(".cht") { continue; }
        let f_tokens = tokenize(fname);
        let mut score = 0i32;
        let mut hits = 0usize;
        for qt in &q_tokens {
            if f_tokens.contains(qt) {
                score += 30;
                hits += 1;
            }
        }
        if hits == 0 { continue; }
        if hits == q_tokens.len() { score += 50; }
        if fname.contains("(USA)") { score += 10; }
        if fname.contains("GameShark") || fname.contains("Action Replay") { score += 4; }
        score -= (f_tokens.len() as i32 - hits as i32).max(0) * 3;
        let dl = entry["download_url"].as_str().unwrap_or("").to_string();
        if !dl.is_empty() && best.as_ref().map(|b| score > b.0).unwrap_or(true) {
            best = Some((score, fname.to_string(), dl));
        }
    }

    let Some((_, fname, dl_url)) = best else {
        return CheatFetchResult {
            ok: false, matched_file: String::new(), cheats: Vec::new(),
            error: format!("No verified cheat file found for '{game_name}' in {folder}"),
        };
    };

    match ureq::get(&dl_url)
        .set("User-Agent", "Omnis-CheatDB/3.0")
        .timeout(Duration::from_secs(10))
        .call()
    {
        Ok(r) => match r.into_string() {
            Ok(txt) => {
                let parsed = parse_cht_text(&txt);
                CheatFetchResult {
                    ok: !parsed.is_empty(),
                    matched_file: fname,
                    cheats: parsed,
                    error: String::new(),
                }
            }
            Err(e) => CheatFetchResult { ok: false, matched_file: fname, cheats: Vec::new(), error: e.to_string() },
        },
        Err(e) => CheatFetchResult { ok: false, matched_file: fname, cheats: Vec::new(), error: e.to_string() },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_libretro_cht_format_cleanly() {
        let sample = r#"
cheats = 2
cheat0_desc = "Infinite Master Balls"
cheat0_code = "010138D5"
cheat0_enable = false
cheat1_desc = "Walk Through Walls"
cheat1_code = "010138CD+010139CD"
cheat1_enable = false
"#;
        let out = parse_cht_text(sample);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].name, "Infinite Master Balls");
        assert_eq!(out[0].code, "010138D5");
        assert_eq!(out[1].code, "010138CD 010139CD");
    }
}
