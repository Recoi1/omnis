# Omnis

**All-in-One Desktop Emulator for Windows** — built with Rust, Tauri v2, native C/C++ cores (`omnis_native.dll`), SDL3, and MIT `rcheevos`, styled in the **Crimson Eye** theme.

## Highlights (v2.0.0)
- **34 Bundled Non-GPL Retro Systems (100% Native C/C++/Rust):** Game Boy / Color, NES, SNES, GBA, NDS, N64 (with paraLLEl-RDP Vulkan), Genesis / 32X / Sega CD / Master System / Game Gear / SG-1000 / SC-3000, PC Engine / SuperGrafx, PlayStation 1, PlayStation 2 (Play! HLE BIOS), WonderSwan / Color / Pocket Challenge V2, Neo Geo AES / Pocket / Color, Atari 2600 / 5200 / 7800 / Lynx, Virtual Boy, Pokémon Mini, ColecoVision, Odyssey 2, MSX / MSX2, ZX Spectrum, Commodore 64 / VIC-20, Amstrad CPC, Watara Supervision, Game & Watch, My Vision, and CHIP-8.
- **On-Demand Runtime Core Downloader (Zero GPL in Installer):** Fetch modern consoles directly from official upstream releases into `%APPDATA%\Omnis\cores\` (or `.\OmnisData\` in Portable Mode) with live progress tracking — Dolphin (GC/Wii), Lazuli, Azahar (3DS), PPSSPP (PSP), Flycast (Dreamcast), Beetle Saturn, melonDS DS, PCSX2, Xenia Canary / Edge (Xbox 360), Ryubing (Switch), Cemu (Wii U), Vita3K, RPCS3, shadPS4, xemu, and xbased.
- **Signature Omnis v2.0 Features (Unique to Omnis):**
  - **Multi-Game Chaos Shuffler (WarioWare Roulette):** Auto-swap between games mid-play every 15s / 30s / 60s / Random 15–45s using isolated Slot-9 hot-save/resume with a live Crimson countdown bar.
  - **Built-In Live RAM Scanner & Cheat Finder ("Cheat Engine Lite"):** Scan live game memory (`Exact`, `Unknown`, `Changed`, `Increased`, `Decreased`), poke bytes live, and one-click **Freeze → Save to Cheats**.
  - **Live 64×64 Memory Activity Heatmap ("Crimson Matrix RE View"):** Watch RAM bytes flash bright crimson in real time as you play; click any cell to inspect, poke, or freeze.
  - **ShadowPlay-Style 30s Instant Replay (`Alt+F10`):** Rolling 30-second video + audio replay buffer that dumps `.webm` clips after clutch moments.
  - **Built-In Speedrun Split Timer & PB Tracker (LiveSplit-Lite):** Floating viewport HUD with custom splits, live Personal Best & Gold Split deltas, and Sum of Best.
  - **Challenge Mutators ("Remix Modes"):** Mirror World (flipped screen + mirrored L/R controls), Speed Escalation (`1.0x → 1.65x`), Ironman Lock, and Nightmare Crimson / Noir / Acid visual filters.
- **Full Pro Emulator Suite:** CLI Launch (`omnis.exe "game.rom"`), Desktop Shortcuts, Custom `#Collection` Playlists, `.bps`/`.ips`/`.ups` Soft-Patching, CRC32/MD5/SHA-1 Hash Inspector, LAN/Direct-IP TCP Netplay, Discord Rich Presence, Universal SDL3 Controllers + 4-Player + Rumble + Full Big-Picture Gamepad UI, 1–2 Frame Run-Ahead, NDS/3DS Dual-Screen Layouts (`F6`), Audio Latency Tuning, Alt-Tab Auto-Mute/Pause, HD Texture Packs, RetroAchievements, CRT/LCD Shaders, Save Backup & Restore, Portable Mode, and One-Click Self-Updater.

## License Architecture
Omnis strictly bundles **only permissively licensed cores and libraries** (MIT, ISC, BSD, Zlib, Apache-2.0, Unlicense, Artistic-2.0) in its repository and distributed installers. See [`THIRD_PARTY_LICENSES.txt`](THIRD_PARTY_LICENSES.txt) for full attributions.

## Download
Grab the latest Windows installer (`.exe` or `.msi`) from [GitHub Releases](https://github.com/Recoi1/omnis/releases/latest).
