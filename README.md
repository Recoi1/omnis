# Omnis

**All-in-One Desktop Emulator for Windows** — built with Rust, Tauri v2, native C/C++ cores (`omnis_native.dll`), SDL3, and MIT `rcheevos`, styled in the **Crimson Eye** theme.

## Highlights (v1.4.0)
- **34 Bundled Non-GPL Retro Systems (100% Native C/C++/Rust, Zero Legacy WASM):** Game Boy / Color, NES, SNES, GBA, NDS, N64 (with paraLLEl-RDP Vulkan), Genesis / 32X / Sega CD / Master System / Game Gear / SG-1000 / SC-3000, PC Engine / SuperGrafx, PlayStation 1, PlayStation 2 (Play! HLE BIOS), WonderSwan / Color / Pocket Challenge V2, Neo Geo AES / Pocket / Color, Atari 2600 / 5200 / 7800 / Lynx, Virtual Boy, Pokémon Mini, ColecoVision, Odyssey 2, MSX / MSX2, ZX Spectrum, Commodore 64 / VIC-20, Amstrad CPC, Watara Supervision, Game & Watch, My Vision, and CHIP-8.
- **On-Demand Runtime Core Downloader (Zero GPL in Installer):** Fetch modern consoles directly from official upstream releases into `%APPDATA%\Omnis\cores\` (or `.\OmnisData\` in Portable Mode) with live progress tracking — Dolphin (GC/Wii), Lazuli, Azahar (3DS), PPSSPP (PSP), Flycast (Dreamcast), Beetle Saturn, melonDS DS, PCSX2, Xenia Canary / Edge (Xbox 360), Ryubing (Switch), Cemu (Wii U), Vita3K, RPCS3, shadPS4, xemu, and xbased.
- **LAN / Direct-IP Netplay:** Built-in Host/Join TCP Netplay with automatic live state sync and 2-player controller routing across `ares` & Libretro cores.
- **Full Big-Picture Gamepad Control:** Universal SDL3 controller support (Xbox, DualSense, DualShock 4, Switch Pro, 8BitDo, DirectInput), 4-player multiplayer, rumble, visual controller button rebinding, hotkey chords, and full gamepad navigation across the Library, Quick Pause Overlay, Game Settings, and Cores modals.
- **Pro Emulation Features:** 1–2 Frame **Run-Ahead** latency reduction for 2D retro systems, **NDS/3DS Dual-Screen Layouts** (Stacked, Side-by-Side, Hybrid, Swapped — `F6`), **Native `ares`/`SkyEmu` + Libretro Cheats**, **HD Texture Pack** installer (Dolphin & PPSSPP), **Drag-and-Drop** ROM/Folder/BIOS auto-importer, Auto-Save & Instant Resume, 3-slot Save States with hover thumbnails, real-time Rewind, per-game Turbo / Rapid-Fire, RetroAchievements, CRT & LCD shaders, `.zip`/`.7z` ROM scanning, `.m3u` multi-disc swapping, instant PNG screenshots (`F12`), one-click Save Backup & Restore (`.zip`), **Portable Mode**, and one-click in-app self-updater.

## License Architecture
Omnis strictly bundles **only permissively licensed cores and libraries** (MIT, ISC, BSD, Zlib, Apache-2.0, Unlicense, Artistic-2.0) in its repository and distributed installers. See [`THIRD_PARTY_LICENSES.txt`](THIRD_PARTY_LICENSES.txt) for full attributions.

## Download
Grab the latest Windows installer (`.exe` or `.msi`) from [GitHub Releases](https://github.com/Recoi1/omnis/releases/latest).
