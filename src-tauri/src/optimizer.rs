/*
 * Omnis Per-Game Auto-Optimizer & Curated Compatibility Database
 *
 * Keyed by system + normalized title tokens (and optional CRC32/MD5 hash),
 * recommends optimal display, shader, 3D scale, dual-screen layout, run-ahead,
 * widescreen, and compatibility hints so games look and run great out of the box
 * with zero tweaking — plus a 1-click toggle back to Vanilla.
 */
use serde::Serialize;

#[derive(Clone, Serialize)]
pub struct GameProfile {
    pub matched: bool,
    pub profile_id: String,
    pub label: String,
    pub summary: String,
    pub tips: Vec<String>,
    /// Suggested partial game config overrides (applied only when user enables Auto-Optimize)
    pub cfg: ProfileSettings,
}

#[derive(Clone, Serialize)]
pub struct ProfileSettings {
    pub filter: String,      // "pixelated" | "smooth"
    pub shader: String,      // "none" | "crt" | "lcd" | "scanlines"
    pub scale: String,       // "fit" | "integer" | "stretch"
    pub res3d: u8,           // 1 | 2 | 3
    pub widescreen: bool,
    pub ds_layout: String,   // "stacked" | "side" | "hybrid" | "swapped"
    pub run_ahead: u8,       // 0 | 1 | 2
    pub auto_save: bool,
}

struct Rule {
    id: &'static str,
    sys: &'static str,
    keywords: &'static [&'static str],
    label: &'static str,
    summary: &'static str,
    tips: &'static [&'static str],
    filter: &'static str,
    shader: &'static str,
    scale: &'static str,
    res3d: u8,
    widescreen: bool,
    ds_layout: &'static str,
    run_ahead: u8,
    auto_save: bool,
}

const RULES: &[Rule] = &[
    // --- GameCube / Wii ---
    Rule {
        id: "gc-sunshine",
        sys: "gc",
        keywords: &["sunshine"],
        label: "Super Mario Sunshine — HD Clean Profile",
        summary: "2x HD internal resolution, smooth filtering, auto-save disabled for Dolphin stability, heat-shimmer friendly setup.",
        tips: &[
            "Use Dolphin's hybrid shaders (auto-configured by Omnis) to eliminate intro cutscene stutter.",
            "Right-trigger half-press works smoothly on Xbox/PS analog triggers.",
        ],
        filter: "smooth", shader: "none", scale: "fit", res3d: 2, widescreen: false, ds_layout: "stacked", run_ahead: 0, auto_save: false,
    },
    Rule {
        id: "gc-windwaker",
        sys: "gc",
        keywords: &["wind", "waker"],
        label: "The Legend of Zelda: Wind Waker — 3x Cel-Shaded HD",
        summary: "3x internal resolution + 16:9 widescreen makes cel-shading razor sharp at 60Hz.",
        tips: &["Cel-shaded visuals scale cleanly to 3x even on mid-range GPUs."],
        filter: "smooth", shader: "none", scale: "fit", res3d: 3, widescreen: true, ds_layout: "stacked", run_ahead: 0, auto_save: false,
    },
    Rule {
        id: "gc-melee",
        sys: "gc",
        keywords: &["melee"],
        label: "Super Smash Bros. Melee — Low-Latency Tournament",
        summary: "2x crisp scale, 4:3 exact aspect, zero post-processing latency for responsive inputs.",
        tips: &["Use a wired Xbox/PS/GC controller for lowest input lag."],
        filter: "smooth", shader: "none", scale: "fit", res3d: 2, widescreen: false, ds_layout: "stacked", run_ahead: 0, auto_save: false,
    },
    Rule {
        id: "gc-metroid-prime",
        sys: "gc",
        keywords: &["metroid", "prime"],
        label: "Metroid Prime — 2x Atmospheric HD",
        summary: "2x resolution + 16:9 widescreen; visor effects remain clean without flicker.",
        tips: &["Keep resolution at 2x if visor thermal/x-ray transitions dip in framerate."],
        filter: "smooth", shader: "none", scale: "fit", res3d: 2, widescreen: true, ds_layout: "stacked", run_ahead: 0, auto_save: false,
    },
    Rule {
        id: "gc-ttyd",
        sys: "gc",
        keywords: &["thousand", "year", "door"],
        label: "Paper Mario: TTYD — 3x Paper Crisp",
        summary: "3x scale makes the 2D paper sprites & 3D environments look remastered.",
        tips: &["Keep 4:3 aspect ratio so curtain/bounding-box transitions stay glitch-free."],
        filter: "smooth", shader: "none", scale: "fit", res3d: 3, widescreen: false, ds_layout: "stacked", run_ahead: 0, auto_save: false,
    },
    // --- Nintendo DS ---
    Rule {
        id: "nds-pokemon-gen5",
        sys: "nds",
        keywords: &["pokemon", "black"],
        label: "Pokémon Gen 5 — Hybrid Dual-Screen",
        summary: "Hybrid layout enlarges the main battle/overworld screen while keeping the C-Gear & touch menu clickable on the right.",
        tips: &["Press F6 anytime to cycle Stacked / Side-by-Side / Hybrid layouts."],
        filter: "pixelated", shader: "lcd", scale: "fit", res3d: 1, widescreen: false, ds_layout: "hybrid", run_ahead: 0, auto_save: true,
    },
    Rule {
        id: "nds-pokemon-white",
        sys: "nds",
        keywords: &["pokemon", "white"],
        label: "Pokémon White — Hybrid Dual-Screen",
        summary: "Hybrid layout enlarges the main battle/overworld screen while keeping touch battle menus clickable on the right.",
        tips: &["Press F6 anytime to cycle Stacked / Side-by-Side / Hybrid layouts."],
        filter: "pixelated", shader: "lcd", scale: "fit", res3d: 1, widescreen: false, ds_layout: "hybrid", run_ahead: 0, auto_save: true,
    },
    Rule {
        id: "nds-pokemon-gen4",
        sys: "nds",
        keywords: &["pokemon", "platinum"],
        label: "Pokémon Platinum — Hybrid LCD Profile",
        summary: "Crisp LCD grid + Hybrid layout with big top screen and accessible Pokétch / battle touch screen.",
        tips: &["Press F6 to switch back to classic Stacked DS view."],
        filter: "pixelated", shader: "lcd", scale: "fit", res3d: 1, widescreen: false, ds_layout: "hybrid", run_ahead: 0, auto_save: true,
    },
    Rule {
        id: "nds-heartgold-soulsilver",
        sys: "nds",
        keywords: &["heartgold"],
        label: "Pokémon HeartGold — Side-by-Side Touch",
        summary: "Side-by-Side gives equal room to the top screen and always-on touch menu.",
        tips: &["Click directly on the right screen to tap touch buttons."],
        filter: "pixelated", shader: "lcd", scale: "fit", res3d: 1, widescreen: false, ds_layout: "side", run_ahead: 0, auto_save: true,
    },
    Rule {
        id: "nds-soulsilver",
        sys: "nds",
        keywords: &["soulsilver"],
        label: "Pokémon SoulSilver — Side-by-Side Touch",
        summary: "Side-by-Side gives equal room to the top screen and always-on touch menu.",
        tips: &["Click directly on the right screen to tap touch buttons."],
        filter: "pixelated", shader: "lcd", scale: "fit", res3d: 1, widescreen: false, ds_layout: "side", run_ahead: 0, auto_save: true,
    },
    Rule {
        id: "nds-mkds",
        sys: "nds",
        keywords: &["mario", "kart"],
        label: "Mario Kart DS — Hybrid Racer",
        summary: "Large race view + compact minimap on the side for crisp arcade racing.",
        tips: &["Hold Tab or toggle 2x to skip between Grand Prix trophies."],
        filter: "pixelated", shader: "none", scale: "fit", res3d: 1, widescreen: false, ds_layout: "hybrid", run_ahead: 0, auto_save: true,
    },
    // --- Game Boy / GBC / GBA ---
    Rule {
        id: "gbc-pokemon",
        sys: "gbc",
        keywords: &["pokemon"],
        label: "Pokémon GBC — Authentic LCD + Instant Resume",
        summary: "Subtle handheld LCD matrix, pixel-sharp scaling, 1-frame Run-Ahead & auto-save on exit.",
        tips: &["RetroAchievements work natively on GB/GBC with ares!"],
        filter: "pixelated", shader: "lcd", scale: "fit", res3d: 1, widescreen: false, ds_layout: "stacked", run_ahead: 1, auto_save: true,
    },
    Rule {
        id: "gba-pokemon",
        sys: "gba",
        keywords: &["pokemon"],
        label: "Pokémon GBA — Crisp Handheld LCD",
        summary: "Sharp 3:2 pixel scaling with subtle LCD grid and instant auto-resume.",
        tips: &["Hold Tab for fast-forward grinding in tall grass."],
        filter: "pixelated", shader: "lcd", scale: "fit", res3d: 1, widescreen: false, ds_layout: "stacked", run_ahead: 0, auto_save: true,
    },
    Rule {
        id: "gba-metroid",
        sys: "gba",
        keywords: &["metroid"],
        label: "Metroid GBA — Zero-Blur Action",
        summary: "Sharp pixel scaling with zero blur for tight wall-jumping and aiming.",
        tips: &["Enable Turbo B in Controls for rapid beam fire."],
        filter: "pixelated", shader: "lcd", scale: "fit", res3d: 1, widescreen: false, ds_layout: "stacked", run_ahead: 0, auto_save: true,
    },
    // --- SNES / NES / Genesis (1-frame Run-Ahead + CRT) ---
    Rule {
        id: "snes-super-metroid",
        sys: "snes",
        keywords: &["super", "metroid"],
        label: "Super Metroid — CRT + 1-Frame Run-Ahead",
        summary: "Authentic CRT scanlines with 1-frame Run-Ahead for razor-sharp wall-jumps and mockballs.",
        tips: &["Try the built-in Speedrun Split Timer in the play bar!"],
        filter: "pixelated", shader: "crt", scale: "fit", res3d: 1, widescreen: false, ds_layout: "stacked", run_ahead: 1, auto_save: true,
    },
    Rule {
        id: "snes-smw",
        sys: "snes",
        keywords: &["super", "mario", "world"],
        label: "Super Mario World — Low-Latency 1-Frame Run-Ahead",
        summary: "1-frame Run-Ahead cuts emulator latency below original hardware + warm CRT mask.",
        tips: &["Soft-patch Kaizo or ROM hacks automatically by placing a matching .bps file beside the ROM."],
        filter: "pixelated", shader: "crt", scale: "fit", res3d: 1, widescreen: false, ds_layout: "stacked", run_ahead: 1, auto_save: true,
    },
    Rule {
        id: "snes-chrono",
        sys: "snes",
        keywords: &["chrono", "trigger"],
        label: "Chrono Trigger — Warm CRT RPG",
        summary: "Rich CRT scanlines designed for 16-bit pixel art + automatic resume on exit.",
        tips: &["Use Cloud Save Sync to keep your playthrough synced across devices."],
        filter: "pixelated", shader: "crt", scale: "fit", res3d: 1, widescreen: false, ds_layout: "stacked", run_ahead: 0, auto_save: true,
    },
    Rule {
        id: "nes-action",
        sys: "nes",
        keywords: &["mario"],
        label: "NES Classic — 1-Frame Run-Ahead + CRT",
        summary: "Ultra-responsive 1-frame Run-Ahead for tight NES platforming with classic CRT glow.",
        tips: &["RetroAchievements & Netplay co-op both work natively on ares NES."],
        filter: "pixelated", shader: "crt", scale: "fit", res3d: 1, widescreen: false, ds_layout: "stacked", run_ahead: 1, auto_save: true,
    },
    Rule {
        id: "gen-sonic",
        sys: "gen",
        keywords: &["sonic"],
        label: "Sonic Genesis — CRT Waterfall Blend + Run-Ahead",
        summary: "CRT shader restores Sega's intended dithering transparency (like Green Hill waterfalls) + 1-frame Run-Ahead.",
        tips: &["Genesis games used CRT horizontal bleed for transparency effects."],
        filter: "pixelated", shader: "crt", scale: "fit", res3d: 1, widescreen: false, ds_layout: "stacked", run_ahead: 1, auto_save: true,
    },
    // --- N64 / PS1 / PS2 / PSP ---
    Rule {
        id: "n64-zelda",
        sys: "n64",
        keywords: &["zelda"],
        label: "Zelda N64 — paraLLEl-RDP Accurate + CRT",
        summary: "Accurate N64 hardware rendering via ares + subtle CRT scanlines.",
        tips: &["Tip: Native 4K/120fps PC Recomp ports exist for OoT (Ship of Harkinian) and Majora's Mask (Zelda64Recomp)!"],
        filter: "smooth", shader: "scanlines", scale: "fit", res3d: 1, widescreen: false, ds_layout: "stacked", run_ahead: 0, auto_save: true,
    },
    Rule {
        id: "n64-sm64",
        sys: "n64",
        keywords: &["mario", "64"],
        label: "Super Mario 64 — Crisp Analog Profile",
        summary: "Clean N64 rendering with optimal analog stick calibration.",
        tips: &["Tip: Native PC port (sm64coopdx) is also supported in Omnis's PC Recomp Hub."],
        filter: "smooth", shader: "none", scale: "fit", res3d: 1, widescreen: false, ds_layout: "stacked", run_ahead: 0, auto_save: true,
    },
    Rule {
        id: "ps1-rpg",
        sys: "ps1",
        keywords: &["final", "fantasy"],
        label: "Final Fantasy PS1 — CRT Pre-Rendered Blend",
        summary: "Subtle CRT scanlines soften PS1 dithering and make pre-rendered backgrounds shine.",
        tips: &["Multi-disc .m3u playlists unlock the in-game Disc Swapper automatically."],
        filter: "pixelated", shader: "crt", scale: "fit", res3d: 1, widescreen: false, ds_layout: "stacked", run_ahead: 0, auto_save: true,
    },
    Rule {
        id: "psp-hd",
        sys: "psp",
        keywords: &["god", "of", "war"],
        label: "PSP Action — 2x Widescreen HD",
        summary: "2x PSP internal resolution in native 16:9 widescreen.",
        tips: &["Load HD Texture Packs directly in Game Settings -> Graphics."],
        filter: "smooth", shader: "none", scale: "fit", res3d: 2, widescreen: true, ds_layout: "stacked", run_ahead: 0, auto_save: true,
    },
];

fn normalize_title(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { ' ' })
        .collect()
}

/// System-level sensible default profile when no game-specific rule matches
fn system_default_profile(sys: &str) -> GameProfile {
    let (label, summary, filter, shader, res3d, widescreen, ds_layout, run_ahead, auto_save) = match sys {
        "gb" | "gbc" | "gba" | "ws" | "ngp" | "lynx" | "pokemini" => (
            "Handheld LCD Preset",
            "Crisp pixel scaling with subtle handheld LCD subpixel grid.",
            "pixelated", "lcd", 1, false, "stacked", if sys == "gb" || sys == "gbc" { 1 } else { 0 }, true,
        ),
        "nds" | "3ds" => (
            "Dual-Screen Hybrid Preset",
            "Enlarged primary screen with clickable touch screen beside it (press F6 to cycle).",
            "pixelated", "lcd", 1, false, "hybrid", 0, true,
        ),
        "nes" | "snes" | "gen" | "mcd" | "pce" | "neogeo" | "ps1" | "sat" => (
            "Classic 240p CRT Preset",
            "Warm CRT scanlines restore authentic 8/16/32-bit pixel blending + low-latency Run-Ahead.",
            "pixelated", "crt", 1, false, "stacked", if matches!(sys, "nes" | "snes" | "gen") { 1 } else { 0 }, true,
        ),
        "gc" | "psp" | "dc" | "ps2" | "x360" => (
            "Modern 3D HD Preset",
            "2x crisp internal resolution with smooth filtering.",
            "smooth", "none", 2, sys == "psp" || sys == "x360", "stacked", 0, sys != "gc",
        ),
        _ => (
            "Clean Native Preset",
            "Sharp native aspect ratio with automatic resume.",
            "pixelated", "none", 1, false, "stacked", 0, true,
        ),
    };
    GameProfile {
        matched: false,
        profile_id: format!("sys-{sys}"),
        label: label.to_string(),
        summary: summary.to_string(),
        tips: vec!["You can toggle between Omnis Optimized and Vanilla anytime in Game Settings.".into()],
        cfg: ProfileSettings {
            filter: filter.to_string(),
            shader: shader.to_string(),
            scale: "fit".to_string(),
            res3d,
            widescreen,
            ds_layout: ds_layout.to_string(),
            run_ahead,
            auto_save,
        },
    }
}

pub fn recommend_profile(title: &str, sys: &str) -> GameProfile {
    let norm = normalize_title(title);
    for rule in RULES {
        if rule.sys != sys {
            continue;
        }
        if rule.keywords.iter().all(|kw| norm.contains(kw)) {
            return GameProfile {
                matched: true,
                profile_id: rule.id.to_string(),
                label: rule.label.to_string(),
                summary: rule.summary.to_string(),
                tips: rule.tips.iter().map(|s| s.to_string()).collect(),
                cfg: ProfileSettings {
                    filter: rule.filter.to_string(),
                    shader: rule.shader.to_string(),
                    scale: rule.scale.to_string(),
                    res3d: rule.res3d,
                    widescreen: rule.widescreen,
                    ds_layout: rule.ds_layout.to_string(),
                    run_ahead: rule.run_ahead,
                    auto_save: rule.auto_save,
                },
            };
        }
    }
    system_default_profile(sys)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_sunshine_and_pokemon_crystal() {
        let s = recommend_profile("Super Mario Sunshine (USA).nkit.iso", "gc");
        assert!(s.matched);
        assert_eq!(s.profile_id, "gc-sunshine");
        assert_eq!(s.cfg.res3d, 2);
        assert!(!s.cfg.auto_save);

        let p = recommend_profile("Pokemon - Crystal Version (USA)", "gbc");
        assert!(p.matched);
        assert_eq!(p.cfg.shader, "lcd");
        assert_eq!(p.cfg.run_ahead, 1);

        let fallback = recommend_profile("Obscure Unknown Game", "snes");
        assert!(!fallback.matched);
        assert_eq!(fallback.cfg.shader, "crt");
    }
}
