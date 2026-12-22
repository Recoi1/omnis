<div align="center">

<img src="dist/assets/hero-crimson.jpg" alt="Omnis — All-in-One Native Emulator" width="100%" style="border-radius:10px;max-width:920px;" />

# O M N I S

**The All-in-One Native Desktop Gaming & Emulation Platform for Windows**

*46 Systems · 100% Native Rust + C/C++ · Real WebGL2 CRT Shaders · Zero-Config Cloud Sync, Netplay & Remote Co-Op · Console Big Picture OS · Zero GPL in Installer*

<p>
  <a href="https://github.com/Recoi1/omnis/releases/latest">
    <img src="https://img.shields.io/github/v/release/Recoi1/omnis?color=dc143c&label=Latest%20Release&style=for-the-badge" alt="Latest Release" />
  </a>
  <a href="https://github.com/Recoi1/omnis/releases">
    <img src="https://img.shields.io/github/downloads/Recoi1/omnis/total?color=b80f30&label=Downloads&style=for-the-badge" alt="Downloads" />
  </a>
  <img src="https://img.shields.io/badge/Systems-46%20Consoles-1a0a10?style=for-the-badge&logoColor=white&labelColor=dc143c" alt="46 Consoles" />
  <img src="https://img.shields.io/badge/Platform-Windows%2010%2F11-1a0a10?style=for-the-badge&logo=windows&logoColor=white&labelColor=8a0c26" alt="Windows 10/11" />
  <img src="https://img.shields.io/badge/Engine-Rust%20%2B%20Tauri%20v2-1a0a10?style=for-the-badge&logo=rust&logoColor=white&labelColor=8a0c26" alt="Rust + Tauri v2" />
</p>

<h3>
  <a href="https://github.com/Recoi1/omnis/releases/latest">⬇ Download Omnis v4.0.0 ("The Omnis 100") for Windows (.exe / .msi)</a>
</h3>

</div>

---

## Why Switch to Omnis?

Most retro setups force you to juggle RetroArch's maze of menus, 10 standalone emulators, third-party cloud sync scripts, Parsec, Steam ROM Manager, Lunar IPS, and paid BigBox frontends.

**Omnis unifies everything into one fast, native ~10 MB Windows desktop app** styled in the **Crimson Eye** theme — drop in a folder (or try 1-click free legal Homebrew with zero ROMs), click a cover, and play immediately.

---

## New in v4.0.0 — "The Omnis 100" Power Suite

Omnis v4.0.0 adds **100 new power features** organized cleanly inside the **Omnis Hub** (zero top-bar clutter), plus upgraded hardware-accurate GameCube, Dreamcast, Xbox 360, and PSP-3000 controller artwork:

| Pillar | Highlights |
| :--- | :--- |
| **1. Gameplay & Emulation Magic** | GGPO-style Rollback Netcode engine, EPX-2x / Real-ESRGAN Texture Upscaler, 16:9/21:9 Widescreen & 60/120 FPS Patch DB, AI RPG Voice-Acting TTS, Multibox Shiny Hunter, Virtual Link Cable IPC (`55440`), Virtual Peripherals (Boktai Solar / Tilt / Mic / Rumble), Daltonization filters & **Xbox-Style 6-Slot Quick Resume**. |
| **2. Speedrunning, TAS & Competitive** | LiveSplit `.lss` Auto-Splitter & Timer HUD, Input Telemetry HUD, TAS Studio Piano-Roll Editor (`.omnis-tas`), Memory Watch RAM Dashboard, Live **Pokémon Gen 1–2 RAM Party HUD**, Automated Nuzlocke Companion, Daily/Weekly Challenges & RNG LCG Predictor. |
| **3. Visuals & Display Tech** | HDR10 Phosphor Bloom, 120Hz OLED Black Frame Insertion (BFI), Node Shader Graph & xBRZ Upscaler, **Dual-Screen Multi-Monitor Pop-Out Window** (DS/3DS/Wii U), TATE 90° Rotation, VR Stereoscopic 3D SBS & Toggleable Console Boot Intros. |
| **4. Library & Discovery** | Game Roulette Wheel, HowLongToBeat Estimator, Smart Collections, 1977–2026 History Timeline, **3D Virtual Game Shelf**, Multi-Disc `.m3u` Auto-Grouper, Legal ROM Hack Patch Catalog, Regional Stacker & Annual **Omnis Wrapped** Heatmap. |
| **5. Social & Multiplayer** | LAN UDP Netplay Lobby Browser (`55441`), Pass-the-Controller Hotseat Online, **Synchronized Watch-Party Theater** (port `55442`, up to 8 friends + emoji reactions), Community Controller Layouts & Double-Elimination Tournament Brackets. |
| **6. Controls & Hardware** | DualSense Adaptive Trigger Profiles (GameCube soft/click detent, recoil, bow), Gyro-to-Aim, Light-Gun Zapper mode, Wheel FFB, Fightstick SOCD Cleaner, Macro Recorder, Real Win32 XInput Wireless Battery Monitor, **OpenRGB / Chroma RGB Lighting Sync** & Offline Voice Commands. |
| **7. Audio & Music Studio** | Standalone Chiptune/VGM Jukebox (`.spc`, `.nsf`, `.gbs`, `.vgm`, `.wav`), Sound-Channel Mixer, MSU-1 Orchestral Packs, Fast-Forward Pitch Lock, Binaural HRTF 3D, Rhythm Latency Calibrator, Live **CRT Oscilloscope HUD** & Seamless Looping Ringtone Exporter. |
| **8. Developer & RE Suite** | Live Interactive Hex RAM Editor & Diff, **2bpp VRAM Tile/Sprite Sheet Viewer**, Lua/JS Hitbox Overlay, **Archipelago Multiworld Client**, Pure-Rust Multi-Arch CPU Disassembler (`SM83`, `6502`, `MIPS`), Save Struct Inspector, **Ghidra/Binary Ninja Live TCP Bridge (`55443`)** & No-Intro/Redump `.dat` Verifier. |
| **9. System & Portability** | Per-User Windows Shell *"Play with Omnis"* Context Menu (zero admin), Live Background ROM Folder Watcher, Batch Storage Optimizer, Linux/macOS Cross-Platform Packaging Scripts, Real Win32 Battery Power Saver & **Encrypted `.omnis-backup` Capsule**. |
| **10. QoL & Polish** | Gameplay Time-Lapse Recorder, Per-Game Quest Pinboard & Sketch Notes, Smart *"Previously On..."* RPG Recap, Interactive World Map Pinboard, Kids Safe Mode PIN Lock, **8-Language Localization** (EN/ES/JA/PT/FR/DE/KO/ZH), Frame-Time Profiler HUD, **Community Theme Packs** & 46-System Hardware Museum. |

---

## Flagship Core Platform Features (v3.0.0)

### Play, Visuals & Audio
| Feature | What It Does |
| :--- | :--- |
| **WebGL2 GPU Shader & CRT Studio** | Real 60 FPS GLSL GPU shaders (**Sony Trinitron Aperture Grille CRT**, **Arcade Bloom**, **Game Boy DMG Dot-Matrix**, **True-Color GBA LCD**, **Composite NTSC**, **Sharp Pixel Upscaler**) with an interactive **Live Before/After Split Slider**. |
| **Console Bezels & Dynamic Ambient Glow** | Fill 16:9 / ultrawide sidebars with authentic DMG / GBC / GBA / NDS / Arcade CRT bezels or real-time edge-color ambient glow. |
| **Free Console "Big Picture" OS (`F1`)** | Full-screen controller-first dashboard with blurred full-bleed cover backdrops, cover carousel, system ribbon (`LB`/`RB`), and **Wake-on-Controller** (press Guide or Start+Select). |
| **Real-Time Retro Audio Studio** | Live 5-band WebAudio EQ + Spatial Hall Reverb presets (*Warm CRT Speaker*, *Headphone Spatial*, *Arcade Bass*, *Crisp Chiptune*) + **1-Click OST Soundtrack Recorder** (`.webm`). |
| **Visual Controller Rebinding & Presets** | Universal SDL3 support (Xbox, DualSense, DualShock 4, Switch Pro, 4-player, rumble), click-to-rebind controller artwork, **Copilot / Split-Controller Mode**, `L3+R3` **Radial Quick-Wheel**, and 1-click **N64 Twin-Stick FPS / 6-Btn Fighter / One-Hand RPG** presets. |
| **Instant Core Switcher** | Click the bottom status bar or system badge mid-game to hot-swap cores or download alternate cores (`SameBoy`, `Gambatte`, `mGBA`, `Mesen`, `FCEUmm`, `bsnes`, `Snes9x`, `Genesis Plus GX`, `Mupen64Plus-Next`, `SwanStation`, `Beetle PSX`, `Dolphin`, `PPSSPP`, `Azahar`, etc.) with live progress bars. |

### Zero-Friction Cloud, Migration & Multi-Device
| Feature | What It Does |
| :--- | :--- |
| **Built-In Cloud Save Sync** | Sync battery saves, playtime & per-game configs across PCs, laptops, ROG Ally & Legion Go via **OneDrive / Google Drive / Dropbox / Syncthing / NAS** OR a **GitHub Private Repo** — with SHA-256 comparison & automatic **conflict rollback snapshots**. |
| **One-Click "Switch to Omnis" Wizard** | Auto-scans Windows for **RetroArch, Dolphin, PCSX2, PPSSPP, melonDS, Azahar/Citra, Ryujinx & Playnite** and safely copies (never deletes) your BIOS files, battery saves, and ROM folders in one click. |
| **Phone Companion & Second Screen (QR)** | Scan a QR code on Wi-Fi (zero app install) to browse & launch games from your couch OR watch live **RetroAchievements** & **Pokémon Type Charts** on your phone while your PC stays pure fullscreen. |
| **Home Wi-Fi "AirDrop" Portal** | PIN-protected LAN portal to download ROMs & latest `.sav` files straight onto **iPhone (Delta/Provenance), Android, or Steam Deck** and push updated saves right back to your PC. |
| **Handheld SD Card & Flashcart Exporter** | 1-click export of Favorites or your library (ROMs + compatible saves + box art) in the exact directory layout for **Miyoo Mini (OnionOS)**, **Anbernic (GarlicOS/MuOS)**, **Steam Deck/Retroid (ES-DE)**, **Analogue Pocket**, and **EverDrive**. |
| **Universal Save Converter** | Pure-Rust converter between **Raw `.sav`**, **RetroArch `.srm`**, **DeSmuME `.dsv`** (122-byte footer strip/append), **N64 32-bit/16-bit endian byte-swaps**, and **128 KB PS1 `.mcr`**. |
| **Switch-Style Multi-User Profiles** | Isolated battery saves and save states per user (*Main*, *Guest*, custom profiles) right from the top bar. |

### Online Multiplayer, Streaming & Discovery
| Feature | What It Does |
| :--- | :--- |
| **Zero-Config Room-Code Netplay** | Automatic pure-Rust **UPnP IGD** router port-forwarding + shareable **`OMN-XXXX-XXXX`** Room Codes + **Spectator Mode** + live in-game chat. |
| **Browser Remote Co-Op ("Parsec-Lite")** | Stream any game live over HTTP/MJPEG to a friend's phone or laptop browser (zero install, zero ROM needed!) so they play as **Player 2** with touch controls or a USB/Bluetooth gamepad — works on **every core including GameCube & PS2**. |
| **Live Screen Translator (`F7`)** | Play untranslated Japanese / Korean / Chinese games in real time using **built-in Windows WinRT OCR** (zero extra installs) + cached HTTPS translation (or optional local Ollama / OpenAI Vision) with clean in-game subtitles. |
| **Native PC Recomp & Decomp Hub** | Auto-detects & launches native 4K/120fps PC recomps (*Ship of Harkinian*, *Zelda 64: Recompiled*, *2Ship2Harkinian*, *Star Fox 64: Recompiled*, *Goemon 64: Recompiled*, *SpaghettiKart*, *sm64coopdx*, *Unleashed Recompiled*, *OpenGOAL*, *Perfect Dark PC*, *DevilutionX*) and flags matching ROMs in your library. |
| **Instant-Play Legal Homebrew Store** | Curated Hall of Fame (*Apotris v4.2.0*, *Celeste Classic GBA*, *µCity*, *Nova the Squirrel*, *Libbet*, *240p Test Suite*) + live search across **1,000+ legal Homebrew Hub** titles. |
| **OBS Overlay & Zero-OAuth Twitch Studio** | 1-URL transparent OBS HUD (Now Playing, RA, Splits, live controller buttons) + zero-login Twitch IRC for **Chat Chaos** (`!mirror`, `!noir`, `!acid`, `!turbo`) and **Chat Plays** (`!up/!down/!a/!b/!start`). |

### Library Power Tools, Modding, Speedrunning & RE Lab
* **Per-Game Auto-Optimizer DB:** Curated optimal presets for popular titles with 1-click *Apply Optimized / Vanilla* toggle.
* **Library Doctor:** Finds exact CRC32 & multi-region duplicates (safely moves to `_Omnis_Quarantine`), estimates ISO compression savings, and batch-packs 2D ROMs to `.zip` in pure Rust.
* **MD5-Smart BIOS Doctor & Auto-Renamer:** Verifies 17 console BIOS hashes and auto-identifies, renames, and installs misnamed BIOS files from any folder or `.zip`.
* **1-Click Verified Cheat Database Fetcher:** Fetches verified `.cht` files from `libretro-database` as toggleable checkboxes right in **Game Settings → Cheats**.
* **Branching Save Vault & Auto-Checkpoints:** Unlimited named save checkpoints with thumbnails, branch cloning, and rolling 10-minute auto-checkpoints.
* **Multi-Mod Manager & Built-In `.bps`/`.ips` Patch Creator:** Switch between Vanilla, Fan Translations, and ROM hacks without duplicating ROMs — and legally generate verified `.bps`/`.ips` patches right inside Omnis.
* **Seeded Game Randomizer Studio:** Non-destructive `OMN-SEED-XXXXXX` ROM randomizer with automatic GB/GBC & Genesis hardware checksum repair.
* **One-Click Steam Library Sync:** Pure-Rust Valve `shortcuts.vdf` + portrait grid cover exporter (with automatic `.omnis.bak` backup).
* **In-Game Guide, PDF Manual Viewer & Pokémon Type Chart (`F4`):** Inline PDF manuals, 18-type weakness lookup, and 3-level spoiler-free AI hints.
* **Shareable `.omnis-challenge` & `.omnis-ghost` Files:** Export/drag-and-drop boss challenges (state + mutators) or tiny ~2–10 KB deterministic input replays & Ghost Races.
* **Boss Practice Loop (`0.25x`/`0.5x` Slow-Mo & `.` Frame-Step), Live RAM Scanner, 64×64 Memory Activity Heatmap, Multi-Game Chaos Shuffler, 30s Instant Replay (`Alt+F10`), Speedrun Splits, 3D Spinning Game Box, Retro Profile & Shareable Gamer Card PNG, RetroAchievements, and Discord Rich Presence.**

---

## Supported Systems (46 Consoles — Strict Two-Bucket License Architecture)

Omnis strictly bundles **only permissively licensed cores** (MIT, ISC, BSD, Zlib, Apache-2.0, Unlicense, Artistic-2.0) in its repository and distributed installers. **Zero GPL code ships in the repo or installer.**

<details open>
<summary><strong>Bucket 1 — 34 Built-In Native Systems (Ready Out of the Box, Zero GPL)</strong></summary>

| Family | Systems | Bundled Native Core (License) |
| :--- | :--- | :--- |
| **Nintendo** | Game Boy, Game Boy Color, NES / Famicom, SNES / Super Famicom, Nintendo 64 (+ paraLLEl-RDP) | `ares` (ISC) |
| **Nintendo Handheld** | Game Boy Advance, Nintendo DS | `SkyEmu` (MIT) |
| **Nintendo Specialty** | Virtual Boy, Pokémon Mini, Game & Watch | `rustual-boy` (MIT/Apache-2.0), `MiniBread` (MIT), `gw-libretro` (Zlib) |
| **Sega** | Genesis / Mega Drive, 32X, Sega CD, Master System, Game Gear, SG-1000, SC-3000 | `ares` (ISC) |
| **Sony** | PlayStation 1, PlayStation 2 (built-in HLE BIOS) | `ares` (ISC), `Play!` (BSD-2-Clause) |
| **NEC / Bandai / SNK** | PC Engine / TG16 / SuperGrafx, WonderSwan / Color, Pocket Challenge V2, Neo Geo AES, Neo Geo Pocket / Color | `ares` (ISC) |
| **Atari & Classic** | Atari 2600, 5200, 7800, Lynx, ColecoVision, MSX / MSX2, ZX Spectrum, Commodore 64, VIC-20, Amstrad CPC, Odyssey 2, Watara Supervision, My Vision, CHIP-8 | `ares` (ISC), `muhtari` (MIT), `Handy` (Zlib), `floooh/chips` (Zlib), `O2EM` (Artistic-2.0), `Potator` (Unlicense), `Omnis CHIP-8` (MIT) |

</details>

<details>
<summary><strong>Bucket 2 — On-Demand Runtime Core Downloader (12 Modern Systems + 12 Alternate Cores)</strong></summary>

Fetched directly from official upstream buildbots/releases into `%APPDATA%\Omnis\cores\` (or `.\OmnisData\cores\` in Portable Mode) with live progress bars:

* **Modern Consoles:** Dolphin (GC/Wii), Lazuli (Rust GC/Wii), Azahar (3DS), PPSSPP (PSP), Flycast (Dreamcast/NAOMI), Beetle Saturn, PCSX2 (PS2), Iris (MIT PS2), Xenia Canary & Edge (Xbox 360), Ryubing / Ryujinx (Switch), Cemu (Wii U), Vita3K (PS Vita), RPCS3 (PS3), shadPS4 (PS4), xemu & xbased (Original Xbox).
* **Alternate Retro Cores (Hot-Swappable from the Status Bar):** SameBoy (MIT), mGBA (MPL-2.0), Gambatte, melonDS DS, Mesen, FCEUmm, bsnes, Snes9x, Genesis Plus GX, Mupen64Plus-Next, SwanStation (DuckStation), Beetle PSX, Beetle PCE.

</details>

---

## Essential Hotkeys

| Key / Combo | Action |
| :--- | :--- |
| `F1` / `Guide` / `Start+Select` | Toggle **Big Picture Console OS** |
| `F4` | Open **In-Game Guide, PDF Manual & Pokémon Type Chart** |
| `F5` / `F8` | Quick Save / Load State (`Select + R1 / L1` on controller) |
| `F6` | Cycle **NDS / 3DS Dual-Screen Layouts** (Stacked / Side / Hybrid / Swapped) |
| `F7` | **Live Screen Translator** (Windows WinRT OCR → English subtitles) |
| `F9` / `F11` | Toggle FPS Counter / Fullscreen |
| `F10` / `Alt+F10` | Record Gameplay Clip (`.webm`) / Dump **30s Instant Replay** |
| `F12` / `Backspace` | Screenshot (`.png`) / Live **Rewind** |
| `.` (Period) / `L3 + R3` | **Single Frame-Step** / Controller **Radial Quick-Wheel** |

---

## Quick Start & Building from Source

### Install (Recommended)
1. Download **`Omnis_3.0.0_x64-setup.exe`** (or `.msi`) from [GitHub Releases](https://github.com/Recoi1/omnis/releases/latest).
2. Launch Omnis → click **`+ Add Folder`** (or **`Hub → Switch to Omnis`** to import from RetroArch/Dolphin/PCSX2, or **`Hub → Free Homebrew`** to play immediately with zero ROMs).
3. Want **Portable Mode**? Toggle it in `Cores → Data & Backups` (creates `portable.txt` and stores everything in `.\OmnisData\`).

### Build from Source (Windows 10/11)
Requires Rust (MSVC toolchain), VS Build Tools, and Node.js (for Tauri CLI bundling):

```powershell
git clone https://github.com/Recoi1/omnis.git
cd omnis/src-tauri
cargo test
cargo build --release
# Distributable NSIS + MSI installers:
npx.cmd --yes @tauri-apps/cli@2 build
```

---

## License & Third-Party Attributions

Omnis's frontend and Rust backend are permissively licensed, and all bundled cores & libraries use permissive licenses (MIT, ISC, BSD, Zlib, Apache-2.0, Unlicense, Artistic-2.0). See [`THIRD_PARTY_LICENSES.txt`](THIRD_PARTY_LICENSES.txt) for complete attributions. Users supply their own legally obtained ROMs and BIOS files.
