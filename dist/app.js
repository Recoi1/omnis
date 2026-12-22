/* Omnis — front controller with unified OmnisCores registry & Per-Game Settings. */
(() => {
  "use strict";
  const $ = (id) => document.getElementById(id);
  const TAURI = typeof window.__TAURI__ !== "undefined" && window.__TAURI__.core;

  async function api(method, args) {
    if (TAURI) return window.__TAURI__.core.invoke(method, args || {});
    const map = {
      systems: async () => [],
      detect: async () => ({ id: null }),
      launch: async () => ({ ok: false, error: "browser preview mode" }),
      pick_file: async () => null,
      pick_folder: async () => null,
      scan_folder: async () => [],
      read_file_bytes: async () => null,
      quit: async () => {},
      lookup: async () => ({ title: "", desc: "", image: "" }),
    };
    return map[method](args);
  }

  const LS_FOLDERS = "omnis.folders";
  const LS_META = "omnis.meta.v3";
  const LS_GAME_CFG = "omnis.gameSettings.v1";

  const PALETTE_LABELS = {
    crimson: "CRIMSON",
    dmggreen: "GREEN",
    pocket: "MONO",
    gray: "GRAY",
  };

  const ALL_BIND_LABELS = {
    up: "D-Pad / Stick Up",
    down: "D-Pad / Stick Down",
    left: "D-Pad / Stick Left",
    right: "D-Pad / Stick Right",
    a: "A / Cross / II / 1",
    b: "B / Square / I / 2",
    x: "X / Circle / C / III",
    y: "Y / Triangle / V",
    l: "L / L1 / IV",
    r: "R / R1 / Z / VI",
    l2: "L2 / N64 Z-Trigger",
    r2: "R2",
    cUp: "C-Up",
    cDown: "C-Down",
    cLeft: "C-Left",
    cRight: "C-Right",
    start: "Start / Run / Pause",
    select: "Select / Mode",
    fastForward: "Fast-Forward (Hold)",
  };

  /* Unified built-in permissive core registry (MIT WASM + MIT/ISC Native DLL) */
  const CORES = {
    gb:   { get: () => window.OmnisNativeGB,  name: "ARES GB",    native: true,  w: 160, h: 144, aspect: 160 / 144, hasPalette: false, keys: ["up","down","left","right","a","b","start","select","fastForward"] },
    gbc:  { get: () => window.OmnisNativeGBC, name: "ARES GBC",   native: true,  w: 160, h: 144, aspect: 160 / 144, hasPalette: false, keys: ["up","down","left","right","a","b","start","select","fastForward"] },
    nes:  { get: () => window.OmnisNativeNES,  name: "ARES NES",   native: true,  w: 256, h: 240, aspect: 4 / 3,     hasPalette: false, keys: ["up","down","left","right","a","b","start","select","fastForward"] },
    snes: { get: () => window.OmnisNativeSNES, name: "ARES SNES",  native: true,  w: 256, h: 224, aspect: 4 / 3,     hasPalette: false, keys: ["up","down","left","right","a","b","x","y","l","r","start","select","fastForward"] },
    gba:  { get: () => window.OmnisNativeGBA, name: "SKYEMU",     native: true,  w: 240, h: 160, aspect: 3 / 2,     hasPalette: false, keys: ["up","down","left","right","a","b","l","r","start","select","fastForward"] },
    nds:  { get: () => window.OmnisNativeNDS, name: "SKYEMU",     native: true,  w: 256, h: 384, aspect: 256 / 384, hasPalette: false, keys: ["up","down","left","right","a","b","x","y","l","r","start","select","fastForward"] },
    gen:  { get: () => window.OmnisGEN,       name: "ARES SEGA",  native: true,  w: 320, h: 224, aspect: 4 / 3,     hasPalette: false, keys: ["up","down","left","right","b","a","x","l","y","r","start","select","fastForward"] },
    pce:  { get: () => window.OmnisPCE,       name: "ARES PCE",   native: true,  w: 256, h: 240, aspect: 4 / 3,     hasPalette: false, keys: ["up","down","left","right","a","b","x","l","y","r","start","select","fastForward"] },
    ps1:    { get: () => window.OmnisPS1,       name: "ARES PS1",    native: true,  w: 320, h: 240, aspect: 4 / 3,     hasPalette: false, hasBios: true,  keys: ["up","down","left","right","a","b","x","y","l","r","l2","r2","start","select","fastForward"] },
    ps2:    { get: () => window.OmnisPS2,       name: "PLAY! PS2",   native: true,  w: 640, h: 448, aspect: 4 / 3,     hasPalette: false, hasBios: false, has3D: true, keys: ["up","down","left","right","a","b","x","y","l","r","l2","r2","start","select","fastForward"] },
    n64:    { get: () => window.OmnisN64,       name: "ARES N64",    native: true,  w: 320, h: 240, aspect: 4 / 3,     hasPalette: false, hasBios: false, keys: ["up","down","left","right","a","b","l","r","l2","cUp","cDown","cLeft","cRight","start","fastForward"] },
    ws:     { get: () => window.OmnisWS,        name: "ARES WS",     native: true,  w: 224, h: 144, aspect: 224 / 144, hasPalette: false, hasBios: false, keys: ["up","down","left","right","a","b","l","r","l2","r2","start","fastForward"] },
    ngp:    { get: () => window.OmnisNGP,       name: "ARES NGP",    native: true,  w: 160, h: 152, aspect: 160 / 152, hasPalette: false, hasBios: true,  keys: ["up","down","left","right","a","b","start","fastForward"] },
    neogeo: { get: () => window.OmnisNeoGeo,    name: "ARES NEOGEO", native: true,  w: 320, h: 224, aspect: 4 / 3,     hasPalette: false, hasBios: true,  keys: ["up","down","left","right","a","b","x","y","start","select","fastForward"] },
    a26:    { get: () => window.OmnisA26,       name: "ARES A2600",  native: true,  w: 160, h: 210, aspect: 4 / 3,     hasPalette: false, hasBios: false, keys: ["up","down","left","right","a","start","select","fastForward"] },
    a52:    { get: () => window.OmnisA52,       name: "ARES A5200",  native: true,  w: 320, h: 240, aspect: 4 / 3,     hasPalette: false, hasBios: true,  keys: ["up","down","left","right","a","b","start","select","fastForward"] },
    cv:       { get: () => window.OmnisCV,        name: "ARES COLECO", native: true,  w: 256, h: 192, aspect: 4 / 3,     hasPalette: false, hasBios: true,  keys: ["up","down","left","right","a","b","start","select","fastForward"] },
    msx:      { get: () => window.OmnisMSX,       name: "ARES MSX",    native: true,  w: 256, h: 192, aspect: 4 / 3,     hasPalette: false, hasBios: true,  keys: ["up","down","left","right","a","b","start","select","fastForward"] },
    lynx:     { get: () => window.OmnisLynx,      name: "HANDY LYNX",  native: true,  w: 160, h: 102, aspect: 160 / 102, hasPalette: false, hasBios: true,  keys: ["up","down","left","right","a","b","l","r","start","fastForward"] },
    sv:       { get: () => window.OmnisSV,        name: "POTATOR SV",  native: true,  w: 160, h: 160, aspect: 1,         hasPalette: false, hasBios: false, keys: ["up","down","left","right","a","b","start","select","fastForward"] },
    gw:       { get: () => window.OmnisGW,        name: "GW SIM",      native: true,  w: 320, h: 240, aspect: 4 / 3,     hasPalette: false, hasBios: false, keys: ["up","down","left","right","a","b","start","select","fastForward"] },
    o2:       { get: () => window.OmnisO2,        name: "O2EM",        native: true,  w: 340, h: 250, aspect: 4 / 3,     hasPalette: false, hasBios: true,  keys: ["up","down","left","right","a","b","x","start","select","fastForward"] },
    chip8:    { get: () => window.OmnisChip8,     name: "OMNIS CHIP8", native: true,  w: 128, h: 64,  aspect: 2,         hasPalette: false, hasBios: false, keys: ["up","down","left","right","a","b","x","y","l","r","l2","r2","start","select","cUp","cDown","fastForward"] },
    spec:     { get: () => window.OmnisSpec,      name: "ARES ZX",     native: true,  w: 352, h: 296, aspect: 4 / 3,     hasPalette: false, hasBios: false, keys: ["up","down","left","right","a","b","start","select","fastForward"] },
    sc3000:   { get: () => window.OmnisSC3000,    name: "ARES SC3000", native: true,  w: 284, h: 243, aspect: 4 / 3,     hasPalette: false, hasBios: false, keys: ["up","down","left","right","a","b","start","fastForward"] },
    myvision: { get: () => window.OmnisMyVision,  name: "ARES MYVIS",  native: true,  w: 284, h: 243, aspect: 4 / 3,     hasPalette: false, hasBios: false, keys: ["up","down","left","right","a","b","x","y","start","fastForward"] },
    pcv2:     { get: () => window.OmnisPCV2,      name: "ARES PCV2",   native: true,  w: 224, h: 144, aspect: 224 / 144, hasPalette: false, hasBios: false, keys: ["up","down","left","right","a","b","x","y","start","fastForward"] },
    mcd:      { get: () => window.OmnisMCD,       name: "ARES SEGACD", native: true,  w: 320, h: 224, aspect: 4 / 3,     hasPalette: false, hasBios: true,  keys: ["up","down","left","right","b","a","x","l","y","r","start","select","fastForward"] },
    c64:      { get: () => window.OmnisC64,       name: "CHIPS C64",   native: true,  w: 392, h: 272, aspect: 4 / 3,     hasPalette: false, hasBios: true,  keys: ["up","down","left","right","a","b","start","select","fastForward"] },
    a78:      { get: () => window.OmnisA78,       name: "MUHTARI 7800",native: true,  w: 320, h: 240, aspect: 4 / 3,     hasPalette: false, hasBios: true,  keys: ["up","down","left","right","a","b","start","select","fastForward"] },
    vb:       { get: () => window.OmnisVB,        name: "RUSTUAL BOY", native: true,  w: 384, h: 224, aspect: 384 / 224, hasPalette: false, hasBios: false, keys: ["up","down","left","right","a","b","x","y","l","r","l2","r2","start","select","fastForward"] },
    pokemini: { get: () => window.OmnisPokeMini,  name: "MINIBREAD",   native: true,  w: 96,  h: 64,  aspect: 3 / 2,     hasPalette: false, hasBios: true,  keys: ["up","down","left","right","a","b","x","start","fastForward"] },
    cpc:      { get: () => window.OmnisCPC,       name: "CHIPS CPC",   native: true,  w: 768, h: 272, aspect: 4 / 3,     hasPalette: false, hasBios: true,  keys: ["up","down","left","right","a","b","start","select","fastForward"] },
    vic20:    { get: () => window.OmnisVIC20,     name: "CHIPS VIC20", native: true,  w: 232, h: 272, aspect: 4 / 3,     hasPalette: false, hasBios: true,  keys: ["up","down","left","right","a","b","start","select","fastForward"] },
    gc:       { get: () => window.OmnisGC,        name: "DOLPHIN",     native: true,  w: 640, h: 480, aspect: 4 / 3,     hasPalette: false, hasBios: false, has3D: true, keys: ["up","down","left","right","a","b","x","y","l","r","l2","start","fastForward"] },
    "3ds":    { get: () => window.Omnis3DS,       name: "AZAHAR 3DS",  native: true,  w: 400, h: 480, aspect: 400 / 480, hasPalette: false, hasBios: false, has3D: true, keys: ["up","down","left","right","a","b","x","y","l","r","start","select","fastForward"] },
    psp:      { get: () => window.OmnisPSP,       name: "PPSSPP",      native: true,  w: 480, h: 272, aspect: 16 / 9,    hasPalette: false, hasBios: false, has3D: true, keys: ["up","down","left","right","a","b","x","y","l","r","start","select","fastForward"] },
    dc:       { get: () => window.OmnisDC,        name: "FLYCAST",     native: true,  w: 640, h: 480, aspect: 4 / 3,     hasPalette: false, hasBios: false, has3D: true, keys: ["up","down","left","right","a","b","x","y","l","r","start","fastForward"] },
    sat:      { get: () => window.OmnisSAT,       name: "BEETLE SAT",  native: true,  w: 320, h: 224, aspect: 4 / 3,     hasPalette: false, hasBios: true,  keys: ["up","down","left","right","b","a","x","l","y","r","l2","r2","start","fastForward"] },
    x360:     { get: () => window.OmnisX360,      name: "XENIA EDGE",  native: true,  w: 1280,h: 720, aspect: 16 / 9,    hasPalette: false, hasBios: false, has3D: true, keys: ["up","down","left","right","a","b","x","y","l","r","l2","r2","start","select","fastForward"] },
  };

  let activeDriverOverride = null;
  function isBuiltIn(sys) { return !!(sys && CORES[sys]); }
  function coreSpec(sys) { return CORES[sys] || null; }
  function activeDriver() {
    if (activeDriverOverride) return activeDriverOverride;
    if (!activeGame) return null;
    const spec = coreSpec(activeGame.sys);
    return spec ? spec.get() : null;
  }

  function defaultGameCfg(sys) {
    const spec = coreSpec(sys);
    const drv = spec ? spec.get() : null;
    return {
      scale: "fit",
      filter: "pixelated",
      shader: "none",
      palette: "crimson",
      scanlines: 0,
      volume: 100,
      audioLatency: 60,
      speed: 1,
      res3d: 1,
      widescreen: false,
      customTextures: false,
      dsLayout: "stacked",
      runAhead: 0,
      autoSave: sys !== "gc",
      mutMirror: false,
      mutEscalate: false,
      mutIronman: false,
      mutVisual: "none",
      turboA: false,
      turboB: false,
      turboHz: 0,
      binds: drv && drv.DEFAULT_BINDS ? Object.assign({}, drv.DEFAULT_BINDS) : {},
      padBinds: window.OmnisGamepad ? window.OmnisGamepad.defaultBindsFor(sys) : {},
      padDevice: -1,
      deadzone: 12,
      favorite: false,
      tags: [],
      playtimeSec: 0,
      lastPlayed: 0,
      cheats: [],
      extraArgs: "",
      biosPath: "",
      patchPath: "",
      customTitle: "",
      customImage: "",
    };
  }

  const DEFAULT_HOTKEYS = {
    saveState: "F5",
    loadState: "F8",
    dsLayout: "F6",
    fpsHud: "F9",
    recordClip: "F10",
    screenshot: "F12",
    rewind: "Backspace",
  };
  const HOTKEY_LABELS = {
    saveState: "Save State",
    loadState: "Load State",
    dsLayout: "Dual-Screen Layout",
    fpsHud: "FPS HUD",
    recordClip: "Record Clip (.webm)",
    screenshot: "Screenshot (.png)",
    rewind: "Rewind",
  };
  let globalHotkeys = Object.assign({}, DEFAULT_HOTKEYS);
  let listeningGlobalHk = null;
  let discordRpcEnabled = true;
  let pauseOnBlur = false;
  let muteOnBlur = true;
  let autoPausedByBlur = false;
  let autoMutedByBlur = false;
  try { Object.assign(globalHotkeys, JSON.parse(localStorage.getItem("omnis.hotkeys.v1") || "{}")); } catch (e) {}
  try { const dr = localStorage.getItem("omnis.discordRpc"); if (dr !== null) discordRpcEnabled = dr !== "0"; } catch (e) {}
  try { const pb = localStorage.getItem("omnis.pauseOnBlur"); if (pb !== null) pauseOnBlur = pb === "1"; } catch (e) {}
  try { const mb = localStorage.getItem("omnis.muteOnBlur"); if (mb !== null) muteOnBlur = mb !== "0"; } catch (e) {}
  function saveHotkeys() { try { localStorage.setItem("omnis.hotkeys.v1", JSON.stringify(globalHotkeys)); } catch (e) {} }
  function updateDiscordPresence(gameObj) {
    if (!TAURI) return;
    if (!discordRpcEnabled) {
      api("discord_set_presence", { enabled: false, game: null, system: null }).catch(() => {});
      return;
    }
    if (gameObj) {
      api("discord_set_presence", { enabled: true, game: displayTitleFor(gameObj), system: sysCode(gameObj.sys) }).catch(() => {});
    } else {
      api("discord_set_presence", { enabled: true, game: null, system: null }).catch(() => {});
    }
  }

  /* ---------- Gameplay WebM Clip Recorder ---------- */
  let clipRec = null;
  let clipChunks = [];
  let clipTimer = 0;
  let clipStartMs = 0;

  function updateRecButtonUi(recording) {
    const btn = $("btn-rec");
    if (!btn) return;
    btn.classList.toggle("btn-rec-active", !!recording);
    if (!recording) {
      btn.textContent = "\u25CF Rec";
    } else {
      const sec = Math.floor((Date.now() - clipStartMs) / 1000);
      const m = Math.floor(sec / 60);
      const s = String(sec % 60).padStart(2, "0");
      btn.textContent = "\u25CF " + m + ":" + s;
    }
  }

  function stopClipRecording() {
    if (clipTimer) { clearInterval(clipTimer); clipTimer = 0; }
    if (clipRec && clipRec.state !== "inactive") {
      try { clipRec.stop(); } catch (e) {}
    }
    updateRecButtonUi(false);
  }

  function toggleClipRecording() {
    if (!activeGame || $("play").hidden) return;
    if (clipRec && clipRec.state === "recording") {
      stopClipRecording();
      return;
    }
    const canvas = $("emu-screen");
    if (!canvas || !canvas.captureStream || typeof MediaRecorder === "undefined") {
      showToast("Clip recording unsupported in this WebView");
      return;
    }
    try {
      const vStream = canvas.captureStream(60);
      const tracks = vStream.getVideoTracks().slice();
      const drv = activeDriver();
      const aStream = (drv && drv.getAudioMediaStream) ? drv.getAudioMediaStream() : null;
      if (aStream) {
        for (const t of aStream.getAudioTracks()) tracks.push(t);
      }
      const combined = new MediaStream(tracks);
      const mime = MediaRecorder.isTypeSupported("video/webm;codecs=vp9,opus")
        ? "video/webm;codecs=vp9,opus"
        : (MediaRecorder.isTypeSupported("video/webm;codecs=vp8,opus") ? "video/webm;codecs=vp8,opus" : "video/webm");
      clipChunks = [];
      const gameName = displayTitleFor(activeGame);
      clipRec = new MediaRecorder(combined, { mimeType: mime, videoBitsPerSecond: 6000000 });
      clipRec.ondataavailable = (ev) => { if (ev.data && ev.data.size > 0) clipChunks.push(ev.data); };
      clipRec.onstop = async () => {
        const chunks = clipChunks.slice();
        clipChunks = [];
        clipRec = null;
        if (!chunks.length) return;
        const blob = new Blob(chunks, { type: "video/webm" });
        const ab = await blob.arrayBuffer();
        const bytes = Array.from(new Uint8Array(ab));
        if (TAURI) {
          const res = await api("save_video_clip", { gameName, webmBytes: bytes });
          if (res && res.ok) {
            const mb = (bytes.length / (1024 * 1024)).toFixed(1);
            showToast("Saved clip (" + mb + " MB) to Documents\\Omnis\\clips");
          } else {
            showToast("Clip save failed");
          }
        }
      };
      clipRec.start(500);
      clipStartMs = Date.now();
      updateRecButtonUi(true);
      clipTimer = setInterval(() => updateRecButtonUi(true), 500);
      showToast("Recording gameplay clip\u2026 (press " + globalHotkeys.recordClip + " to stop)");
    } catch (e) {
      showToast("Clip recording error");
    }
  }

  let games = [];
  let folders = [];
  let metaCache = {};
  let gameConfigs = {};
  let activeFilter = "all";
  let searchQuery = "";
  let activeGame = null;
  let editingGame = null;
  let playing = false;
  let ffToggled = false;
  let prevVol = 100;
  let listeningBind = null;
  let listeningPadBind = null;
  let ctrlMode = "kb"; // "kb" | "pad"
  let ctrlListView = false;
  let activeSaveSlot = 1;
  let slotMeta = {};
  let sramFlushTimer = 0;
  let raExtRamTimer = 0;
  let fpsHudTimer = 0;
  let fpsHudOn = false;
  let pauseOverlayOpen = false;
  let playSessionStartMs = 0;
  let libSort = localStorage.getItem("omnis.sort") || "name";
  let gridSize = localStorage.getItem("omnis.gridSize") || "std";
  let toastTimer = 0;
  let prevChordMask = 0;
  let prevGuideHeld = false;
  const tileEls = {};

  function formatPlaytime(sec) {
    const s = Math.floor(Number(sec) || 0);
    if (s < 60) return s > 0 ? "< 1m" : "";
    const mins = Math.floor(s / 60);
    if (mins < 60) return mins + "m";
    const hrs = Math.floor(mins / 60);
    const rem = mins % 60;
    return hrs + "h " + (rem ? (rem + "m") : "");
  }

  function flushPlaytime() {
    if (!activeGame || !playSessionStartMs) return;
    const elapsed = Math.floor((Date.now() - playSessionStartMs) / 1000);
    playSessionStartMs = Date.now();
    if (elapsed > 0) {
      const cur = getGameCfg(activeGame.path, activeGame.sys);
      updateGameCfg(activeGame.path, activeGame.sys, {
        playtimeSec: (cur.playtimeSec || 0) + elapsed,
        lastPlayed: Math.floor(Date.now() / 1000),
      });
    }
  }

  async function doRewind() {
    if (!activeGame) return;
    if (getGameCfg(activeGame.path, activeGame.sys).mutIronman) {
      showToast("Ironman Mode active \u2014 Rewind is locked!");
      return;
    }
    const drv = activeDriver();
    if (!drv || !drv.rewind) {
      showToast("Rewind unavailable for this core");
      return;
    }
    try {
      const res = await drv.rewind();
      if (res && res.ok) showToast("\u21BA Rewound");
      else showToast("Nothing to rewind yet");
    } catch (e) {
      showToast("Rewind unavailable");
    }
  }

  async function takeScreenshot() {
    if (!activeGame || !TAURI) return;
    const cv = $("emu-screen");
    if (!cv || !cv.width || !cv.height) return;
    const inner = $("crt-inner");
    if (inner) {
      inner.classList.add("shot-flash");
      setTimeout(() => inner.classList.remove("shot-flash"), 160);
    }
    try {
      const blob = await new Promise((resolve) => cv.toBlob(resolve, "image/png"));
      if (!blob) return;
      const bytes = new Uint8Array(await blob.arrayBuffer());
      const res = await api("save_screenshot", { gameName: displayTitleFor(activeGame), pngBytes: Array.from(bytes) });
      if (res && res.ok) {
        const fname = String(res.path || "").split(/[\\/]/).pop();
        showToast("Screenshot saved: " + fname);
      } else {
        showToast("Screenshot failed");
      }
    } catch (e) {
      showToast("Screenshot failed");
    }
  }

  function toggleFpsHud(force) {
    fpsHudOn = (typeof force === "boolean") ? force : !fpsHudOn;
    const el = $("fps-hud");
    const btn = $("btn-fps-hud");
    if (el) el.hidden = !fpsHudOn;
    if (btn) btn.classList.toggle("active-toggle", fpsHudOn);
    if (fpsHudTimer) { clearInterval(fpsHudTimer); fpsHudTimer = 0; }
    if (fpsHudOn && activeGame) {
      const upd = () => {
        const drv = activeDriver();
        const st = (drv && drv.getStats) ? drv.getStats() : { fps: 60, w: 0, h: 0 };
        const spec = coreSpec(activeGame.sys);
        const label = spec ? spec.name : sysCode(activeGame.sys);
        if (el) el.textContent = (st.fps || 0) + " FPS \u00B7 " + (st.w || 0) + "\u00D7" + (st.h || 0) + " \u00B7 " + label;
      };
      upd();
      fpsHudTimer = setInterval(upd, 500);
    }
  }

  function openPauseOverlay() {
    if (!activeGame || $("play").hidden) return;
    pauseOverlayOpen = true;
    const drv = activeDriver();
    if (drv && playing) { drv.stop(); playing = false; updatePlayPauseBtn(); }
    const titleEl = $("pause-game-title");
    if (titleEl) titleEl.textContent = displayTitleFor(activeGame);
    const ov = $("pause-overlay");
    if (ov) ov.hidden = false;
    gpPauseIdx = 0;
    if (window.OmnisGamepad && window.OmnisGamepad.getState().count > 0) applyPauseFocus();
  }

  function closePauseOverlay(resume) {
    pauseOverlayOpen = false;
    const ov = $("pause-overlay");
    if (ov) ov.hidden = true;
    if (resume && activeGame && !$("play").hidden) {
      const drv = activeDriver();
      if (drv && !playing) { drv.start(); playing = true; updatePlayPauseBtn(); }
    }
  }

  async function applyActiveCheats() {
    if (!activeGame) return;
    const drv = activeDriver();
    if (!drv || !drv.applyCheats) return;
    const cfg = getGameCfg(activeGame.path, activeGame.sys);
    const list = cfg.mutIronman ? [] : (cfg.cheats || []).map((c) => ({ enabled: !!c.enabled, code: String(c.code || "") }));
    try { await drv.applyCheats(list); } catch (e) {}
  }

  function formatSlotTime(ts) {
    if (!ts) return "Saved";
    const d = new Date(ts * 1000);
    return d.toLocaleDateString(undefined, { month: "short", day: "numeric" }) + " " +
           d.toLocaleTimeString(undefined, { hour: "2-digit", minute: "2-digit" });
  }

  async function refreshStateMeta() {
    slotMeta = {};
    document.querySelectorAll(".slot-btn").forEach((b) => b.classList.remove("has-save"));
    if (!TAURI || !activeGame) return;
    try {
      const list = await api("state_meta", { romPath: activeGame.path });
      if (Array.isArray(list)) {
        for (const it of list) {
          slotMeta[it.slot] = it;
          const btn = document.querySelector('.slot-btn[data-slot="' + it.slot + '"]');
          if (btn) btn.classList.toggle("has-save", !!it.exists);
        }
      }
    } catch (e) {}
  }

  function captureStateThumb() {
    try {
      const src = $("emu-screen");
      if (!src || !src.width || !src.height) return "";
      const tw = 220;
      const th = Math.max(80, Math.round(tw * (src.height / src.width)));
      const tmp = document.createElement("canvas");
      tmp.width = tw; tmp.height = th;
      tmp.getContext("2d").drawImage(src, 0, 0, tw, th);
      return tmp.toDataURL("image/jpeg", 0.78);
    } catch (e) { return ""; }
  }

  async function refreshDiscSelector() {
    const sel = $("play-disc-sel");
    if (!sel) return;
    sel.hidden = true;
    sel.innerHTML = "";
    const drv = activeDriver();
    if (!TAURI || !drv || !drv.discInfo) return;
    try {
      const info = await drv.discInfo();
      if (info && info.count > 1) {
        for (let i = 0; i < info.count; i++) {
          const opt = document.createElement("option");
          opt.value = String(i);
          opt.textContent = "Disc " + (i + 1) + "/" + info.count;
          sel.appendChild(opt);
        }
        sel.value = String(info.index || 0);
        sel.hidden = false;
      }
    } catch (e) {}
  }

  function handleGamepadChords(st) {
    if (!activeGame || $("play").hidden || !$("settings-modal").hidden || !st || st.count === 0) {
      prevChordMask = 0;
      prevGuideHeld = false;
      return;
    }
    const selHeld = !!(st.buttons & (1 << 13)); // Back / Select / Share
    const guideHeld = !!(st.buttons & (1 << 16)); // Guide / Home / PS
    if (guideHeld && !prevGuideHeld && !selHeld) {
      prevGuideHeld = true;
      if (pauseOverlayOpen) closePauseOverlay(true);
      else openPauseOverlay();
      return;
    }
    prevGuideHeld = guideHeld;
    if (!selHeld) { prevChordMask = 0; return; }
    const mask = st.buttons & ((1 << 2) | (1 << 8) | (1 << 9) | (1 << 12) | (1 << 7) | (1 << 16));
    const newly = mask & ~prevChordMask;
    prevChordMask = mask;
    if (!newly) return;
    if (newly & (1 << 9)) { saveStateSlot(activeSaveSlot); return; }        // Select + R1
    if (newly & (1 << 8)) { loadStateSlot(activeSaveSlot); return; }        // Select + L1
    if (newly & (1 << 2)) { doRewind(); return; }                           // Select + D-Pad Left
    if (newly & (1 << 12)) { $("btn-play-pause").click(); return; }         // Select + Start
    if (newly & (1 << 7)) { ffToggled = !ffToggled; applyActiveGameSettings(); showToast(ffToggled ? "Fast-Forward: 2x" : "Speed: Normal"); return; } // Select + North
    if (newly & (1 << 16)) { backToLibrary(); return; }                     // Select + Guide
  }

  /* ---------- Couch / Big-Picture Gamepad UI Navigation ---------- */
  let gpFocusIdx = -1;
  let gpPauseIdx = 0;
  let gpModalIdx = 0;
  let gpNavPrevDir = 0;
  let gpNavRepeatAt = 0;
  let gpNavPrevBtns = 0;

  function clearGpFocus() {
    document.querySelectorAll(".gp-focus, .modal-gp-focus").forEach((el) => {
      el.classList.remove("gp-focus");
      el.classList.remove("modal-gp-focus");
    });
  }

  function getModalFocusables(modalEl) {
    if (!modalEl || modalEl.hidden) return [];
    const root = modalEl.id === "settings-modal"
      ? (modalEl.querySelector(".spane:not([hidden])") || modalEl)
      : (modalEl.querySelector("#modal-body") || modalEl);
    return Array.from(root.querySelectorAll("button, select, input")).filter((el) => {
      if (el.disabled || el.hidden) return false;
      if (el.closest("[hidden]")) return false;
      const r = el.getBoundingClientRect();
      return r.width > 0 && r.height > 0;
    });
  }

  function applyModalFocus(modalEl) {
    const items = getModalFocusables(modalEl);
    clearGpFocus();
    if (!items.length) return null;
    gpModalIdx = ((gpModalIdx % items.length) + items.length) % items.length;
    items[gpModalIdx].classList.add("modal-gp-focus");
    items[gpModalIdx].scrollIntoView({ block: "nearest", behavior: "smooth" });
    return items[gpModalIdx];
  }

  function applyPauseFocus() {
    const btns = Array.from(document.querySelectorAll("#pause-overlay .pause-menu-btn")).filter((b) => !b.hidden);
    clearGpFocus();
    if (!btns.length) return;
    gpPauseIdx = ((gpPauseIdx % btns.length) + btns.length) % btns.length;
    btns[gpPauseIdx].classList.add("gp-focus");
  }

  function applyLibFocus() {
    const cards = Array.from(document.querySelectorAll("#games .game"));
    clearGpFocus();
    if (!cards.length) { gpFocusIdx = -1; return; }
    if (gpFocusIdx < 0) gpFocusIdx = 0;
    if (gpFocusIdx >= cards.length) gpFocusIdx = cards.length - 1;
    cards[gpFocusIdx].classList.add("gp-focus");
    cards[gpFocusIdx].scrollIntoView({ block: "nearest", behavior: "smooth" });
  }

  function gridColumnsCount(cards) {
    if (cards.length < 2) return 1;
    const top0 = Math.round(cards[0].getBoundingClientRect().top);
    let cols = 1;
    for (let i = 1; i < cards.length; i++) {
      if (Math.abs(Math.round(cards[i].getBoundingClientRect().top) - top0) <= 6) cols++;
      else break;
    }
    return Math.max(1, cols);
  }

  function handleGamepadUiNav(st) {
    if (!st || !st.count) return;
    if (listeningPadBind || listeningBind) return;
    const inPause = pauseOverlayOpen && !$("play").hidden;
    const inSettings = !$("settings-modal").hidden;
    const inInfoModal = !$("modal").hidden;
    const inLib = !$("library").hidden && !inSettings && !inInfoModal && $("ra-modal").hidden;
    if (!inPause && !inLib && !inSettings && !inInfoModal) {
      gpNavPrevDir = 0;
      gpNavPrevBtns = st.buttons || 0;
      return;
    }

    const b = st.buttons || 0;
    const lx = st.lx || 0;
    const ly = st.ly || 0;
    let dir = 0;
    if ((b & (1 << 0)) || ly < -18000) dir = 1;      // Up
    else if ((b & (1 << 1)) || ly > 18000) dir = 2;  // Down
    else if ((b & (1 << 2)) || lx < -18000) dir = 3; // Left
    else if ((b & (1 << 3)) || lx > 18000) dir = 4;  // Right

    const now = performance.now();
    let fireDir = 0;
    if (dir !== gpNavPrevDir) {
      gpNavPrevDir = dir;
      if (dir) { fireDir = dir; gpNavRepeatAt = now + 320; }
    } else if (dir && now >= gpNavRepeatAt) {
      fireDir = dir;
      gpNavRepeatAt = now + 125;
    }

    const newly = b & ~gpNavPrevBtns;
    gpNavPrevBtns = b;

    if (inSettings || inInfoModal) {
      const mEl = inSettings ? $("settings-modal") : $("modal");
      if (newly & (1 << 5)) { // B / Circle -> Close Modal
        if (inSettings) closeSettings();
        else closeModal();
        clearGpFocus();
        return;
      }
      if (newly & ((1 << 8) | (1 << 9))) { // LB / RB -> Switch Modal Tabs
        const tabSel = inSettings ? ".stab:not([hidden])" : ".cm-tab";
        const tabs = Array.from(mEl.querySelectorAll(tabSel));
        if (tabs.length > 1) {
          const cur = Math.max(0, tabs.findIndex((t) => t.classList.contains("active")));
          const delta = (newly & (1 << 9)) ? 1 : -1;
          tabs[(cur + delta + tabs.length) % tabs.length].click();
          gpModalIdx = 0;
          requestAnimationFrame(() => applyModalFocus(mEl));
        }
        return;
      }
      if (fireDir === 1) { gpModalIdx--; applyModalFocus(mEl); return; }
      if (fireDir === 2) { gpModalIdx++; applyModalFocus(mEl); return; }
      if (fireDir === 3 || fireDir === 4) {
        const curEl = applyModalFocus(mEl);
        if (!curEl) return;
        const delta = fireDir === 4 ? 1 : -1;
        if (curEl.tagName === "INPUT" && curEl.type === "range") {
          const step = Number(curEl.step) || 5;
          const min = Number(curEl.min) || 0;
          const max = Number(curEl.max) || 100;
          curEl.value = String(Math.max(min, Math.min(max, Number(curEl.value) + delta * step)));
          curEl.dispatchEvent(new Event("input", { bubbles: true }));
        } else if (curEl.tagName === "SELECT" && curEl.options.length > 0) {
          curEl.selectedIndex = (curEl.selectedIndex + delta + curEl.options.length) % curEl.options.length;
          curEl.dispatchEvent(new Event("change", { bubbles: true }));
        } else {
          gpModalIdx += delta;
          applyModalFocus(mEl);
        }
        return;
      }
      if (newly & (1 << 4)) { // A / Cross -> Activate or Toggle
        const curEl = applyModalFocus(mEl);
        if (!curEl) return;
        if (curEl.tagName === "INPUT" && curEl.type === "checkbox") {
          curEl.checked = !curEl.checked;
          curEl.dispatchEvent(new Event("change", { bubbles: true }));
        } else if (curEl.tagName === "SELECT") {
          curEl.selectedIndex = (curEl.selectedIndex + 1) % curEl.options.length;
          curEl.dispatchEvent(new Event("change", { bubbles: true }));
        } else {
          curEl.click();
        }
      }
      return;
    }

    if (inPause) {
      const btns = Array.from(document.querySelectorAll("#pause-overlay .pause-menu-btn")).filter((x) => !x.hidden);
      if (!btns.length) return;
      if (fireDir === 1 || fireDir === 3) { gpPauseIdx--; applyPauseFocus(); return; }
      if (fireDir === 2 || fireDir === 4) { gpPauseIdx++; applyPauseFocus(); return; }
      if (newly & (1 << 4)) { // A / Cross -> Activate
        applyPauseFocus();
        btns[gpPauseIdx].click();
        return;
      }
      if (newly & (1 << 5)) { // B / Circle -> Resume
        closePauseOverlay(true);
        return;
      }
      return;
    }

    // Library Grid Couch Navigation
    if (newly & ((1 << 8) | (1 << 9))) { // LB / RB -> Cycle System Filter Pills
      const pills = Array.from(document.querySelectorAll("#sys-pills .pill"));
      if (pills.length > 1) {
        const cur = Math.max(0, pills.findIndex((p) => p.classList.contains("active")));
        const delta = (newly & (1 << 9)) ? 1 : -1;
        const next = (cur + delta + pills.length) % pills.length;
        gpFocusIdx = 0;
        pills[next].click();
        requestAnimationFrame(applyLibFocus);
      }
      return;
    }

    const cards = Array.from(document.querySelectorAll("#games .game"));
    if (!cards.length) return;
    if (fireDir) {
      if (gpFocusIdx < 0) {
        gpFocusIdx = 0;
      } else {
        const cols = gridColumnsCount(cards);
        if (fireDir === 3) gpFocusIdx = Math.max(0, gpFocusIdx - 1);
        else if (fireDir === 4) gpFocusIdx = Math.min(cards.length - 1, gpFocusIdx + 1);
        else if (fireDir === 1) gpFocusIdx = Math.max(0, gpFocusIdx - cols);
        else if (fireDir === 2) gpFocusIdx = Math.min(cards.length - 1, gpFocusIdx + cols);
      }
      applyLibFocus();
      return;
    }

    if (gpFocusIdx < 0 || gpFocusIdx >= cards.length) {
      if (newly & ((1 << 4) | (1 << 6) | (1 << 7))) {
        gpFocusIdx = 0;
        applyLibFocus();
      }
      return;
    }
    const targetPath = cards[gpFocusIdx].dataset.path;
    const targetGame = games.find((g) => g.path === targetPath);
    if (!targetGame) return;

    if (newly & (1 << 4)) { // A / Cross -> Play
      openGame(targetGame);
    } else if (newly & (1 << 7)) { // Y / Triangle -> Game Settings
      openGameSettings(targetGame);
    } else if (newly & (1 << 6)) { // X / Square -> Toggle Favorite
      const cur = getGameCfg(targetGame.path, targetGame.sys);
      updateGameCfg(targetGame.path, targetGame.sys, { favorite: !cur.favorite });
      showToast(!cur.favorite ? "Added to Favorites \u2605" : "Removed from Favorites");
      renderSystemPills();
      renderGames();
      requestAnimationFrame(applyLibFocus);
    }
  }

  function showToast(msg) {
    let el = document.querySelector(".omnis-toast");
    if (!el) {
      el = document.createElement("div");
      el.className = "omnis-toast";
      document.body.appendChild(el);
    }
    el.textContent = msg;
    el.hidden = false;
    if (toastTimer) clearTimeout(toastTimer);
    toastTimer = setTimeout(() => { if (el) el.hidden = true; }, 2000);
  }

  function toU8(raw) {
    if (!raw) return null;
    if (raw instanceof Uint8Array) return raw;
    if (raw instanceof ArrayBuffer) return new Uint8Array(raw);
    if (ArrayBuffer.isView(raw)) return new Uint8Array(raw.buffer, raw.byteOffset, raw.byteLength);
    if (Array.isArray(raw)) return new Uint8Array(raw);
    return null;
  }

  async function flushWasmSram(force) {
    if (!TAURI || !activeGame) return;
    const drv = activeDriver();
    if (!drv || !drv.exportSram) return;
    if (!force && drv.isSramDirty && !drv.isSramDirty()) return;
    try {
      const bytes = drv.exportSram();
      if (bytes && bytes.length > 0) {
        await api("save_game_bytes", { romPath: activeGame.path, ext: "sav", data: Array.from(bytes) });
      }
    } catch (e) {}
  }

  async function saveStateSlot(slot) {
    if (!activeGame) return;
    if (getGameCfg(activeGame.path, activeGame.sys).mutIronman) {
      showToast("Ironman Mode active \u2014 Save States are locked!");
      return;
    }
    const drv = activeDriver();
    if (!drv) return;
    const s = Number(slot) || activeSaveSlot || 1;
    try {
      let ok = false;
      if (drv.saveState) {
        const res = await drv.saveState(activeGame.path, s);
        ok = !!(res && res.ok);
      } else if (drv.exportState && TAURI) {
        const bytes = drv.exportState();
        if (bytes && bytes.length > 0) {
          const res = await api("save_game_bytes", { romPath: activeGame.path, ext: "state" + s, data: Array.from(bytes) });
          ok = !!(res && res.ok);
        }
      } else {
        showToast("Save states not supported on this core yet");
        return;
      }
      if (ok) {
        const thumb = captureStateThumb();
        if (thumb && TAURI) await api("save_state_thumb", { romPath: activeGame.path, slot: s, dataUrl: thumb });
        await refreshStateMeta();
        showToast("Saved State — Slot " + s);
        setStatus(sysCode(activeGame.sys), "saved state slot " + s);
      } else {
        showToast("Save state unavailable for this core");
      }
    } catch (e) {
      showToast("Save state error");
    }
  }

  async function loadStateSlot(slot) {
    if (!activeGame) return;
    if (getGameCfg(activeGame.path, activeGame.sys).mutIronman) {
      showToast("Ironman Mode active \u2014 Save States are locked!");
      return;
    }
    const drv = activeDriver();
    if (!drv) return;
    const s = Number(slot) || activeSaveSlot || 1;
    try {
      if (drv.loadState) {
        const res = await drv.loadState(activeGame.path, s);
        if (res && res.ok) {
          showToast("Loaded State — Slot " + s);
          setStatus(sysCode(activeGame.sys), "loaded state slot " + s);
        } else {
          showToast("No saved state in Slot " + s);
        }
      } else if (drv.importState && TAURI) {
        const raw = await api("load_game_bytes", { romPath: activeGame.path, ext: "state" + s });
        const bytes = toU8(raw);
        if (bytes && bytes.length > 0 && drv.importState(bytes)) {
          showToast("Loaded State — Slot " + s);
          setStatus(sysCode(activeGame.sys), "loaded state slot " + s);
        } else {
          showToast("No saved state in Slot " + s);
        }
      } else {
        showToast("Save states not supported on this core yet");
      }
    } catch (e) {
      showToast("Load state error");
    }
  }

  function startDownloadProgressPoller(coreId, fillEl, txtEl) {
    if (!TAURI) return () => {};
    let stopped = false;
    const fmtMb = (b) => (b / (1024 * 1024)).toFixed(1) + " MB";
    const tick = async () => {
      if (stopped) return;
      try {
        const p = await api("core_download_progress");
        if (!stopped && p && p.active && (!coreId || p.core_id === coreId)) {
          const pct = Math.max(0, Math.min(100, Number(p.percent) || 0));
          if (fillEl) fillEl.style.width = (p.bytes_total > 0 ? pct : 35) + "%";
          if (txtEl) {
            if (p.bytes_total > 0) {
              txtEl.textContent = (p.stage || "Downloading") + " — " + fmtMb(p.bytes_done) + " / " + fmtMb(p.bytes_total) + " (" + pct + "%)";
            } else if (p.bytes_done > 0) {
              txtEl.textContent = (p.stage || "Downloading") + " — " + fmtMb(p.bytes_done);
            } else {
              txtEl.textContent = p.stage || "Connecting…";
            }
          }
        }
      } catch (e) {}
      if (!stopped) setTimeout(tick, 160);
    };
    tick();
    return () => { stopped = true; };
  }

  try { folders = JSON.parse(localStorage.getItem(LS_FOLDERS) || "[]"); } catch (e) {}
  try { metaCache = JSON.parse(localStorage.getItem(LS_META) || "{}"); } catch (e) {}
  try { gameConfigs = JSON.parse(localStorage.getItem(LS_GAME_CFG) || "{}"); } catch (e) {}

  function saveFolders() { try { localStorage.setItem(LS_FOLDERS, JSON.stringify(folders)); } catch (e) {} }
  function saveMeta() { try { localStorage.setItem(LS_META, JSON.stringify(metaCache)); } catch (e) {} }
  function saveGameConfigs() { try { localStorage.setItem(LS_GAME_CFG, JSON.stringify(gameConfigs)); } catch (e) {} }

  function getGameCfg(path, sys) {
    const def = defaultGameCfg(sys);
    const stored = (path && gameConfigs[path]) ? gameConfigs[path] : {};
    return Object.assign({}, def, stored, {
      binds: Object.assign({}, def.binds, stored.binds || {}),
      padBinds: Object.assign({}, def.padBinds, stored.padBinds || {}),
    });
  }

  function updateGameCfg(path, sys, patch) {
    if (!path) return defaultGameCfg(sys);
    const cur = getGameCfg(path, sys);
    const next = Object.assign({}, cur, patch);
    if (patch.binds) next.binds = Object.assign({}, cur.binds, patch.binds);
    if (patch.padBinds) next.padBinds = Object.assign({}, cur.padBinds, patch.padBinds);
    gameConfigs[path] = next;
    saveGameConfigs();
    return next;
  }

  function esc(s) {
    return String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
  }
  function sysCode(id) { return id ? id.toUpperCase() : "?"; }

  function cleanDisplayName(raw) {
    return String(raw)
      .replace(/\([^)]*\)/g, "")
      .replace(/\[[^\]]*\]/g, "")
      .replace(/^\d+\s*-\s*/, "")
      .replace(/_/g, " ")
      .replace(/\s+/g, " ")
      .trim() || raw;
  }

  function detectRegionTag(raw) {
    const s = String(raw || "");
    const m = s.match(/\((USA, Europe|USA|Europe|Japan|World|Korea|Australia|France|Germany|Spain|U|E|J|W)\)/i);
    if (!m) return "";
    const k = m[1].toLowerCase();
    if (k === "usa, europe") return "USA/EUR";
    if (k === "usa" || k === "u") return "USA";
    if (k === "europe" || k === "e") return "EUR";
    if (k === "japan" || k === "j") return "JPN";
    if (k === "world" || k === "w") return "WLD";
    return m[1].slice(0, 3).toUpperCase();
  }

  function displayTitleFor(g) {
    const cfg = getGameCfg(g.path, g.sys);
    if (cfg.customTitle && cfg.customTitle.trim()) return cfg.customTitle.trim();
    const m = metaCache[g.path];
    if (m && m.title) return m.title;
    return cleanDisplayName(g.name);
  }

  function coverUrlFor(g) {
    const cfg = getGameCfg(g.path, g.sys);
    if (cfg.customImage && cfg.customImage.trim()) return cfg.customImage.trim();
    const m = metaCache[g.path];
    return (m && m.image) ? m.image : "";
  }

  function prettyKey(code) {
    if (!code) return "Unbound";
    return code
      .replace(/^Key/, "")
      .replace(/^Digit/, "")
      .replace(/^Arrow/, "")
      .replace("ShiftRight", "R-Shift")
      .replace("ShiftLeft", "L-Shift");
  }

  /* ---------- Play Viewport Sizing (Adapts to Every Core's Exact Aspect Ratio) ---------- */
  function layoutPlayViewport() {
    const vp = $("play-viewport");
    const bezel = $("crt-bezel");
    const inner = $("crt-inner");
    if (!vp || !bezel || !inner || $("play").hidden || !activeGame) return;

    const spec = coreSpec(activeGame.sys) || { w: 160, h: 144, aspect: 160 / 144 };
    const cfg = getGameCfg(activeGame.path, activeGame.sys);
    const rect = vp.getBoundingClientRect();
    const availW = Math.max(160, rect.width - 44);
    const availH = Math.max(144, rect.height - 32);

    bezel.classList.toggle("stretch-mode", cfg.scale === "stretch");

    if (cfg.scale === "stretch") {
      inner.style.width = "100%";
      inner.style.height = "100%";
      return;
    }

    if (cfg.scale === "integer") {
      const mult = Math.max(1, Math.min(Math.floor(availW / spec.w), Math.floor(availH / spec.h)));
      inner.style.width = (spec.w * mult) + "px";
      inner.style.height = (spec.h * mult) + "px";
      return;
    }

    let aspect = (cfg.widescreen && spec && spec.has3D && activeGame.sys !== "3ds") ? (16 / 9) : spec.aspect;
    if (activeGame.sys === "nds" || activeGame.sys === "3ds") {
      const dl = cfg.dsLayout || "stacked";
      if (dl === "side") aspect = (spec.w * 2) / (spec.h / 2);
      else if (dl === "hybrid") aspect = (spec.w * 3) / spec.h;
      else aspect = spec.w / spec.h;
    }
    let w = availW;
    let h = w / aspect;
    if (h > availH) { h = availH; w = h * aspect; }
    inner.style.width = Math.floor(w) + "px";
    inner.style.height = Math.floor(h) + "px";
  }

  function applyActiveGameSettings() {
    if (!activeGame) return;
    const spec = coreSpec(activeGame.sys);
    const drv = activeDriver();
    const cfg = getGameCfg(activeGame.path, activeGame.sys);

    if (drv) {
      if (drv.setPalette && spec && spec.hasPalette) drv.setPalette(cfg.palette);
      if (drv.setVolume) drv.setVolume(cfg.volume / 100);
      if (drv.setAudioLatency) drv.setAudioLatency(cfg.audioLatency || 60);
      if (drv.setSpeed) drv.setSpeed(ffToggled ? Math.max(cfg.speed, 2) : cfg.speed);
      if (drv.setTurbo) drv.setTurbo({ a: !!cfg.turboA, b: !!cfg.turboB, hz: Number(cfg.turboHz) || 0 });
      if (drv.setDsLayout) drv.setDsLayout(cfg.dsLayout || "stacked");
      if (drv.setRunAhead) drv.setRunAhead(Number(cfg.runAhead) || 0);
      if (drv.setBinds) drv.setBinds(cfg.binds);
      if (drv.setPadBinds) drv.setPadBinds(cfg.padBinds);
    }
    if (window.OmnisGamepad) {
      window.OmnisGamepad.setPreferredIndex(cfg.padDevice);
      if (window.OmnisGamepad.setDeadzone) window.OmnisGamepad.setDeadzone(cfg.deadzone || 12);
    }

    const innerEl = $("crt-inner");
    innerEl.classList.toggle("smooth", cfg.filter === "smooth");
    innerEl.classList.remove("shader-crt", "shader-lcd", "shader-scanlines");
    if (window.OmnisShaders && window.OmnisShaders.isGpuShader(cfg.shader)) {
      window.OmnisShaders.apply(cfg.shader);
    } else {
      if (window.OmnisShaders) window.OmnisShaders.apply("none");
      if (cfg.shader === "scanlines") innerEl.classList.add("shader-scanlines");
    }
    $("lcd-scanline").style.opacity = String(cfg.scanlines / 100);
    const vol = Math.max(0, Math.min(100, Math.round(cfg.volume)));
    if (vol > 0) prevVol = vol;
    const volEl = $("stat-vol");
    if (volEl) {
      volEl.hidden = false;
      volEl.textContent = vol === 0 ? "Muted" : ("Volume " + vol + "%");
    }
    $("btn-ff").classList.toggle("active-toggle", ffToggled || cfg.speed > 1);
    $("play-title").textContent = displayTitleFor(activeGame);
    if (window.OmnisV2) window.OmnisV2.applyMutators(activeGame, cfg, drv);
    if (window.OmnisGameplay) window.OmnisGameplay.applyBezel(cfg.bezel || "none", activeGame.sys);
    layoutPlayViewport();
  }

  /* ---------- Ambient Background Particles ---------- */
  (function () {
    const cv = $("bg-fx"), ctx = cv.getContext("2d");
    let pts = [];
    function size() { cv.width = innerWidth; cv.height = innerHeight; }
    function build() {
      pts = [];
      const count = Math.min(80, Math.floor((cv.width * cv.height) / 18000));
      for (let i = 0; i < count; i++) {
        pts.push({
          x: Math.random() * cv.width,
          y: Math.random() * cv.height,
          r: Math.random() * 1.3 + 0.4,
          a: Math.random() * 0.4 + 0.12,
          accent: Math.random() < 0.3,
          phase: Math.random() * 6.283,
        });
      }
    }
    function draw() {
      ctx.clearRect(0, 0, cv.width, cv.height);
      const t = Date.now() / 1000;
      for (const s of pts) {
        const alpha = (s.a * (0.45 + 0.55 * Math.sin(t * 1.4 + s.phase))).toFixed(3);
        ctx.fillStyle = "rgba(" + (s.accent ? "224,12,26" : "255,235,238") + "," + alpha + ")";
        ctx.beginPath();
        ctx.arc(s.x, s.y, s.r, 0, 6.283);
        ctx.fill();
      }
      requestAnimationFrame(draw);
    }
    size(); build(); draw();
    window.addEventListener("resize", () => { size(); build(); layoutPlayViewport(); });
  })();

  /* ---------- Library Rendering & Filters ---------- */
  function renderSystemPills() {
    const wrap = $("sys-pills");
    wrap.innerHTML = "";
    const counts = {};
    const tagCounts = {};
    let favCount = 0;
    for (const g of games) {
      counts[g.sys] = (counts[g.sys] || 0) + 1;
      const gcfg = getGameCfg(g.path, g.sys);
      if (gcfg.favorite) favCount++;
      for (const rawT of (gcfg.tags || [])) {
        const t = String(rawT || "").trim();
        if (t) tagCounts[t] = (tagCounts[t] || 0) + 1;
      }
    }
    const keys = Object.keys(counts).sort();
    const tagKeys = Object.keys(tagCounts).sort((a, b) => a.localeCompare(b));
    if (keys.length <= 1 && favCount === 0 && tagKeys.length === 0) { activeFilter = "all"; return; }

    const allBtn = document.createElement("button");
    allBtn.className = "pill" + (activeFilter === "all" ? " active" : "");
    allBtn.textContent = "ALL (" + games.length + ")";
    allBtn.addEventListener("click", () => { activeFilter = "all"; renderSystemPills(); renderGames(); });
    wrap.appendChild(allBtn);

    if (favCount > 0) {
      const fb = document.createElement("button");
      fb.className = "pill" + (activeFilter === "__fav__" ? " active" : "");
      fb.textContent = "\u2605 (" + favCount + ")";
      fb.addEventListener("click", () => { activeFilter = "__fav__"; renderSystemPills(); renderGames(); });
      wrap.appendChild(fb);
    }

    for (const t of tagKeys) {
      const fk = "tag:" + t;
      const tb = document.createElement("button");
      tb.className = "pill pill-tag" + (activeFilter === fk ? " active" : "");
      tb.textContent = "#" + t.toUpperCase() + " (" + tagCounts[t] + ")";
      tb.addEventListener("click", () => { activeFilter = fk; renderSystemPills(); renderGames(); });
      wrap.appendChild(tb);
    }

    for (const k of keys) {
      const b = document.createElement("button");
      b.className = "pill" + (activeFilter === k ? " active" : "");
      b.textContent = sysCode(k) + " (" + counts[k] + ")";
      b.addEventListener("click", () => { activeFilter = k; renderSystemPills(); renderGames(); });
      wrap.appendChild(b);
    }
  }

  function coverHtml(imgUrl) {
    if (imgUrl) {
      return (
        '<div class="cover-blur" style="background-image:url(\'' + esc(imgUrl) + '\')"></div>' +
        '<img src="' + esc(imgUrl) + '" alt="" loading="lazy" onerror="this.parentNode.classList.add(\'no-img\')">'
      );
    }
    return '<div class="cover-ph"><img src="assets/icon-crimson.jpg" alt=""><span>AWAITING ART</span></div>';
  }

  function renderRecentStrip() {
    const strip = $("recent-strip");
    const row = $("recent-row");
    if (!strip || !row) return;
    const recent = games
      .map((g) => ({ g, cfg: getGameCfg(g.path, g.sys) }))
      .filter((x) => (x.cfg.lastPlayed || 0) > 0)
      .sort((a, b) => (b.cfg.lastPlayed || 0) - (a.cfg.lastPlayed || 0))
      .slice(0, 6);
    if (!recent.length || searchQuery.trim() || activeFilter !== "all") {
      strip.hidden = true;
      return;
    }
    strip.hidden = false;
    row.innerHTML = "";
    for (const { g, cfg } of recent) {
      const card = document.createElement("div");
      card.className = "recent-card";
      const img = coverUrlFor(g) || "assets/icon-crimson.jpg";
      const pt = formatPlaytime(cfg.playtimeSec);
      card.innerHTML =
        '<img src="' + esc(img) + '" alt="">' +
        '<div class="recent-info">' +
          '<div class="recent-name">' + esc(displayTitleFor(g)) + '</div>' +
          '<div class="recent-sub">' + esc(sysCode(g.sys)) + (pt ? (' \u00B7 ' + esc(pt)) : '') + '</div>' +
        '</div>';
      card.addEventListener("click", () => openGame(g));
      row.appendChild(card);
    }
  }

  function renderGames() {
    const grid = $("games");
    grid.innerHTML = "";
    grid.classList.toggle("grid-compact", gridSize === "compact");
    grid.classList.toggle("grid-large", gridSize === "large");
    for (const k in tileEls) delete tileEls[k];
    renderRecentStrip();

    const q = searchQuery.trim().toLowerCase();
    const visible = games.filter((g) => {
      const gcfg = getGameCfg(g.path, g.sys);
      if (activeFilter === "__fav__") {
        if (!gcfg.favorite) return false;
      } else if (activeFilter.startsWith("tag:")) {
        const want = activeFilter.slice(4);
        if (!(gcfg.tags || []).some((t) => String(t).trim() === want)) return false;
      } else if (activeFilter !== "all" && g.sys !== activeFilter) {
        return false;
      }
      if (!q) return true;
      const hay = (g.name + " " + displayTitleFor(g) + " " + g.sys + " " + (gcfg.tags || []).join(" ")).toLowerCase();
      return hay.includes(q);
    });
    visible.sort((a, b) => {
      const ca = getGameCfg(a.path, a.sys), cb = getGameCfg(b.path, b.sys);
      if (libSort === "recent") return (cb.lastPlayed || 0) - (ca.lastPlayed || 0) || displayTitleFor(a).localeCompare(displayTitleFor(b));
      if (libSort === "playtime") return (cb.playtimeSec || 0) - (ca.playtimeSec || 0) || displayTitleFor(a).localeCompare(displayTitleFor(b));
      if (libSort === "sys") return a.sys.localeCompare(b.sys) || displayTitleFor(a).localeCompare(displayTitleFor(b));
      return displayTitleFor(a).localeCompare(displayTitleFor(b));
    });

    $("lib-count").textContent = visible.length + (visible.length === 1 ? " game" : " games");
    const hero = $("hero-banner");
    if (hero) hero.classList.toggle("compact", games.length > 0);
    const fldBtn = $("btn-hdr-folders");
    if (fldBtn) fldBtn.hidden = folders.length === 0;

    if (!games.length) {
      const e = document.createElement("div");
      e.className = "empty";
      e.id = "empty";
      e.innerHTML =
        '<img class="empty-art" src="assets/icon-crimson.jpg" alt="Omnis">' +
        '<h3>Your library is empty</h3>' +
        '<p>Add a ROM folder and Omnis will automatically detect your consoles and fetch cover art.</p>' +
        '<button class="btn-primary" data-act="add-folder">+ Add ROM Folder</button>';
      e.addEventListener("dblclick", addFolder);
      grid.appendChild(e);
      return;
    }

    if (!visible.length) {
      const e = document.createElement("div");
      e.className = "empty";
      e.innerHTML = '<h3>No matching games</h3><p>Try clearing your search or system filter.</p>';
      grid.appendChild(e);
      return;
    }

    for (const g of visible) {
      const m = metaCache[g.path];
      const cfg = getGameCfg(g.path, g.sys);
      const displayTitle = displayTitleFor(g);
      const imgUrl = coverUrlFor(g);
      const pt = formatPlaytime(cfg.playtimeSec);
      const reg = detectRegionTag(g.name);
      const el = document.createElement("div");
      el.className = "game";
      el.dataset.path = g.path;
      el.title = g.name + " (Right-click for Game Settings)";
      el.innerHTML =
        '<div class="game-cover">' +
          coverHtml(imgUrl) +
          '<button class="fav-chip' + (cfg.favorite ? ' is-fav' : '') + '" title="Toggle Favorite">' + (cfg.favorite ? '&#9733;' : '&#9734;') + '</button>' +
          '<div class="play-overlay">' +
            '<span class="play-chip">&#9654; Play</span>' +
            '<button class="gear-chip" title="Game Settings">&#9881;</button>' +
          '</div>' +
        '</div>' +
        '<div class="game-body">' +
          '<div class="game-head">' +
            '<div class="game-name">' + esc(displayTitle) + '</div>' +
            (cfg.mutIronman ? '<span class="ironman-badge">IRON</span>' : '') +
            (reg ? '<span class="region-badge">' + esc(reg) + '</span>' : '') +
            '<span class="game-sys builtin">' + sysCode(g.sys) + '</span>' +
          '</div>' +
          (pt ? '<div class="game-meta-line">Played ' + esc(pt) + '</div>' : '') +
          (m && m.desc ? '<div class="game-desc">' + esc(m.desc) + '</div>' : '') +
        '</div>';

      el.querySelector(".fav-chip").addEventListener("click", (ev) => {
        ev.stopPropagation();
        const cur = getGameCfg(g.path, g.sys);
        updateGameCfg(g.path, g.sys, { favorite: !cur.favorite });
        renderSystemPills();
        renderGames();
      });
      el.querySelector(".gear-chip").addEventListener("click", (ev) => {
        ev.stopPropagation();
        openGameSettings(g);
      });
      el.addEventListener("contextmenu", (ev) => {
        ev.preventDefault();
        openGameSettings(g);
      });
      el.addEventListener("click", () => openGame(g));

      tileEls[g.path] = el;
      grid.appendChild(el);
    }
  }

  function refreshTile(g) {
    const el = tileEls[g.path];
    if (!el) return;
    const m = metaCache[g.path];
    const imgUrl = coverUrlFor(g);
    const c = el.querySelector(".game-cover");
    if (c) {
      c.classList.remove("no-img");
      const overlay = c.querySelector(".play-overlay");
      c.innerHTML = coverHtml(imgUrl);
      if (overlay) c.appendChild(overlay);
    }
    const n = el.querySelector(".game-name");
    if (n) n.textContent = displayTitleFor(g);
    const d = el.querySelector(".game-desc");
    if (d) d.textContent = (m && m.desc) ? m.desc : "";
  }

  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  let enrichSeq = 0;

  async function enrichAll(force = false) {
    const seq = ++enrichSeq;
    const todo = force ? games.slice() : games.filter((g) => !metaCache[g.path] || !metaCache[g.path].image);
    if (!todo.length) { setStatus("LIBRARY", "ready"); return; }
    let done = 0;
    for (const g of todo) {
      if (seq !== enrichSeq) return;
      setStatus("SCRAPER", "scraping (" + (done + 1) + "/" + todo.length + "): " + cleanDisplayName(g.name));
      try {
        const m = await api("lookup", { name: g.name, sys: g.sys });
        if (seq !== enrichSeq) return;
        if (m && (m.image || m.desc || m.title)) {
          metaCache[g.path] = m;
          saveMeta();
          refreshTile(g);
        }
      } catch (e) {}
      done++;
      if (done < todo.length) await sleep(260);
    }
    if (seq === enrichSeq) setStatus("LIBRARY", "ready (" + games.length + " games)");
  }

  async function scanAll() {
    const all = [];
    for (const f of folders) {
      try {
        const r = await api("scan_folder", { path: f });
        all.push(...(r || []));
      } catch (e) {}
    }
    const seen = new Set();
    games = all.filter((g) => {
      if (seen.has(g.path)) return false;
      seen.add(g.path);
      return true;
    });
    renderSystemPills();
    renderGames();
    const hb = $("hero-banner");
    if (hb) hb.classList.toggle("hero-compact", games.length > 0);
    enrichAll(false);
  }

  async function addFolder() {
    const f = await api("pick_folder");
    if (!f) return;
    if (!folders.includes(f)) folders.push(f);
    saveFolders();
    await scanAll();
  }

  async function rescrapeAll() {
    metaCache = {};
    saveMeta();
    renderGames();
    await enrichAll(true);
  }

  async function openGame(g, opts) {
    let resolved = { mode: isBuiltIn(g.sys) ? "bundled" : "unsupported" };
    if (TAURI) {
      try {
        resolved = await api("core_resolve", { sysId: g.sys });
      } catch (e) {}
    }

    if (resolved.mode === "bundled") {
      await playBuiltIn(g, null, opts);
      return;
    }
    if (resolved.mode === "libretro") {
      await playBuiltIn(g, resolved, opts);
      return;
    }
    if (resolved.mode === "standalone") {
      setStatus(sysCode(g.sys), "launching in " + resolved.core_name + "\u2026");
      const res = await api("core_launch_standalone", { coreId: resolved.core_id, path: g.path });
      if (res && res.ok) setStatus(sysCode(g.sys), "launched in " + resolved.core_name);
      else setStatus("ERROR", (res && res.error) || ("failed to launch " + resolved.core_name));
      return;
    }
    if (resolved.mode === "missing") {
      showMissingCorePrompt(g, resolved);
      return;
    }
    setStatus("Unsupported", "No core available for " + sysCode(g.sys));
  }

  function showMissingCorePrompt(g, rec) {
    const licClass = rec.bucket === "gpl" ? "lic-gpl" : "lic-perm";
    openModal(
      "DOWNLOAD RUNTIME CORE",
      '<div class="cm-prompt">' +
        '<p><strong>' + esc(displayTitleFor(g)) + '</strong> (' + esc(sysCode(g.sys)) + ') uses the <strong>' + esc(rec.core_name) + '</strong> runtime core <span class="cm-lic ' + licClass + '">' + esc(rec.license) + '</span>.</p>' +
        '<p class="s-help">' + esc(rec.note || "Downloaded on demand from official upstream releases into your AppData folder.") + '</p>' +
        '<div id="cm-dl-prog" class="cm-prog-wrap" hidden>' +
          '<div class="cm-prog-bar"><div id="cm-dl-fill" class="cm-prog-fill"></div></div>' +
          '<div id="cm-dl-status" class="cm-prog-txt"></div>' +
        '</div>' +
        '<div class="s-actions" style="margin-top:14px;">' +
          '<button class="btn-ghost btn-sm" id="cm-open-mgr">Open Core Manager</button>' +
          '<button class="btn-primary btn-sm" id="cm-dl-play">Download ' + esc(rec.core_name) + ' &amp; Play</button>' +
        '</div>' +
      '</div>'
    );
    $("cm-open-mgr").addEventListener("click", () => showSystemsModal("downloader"));
    $("cm-dl-play").addEventListener("click", async () => {
      const btn = $("cm-dl-play");
      const prog = $("cm-dl-prog");
      const fill = $("cm-dl-fill");
      const st = $("cm-dl-status");
      btn.disabled = true;
      btn.textContent = "Downloading\u2026";
      prog.hidden = false;
      st.textContent = "Connecting to official " + rec.core_name + " release\u2026";
      const stopPoll = startDownloadProgressPoller(rec.core_id, fill, st);
      const res = await api("core_download", { coreId: rec.core_id });
      stopPoll();
      if (res && res.ok) {
        if (fill) fill.style.width = "100%";
        closeModal();
        await openGame(g);
      } else {
        btn.disabled = false;
        btn.textContent = "Retry Download";
        st.textContent = "Download failed: " + ((res && res.error) || "network error");
      }
    });
  }

  /* ---------- Unified Built-In & Native Libretro Player ---------- */
  function stopAllDrivers() {
    if (activeDriverOverride) {
      if (activeDriverOverride.unload) activeDriverOverride.unload();
      else if (activeDriverOverride.stop) activeDriverOverride.stop();
      activeDriverOverride = null;
    }
    for (const k in CORES) {
      const d = CORES[k].get();
      if (d && d.unload) d.unload();
      else if (d && d.stop) d.stop();
    }
  }

  function updatePlayPauseBtn() {
    $("btn-play-pause").textContent = playing ? "Pause" : "Resume";
  }

  async function playBuiltIn(g, lrMeta, opts) {
    stopAllDrivers();
    const spec = coreSpec(g.sys);
    const useNativeLibretro = !!(lrMeta && lrMeta.mode === "libretro");
    let drv = null;
    if (useNativeLibretro) {
      drv = (spec && spec.native && spec.get()) ? spec.get() : (window.OmnisNativeFor ? window.OmnisNativeFor(g.sys) : null);
      activeDriverOverride = drv;
    } else {
      drv = spec ? spec.get() : null;
    }
    if (!drv) {
      setStatus("ERROR", "core unavailable for " + sysCode(g.sys));
      return;
    }

    const coreLabel = useNativeLibretro ? lrMeta.core_name : (spec ? spec.name : sysCode(g.sys));
    activeGame = g;
    $("library").hidden = true;
    $("play").hidden = false;
    $("play-title").textContent = displayTitleFor(g);
    $("play-sys-badge").textContent = sysCode(g.sys);
    ffToggled = false;

    const canvas = $("emu-screen");
    drv.init(canvas);
    applyActiveGameSettings();
    requestAnimationFrame(layoutPlayViewport);

    let ok = false;
    if ((useNativeLibretro || (spec && spec.native)) && drv.loadPath) {
      setStatus(sysCode(g.sys), "booting " + coreLabel + "\u2026");
      await new Promise((r) => requestAnimationFrame(r));
      const cfg = getGameCfg(g.path, g.sys);
      ok = await drv.loadPath(g.path, {
        biosPath: cfg.biosPath || null,
        patchPath: cfg.patchPath || null,
        resScale: cfg.res3d || 1,
        widescreen: !!cfg.widescreen,
        customTextures: !!cfg.customTextures,
        runAhead: Number(cfg.runAhead) || 0
      });
    } else {
      setStatus(sysCode(g.sys), "reading ROM from disk\u2026");
      await new Promise((r) => requestAnimationFrame(r));
      const raw = await api("read_file_bytes", { path: g.path });
      const romBytes = toU8(raw);
      if (!romBytes || !romBytes.byteLength) {
        backToLibrary();
        setStatus("ERROR", "failed to read ROM");
        return;
      }
      const mb = (romBytes.byteLength / (1024 * 1024)).toFixed(romBytes.byteLength >= 1048576 ? 1 : 2);
      setStatus(sysCode(g.sys), "booting " + mb + " MB in " + coreLabel + "\u2026");
      await new Promise((r) => requestAnimationFrame(r));
      ok = await drv.loadROM(romBytes);
      if (ok && drv.importSram && TAURI) {
        try {
          const savRaw = await api("load_game_bytes", { romPath: g.path, ext: "sav" });
          const savBytes = toU8(savRaw);
          if (savBytes && savBytes.length > 0) drv.importSram(savBytes);
        } catch (e) {}
      }
    }

    if (ok) {
      applyActiveGameSettings();
      const autoCfg = getGameCfg(g.path, g.sys);
      if (!(opts && opts.skipAutoResume) && autoCfg.autoSave && !autoCfg.mutIronman && drv.loadState && TAURI) {
        try {
          const ar = await drv.loadState(g.path, 0);
          if (ar && ar.ok) showToast("Resumed where you left off");
        } catch (e) {}
      }
      if (window.OmnisGamepad) window.OmnisGamepad.setFastMode(true);
      drv.start();
      playing = true;
      updatePlayPauseBtn();
      if (sramFlushTimer) clearInterval(sramFlushTimer);
      if (drv.exportSram) sramFlushTimer = setInterval(() => flushWasmSram(false), 15000);
      if (raExtRamTimer) clearInterval(raExtRamTimer);
      if (!useNativeLibretro && !(spec && spec.native) && drv.readRaRam && TAURI) {
        raExtRamTimer = setInterval(() => {
          if (!playing || !window.OmnisRA || !window.OmnisRA.isLoggedIn()) return;
          const ram = drv.readRaRam();
          if (ram && ram.length) api("ra_tick_ext_ram", { data: Array.from(ram) }).catch(() => {});
        }, 120);
      }
      refreshStateMeta();
      refreshDiscSelector();
      applyActiveCheats();
      playSessionStartMs = Date.now();
      updateGameCfg(g.path, g.sys, { lastPlayed: Math.floor(Date.now() / 1000) });
      if (fpsHudOn) toggleFpsHud(true);
      const patchedName = drv.getLastPatched ? drv.getLastPatched() : null;
      if (patchedName) showToast("Soft-Patched: " + patchedName);
      updateDiscordPresence(g);
      setStatus(sysCode(g.sys), "playing (" + coreLabel + "): " + displayTitleFor(g));
      if (window.OmnisRA) window.OmnisRA.onGameStart(g, useNativeLibretro || !!(spec && spec.native));
      if (window.OmnisV2) window.OmnisV2.onGameStart(g);
      if (window.OmnisV6) window.OmnisV6.onGameStart(g);
      if (window.OmnisV4_100) window.OmnisV4_100.onGameStart(g);
    } else {
      const errMsg = (drv.getLastError && drv.getLastError()) || ("failed to boot " + sysCode(g.sys) + " ROM");
      backToLibrary();
      setStatus("ERROR", errMsg);
      if (spec && spec.hasBios && errMsg.toLowerCase().includes("bios")) {
        openGameSettings(g, "display");
      }
    }
  }

  async function backToLibrary() {
    stopClipRecording();
    updateDiscordPresence(null);
    if (window.OmnisV2) window.OmnisV2.onGameStop();
    if (window.OmnisV3) window.OmnisV3.onGameStop();
    if (window.OmnisV4) window.OmnisV4.onGameStop();
    if (window.OmnisV6) window.OmnisV6.onGameStop();
    if (window.OmnisV4_100) window.OmnisV4_100.onGameStop();
    if (window.OmnisGameplay) window.OmnisGameplay.onGameStop();
    if (window.OmnisShaders) window.OmnisShaders.apply("none");
    flushPlaytime();
    playSessionStartMs = 0;
    closePauseOverlay(false);
    if (activeGame && TAURI) {
      const cfg = getGameCfg(activeGame.path, activeGame.sys);
      const drv = activeDriver();
      if (cfg.autoSave && !cfg.mutIronman && drv && drv.saveState) {
        try { await drv.saveState(activeGame.path, 0); } catch (e) {}
      }
    }
    if (fpsHudTimer) { clearInterval(fpsHudTimer); fpsHudTimer = 0; }
    if ($("fps-hud")) $("fps-hud").hidden = true;
    if (sramFlushTimer) { clearInterval(sramFlushTimer); sramFlushTimer = 0; }
    if (raExtRamTimer) { clearInterval(raExtRamTimer); raExtRamTimer = 0; }
    const discSel = $("play-disc-sel");
    if (discSel) discSel.hidden = true;
    const prev = $("state-preview");
    if (prev) prev.hidden = true;
    flushWasmSram(true);
    if (document.fullscreenElement) document.exitFullscreen().catch(() => {});
    stopAllDrivers();
    if (window.OmnisRA) window.OmnisRA.onGameStop();
    if (window.OmnisGamepad) {
      window.OmnisGamepad.setPreferredIndex(-1);
      window.OmnisGamepad.setFastMode(false);
    }
    playing = false;
    ffToggled = false;
    activeGame = null;
    $("play").hidden = true;
    $("library").hidden = false;
    renderSystemPills();
    renderGames();
    const volEl = $("stat-vol");
    if (volEl) volEl.hidden = true;
    setStatus(null, "Ready");
  }

  function toggleFullscreen() {
    if (!document.fullscreenElement) document.documentElement.requestFullscreen().catch(() => {});
    else document.exitFullscreen().catch(() => {});
  }
  document.addEventListener("fullscreenchange", () => requestAnimationFrame(layoutPlayViewport));

  /* ---------- Per-Game Settings Modal ---------- */
  function populateSettingsForm() {
    if (!editingGame) return;
    const cfg = getGameCfg(editingGame.path, editingGame.sys);
    const builtin = isBuiltIn(editingGame.sys);
    const spec = coreSpec(editingGame.sys);

    $("gs-cover").src = coverUrlFor(editingGame) || "assets/icon-crimson.jpg";
    $("gs-sys").textContent = sysCode(editingGame.sys);
    $("gs-title").textContent = displayTitleFor(editingGame);
    $("gs-path").textContent = editingGame.path;

    $("tab-display").hidden = false;
    $("tab-controls").hidden = false;
    $("row-dmg-palette").hidden = !(spec && spec.hasPalette);
    const FAST2D_SYS = new Set(["gb","gbc","nes","snes","gen","mcd","pce","ws","pcv2","ngp","neogeo","a26","a52","cv","msx","spec","sc3000","myvision"]);
    $("row-3d-res").hidden = !(spec && spec.has3D);
    $("row-3d-wide").hidden = !(spec && spec.has3D);
    if ($("row-ds-layout")) $("row-ds-layout").hidden = !(editingGame.sys === "nds" || editingGame.sys === "3ds");
    if ($("row-runahead")) $("row-runahead").hidden = !FAST2D_SYS.has(editingGame.sys);
    if ($("row-hd-tex")) $("row-hd-tex").hidden = !(editingGame.sys === "gc" || editingGame.sys === "psp");
    $("row-bios-path").hidden = !(spec && spec.hasBios);

    $("set-scale").value = cfg.scale;
    $("set-filter").value = cfg.filter;
    $("set-shader").value = cfg.shader || "none";
    if ($("set-bezel")) $("set-bezel").value = cfg.bezel || "none";
    $("set-palette").value = cfg.palette;
    $("set-res3d").value = String(cfg.res3d || 1);
    $("set-widescreen").checked = !!cfg.widescreen;
    if ($("set-ds-layout")) $("set-ds-layout").value = cfg.dsLayout || "stacked";
    if ($("set-runahead")) $("set-runahead").value = String(cfg.runAhead || 0);
    if ($("set-custom-textures")) $("set-custom-textures").checked = !!cfg.customTextures;
    if ($("set-autosave")) $("set-autosave").checked = cfg.autoSave !== false;
    if ($("set-mut-mirror")) $("set-mut-mirror").checked = !!cfg.mutMirror;
    if ($("set-mut-escalate")) $("set-mut-escalate").checked = !!cfg.mutEscalate;
    if ($("set-mut-ironman")) $("set-mut-ironman").checked = !!cfg.mutIronman;
    if ($("set-mut-visual")) $("set-mut-visual").value = cfg.mutVisual || "none";
    $("set-scanlines").value = String(cfg.scanlines);
    $("scanline-readout").textContent = cfg.scanlines + "%";
    $("set-volume").value = String(cfg.volume);
    $("vol-readout").textContent = cfg.volume + "%";
    if ($("set-audio-latency")) {
      const lat = cfg.audioLatency || 60;
      $("set-audio-latency").value = String(lat);
      if ($("latency-readout")) $("latency-readout").textContent = lat + " ms";
    }
    $("set-speed").value = String(cfg.speed);
    $("set-bios-path").value = cfg.biosPath || "";
    $("set-deadzone").value = String(cfg.deadzone || 12);
    $("deadzone-readout").textContent = (cfg.deadzone || 12) + "%";
    if ($("set-turbo-a")) $("set-turbo-a").checked = !!cfg.turboA;
    if ($("set-turbo-b")) $("set-turbo-b").checked = !!cfg.turboB;
    if ($("set-turbo-hz")) $("set-turbo-hz").value = String(cfg.turboHz || 0);
    $("set-custom-title").value = cfg.customTitle || "";
    if ($("set-game-tags")) $("set-game-tags").value = (cfg.tags || []).join(", ");
    $("set-custom-image").value = cfg.customImage || "";
    if ($("set-patch-path")) $("set-patch-path").value = cfg.patchPath || "";
    const hb = $("gs-hash-box");
    if (hb) { hb.hidden = true; hb.innerHTML = ""; }
    const pt = formatPlaytime(cfg.playtimeSec);
    const ptEl = $("gs-playtime-info");
    if (ptEl) ptEl.textContent = pt ? ("Total playtime: " + pt) : "Not played yet";
    const favBtn = $("btn-toggle-fav");
    if (favBtn) favBtn.textContent = cfg.favorite ? "\u2605 Favorited" : "\u2606 Favorite";

    renderCheatsList();
    renderBindsList();
    if (window.OmnisV3 && editingGame) window.OmnisV3.onOpenGameSettings(editingGame);
    if (window.OmnisV4 && editingGame) window.OmnisV4.renderModsManager(editingGame);
  }

  function renderCheatsList() {
    const wrap = $("cheats-list");
    if (!wrap || !editingGame) return;
    const cfg = getGameCfg(editingGame.path, editingGame.sys);
    const list = cfg.cheats || [];
    wrap.innerHTML = "";
    if (!list.length) {
      wrap.innerHTML = '<div class="s-help">No cheat codes added for this game yet.</div>';
      return;
    }
    list.forEach((ch, idx) => {
      const row = document.createElement("div");
      row.className = "cheat-row";
      row.innerHTML =
        '<input type="checkbox" class="ra-check"' + (ch.enabled ? ' checked' : '') + '>' +
        '<div class="cheat-info">' +
          '<div class="cheat-name">' + esc(ch.name || ("Cheat #" + (idx + 1))) + '</div>' +
          '<div class="cheat-code">' + esc(ch.code || "") + '</div>' +
        '</div>' +
        '<button class="btn-ghost btn-sm">Delete</button>';
      row.querySelector("input").addEventListener("change", (e) => {
        const next = list.map((x, i) => i === idx ? Object.assign({}, x, { enabled: !!e.target.checked }) : x);
        onEditGameSetting({ cheats: next });
        if (activeGame && activeGame.path === editingGame.path) applyActiveCheats();
      });
      row.querySelector("button").addEventListener("click", () => {
        const next = list.filter((_, i) => i !== idx);
        onEditGameSetting({ cheats: next });
        if (activeGame && activeGame.path === editingGame.path) applyActiveCheats();
      });
      wrap.appendChild(row);
    });
  }

  function updateGamepadUI() {
    if (!window.OmnisGamepad) return;
    const st = window.OmnisGamepad.getState();
    const statEl = $("stat-pad");
    if (statEl) {
      if (st.count > 0) {
        const shortName = st.name.length > 26 ? (st.name.slice(0, 24) + "\u2026") : st.name;
        statEl.textContent = st.kind + " \u00B7 " + shortName;
        statEl.classList.add("pad-connected");
      } else {
        statEl.textContent = "No controller";
        statEl.classList.remove("pad-connected");
      }
    }

    if ($("settings-modal").hidden || !editingGame) return;
    const badge = $("pad-kind-badge");
    const nameEl = $("pad-status-name");
    const testEl = $("pad-live-test");
    const sel = $("set-pad-device");
    if (badge && nameEl && testEl) {
      if (st.count > 0) {
        badge.textContent = st.kind;
        badge.classList.add("connected");
        nameEl.textContent = st.name + (st.count > 1 ? (" (+" + (st.count - 1) + " more)") : "");
        const pressed = window.OmnisGamepad.activeInputs().map((id) => window.OmnisGamepad.prettyInput(id, st.kind));
        testEl.textContent = pressed.length
          ? ("Active: " + pressed.join(" + "))
          : "Connected — press any button to test or click a Pad slot below to rebind.";
      } else {
        badge.textContent = "PAD";
        badge.classList.remove("connected");
        nameEl.textContent = "No controller detected";
        testEl.textContent = "Connect Xbox, PS4, PS5, Switch Pro, 8BitDo, or any USB/Bluetooth controller.";
      }
    }
    if (sel) {
      sel.hidden = st.count < 2;
      const cfg = getGameCfg(editingGame.path, editingGame.sys);
      const wantVal = String(cfg.padDevice == null ? -1 : cfg.padDevice);
      const opts = [{ value: "-1", text: "Auto (Any Controller)" }];
      for (const d of (st.devices || [])) {
        opts.push({ value: String(d.index), text: "#" + (d.index + 1) + " [" + d.kind + "] " + d.name });
      }
      const sig = opts.map((o) => o.value + ":" + o.text).join("|");
      if (sel.dataset.sig !== sig) {
        sel.dataset.sig = sig;
        sel.innerHTML = "";
        for (const o of opts) {
          const el = document.createElement("option");
          el.value = o.value;
          el.textContent = o.text;
          sel.appendChild(el);
        }
      }
      sel.value = opts.some((o) => o.value === wantVal) ? wantVal : "-1";
    }
    highlightVisualPins();
  }

  function highlightVisualPins() {
    if ($("settings-modal").hidden || !editingGame || ctrlListView || !window.OmnisGamepad) return;
    const pinsWrap = $("ctrl-pins");
    if (!pinsWrap) return;
    const cfg = getGameCfg(editingGame.path, editingGame.sys);
    const active = window.OmnisGamepad.mapActions(editingGame.sys, cfg.padBinds);
    pinsWrap.querySelectorAll(".ctrl-pin").forEach((p) => {
      const act = p.dataset.act;
      p.classList.toggle("pressed", !!(act && active[act]));
    });
  }

  function beginBindAction(act, mode) {
    const drv = activeDriver();
    if (mode === "pad") {
      listeningBind = null;
      if (drv && drv.setCapturingKey) drv.setCapturingKey(false);
      listeningPadBind = act;
      renderBindsList();
      if (window.OmnisGamepad) {
        window.OmnisGamepad.startCapture((padInputId) => {
          if (listeningPadBind === act && editingGame) {
            listeningPadBind = null;
            onEditGameSetting({ padBinds: { [act]: padInputId } });
          }
        });
      }
    } else {
      listeningPadBind = null;
      if (window.OmnisGamepad) window.OmnisGamepad.cancelCapture();
      listeningBind = act;
      if (drv && drv.setCapturingKey) drv.setCapturingKey(true);
      renderBindsList();
    }
  }

  function renderVisualController() {
    if (!editingGame || !window.OmnisCtrlMap) return;
    const layout = window.OmnisCtrlMap.getLayout(editingGame.sys);
    const cfg = getGameCfg(editingGame.path, editingGame.sys);
    const padKind = window.OmnisGamepad ? window.OmnisGamepad.getState().kind : "PAD";

    const img = $("ctrl-stage-img");
    if (img && img.getAttribute("src") !== layout.img) img.setAttribute("src", layout.img);

    const kbTab = $("ctrl-mode-kb");
    const padTab = $("ctrl-mode-pad");
    if (kbTab) kbTab.classList.toggle("active", ctrlMode === "kb");
    if (padTab) padTab.classList.toggle("active", ctrlMode === "pad");

    const ffBtn = $("btn-bind-ff");
    if (ffBtn) {
      const isListenFf = (ctrlMode === "kb" && listeningBind === "fastForward") || (ctrlMode === "pad" && listeningPadBind === "fastForward");
      const ffVal = ctrlMode === "kb"
        ? prettyKey(cfg.binds.fastForward)
        : (window.OmnisGamepad ? window.OmnisGamepad.prettyInput(cfg.padBinds.fastForward, padKind) : "RT");
      ffBtn.textContent = isListenFf ? (ctrlMode === "kb" ? "Press key\u2026" : "Press pad\u2026") : ("FF: " + ffVal);
      ffBtn.classList.toggle("listening", isListenFf);
    }

    const hud = $("ctrl-hud");
    const setHudDefault = () => {
      if (!hud) return;
      if (listeningBind) {
        const lbl = ALL_BIND_LABELS[listeningBind] || listeningBind;
        hud.className = "ctrl-hud listening";
        hud.innerHTML = "Listening for <strong>" + esc(lbl) + "</strong> \u2014 press any keyboard key (Esc to cancel)";
      } else if (listeningPadBind) {
        const lbl = ALL_BIND_LABELS[listeningPadBind] || listeningPadBind;
        hud.className = "ctrl-hud listening";
        hud.innerHTML = "Listening for <strong>" + esc(lbl) + "</strong> \u2014 press any button on your controller (Esc to cancel)";
      } else {
        hud.className = "ctrl-hud";
        hud.innerHTML = esc(layout.title) + " \u2014 click any button to rebind (" + (ctrlMode === "kb" ? "<strong>Keyboard</strong>" : "<strong>Controller</strong>") + ")";
      }
    };
    setHudDefault();

    const pinsWrap = $("ctrl-pins");
    if (!pinsWrap) return;
    pinsWrap.innerHTML = "";

    for (const pin of layout.pins) {
      const isListen = (ctrlMode === "kb" && listeningBind === pin.act) || (ctrlMode === "pad" && listeningPadBind === pin.act);
      const kbTxt = prettyKey(cfg.binds[pin.act]);
      const padTxt = window.OmnisGamepad ? window.OmnisGamepad.prettyInput(cfg.padBinds[pin.act], padKind) : (cfg.padBinds[pin.act] || "\u2014");
      const rawTxt = ctrlMode === "kb" ? kbTxt : padTxt;
      const shortTxt = window.OmnisCtrlMap.shortLabel(rawTxt);

      const el = document.createElement("button");
      el.type = "button";
      el.dataset.act = pin.act;
      el.className = "ctrl-pin" + (pin.sm ? " sm" : "") + (ctrlMode === "pad" ? " mode-pad" : "") + (isListen ? " listening" : "");
      el.style.left = pin.x + "%";
      el.style.top = pin.y + "%";
      el.textContent = isListen ? "\u2026" : shortTxt;
      el.title = pin.label + " (Key: " + kbTxt + " | Pad: " + padTxt + ")";
      el.addEventListener("mouseenter", () => {
        if (listeningBind || listeningPadBind || !hud) return;
        hud.className = "ctrl-hud";
        hud.innerHTML = "<strong>" + esc(pin.label) + "</strong> &rarr; Key: <strong>" + esc(kbTxt) + "</strong> &middot; Pad: <strong>" + esc(padTxt) + "</strong> (click to rebind)";
      });
      el.addEventListener("mouseleave", setHudDefault);
      el.addEventListener("click", () => beginBindAction(pin.act, ctrlMode));
      pinsWrap.appendChild(el);
    }
    highlightVisualPins();
  }

  function renderBindsList() {
    if (!editingGame) return;
    const spec = coreSpec(editingGame.sys);
    if (!spec) return;

    const visWrap = $("ctrl-visual-wrap");
    const listWrap = $("ctrl-list-wrap");
    const toggleBtn = $("btn-toggle-ctrl-view");
    if (visWrap) visWrap.hidden = ctrlListView;
    if (listWrap) listWrap.hidden = !ctrlListView;
    if (toggleBtn) toggleBtn.textContent = ctrlListView ? "Switch to visual controller" : "Switch to list view";

    renderVisualController();

    const cfg = getGameCfg(editingGame.path, editingGame.sys);
    const padKind = window.OmnisGamepad ? window.OmnisGamepad.getState().kind : "PAD";
    const wrap = $("binds-list");
    wrap.innerHTML = "";
    for (const act of spec.keys) {
      const label = ALL_BIND_LABELS[act] || act;
      const row = document.createElement("div");
      row.className = "bind-row";

      const kbBtn = document.createElement("button");
      kbBtn.className = "bind-btn" + (listeningBind === act ? " listening" : "");
      kbBtn.textContent = listeningBind === act ? "Press key\u2026" : prettyKey(cfg.binds[act]);
      kbBtn.addEventListener("click", () => beginBindAction(act, "kb"));

      const padBtn = document.createElement("button");
      padBtn.className = "bind-btn pad-bind" + (listeningPadBind === act ? " listening" : "");
      const padLabel = window.OmnisGamepad ? window.OmnisGamepad.prettyInput(cfg.padBinds[act], padKind) : (cfg.padBinds[act] || "\u2014");
      padBtn.textContent = listeningPadBind === act ? "Press pad\u2026" : padLabel;
      padBtn.addEventListener("click", () => beginBindAction(act, "pad"));

      row.innerHTML = "<span>" + esc(label) + "</span>";
      row.appendChild(kbBtn);
      row.appendChild(padBtn);
      wrap.appendChild(row);
    }
    updateGamepadUI();
  }

  function selectSettingsTab(tabName) {
    document.querySelectorAll(".stab").forEach((b) => b.classList.toggle("active", b.dataset.stab === tabName));
    document.querySelectorAll(".spane").forEach((p) => { p.hidden = p.dataset.spane !== tabName; });
    if (window.OmnisGamepad) window.OmnisGamepad.setFastMode(playing || tabName === "controls");
    if (tabName === "controls") renderBindsList();
  }

  function openGameSettings(g, initialTab) {
    if (!g) {
      setStatus(null, "right-click a game or start playing to open Game Settings");
      return;
    }
    editingGame = g;
    ctrlListView = false;
    if (window.OmnisGamepad && window.OmnisGamepad.getState().count > 0) ctrlMode = "pad";
    populateSettingsForm();
    const defaultTab = isBuiltIn(g.sys) ? "display" : "info";
    selectSettingsTab(initialTab || defaultTab);
    $("settings-modal").hidden = false;
    updateGamepadUI();
  }

  function closeSettings() {
    listeningBind = null;
    listeningPadBind = null;
    if (window.OmnisGamepad) {
      window.OmnisGamepad.cancelCapture();
      window.OmnisGamepad.setFastMode(playing);
    }
    const drv = activeDriver();
    if (drv && drv.setCapturingKey) drv.setCapturingKey(false);
    editingGame = null;
    $("settings-modal").hidden = true;
  }

  function onEditGameSetting(patch) {
    if (!editingGame) return;
    updateGameCfg(editingGame.path, editingGame.sys, patch);
    populateSettingsForm();
    refreshTile(editingGame);
    if (activeGame && activeGame.path === editingGame.path) {
      applyActiveGameSettings();
    }
  }

  /* ---------- Info / Utility Modals ---------- */
  function openModal(title, html) {
    $("modal-title").textContent = title;
    $("modal-body").innerHTML = html;
    const mc = document.querySelector("#modal .modal-card");
    if (mc) mc.classList.toggle("modal-hub", title === "OMNIS HUB");
    $("modal").hidden = false;
  }
  function closeModal() {
    const mc = document.querySelector("#modal .modal-card");
    if (mc) mc.classList.remove("modal-hub");
    $("modal").hidden = true;
  }

  function showFoldersModal() {
    openModal(
      "ROM FOLDERS",
      '<div class="s-section-head"><span>WATCHED FOLDERS</span><button class="btn-primary btn-sm" id="mf-add">+ Add Folder</button></div>' +
      '<div class="folder-list" id="mf-list"></div>'
    );
    const renderList = () => {
      const wrap = $("mf-list");
      wrap.innerHTML = "";
      if (!folders.length) {
        wrap.innerHTML = '<div class="s-help">No ROM folders added yet.</div>';
        return;
      }
      for (const f of folders) {
        const row = document.createElement("div");
        row.className = "folder-item";
        const span = document.createElement("span");
        span.textContent = f;
        const rm = document.createElement("button");
        rm.className = "btn-ghost btn-sm";
        rm.textContent = "Remove";
        rm.addEventListener("click", async () => {
          folders = folders.filter((x) => x !== f);
          saveFolders();
          renderList();
          await scanAll();
        });
        row.appendChild(span);
        row.appendChild(rm);
        wrap.appendChild(row);
      }
    };
    renderList();
    $("mf-add").addEventListener("click", async () => { await addFolder(); renderList(); });
  }

  async function showSystemsModal(initialTab) {
    let tab = initialTab || "bundled";
    openModal(
      "CORES & SYSTEMS",
      '<div class="cm-tabs">' +
        '<button class="cm-tab" data-cm-tab="bundled">Bundled Ready</button>' +
        '<button class="cm-tab" data-cm-tab="downloader">Core Downloader</button>' +
        '<button class="cm-tab" data-cm-tab="upgrades">Enhanced Upgrades</button>' +
        '<button class="cm-tab" data-cm-tab="bios">BIOS Files</button>' +
        '<button class="cm-tab" data-cm-tab="data">Data &amp; Backups</button>' +
      '</div>' +
      '<div class="sys-list" id="modal-sys-list">Loading\u2026</div>'
    );

    async function render() {
      document.querySelectorAll("[data-cm-tab]").forEach((b) => {
        b.classList.toggle("active", b.dataset.cmTab === tab);
      });
      const [list, catalog] = await Promise.all([
        api("systems"),
        TAURI ? api("cores_catalog") : Promise.resolve([])
      ]);
      const c = $("modal-sys-list");
      if (!c) return;

      if (tab === "bios") {
        const b = TAURI ? await api("bios_status") : { dir: "Documents\\Omnis\\bios", items: [] };
        const foundCount = (b.items || []).filter((x) => x.found).length;
        c.innerHTML =
          '<div class="s-section-head" style="margin-bottom:10px;">' +
            '<span>BIOS Status (' + foundCount + '/' + (b.items || []).length + ' found) &middot; <code>' + esc(b.dir || "") + '</code></span>' +
            '<button class="btn-primary btn-sm" id="btn-open-bios-dir">Open BIOS Folder</button>' +
          '</div>' +
          '<div class="cm-list">' +
          (b.items || []).map((it) =>
            '<div class="cm-card">' +
              '<div class="cm-card-main">' +
                '<div class="cm-card-top">' +
                  '<strong>' + esc(it.name) + '</strong>' +
                  '<span class="cm-sys-tag">' + esc(it.code) + '</span>' +
                '</div>' +
                '<div class="cm-card-note">' + (it.found ? ('Found: ' + esc(it.path)) : ('Expected: ' + esc(it.expected))) + '</div>' +
              '</div>' +
              '<div class="cm-card-acts"><span class="' + (it.found ? 'bios-ok' : 'bios-miss') + '">' + (it.found ? 'READY' : 'MISSING') + '</span></div>' +
            '</div>'
          ).join("") +
          '</div>';
        const openBtn = $("btn-open-bios-dir");
        if (openBtn) openBtn.addEventListener("click", () => api("open_bios_folder"));
        return;
      }

      if (tab === "data") {
        const [portInfo, cStats] = await Promise.all([
          TAURI ? api("portable_status") : Promise.resolve({ portable: false, data_dir: "%APPDATA%\\Omnis" }),
          TAURI ? api("cache_stats") : Promise.resolve({ files: 0, bytes: 0 }),
        ]);
        const cacheMb = ((cStats && cStats.bytes ? cStats.bytes : 0) / (1024 * 1024)).toFixed(1);
        const hkRows = Object.keys(HOTKEY_LABELS).map((k) =>
          '<div class="hk-item">' +
            '<span>' + esc(HOTKEY_LABELS[k]) + '</span>' +
            '<button class="bind-btn" style="width:92px;" data-hk-key="' + esc(k) + '">' +
              (listeningGlobalHk === k ? 'Press key\u2026' : esc(globalHotkeys[k] || DEFAULT_HOTKEYS[k])) +
            '</button>' +
          '</div>'
        ).join("");
        c.innerHTML =
          '<div class="data-tools-grid">' +
            '<div class="data-card">' +
              '<div class="data-card-title">Save Files &amp; States</div>' +
              '<div class="data-card-sub">Browse battery saves (.sav), memory cards, and save states in <code>' + esc(portInfo.data_dir || "") + '\\saves</code>.</div>' +
              '<button class="btn-ghost btn-sm" id="btn-data-saves">Open Saves Folder</button>' +
            '</div>' +
            '<div class="data-card">' +
              '<div class="data-card-title">Screenshots &amp; Clips</div>' +
              '<div class="data-card-sub">View PNG screenshots (' + esc(globalHotkeys.screenshot) + ') and WebM gameplay clips (' + esc(globalHotkeys.recordClip) + ').</div>' +
              '<div class="data-card-btns">' +
                '<button class="btn-ghost btn-sm" id="btn-data-shots">Screenshots</button>' +
                '<button class="btn-ghost btn-sm" id="btn-data-clips">Clips</button>' +
              '</div>' +
            '</div>' +
            '<div class="data-card">' +
              '<div class="data-card-title">Save Backup &amp; Restore</div>' +
              '<div class="data-card-sub">Export every battery save and save state into a single .zip, or restore a backup onto any PC.</div>' +
              '<div class="data-card-btns">' +
                '<button class="btn-primary btn-sm" id="btn-data-backup">Export (.zip)</button>' +
                '<button class="btn-ghost btn-sm" id="btn-data-restore">Import (.zip)</button>' +
              '</div>' +
            '</div>' +
            '<div class="data-card">' +
              '<div class="data-card-title">Portable Mode</div>' +
              '<div class="data-card-sub" id="data-portable-sub">' +
                (portInfo.portable
                  ? 'Active — all cores, saves, BIOS &amp; captures live in <code>.\\OmnisData\\</code> next to omnis.exe.'
                  : 'Standard — data stored in AppData &amp; Documents. Enable Portable Mode for USB drives.') +
              '</div>' +
              '<button class="btn-ghost btn-sm" id="btn-data-portable">' + (portInfo.portable ? 'Disable Portable Mode' : 'Enable Portable Mode') + '</button>' +
            '</div>' +
            '<div class="data-card">' +
              '<div class="data-card-title">Discord Rich Presence</div>' +
              '<div class="data-card-sub">Show your active game and elapsed time on Discord via local IPC (zero background overhead).</div>' +
              '<label class="turbo-chk"><input type="checkbox" id="chk-discord-rpc" class="ra-check"' + (discordRpcEnabled ? ' checked' : '') + '> Enable Discord Presence</label>' +
            '</div>' +
            '<div class="data-card">' +
              '<div class="data-card-title">Temp Cache Cleaner</div>' +
              '<div class="data-card-sub" id="data-cache-sub">Extracted .zip/.7z &amp; patched ROM cache: <strong>' + (cStats.files || 0) + ' files (' + cacheMb + ' MB)</strong>.</div>' +
              '<div class="data-card-btns">' +
                '<button class="btn-ghost btn-sm" id="btn-clear-rom-cache">Clear ROM Cache</button>' +
                '<button class="btn-ghost btn-sm" id="btn-clear-art-cache">Clear Art Cache</button>' +
              '</div>' +
            '</div>' +
            '<div class="data-card">' +
              '<div class="data-card-title">Window Focus Behavior</div>' +
              '<div class="data-card-sub">Automatically pause or mute when you Alt-Tab away from Omnis.</div>' +
              '<div style="display:flex;flex-direction:column;gap:6px;">' +
                '<label class="turbo-chk"><input type="checkbox" id="chk-mute-blur" class="ra-check"' + (muteOnBlur ? ' checked' : '') + '> Auto-Mute on Alt-Tab</label>' +
                '<label class="turbo-chk"><input type="checkbox" id="chk-pause-blur" class="ra-check"' + (pauseOnBlur ? ' checked' : '') + '> Auto-Pause on Alt-Tab</label>' +
              '</div>' +
            '</div>' +
            '<div class="data-card">' +
              '<div class="data-card-title">System Diagnostics</div>' +
              '<div class="data-card-sub">Copy version, installed cores, BIOS status, controllers &amp; cache info for bug reports.</div>' +
              '<button class="btn-ghost btn-sm" id="btn-copy-diag">Copy Diagnostics</button>' +
            '</div>' +
            '<div class="data-card" style="grid-column:1/-1;">' +
              '<div style="display:flex;align-items:center;justify-content:space-between;gap:10px;">' +
                '<div class="data-card-title">Global Hotkeys</div>' +
                '<button class="btn-ghost btn-sm" id="btn-reset-hotkeys">Reset Defaults</button>' +
              '</div>' +
              '<div class="hk-grid">' + hkRows + '</div>' +
            '</div>' +
            '<div class="data-card" style="grid-column:1/-1;">' +
              '<div class="data-card-title">Omnis Software Updates (v4.0.0)</div>' +
              '<div class="data-card-sub" id="data-update-status">Check GitHub Releases and one-click download &amp; install new builds directly inside Omnis.</div>' +
              '<div class="cm-prog-wrap" id="upd-prog" hidden><div class="cm-prog-bar"><div class="cm-prog-fill" id="upd-fill"></div></div><div class="cm-prog-txt" id="upd-txt"></div></div>' +
              '<div class="data-card-btns">' +
                '<button class="btn-ghost btn-sm" id="btn-data-updates">Check for Updates</button>' +
                '<button class="btn-primary btn-sm" id="btn-data-install-upd" hidden>Download &amp; Install Update</button>' +
              '</div>' +
            '</div>' +
          '</div>';
        $("btn-data-saves").addEventListener("click", () => api("open_saves_folder"));
        $("btn-data-shots").addEventListener("click", () => api("open_screenshots_folder"));
        $("btn-data-clips").addEventListener("click", () => api("open_clips_folder"));
        $("chk-discord-rpc").addEventListener("change", (e) => {
          discordRpcEnabled = !!e.target.checked;
          try { localStorage.setItem("omnis.discordRpc", discordRpcEnabled ? "1" : "0"); } catch (err) {}
          updateDiscordPresence(activeGame);
          showToast(discordRpcEnabled ? "Discord Rich Presence enabled" : "Discord Rich Presence disabled");
        });
        $("chk-mute-blur").addEventListener("change", (e) => {
          muteOnBlur = !!e.target.checked;
          try { localStorage.setItem("omnis.muteOnBlur", muteOnBlur ? "1" : "0"); } catch (err) {}
        });
        $("chk-pause-blur").addEventListener("change", (e) => {
          pauseOnBlur = !!e.target.checked;
          try { localStorage.setItem("omnis.pauseOnBlur", pauseOnBlur ? "1" : "0"); } catch (err) {}
        });
        $("btn-copy-diag").addEventListener("click", async () => {
          const r = await api("get_diagnostics");
          if (r && r.ok && r.report) {
            if (navigator.clipboard) navigator.clipboard.writeText(r.report).catch(() => {});
            showToast("Diagnostics copied to clipboard");
          }
        });
        $("btn-clear-rom-cache").addEventListener("click", async () => {
          const r = await api("clear_temp_cache");
          if (r && r.ok) {
            const mb = ((r.bytes || 0) / (1024 * 1024)).toFixed(1);
            showToast("Cleared " + (r.files || 0) + " temp files (" + mb + " MB freed)");
            render();
          }
        });
        $("btn-clear-art-cache").addEventListener("click", () => {
          metaCache = {};
          saveMeta();
          renderGames();
          showToast("Cleared scraped cover art cache");
        });
        $("btn-reset-hotkeys").addEventListener("click", () => {
          globalHotkeys = Object.assign({}, DEFAULT_HOTKEYS);
          listeningGlobalHk = null;
          saveHotkeys();
          showToast("Global hotkeys reset");
          render();
        });
        c.querySelectorAll("[data-hk-key]").forEach((btn) => {
          btn.addEventListener("click", () => {
            listeningGlobalHk = btn.dataset.hkKey;
            render();
          });
        });
        $("btn-data-backup").addEventListener("click", async () => {
          const btn = $("btn-data-backup");
          btn.disabled = true;
          btn.textContent = "Exporting\u2026";
          const res = await api("backup_all_saves");
          btn.disabled = false;
          btn.textContent = "Export (.zip)";
          if (res && res.ok) {
            const kb = Math.max(1, Math.round((res.bytes || 0) / 1024));
            showToast("Exported " + (res.count || 0) + " save files (" + kb + " KB)");
          } else if (res && !res.cancelled) {
            showToast("Backup failed: " + (res.error || "error"));
          }
        });
        $("btn-data-restore").addEventListener("click", async () => {
          const btn = $("btn-data-restore");
          btn.disabled = true;
          btn.textContent = "Restoring\u2026";
          const res = await api("restore_all_saves");
          btn.disabled = false;
          btn.textContent = "Import (.zip)";
          if (res && res.ok) {
            const kb = Math.max(1, Math.round((res.bytes || 0) / 1024));
            showToast("Restored " + (res.count || 0) + " save files (" + kb + " KB)");
          } else if (res && !res.cancelled) {
            showToast("Restore failed: " + (res.error || "error"));
          }
        });
        $("btn-data-portable").addEventListener("click", async () => {
          const res = await api("toggle_portable_mode");
          if (res && res.ok) {
            showToast(res.portable ? "Portable Mode enabled (.\\OmnisData)" : "Portable Mode disabled");
            render();
          } else if (res && res.error) {
            showToast(res.error);
          }
        });
        $("btn-data-updates").addEventListener("click", async () => {
          const st = $("data-update-status");
          const btn = $("btn-data-updates");
          const instBtn = $("btn-data-install-upd");
          btn.disabled = true;
          st.textContent = "Checking GitHub Releases\u2026";
          const res = await api("check_updates");
          btn.disabled = false;
          if (res && res.ok) {
            if (res.update_available) {
              st.innerHTML = 'Update available: <strong>' + esc(res.latest) + '</strong> &middot; Ready for one-click install!';
              if (instBtn) instBtn.hidden = false;
            } else {
              st.textContent = "You're up to date! (v" + (res.current || "1.5.0") + ")";
              if (instBtn) instBtn.hidden = true;
            }
          } else {
            st.textContent = "Could not check updates: " + ((res && res.error) || "offline");
          }
        });
        $("btn-data-install-upd").addEventListener("click", async () => {
          const btn = $("btn-data-install-upd");
          const prog = $("upd-prog");
          const fill = $("upd-fill");
          const txt = $("upd-txt");
          btn.disabled = true;
          btn.textContent = "Downloading\u2026";
          if (prog) prog.hidden = false;
          const stopPoll = startDownloadProgressPoller("omnis_update", fill, txt);
          const res = await api("install_latest_update");
          stopPoll();
          if (!res || !res.ok) {
            btn.disabled = false;
            btn.textContent = "Retry Install";
            if (txt) txt.textContent = "Update failed: " + ((res && res.error) || "network error");
          }
        });
        return;
      }

      if (tab === "bundled") {
        const bundled = (list || []).filter((s) => s.builtin);
        c.innerHTML =
          '<div class="sys-group-head">Bucket 1 \u2014 Bundled Non-GPL Cores (' + bundled.length + ' ready out of the box)</div>' +
          '<div class="sys-grid">' +
          bundled.map((s) =>
            '<div class="sys-item">' +
              '<span class="sys-dot"></span>' +
              '<strong>' + esc(s.code) + '</strong>' +
              '<span>' + esc(s.name) + '</span>' +
            '</div>'
          ).join("") +
          '</div>';
        return;
      }

      const items = (catalog || []).filter((item) => tab === "upgrades" ? item.is_upgrade : !item.is_upgrade);
      const subtitle = tab === "upgrades"
        ? "Bundled non-GPL cores play immediately by default. Optionally download enhanced cores below and toggle them anytime."
        : "Runtime-downloaded directly from official upstream releases into AppData\\Omnis\\cores\\ (never bundled in installer).";

      c.innerHTML =
        '<div class="s-help" style="margin-bottom:10px;">' + esc(subtitle) + '</div>' +
        '<div class="cm-list">' +
        items.map((it) => {
          const licCls = it.bucket === "gpl" ? "lic-gpl" : "lic-perm";
          const modeTag = it.kind === "libretro" ? "IN-APP" : "CLI";
          const sysTags = it.systems.map((s) => sysCode(s)).join(" / ");
          const isActive = it.active_systems && it.active_systems.length > 0;
          let actions = "";
          if (!it.installed) {
            const label = it.is_upgrade ? "Download Enhanced Core" : "Download Core";
            actions = '<button class="btn-primary btn-sm" data-cm-dl="' + esc(it.id) + '">' + label + '</button>';
          } else {
            if (it.is_upgrade) {
              const firstSys = it.systems[0];
              if (isActive) {
                actions += '<button class="btn-ghost btn-sm" data-cm-use-bundled="' + esc(firstSys) + '">Use Bundled</button>';
              } else {
                actions += '<button class="btn-primary btn-sm" data-cm-activate="' + esc(it.id) + '" data-cm-sys="' + esc(it.systems.join(",")) + '">Use ' + esc(it.name) + '</button>';
              }
            } else if (!isActive) {
              actions += '<button class="btn-primary btn-sm" data-cm-activate="' + esc(it.id) + '" data-cm-sys="' + esc(it.systems.join(",")) + '">Set Active</button>';
            } else {
              actions += '<span class="cm-active-pill">Active</span>';
            }
            actions += '<button class="btn-ghost btn-sm" data-cm-rm="' + esc(it.id) + '">Remove</button>';
          }
          return (
            '<div class="cm-card" data-cm-card="' + esc(it.id) + '">' +
              '<div class="cm-card-main">' +
                '<div class="cm-card-top">' +
                  '<strong>' + esc(it.name) + '</strong>' +
                  '<span class="cm-sys-tag">' + esc(sysTags) + '</span>' +
                  '<span class="cm-lic ' + licCls + '">' + esc(it.license) + '</span>' +
                  '<span class="cm-mode-tag">' + modeTag + '</span>' +
                '</div>' +
                '<div class="cm-card-note">' + esc(it.note) + '</div>' +
                '<div class="cm-prog-wrap" hidden>' +
                  '<div class="cm-prog-bar"><div class="cm-prog-fill"></div></div>' +
                  '<div class="cm-prog-txt"></div>' +
                '</div>' +
              '</div>' +
              '<div class="cm-card-acts">' + actions + '</div>' +
            '</div>'
          );
        }).join("") +
        '</div>';

      c.querySelectorAll("[data-cm-dl]").forEach((btn) => {
        btn.addEventListener("click", async () => {
          const cid = btn.dataset.cmDl;
          const card = btn.closest(".cm-card");
          const prog = card ? card.querySelector(".cm-prog-wrap") : null;
          const fill = card ? card.querySelector(".cm-prog-fill") : null;
          const txt = card ? card.querySelector(".cm-prog-txt") : null;
          btn.disabled = true;
          btn.textContent = "Downloading\u2026";
          if (prog) prog.hidden = false;
          if (txt) txt.textContent = "Connecting\u2026";
          setStatus("CORES", "downloading " + cid + "\u2026");
          const stopPoll = startDownloadProgressPoller(cid, fill, txt);
          const res = await api("core_download", { coreId: cid });
          stopPoll();
          if (res && res.ok) {
            if (fill) fill.style.width = "100%";
            setStatus("CORES", cid + " installed");
            await render();
          } else {
            btn.disabled = false;
            btn.textContent = "Retry";
            if (txt) txt.textContent = "Failed: " + ((res && res.error) || "download failed");
            setStatus("ERROR", (res && res.error) || "download failed");
          }
        });
      });

      c.querySelectorAll("[data-cm-rm]").forEach((btn) => {
        btn.addEventListener("click", async () => {
          await api("core_remove", { coreId: btn.dataset.cmRm });
          await render();
        });
      });

      c.querySelectorAll("[data-cm-activate]").forEach((btn) => {
        btn.addEventListener("click", async () => {
          const cid = btn.dataset.cmActivate;
          const syss = (btn.dataset.cmSys || "").split(",").filter(Boolean);
          for (const s of syss) await api("core_set_active", { sysId: s, coreId: cid });
          await render();
        });
      });

      c.querySelectorAll("[data-cm-use-bundled]").forEach((btn) => {
        btn.addEventListener("click", async () => {
          const s = btn.dataset.cmUseBundled;
          await api("core_set_active", { sysId: s, coreId: "bundled" });
          if (s === "gb") await api("core_set_active", { sysId: "gbc", coreId: "bundled" });
          await render();
        });
      });
    }

    document.querySelectorAll("[data-cm-tab]").forEach((b) => {
      b.addEventListener("click", () => { tab = b.dataset.cmTab; render(); });
    });
    await render();
  }

  async function showNetplayModal() {
    openModal(
      "NETPLAY (LAN / DIRECT IP)",
      '<div id="np-content">Loading\u2026</div>'
    );
    async function renderNp() {
      const st = TAURI ? await api("netplay_status") : { role: "off", connected: false };
      const wrap = $("np-content");
      if (!wrap) return;
      const live = !!st.connected;
      const pillTxt = st.role === "off" ? "OFFLINE" : (live ? (st.role.toUpperCase() + " CONNECTED") : "WAITING FOR P2");
      wrap.innerHTML =
        '<div class="netplay-status-box">' +
          '<div>' +
            '<div class="s-label">' + (st.role === "host" ? ("Hosting at " + esc(st.local_addr || "")) : st.role === "client" ? ("Joined " + esc(st.peer_addr || "")) : "Play 2-Player Games Together") + '</div>' +
            '<div class="s-help">' + (live ? ("Peer: " + esc(st.peer_addr || "") + " \u00B7 " + (st.frames || 0) + " frames synced") : "Launch the same ROM on both PCs, then Host or Join over LAN / ZeroTier / Tailscale / Port Forward.") + '</div>' +
          '</div>' +
          '<span class="netplay-pill' + (live ? ' live' : '') + '">' + pillTxt + '</span>' +
        '</div>' +
        '<div class="data-tools-grid">' +
          '<div class="data-card">' +
            '<div class="data-card-title">Host Room (Player 1)</div>' +
            '<div class="data-card-sub">Opens TCP port 55435 and automatically syncs your game state when Player 2 connects.</div>' +
            '<div class="netplay-row">' +
              '<input type="number" id="np-port" class="s-input" value="55435" style="width:96px;">' +
              '<button class="btn-primary btn-sm" id="np-btn-host">Start Host</button>' +
              (st.role === "host" && live ? '<button class="btn-ghost btn-sm" id="np-btn-sync">Sync State</button>' : '') +
            '</div>' +
          '</div>' +
          '<div class="data-card">' +
            '<div class="data-card-title">Join Room (Player 2)</div>' +
            '<div class="data-card-sub">Connect to a friend\'s Host address (e.g. <code>192.168.1.42:55435</code>).</div>' +
            '<div class="netplay-row">' +
              '<input type="text" id="np-addr" class="s-input" placeholder="192.168.1.10:55435" style="flex:1;">' +
              '<button class="btn-primary btn-sm" id="np-btn-join">Join</button>' +
            '</div>' +
          '</div>' +
        '</div>' +
        (st.role !== "off" ? '<div class="s-actions" style="margin-top:14px;"><button class="btn-ghost btn-sm" id="np-btn-disc">Disconnect Netplay</button></div>' : '');

      $("np-btn-host").addEventListener("click", async () => {
        const port = Number($("np-port").value) || 55435;
        const r = await api("netplay_host", { port });
        if (r && r.ok) {
          showToast("Hosting Netplay at " + r.local_addr);
          renderNp();
        } else {
          showToast("Host failed: " + ((r && r.error) || "error"));
        }
      });
      $("np-btn-join").addEventListener("click", async () => {
        const addr = ($("np-addr").value || "").trim();
        const r = await api("netplay_join", { addr });
        if (r && r.ok) {
          showToast("Connected to " + r.peer_addr);
          renderNp();
        } else {
          showToast("Join failed: " + ((r && r.error) || "error"));
        }
      });
      const syncBtn = $("np-btn-sync");
      if (syncBtn) syncBtn.addEventListener("click", async () => {
        const r = await api("netplay_sync");
        showToast(r && r.ok ? "State snapshot sent to Player 2" : "Connect a peer first");
      });
      const discBtn = $("np-btn-disc");
      if (discBtn) discBtn.addEventListener("click", async () => {
        await api("netplay_disconnect");
        showToast("Netplay disconnected");
        renderNp();
      });
    }
    await renderNp();
  }

  /* ---------- Quick Core Switcher & Downloader (Click Bottom Status Bar or System Badge) ---------- */
  async function showQuickCoreSwitcher(sysId) {
    if (!sysId) {
      await showSystemsModal("downloader");
      return;
    }
    const g = activeGame;
    const spec = coreSpec(sysId);
    const bundledName = spec ? spec.name : (sysCode(sysId) + " Built-in");
    openModal(
      "CORE SWITCHER & DOWNLOADER — " + sysCode(sysId),
      '<div id="qcs-body">Loading available cores for ' + esc(sysCode(sysId)) + '…</div>'
    );

    async function renderQcs() {
      const wrap = $("qcs-body");
      if (!wrap) return;
      const catalog = TAURI ? await api("cores_catalog") : [];
      const resolved = TAURI ? await api("core_resolve", { sysId }) : { mode: "bundled" };
      const matches = (catalog || []).filter((it) => Array.isArray(it.systems) && it.systems.includes(sysId));
      const hasBundled = isBuiltIn(sysId) && !["gc","3ds","psp","dc","sat","switch","wiiu","x360","vita","ps3","ps4","xbox"].includes(sysId);
      const activeIsBundled = resolved && resolved.mode === "bundled";

      let html =
        '<div class="s-help" style="margin-bottom:10px;">Switch the active core for <strong>' + esc(sysCode(sysId)) + '</strong> or download alternative cores right here. Switching reloads your current game immediately (battery saves carry over!).</div>' +
        '<div class="cm-list">';

      if (hasBundled) {
        html +=
          '<div class="cm-card">' +
            '<div class="cm-card-main">' +
              '<div class="cm-card-top">' +
                '<strong>' + esc(bundledName) + ' (Built-In)</strong>' +
                '<span class="cm-lic lic-perm">Bundled Non-GPL</span>' +
                '<span class="cm-mode-tag">IN-APP</span>' +
              '</div>' +
              '<div class="cm-card-note">Zero-setup native core bundled inside Omnis (Save States, Rewind, RAM Scanner &amp; RetroAchievements).</div>' +
            '</div>' +
            '<div class="cm-card-acts">' +
              (activeIsBundled
                ? '<span class="cm-active-pill">Active &#10003;</span>'
                : '<button class="btn-primary btn-sm" id="qcs-use-bundled">Switch &amp; Relaunch</button>') +
            '</div>' +
          '</div>';
      }

      if (!matches.length) {
        html += '<div class="s-help" style="padding:8px 0;">No additional downloadable cores are cataloged for ' + esc(sysCode(sysId)) + ' yet — open All Cores below to browse all downloadable cores.</div>';
      }

      for (const it of matches) {
        const licCls = it.bucket === "gpl" ? "lic-gpl" : "lic-perm";
        const modeTag = it.kind === "libretro" ? "IN-APP" : "CLI";
        const isActive = resolved && resolved.core_id === it.id;
        let acts = "";
        if (!it.installed) {
          acts = '<button class="btn-primary btn-sm" data-qcs-dl="' + esc(it.id) + '">&#8595; Download Core</button>';
        } else {
          if (isActive) {
            acts += '<span class="cm-active-pill">Active &#10003;</span>';
          } else {
            acts += '<button class="btn-primary btn-sm" data-qcs-use="' + esc(it.id) + '">Switch &amp; Relaunch</button>';
          }
          acts += '<button class="btn-ghost btn-sm" data-qcs-rm="' + esc(it.id) + '">Remove</button>';
        }
        html +=
          '<div class="cm-card" data-qcs-card="' + esc(it.id) + '">' +
            '<div class="cm-card-main">' +
              '<div class="cm-card-top">' +
                '<strong>' + esc(it.name) + '</strong>' +
                '<span class="cm-lic ' + licCls + '">' + esc(it.license) + '</span>' +
                '<span class="cm-mode-tag">' + modeTag + '</span>' +
              '</div>' +
              '<div class="cm-card-note">' + esc(it.note) + '</div>' +
              '<div class="cm-prog-wrap" hidden>' +
                '<div class="cm-prog-bar"><div class="cm-prog-fill"></div></div>' +
                '<div class="cm-prog-txt"></div>' +
              '</div>' +
            '</div>' +
            '<div class="cm-card-acts">' + acts + '</div>' +
          '</div>';
      }

      html +=
        '</div>' +
        '<div class="s-actions" style="margin-top:14px;justify-content:space-between;">' +
          '<button class="btn-ghost btn-sm" id="qcs-all-cores">Browse All Systems &amp; Cores&#8230;</button>' +
          '<button class="btn-ghost btn-sm" id="qcs-close">Close</button>' +
        '</div>';

      wrap.innerHTML = html;

      const useBundled = $("qcs-use-bundled");
      if (useBundled) useBundled.addEventListener("click", async () => {
        await api("core_set_active", { sysId, coreId: "bundled" });
        showToast("Switched " + sysCode(sysId) + " to " + bundledName);
        closeModal();
        if (g && activeGame && activeGame.path === g.path) await openGame(g, { skipAutoResume: true });
      });

      wrap.querySelectorAll("[data-qcs-use]").forEach((btn) => {
        btn.addEventListener("click", async () => {
          const cid = btn.dataset.qcsUse;
          await api("core_set_active", { sysId, coreId: cid });
          showToast("Switched " + sysCode(sysId) + " core to " + cid + "!");
          closeModal();
          if (g && activeGame && activeGame.path === g.path) await openGame(g, { skipAutoResume: true });
        });
      });

      wrap.querySelectorAll("[data-qcs-dl]").forEach((btn) => {
        btn.addEventListener("click", async () => {
          const cid = btn.dataset.qcsDl;
          const card = btn.closest(".cm-card");
          const prog = card ? card.querySelector(".cm-prog-wrap") : null;
          const fill = card ? card.querySelector(".cm-prog-fill") : null;
          const txt = card ? card.querySelector(".cm-prog-txt") : null;
          btn.disabled = true;
          btn.textContent = "Downloading…";
          if (prog) prog.hidden = false;
          if (txt) txt.textContent = "Connecting…";
          const stopPoll = startDownloadProgressPoller(cid, fill, txt);
          const res = await api("core_download", { coreId: cid });
          stopPoll();
          if (res && res.ok) {
            if (fill) fill.style.width = "100%";
            showToast("Downloaded " + cid + "! Click Switch & Relaunch to use it.");
            await renderQcs();
          } else {
            btn.disabled = false;
            btn.textContent = "Retry";
            if (txt) txt.textContent = "Failed: " + ((res && res.error) || "network error");
          }
        });
      });

      wrap.querySelectorAll("[data-qcs-rm]").forEach((btn) => {
        btn.addEventListener("click", async () => {
          await api("core_remove", { coreId: btn.dataset.qcsRm });
          showToast("Removed core");
          await renderQcs();
        });
      });

      $("qcs-all-cores").addEventListener("click", () => showSystemsModal("upgrades"));
      $("qcs-close").addEventListener("click", closeModal);
    }

    await renderQcs();
  }

  /* ---------- Status Bar ---------- */
  function setStatus(mid, status) {
    const el = $("stat-status");
    if (!el) return;
    if (mid && status) el.textContent = mid + " \u00B7 " + status;
    else if (status != null) el.textContent = status;
    else if (mid) el.textContent = mid;
  }

  /* ---------- Event Wiring ---------- */
  document.addEventListener("click", (e) => {
    const tab = e.target.closest(".stab");
    if (tab && !tab.hidden) { selectSettingsTab(tab.dataset.stab); return; }

    const b = e.target.closest("[data-act]");
    if (!b) return;
    const act = b.getAttribute("data-act");
    (async () => {
      const drv = activeDriver();
      switch (act) {
        case "add-folder": await addFolder(); break;
        case "load-rom": {
          const p = await api("pick_file");
          if (p) {
            const id = (await api("detect", { path: p })).id;
            const name = p.split(/[\\/]/).pop().replace(/\.[^.]+$/, "");
            const g = { name, path: p, sys: id };
            await openGame(g);
          }
          break;
        }
        case "game-settings": openGameSettings(activeGame); break;
        case "fullscreen": toggleFullscreen(); break;
        case "folders": showFoldersModal(); break;
        case "systems": await showSystemsModal(); break;
        case "discover": if (window.OmnisV3) window.OmnisV3.openHubModal("discover"); break;
        case "bigpicture": if (window.OmnisBigPicture) window.OmnisBigPicture.open(); break;
        case "migrate": if (window.OmnisV3) window.OmnisV3.openHubModal("migrate"); break;
        case "cloud": if (window.OmnisV3) window.OmnisV3.openHubModal("cloud"); break;
        case "recomps": if (window.OmnisV3) window.OmnisV3.openHubModal("recomps"); break;
        case "netplay": if (window.OmnisV3) window.OmnisV3.openNetplayModal(); else await showNetplayModal(); break;
        case "chaos": if (window.OmnisV2) window.OmnisV2.openShufflerModal(); break;
        case "profile": if (window.OmnisV5) window.OmnisV5.openProfileGalleryModal("stats"); break;
        case "profiles": if (window.OmnisV6) window.OmnisV6.openProfilesModal(); break;
        case "ra-account":
          if (window.OmnisRA) {
            if (activeGame && window.OmnisRA.isLoggedIn()) window.OmnisRA.toggleDrawer();
            else window.OmnisRA.openAccountModal();
          }
          break;
        case "refresh": await scanAll(); break;
        case "rescrape": await rescrapeAll(); break;
      }
    })();
  });

  // Per-Game Settings live inputs
  $("set-scale").addEventListener("change", (e) => onEditGameSetting({ scale: e.target.value }));
  $("set-filter").addEventListener("change", (e) => onEditGameSetting({ filter: e.target.value }));
  $("set-shader").addEventListener("change", (e) => onEditGameSetting({ shader: e.target.value }));
  if ($("set-bezel")) $("set-bezel").addEventListener("change", (e) => onEditGameSetting({ bezel: e.target.value }));
  if ($("btn-fetch-cheats")) $("btn-fetch-cheats").addEventListener("click", () => { if (editingGame && window.OmnisV6) window.OmnisV6.fetchCheatsForGame(editingGame); });
  if ($("btn-3d-box")) $("btn-3d-box").addEventListener("click", () => { if (editingGame && window.OmnisV6) window.OmnisV6.open3DBoxModal(editingGame); });
  $("set-palette").addEventListener("change", (e) => onEditGameSetting({ palette: e.target.value }));
  $("set-res3d").addEventListener("change", (e) => onEditGameSetting({ res3d: Number(e.target.value) || 1 }));
  $("set-widescreen").addEventListener("change", (e) => onEditGameSetting({ widescreen: !!e.target.checked }));
  if ($("set-ds-layout")) $("set-ds-layout").addEventListener("change", (e) => onEditGameSetting({ dsLayout: e.target.value || "stacked" }));
  if ($("set-runahead")) $("set-runahead").addEventListener("change", (e) => onEditGameSetting({ runAhead: Number(e.target.value) || 0 }));
  if ($("set-custom-textures")) $("set-custom-textures").addEventListener("change", (e) => onEditGameSetting({ customTextures: !!e.target.checked }));
  if ($("btn-install-tex")) {
    $("btn-install-tex").addEventListener("click", async () => {
      if (!editingGame) return;
      const res = await api("install_texture_pack", { sys: editingGame.sys });
      if (res && res.ok) {
        onEditGameSetting({ customTextures: true });
        showToast("Installed " + (res.count || 0) + " HD textures!");
      } else if (res && !res.cancelled) {
        showToast("Texture pack error: " + (res.error || "failed"));
      }
    });
  }
  if ($("set-autosave")) $("set-autosave").addEventListener("change", (e) => onEditGameSetting({ autoSave: !!e.target.checked }));
  if ($("set-mut-mirror")) $("set-mut-mirror").addEventListener("change", (e) => onEditGameSetting({ mutMirror: !!e.target.checked }));
  if ($("set-mut-escalate")) $("set-mut-escalate").addEventListener("change", (e) => onEditGameSetting({ mutEscalate: !!e.target.checked }));
  if ($("set-mut-ironman")) $("set-mut-ironman").addEventListener("change", (e) => { onEditGameSetting({ mutIronman: !!e.target.checked }); renderGames(); });
  if ($("set-mut-visual")) $("set-mut-visual").addEventListener("change", (e) => onEditGameSetting({ mutVisual: e.target.value || "none" }));
  $("set-scanlines").addEventListener("input", (e) => onEditGameSetting({ scanlines: Number(e.target.value) }));
  $("set-volume").addEventListener("input", (e) => onEditGameSetting({ volume: Number(e.target.value) }));
  if ($("set-audio-latency")) {
    $("set-audio-latency").addEventListener("input", (e) => onEditGameSetting({ audioLatency: Number(e.target.value) || 60 }));
  }
  $("set-speed").addEventListener("change", (e) => onEditGameSetting({ speed: Number(e.target.value) }));
  $("set-bios-path").addEventListener("change", (e) => onEditGameSetting({ biosPath: e.target.value }));
  $("btn-pick-bios").addEventListener("click", async () => {
    const p = await api("pick_bios");
    if (p) onEditGameSetting({ biosPath: p });
  });
  $("set-custom-title").addEventListener("input", (e) => onEditGameSetting({ customTitle: e.target.value }));
  if ($("set-game-tags")) {
    $("set-game-tags").addEventListener("change", (e) => {
      const tags = String(e.target.value || "").split(",").map((s) => s.trim()).filter(Boolean);
      onEditGameSetting({ tags });
      renderSystemPills();
      renderGames();
    });
  }
  if ($("btn-create-shortcut")) {
    $("btn-create-shortcut").addEventListener("click", async () => {
      if (!editingGame) return;
      const res = await api("create_desktop_shortcut", {
        gameName: displayTitleFor(editingGame),
        romPath: editingGame.path,
      });
      if (res && res.ok) showToast("Desktop shortcut created!");
      else showToast("Shortcut failed: " + ((res && res.error) || "error"));
    });
  }
  $("set-custom-image").addEventListener("change", (e) => onEditGameSetting({ customImage: e.target.value }));
  if ($("btn-pick-cover")) {
    $("btn-pick-cover").addEventListener("click", async () => {
      const res = await api("pick_cover_image");
      if (res && res.ok && res.data_url) {
        onEditGameSetting({ customImage: res.data_url });
        showToast("Custom cover art updated");
      } else if (res && res.error) {
        showToast(res.error);
      }
    });
  }
  if ($("set-patch-path")) $("set-patch-path").addEventListener("change", (e) => onEditGameSetting({ patchPath: e.target.value }));
  if ($("btn-pick-patch")) {
    $("btn-pick-patch").addEventListener("click", async () => {
      const p = await api("pick_patch_file");
      if (p) {
        onEditGameSetting({ patchPath: p });
        showToast("Patch file attached");
      }
    });
  }
  if ($("btn-calc-hashes")) {
    $("btn-calc-hashes").addEventListener("click", async () => {
      if (!editingGame) return;
      const btn = $("btn-calc-hashes");
      const box = $("gs-hash-box");
      btn.disabled = true;
      btn.textContent = "Hashing\u2026";
      const res = await api("rom_hashes", { path: editingGame.path });
      btn.disabled = false;
      btn.textContent = "Compute Hashes";
      if (res && res.ok && box) {
        const mb = (res.size / (1024 * 1024)).toFixed(res.size >= 1048576 ? 2 : 3);
        const rows = [
          ["SIZE", mb + " MB (" + res.size.toLocaleString() + " B)" + (res.partial ? " · first 256MB" : "")],
          ["CRC32", res.crc32],
          ["MD5", res.md5],
          ["SHA-1", res.sha1],
        ];
        box.innerHTML = rows.map(([k, v]) =>
          '<div class="hash-row">' +
            '<span class="hash-lbl">' + k + '</span>' +
            '<span class="hash-val" title="' + esc(v) + '">' + esc(v) + '</span>' +
            (k !== "SIZE" ? '<button class="btn-ghost btn-sm" style="padding:2px 6px;font-size:10px;" data-copy-hash="' + esc(v) + '">Copy</button>' : '') +
          '</div>'
        ).join("");
        box.querySelectorAll("[data-copy-hash]").forEach((cb) => {
          cb.addEventListener("click", () => {
            if (navigator.clipboard) navigator.clipboard.writeText(cb.dataset.copyHash).catch(() => {});
            showToast("Copied hash to clipboard");
          });
        });
        box.hidden = false;
      } else {
        showToast("Hash failed: " + ((res && res.error) || "error"));
      }
    });
  }
  if ($("btn-update-pill")) {
    $("btn-update-pill").addEventListener("click", () => showSystemsModal("data"));
  }

  $("set-pad-device").addEventListener("change", (e) => onEditGameSetting({ padDevice: Number(e.target.value) }));
  $("set-deadzone").addEventListener("input", (e) => onEditGameSetting({ deadzone: Number(e.target.value) || 12 }));
  if ($("set-turbo-a")) $("set-turbo-a").addEventListener("change", (e) => onEditGameSetting({ turboA: !!e.target.checked }));
  if ($("set-turbo-b")) $("set-turbo-b").addEventListener("change", (e) => onEditGameSetting({ turboB: !!e.target.checked }));
  if ($("set-turbo-hz")) $("set-turbo-hz").addEventListener("change", (e) => onEditGameSetting({ turboHz: Number(e.target.value) || 0 }));
  $("btn-toggle-fav").addEventListener("click", () => {
    if (!editingGame) return;
    const cur = getGameCfg(editingGame.path, editingGame.sys);
    onEditGameSetting({ favorite: !cur.favorite });
    renderSystemPills();
    renderGames();
  });
  $("btn-cheat-add").addEventListener("click", () => {
    if (!editingGame) return;
    const nameIn = $("cheat-name-in");
    const codeIn = $("cheat-code-in");
    const code = (codeIn.value || "").trim();
    if (!code) return;
    const name = (nameIn.value || "").trim() || ("Cheat " + ((getGameCfg(editingGame.path, editingGame.sys).cheats || []).length + 1));
    const cur = getGameCfg(editingGame.path, editingGame.sys);
    const next = (cur.cheats || []).concat([{ name, code, enabled: true }]);
    nameIn.value = "";
    codeIn.value = "";
    onEditGameSetting({ cheats: next });
    if (activeGame && activeGame.path === editingGame.path) applyActiveCheats();
  });

  // Library sort & grid size
  const sortEl = $("lib-sort");
  if (sortEl) {
    sortEl.value = libSort;
    sortEl.addEventListener("change", (e) => {
      libSort = e.target.value;
      try { localStorage.setItem("omnis.sort", libSort); } catch (err) {}
      renderGames();
    });
  }
  const gridBtn = $("btn-grid-size");
  if (gridBtn) {
    gridBtn.addEventListener("click", () => {
      gridSize = gridSize === "std" ? "compact" : (gridSize === "compact" ? "large" : "std");
      try { localStorage.setItem("omnis.gridSize", gridSize); } catch (err) {}
      renderGames();
      showToast("Grid: " + (gridSize === "std" ? "Standard" : gridSize === "compact" ? "Compact" : "Large"));
    });
  }
  $("ctrl-mode-kb").addEventListener("click", () => {
    ctrlMode = "kb";
    listeningPadBind = null;
    if (window.OmnisGamepad) window.OmnisGamepad.cancelCapture();
    renderBindsList();
  });
  $("ctrl-mode-pad").addEventListener("click", () => {
    ctrlMode = "pad";
    listeningBind = null;
    const drv = activeDriver();
    if (drv && drv.setCapturingKey) drv.setCapturingKey(false);
    renderBindsList();
  });
  $("btn-bind-ff").addEventListener("click", () => beginBindAction("fastForward", ctrlMode));
  $("btn-toggle-ctrl-view").addEventListener("click", () => {
    ctrlListView = !ctrlListView;
    renderBindsList();
  });

  $("btn-reset-binds").addEventListener("click", () => {
    if (!editingGame) return;
    const def = defaultGameCfg(editingGame.sys);
    onEditGameSetting({ binds: def.binds, padBinds: def.padBinds, padDevice: -1 });
  });

  if (window.OmnisGamepad) {
    window.OmnisGamepad.onChange((st) => {
      updateGamepadUI();
      handleGamepadChords(st);
      handleGamepadUiNav(st);
    });
  }
  window.addEventListener("pointerdown", clearGpFocus);
  $("stat-pad").addEventListener("click", () => {
    if (activeGame) openGameSettings(activeGame, "controls");
    else if (games.length) openGameSettings(games[0], "controls");
  });
  $("btn-ra-drawer").addEventListener("click", () => {
    if (window.OmnisRA) window.OmnisRA.toggleDrawer();
  });

  $("btn-reset-game").addEventListener("click", () => {
    if (!editingGame) return;
    delete gameConfigs[editingGame.path];
    saveGameConfigs();
    populateSettingsForm();
    refreshTile(editingGame);
    if (activeGame && activeGame.path === editingGame.path) applyActiveGameSettings();
  });

  $("btn-rescrape-one").addEventListener("click", async () => {
    if (!editingGame) return;
    const target = editingGame;
    const btn = $("btn-rescrape-one");
    btn.textContent = "Scraping\u2026";
    btn.disabled = true;
    try {
      const m = await api("lookup", { name: target.name, sys: target.sys });
      if (m && (m.image || m.desc || m.title)) {
        metaCache[target.path] = m;
        saveMeta();
        refreshTile(target);
        if (editingGame && editingGame.path === target.path) populateSettingsForm();
      }
    } catch (e) {}
    btn.textContent = "\u21BB Refresh";
    btn.disabled = false;
  });

  // Play bar buttons
  $("back").addEventListener("click", backToLibrary);
  document.querySelectorAll(".slot-btn").forEach((b) => {
    b.addEventListener("click", () => {
      activeSaveSlot = Number(b.dataset.slot) || 1;
      document.querySelectorAll(".slot-btn").forEach((x) => x.classList.toggle("active", Number(x.dataset.slot) === activeSaveSlot));
      showToast("Save Slot " + activeSaveSlot + " selected");
    });
    b.addEventListener("mouseenter", () => {
      const s = Number(b.dataset.slot) || 1;
      const meta = slotMeta[s];
      const prev = $("state-preview");
      const img = $("state-preview-img");
      const txt = $("state-preview-meta");
      if (!prev || !img || !txt || !meta || !meta.exists) return;
      if (meta.thumb) { img.src = meta.thumb; img.hidden = false; }
      else { img.hidden = true; }
      txt.textContent = "Slot " + s + " \u00B7 " + formatSlotTime(meta.ts);
      prev.hidden = false;
    });
    b.addEventListener("mouseleave", () => {
      const prev = $("state-preview");
      if (prev) prev.hidden = true;
    });
  });
  $("play-disc-sel").addEventListener("change", async (e) => {
    const drv = activeDriver();
    const idx = Number(e.target.value) || 0;
    if (drv && drv.discSwap) {
      const res = await drv.discSwap(idx);
      showToast((res && res.ok) ? ("Swapped to Disc " + (idx + 1)) : "Disc swap failed");
    }
  });
  $("btn-state-save").addEventListener("click", () => saveStateSlot(activeSaveSlot));
  $("btn-state-load").addEventListener("click", () => loadStateSlot(activeSaveSlot));
  $("btn-rewind").addEventListener("click", () => doRewind());
  $("btn-shot").addEventListener("click", () => takeScreenshot());
  if ($("btn-rec")) $("btn-rec").addEventListener("click", () => toggleClipRecording());
  $("btn-fps-hud").addEventListener("click", () => toggleFpsHud());
  $("po-resume").addEventListener("click", () => closePauseOverlay(true));
  $("po-save").addEventListener("click", () => { saveStateSlot(activeSaveSlot); closePauseOverlay(true); });
  $("po-load").addEventListener("click", () => { loadStateSlot(activeSaveSlot); closePauseOverlay(true); });
  $("po-rewind").addEventListener("click", () => { doRewind(); closePauseOverlay(true); });
  $("po-shot").addEventListener("click", () => { closePauseOverlay(false); setTimeout(() => { takeScreenshot(); closePauseOverlay(true); }, 60); });
  $("po-cheats").addEventListener("click", () => { closePauseOverlay(false); openGameSettings(activeGame, "cheats"); });
  $("po-quit").addEventListener("click", () => backToLibrary());
  window.addEventListener("beforeunload", () => { flushPlaytime(); flushWasmSram(true); });
  $("btn-play-pause").addEventListener("click", () => {
    const drv = activeDriver();
    if (!drv || !activeGame) return;
    if (playing) { drv.stop(); playing = false; setStatus(null, "paused"); }
    else { drv.start(); playing = true; setStatus(null, "playing"); }
    updatePlayPauseBtn();
  });
  $("btn-reset").addEventListener("click", async () => {
    const drv = activeDriver();
    if (drv && activeGame) {
      await drv.reset();
      playing = true;
      updatePlayPauseBtn();
      if (window.OmnisV2) window.OmnisV2.onGameReset();
      setStatus(null, "reset");
    }
  });
  $("btn-ff").addEventListener("click", () => { if (activeGame) { ffToggled = !ffToggled; applyActiveGameSettings(); } });

  $("brand-home").addEventListener("click", () => { if (!$("play").hidden) backToLibrary(); });
  $("stat-status").addEventListener("click", () => {
    if (activeGame && !$("play").hidden) showQuickCoreSwitcher(activeGame.sys);
    else showSystemsModal("downloader");
  });
  if ($("play-sys-badge")) {
    $("play-sys-badge").addEventListener("click", () => {
      if (activeGame) showQuickCoreSwitcher(activeGame.sys);
    });
  }
  $("search").addEventListener("input", (e) => { searchQuery = e.target.value; renderGames(); });
  $("stat-vol").addEventListener("click", () => {
    if (!activeGame) return;
    const cur = getGameCfg(activeGame.path, activeGame.sys).volume;
    updateGameCfg(activeGame.path, activeGame.sys, { volume: cur === 0 ? prevVol : 0 });
    applyActiveGameSettings();
  });

  // Modals & Keyboard shortcuts
  const playToolsBtn = $("btn-play-tools");
  const playToolsMenu = $("play-tools-menu");
  if (playToolsBtn && playToolsMenu) {
    playToolsBtn.addEventListener("click", (ev) => {
      ev.stopPropagation();
      playToolsMenu.hidden = !playToolsMenu.hidden;
    });
    playToolsMenu.addEventListener("click", () => { playToolsMenu.hidden = true; });
    document.addEventListener("click", (ev) => {
      if (!playToolsMenu.hidden && !ev.target.closest("#play-tools-wrap")) {
        playToolsMenu.hidden = true;
      }
    });
  }

  $("settings-close").addEventListener("click", closeSettings);
  $("settings-modal").addEventListener("click", (e) => { if (e.target === $("settings-modal")) closeSettings(); });
  $("modal-close").addEventListener("click", () => {
    const mc = document.querySelector("#modal .modal-card");
    if (mc) mc.classList.remove("modal-hub");
    closeModal();
  });
  $("modal").addEventListener("click", (e) => {
    if (e.target === $("modal")) {
      const mc = document.querySelector("#modal .modal-card");
      if (mc) mc.classList.remove("modal-hub");
      closeModal();
    }
  });

  document.addEventListener("keydown", (e) => {
    if (listeningGlobalHk) {
      e.preventDefault();
      e.stopPropagation();
      if (e.code !== "Escape") {
        globalHotkeys[listeningGlobalHk] = e.key.length === 1 ? e.code : e.key;
        saveHotkeys();
        showToast(HOTKEY_LABELS[listeningGlobalHk] + " bound to " + globalHotkeys[listeningGlobalHk]);
      }
      listeningGlobalHk = null;
      const activeDataTab = document.querySelector('.cm-tab[data-cm-tab="data"].active');
      if (activeDataTab) activeDataTab.click();
      return;
    }
    if (listeningBind && editingGame) {
      e.preventDefault();
      e.stopPropagation();
      if (e.code !== "Escape") {
        onEditGameSetting({ binds: { [listeningBind]: e.code } });
      }
      listeningBind = null;
      const drv = activeDriver();
      if (drv && drv.setCapturingKey) drv.setCapturingKey(false);
      renderBindsList();
      return;
    }
    if (listeningPadBind && editingGame && e.code === "Escape") {
      e.preventDefault();
      listeningPadBind = null;
      if (window.OmnisGamepad) window.OmnisGamepad.cancelCapture();
      renderBindsList();
      return;
    }
    const matchHk = (hk) => (e.key === hk || e.code === hk);
    const inPlay = !!(activeGame && !$("play").hidden);
    const typing = document.activeElement && (document.activeElement.tagName === "INPUT" || document.activeElement.tagName === "TEXTAREA");
    if (inPlay && !typing) {
      if (matchHk(globalHotkeys.saveState)) { e.preventDefault(); saveStateSlot(activeSaveSlot); return; }
      if (matchHk(globalHotkeys.dsLayout) && (activeGame.sys === "nds" || activeGame.sys === "3ds")) {
        e.preventDefault();
        const order = ["stacked", "side", "hybrid", "swap"];
        const labels = { stacked: "Stacked", side: "Side-by-Side", hybrid: "Hybrid", swap: "Swapped" };
        const cur = getGameCfg(activeGame.path, activeGame.sys).dsLayout || "stacked";
        const next = order[(order.indexOf(cur) + 1) % order.length];
        updateGameCfg(activeGame.path, activeGame.sys, { dsLayout: next });
        applyActiveGameSettings();
        showToast("Screen Layout: " + labels[next]);
        return;
      }
      if (matchHk(globalHotkeys.loadState)) { e.preventDefault(); loadStateSlot(activeSaveSlot); return; }
      if (e.key === "F4" && window.OmnisV4) { e.preventDefault(); window.OmnisV4.toggleGuideDrawer(); return; }
      if (e.key === "F7" && window.OmnisV3) { e.preventDefault(); window.OmnisV3.triggerScreenTranslate(false); return; }
      if (matchHk(globalHotkeys.fpsHud)) { e.preventDefault(); toggleFpsHud(); return; }
      if (e.altKey && e.key === "F10" && window.OmnisV2) { e.preventDefault(); window.OmnisV2.saveInstantReplay(); return; }
      if (matchHk(globalHotkeys.recordClip)) { e.preventDefault(); toggleClipRecording(); return; }
      if (matchHk(globalHotkeys.screenshot)) { e.preventDefault(); takeScreenshot(); return; }
      if (matchHk(globalHotkeys.rewind) && $("settings-modal").hidden && !pauseOverlayOpen) {
        e.preventDefault(); doRewind(); return;
      }
    }
    if (e.key === "F11") { e.preventDefault(); toggleFullscreen(); return; }
    if (e.key === "Escape") {
      if ($("play-tools-menu") && !$("play-tools-menu").hidden) { $("play-tools-menu").hidden = true; return; }
      if ($("guide-drawer") && !$("guide-drawer").hidden && window.OmnisV4) { window.OmnisV4.toggleGuideDrawer(false); return; }
      if (window.OmnisV3 && window.OmnisV3.isTranslatorOpen()) { window.OmnisV3.closeTranslatorOverlay(true); return; }
      if ($("ra-modal") && !$("ra-modal").hidden && window.OmnisRA) { window.OmnisRA.closeAccountModal(); return; }
      if ($("ra-drawer") && !$("ra-drawer").hidden && window.OmnisRA) { window.OmnisRA.closeDrawer(); return; }
      if (!$("settings-modal").hidden) { closeSettings(); return; }
      if (!$("modal").hidden) { closeModal(); return; }
      if (activeGame && !$("play").hidden) {
        if (pauseOverlayOpen) closePauseOverlay(true);
        else openPauseOverlay();
        return;
      }
    }
  });

  /* ---------- Drag-and-Drop ROMs, Folders & BIOS Auto-Importer ---------- */
  if (TAURI && window.__TAURI__.event && window.__TAURI__.event.listen) {
    const ov = $("drop-overlay");
    window.__TAURI__.event.listen("tauri://drag-enter", () => { if (ov) ov.hidden = false; });
    window.__TAURI__.event.listen("tauri://drag-leave", () => { if (ov) ov.hidden = true; });
    window.__TAURI__.event.listen("tauri://drag-drop", async (ev) => {
      if (ov) ov.hidden = true;
      const paths = (ev && ev.payload && Array.isArray(ev.payload.paths)) ? ev.payload.paths : [];
      if (!paths.length) return;
      const res = await api("import_dropped_paths", { paths });
      const items = (res && Array.isArray(res.items)) ? res.items : [];
      let addedFolders = false;
      let biosImported = 0;
      let launchGame = null;
      for (const it of items) {
        if (it.kind === "challenge" && it.path && window.OmnisV4) {
          window.OmnisV4.importAndLaunchChallenge(it.path);
          return;
        }
        if (it.kind === "bios") {
          biosImported++;
        } else if (it.kind === "folder" && it.path) {
          if (!folders.includes(it.path)) { folders.push(it.path); addedFolders = true; }
        } else if (it.kind === "rom" && it.game) {
          if (!launchGame) launchGame = it.game;
        }
      }
      if (biosImported > 0) showToast("Imported " + biosImported + " BIOS file(s) into BIOS folder!");
      if (addedFolders) { saveFolders(); await scanAll(); showToast("Added dropped ROM folder"); }
      if (launchGame && !addedFolders) { await openGame(launchGame); }
    });
  }

  /* ---------- Window Alt-Tab Auto-Pause & Auto-Mute ---------- */
  window.addEventListener("blur", () => {
    if (!activeGame || $("play").hidden) return;
    const drv = activeDriver();
    if (!drv) return;
    if (pauseOnBlur && playing) {
      drv.stop();
      playing = false;
      autoPausedByBlur = true;
      updatePlayPauseBtn();
    } else if (muteOnBlur && drv.setVolume) {
      drv.setVolume(0);
      autoMutedByBlur = true;
    }
  });
  window.addEventListener("focus", () => {
    if (!activeGame || $("play").hidden) { autoPausedByBlur = false; autoMutedByBlur = false; return; }
    const drv = activeDriver();
    if (!drv) return;
    if (autoPausedByBlur) {
      autoPausedByBlur = false;
      if (!playing && !pauseOverlayOpen) {
        drv.start();
        playing = true;
        updatePlayPauseBtn();
      }
    }
    if (autoMutedByBlur) {
      autoMutedByBlur = false;
      const cfg = getGameCfg(activeGame.path, activeGame.sys);
      if (drv.setVolume) drv.setVolume(cfg.volume / 100);
    }
  });

  /* ---------- Init ---------- */
  if (window.OmnisV2) {
    window.OmnisV2.init({
      getGames: () => games,
      getActiveGame: () => activeGame,
      getActiveDriver: () => activeDriver(),
      isPlaying: () => playing,
      isBuiltIn: isBuiltIn,
      getGameCfg: getGameCfg,
      displayTitleFor: displayTitleFor,
      openGame: openGame,
      openModal: openModal,
      closeModal: closeModal,
      showToast: showToast,
      addGameCheat: (name, code) => {
        if (!activeGame) return;
        const cur = getGameCfg(activeGame.path, activeGame.sys);
        const next = (cur.cheats || []).concat([{ name, code, enabled: true }]);
        updateGameCfg(activeGame.path, activeGame.sys, { cheats: next });
        applyActiveCheats();
      },
    });
  }
  if (window.OmnisV3) {
    window.OmnisV3.init({
      getActiveGame: () => activeGame,
      isPlaying: () => playing,
      getGameCfg: getGameCfg,
      openGame: openGame,
      openModal: openModal,
      closeModal: closeModal,
      showToast: showToast,
      addFolderPath: (f) => {
        if (f && !folders.includes(f)) {
          folders.push(f);
          saveFolders();
        }
      },
      rescanLibrary: () => scanAll(),
      applyGameSettingPatch: (g, patch) => {
        updateGameCfg(g.path, g.sys, patch);
        if (editingGame && editingGame.path === g.path) populateSettingsForm();
        if (activeGame && activeGame.path === g.path) applyActiveGameSettings();
      },
      pauseForOverlay: () => {
        const drv = activeDriver();
        if (drv && playing) { drv.stop(); playing = false; updatePlayPauseBtn(); }
      },
      resumeFromOverlay: () => {
        const drv = activeDriver();
        if (drv && activeGame && !playing) { drv.start(); playing = true; updatePlayPauseBtn(); }
      },
      exportSettingsJson: () => JSON.stringify({ gameConfigs, globalHotkeys }),
      importSettingsJson: (txt) => {
        try {
          const parsed = JSON.parse(txt);
          if (parsed && parsed.gameConfigs) {
            Object.assign(gameConfigs, parsed.gameConfigs);
            saveGameConfigs();
          }
          if (parsed && parsed.globalHotkeys) {
            Object.assign(globalHotkeys, parsed.globalHotkeys);
            saveHotkeys();
          }
        } catch (e) {}
      },
    });
  }
  if (window.OmnisBigPicture) {
    window.OmnisBigPicture.init({
      getGames: () => games,
      getGameCfg: getGameCfg,
      getMetaFor: (p) => metaCache[p] || null,
      displayTitleFor: displayTitleFor,
      coverUrlFor: coverUrlFor,
      formatPlaytime: formatPlaytime,
      openGame: openGame,
      openGameSettings: openGameSettings,
    });
  }
  if (window.OmnisV4) {
    window.OmnisV4.init({
      getGames: () => games,
      getFolders: () => folders,
      getActiveGame: () => activeGame,
      getActiveDriver: () => activeDriver(),
      getGameCfg: getGameCfg,
      displayTitleFor: displayTitleFor,
      openGame: openGame,
      openModal: openModal,
      closeModal: closeModal,
      showToast: showToast,
      rescanLibrary: () => scanAll(),
      applyGameSettingPatch: (g, patch) => {
        updateGameCfg(g.path, g.sys, patch);
        if (editingGame && editingGame.path === g.path) populateSettingsForm();
        if (activeGame && activeGame.path === g.path) applyActiveGameSettings();
      },
    });
  }
  if (window.OmnisShaders) window.OmnisShaders.init();
  if (window.OmnisV5) {
    window.OmnisV5.init({
      getGames: () => games,
      getActiveGame: () => activeGame,
      isPlaying: () => playing,
      getGameCfg: getGameCfg,
      displayTitleFor: displayTitleFor,
      coverUrlFor: coverUrlFor,
      openGame: openGame,
      openModal: openModal,
      closeModal: closeModal,
      showToast: showToast,
      applyGameSettingPatch: (g, patch) => {
        updateGameCfg(g.path, g.sys, patch);
        if (editingGame && editingGame.path === g.path) populateSettingsForm();
        if (activeGame && activeGame.path === g.path) applyActiveGameSettings();
      },
    });
  }
  if (window.OmnisGameplay) {
    window.OmnisGameplay.init({
      getActiveGame: () => activeGame,
      getActiveDriver: () => activeDriver(),
      displayTitleFor: displayTitleFor,
      openModal: openModal,
      closeModal: closeModal,
      showToast: showToast,
      applyGameSettingPatch: (g, patch) => {
        updateGameCfg(g.path, g.sys, patch);
        if (editingGame && editingGame.path === g.path) populateSettingsForm();
        if (activeGame && activeGame.path === g.path) applyActiveGameSettings();
      },
    });
  }
  if (window.OmnisV6) {
    window.OmnisV6.init({
      getGames: () => games,
      getActiveGame: () => activeGame,
      getActiveDriver: () => activeDriver(),
      isPlaying: () => playing,
      getGameCfg: getGameCfg,
      displayTitleFor: displayTitleFor,
      coverUrlFor: coverUrlFor,
      openGame: openGame,
      openModal: openModal,
      closeModal: closeModal,
      showToast: showToast,
      addFolderPath: (f) => {
        if (f && !folders.includes(f)) { folders.push(f); saveFolders(); }
      },
      applyGameSettingPatch: (g, patch) => {
        updateGameCfg(g.path, g.sys, patch);
        if (editingGame && editingGame.path === g.path) populateSettingsForm();
        if (activeGame && activeGame.path === g.path) applyActiveGameSettings();
      },
    });
  }
  if (window.OmnisV4_100) {
    window.OmnisV4_100.init({
      getGames: () => games,
      getActiveGame: () => activeGame,
      isPlaying: () => playing,
      displayTitleFor: displayTitleFor,
      coverUrlFor: coverUrlFor,
      openGame: openGame,
      openModal: openModal,
      closeModal: closeModal,
      showToast: showToast,
    });
  }
  scanAll();
  updateDiscordPresence(null);
  if (TAURI) {
    api("get_launch_rom").then((cliGame) => {
      if (cliGame && cliGame.path && cliGame.sys) openGame(cliGame);
    }).catch(() => {});
    setTimeout(async () => {
      try {
        const u = await api("check_updates");
        const pill = $("btn-update-pill");
        if (u && u.ok && u.update_available && pill) {
          pill.textContent = "\u2191 Update " + u.latest;
          pill.hidden = false;
        }
      } catch (e) {}
    }, 3200);
  }
})();
