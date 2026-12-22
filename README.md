# Omnis

**All-in-One Desktop Emulator for Windows** — built with Rust, Tauri v2, native C/C++ cores (`omnis_native.dll`), SDL3, and MIT `rcheevos`, styled in the **Crimson Eye** theme.

## Highlights (v1.6.0)
- **34 Bundled Non-GPL Retro Systems (100% Native C/C++/Rust):** Game Boy / Color, NES, SNES, GBA, NDS, N64 (with paraLLEl-RDP Vulkan), Genesis / 32X / Sega CD / Master System / Game Gear / SG-1000 / SC-3000, PC Engine / SuperGrafx, PlayStation 1, PlayStation 2 (Play! HLE BIOS), WonderSwan / Color / Pocket Challenge V2, Neo Geo AES / Pocket / Color, Atari 2600 / 5200 / 7800 / Lynx, Virtual Boy, Pokémon Mini, ColecoVision, Odyssey 2, MSX / MSX2, ZX Spectrum, Commodore 64 / VIC-20, Amstrad CPC, Watara Supervision, Game & Watch, My Vision, and CHIP-8.
- **On-Demand Runtime Core Downloader (Zero GPL in Installer):** Fetch modern consoles directly from official upstream releases into `%APPDATA%\Omnis\cores\` (or `.\OmnisData\` in Portable Mode) with live progress tracking — Dolphin (GC/Wii), Lazuli, Azahar (3DS), PPSSPP (PSP), Flycast (Dreamcast), Beetle Saturn, melonDS DS, PCSX2, Xenia Canary / Edge (Xbox 360), Ryubing (Switch), Cemu (Wii U), Vita3K, RPCS3, shadPS4, xemu, and xbased.
- **CLI Launch, Desktop Shortcuts & Custom Collections:** Launch any ROM directly via `omnis.exe "path\to\game.rom"`, generate one-click Windows Desktop / Steam-ready shortcuts from **Game Info**, and organize games into custom `#Collection` playlists.
- **ROM Hacks & Integrity Tools:** Automatic transparent **Soft-Patching** for `.bps`, `.ips`, and `.ups` ROM hacks, built-in **CRC32 / MD5 / SHA-1** ROM Hash Inspector, and clean `USA`/`EUR`/`JPN`/`WLD` region badges.
- **LAN / Direct-IP Netplay & Discord Rich Presence:** Built-in Host/Join TCP Netplay with live state sync and 2-player controller routing, plus toggleable zero-bloat local IPC Discord Rich Presence.
- **Full Big-Picture Gamepad Control & Pro Polish:** Universal SDL3 controller support, 4-player multiplayer, rumble, visual controller rebinding, full gamepad modal nav, customizable Global Hotkeys, 1–2 Frame **Run-Ahead**, **NDS/3DS Dual-Screen Layouts** (`F6`), **Audio Latency Tuning** (`30ms–120ms`), **Auto-Mute / Auto-Pause on Alt-Tab**, **Native `ares`/`SkyEmu` + Libretro Cheats**, **HD Texture Packs**, **WebM Clip Recording (`F10`)** + PNG Screenshots (`F12`), **Drag-and-Drop** ROM/Folder/BIOS auto-importer, Auto-Save & Instant Resume, 3-slot Save States with hover thumbnails, real-time Rewind, Turbo, RetroAchievements, CRT/LCD Shaders, Save Backup & Restore (`.zip`), **Portable Mode**, Temp Cache Cleaner, One-Click Diagnostics, GitHub Actions CI, and silent startup update notifications with one-click self-updating.

## License Architecture
Omnis strictly bundles **only permissively licensed cores and libraries** (MIT, ISC, BSD, Zlib, Apache-2.0, Unlicense, Artistic-2.0) in its repository and distributed installers. See [`THIRD_PARTY_LICENSES.txt`](THIRD_PARTY_LICENSES.txt) for full attributions.

## Download
Grab the latest Windows installer (`.exe` or `.msi`) from [GitHub Releases](https://github.com/Recoi1/omnis/releases/latest).
