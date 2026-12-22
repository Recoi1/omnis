/* Omnis — Game Boy / Color driver backed by binjgb (MIT, by Ben Smith).
 * Features:
 * - Custom DMG palettes (Crimson, DMG Green, Pocket, Gray)
 * - Real Web Audio GainNode volume/mute + auto-unlock on first keypress/click
 * - Variable speed / Fast-Forward (1x–3x, plus holdable Fast-Forward key)
 * - Rebindable keyboard bindings + automatic HTML5 Gamepad API polling
 */
(function () {
  "use strict";

  var CPU_TICKS = 4194304;
  var AUDIO_FRAMES = 4096;
  var AUDIO_LATENCY = 0.1;
  var MAX_UPDATE_SEC = 5 / 60;
  var EVENT_NEW_FRAME = 1, EVENT_AUDIO = 2, EVENT_UNTIL = 4;

  function rgba(r, g, b) { return (((255 << 24) | (b << 16) | (g << 8) | r) >>> 0); }

  var PALETTES = {
    crimson:  [rgba(255, 246, 246), rgba(235, 92, 102), rgba(168, 12, 24), rgba(24, 6, 10)],
    dmggreen: [rgba(224, 248, 208), rgba(136, 192, 112), rgba(52, 104, 86), rgba(8, 24, 32)],
    pocket:   [rgba(244, 244, 242), rgba(168, 170, 166), rgba(82, 84, 82), rgba(16, 18, 18)],
    gray:     [rgba(255, 255, 255), rgba(170, 170, 170), rgba(85, 85, 85), rgba(0, 0, 0)]
  };

  var DEFAULT_BINDS = {
    up: "ArrowUp",
    down: "ArrowDown",
    left: "ArrowLeft",
    right: "ArrowRight",
    a: "KeyZ",
    b: "KeyX",
    start: "Enter",
    select: "ShiftRight",
    fastForward: "Tab"
  };

  var S = {
    mod: null, e: null, romPtr: 0, lastRomBytes: null, fbPtr: 0, fb: null, audioBuf: null,
    canvas: null, g2d: null, img: null, audioCtx: null, gainNode: null,
    running: false, raf: 0,
    kbKeys: {}, padKeys: {},
    binds: Object.assign({}, DEFAULT_BINDS),
    palette: "crimson", volume: 1.0, speed: 1.0, ffHeld: false,
    capturingKey: false,
    lastSec: 0, leftoverTicks: 0, startSec: 0, audioStarted: false,
    rewindRing: [], rewindTick: 0,
    fpsFrames: 0, fpsLastMs: 0, fps: 0
  };

  function ensureAudio() {
    if (!S.audioCtx) {
      var AC = window.AudioContext || window.webkitAudioContext;
      if (AC) {
        S.audioCtx = new AC();
        S.gainNode = S.audioCtx.createGain();
        S.gainNode.gain.value = S.volume;
        S.gainNode.connect(S.audioCtx.destination);
      }
    }
  }

  function pollGamepad() {
    if (!window.OmnisGamepad) return;
    S.padKeys = window.OmnisGamepad.mapActions("gb", S.padBinds);
    if (S.padKeys.a || S.padKeys.b || S.padKeys.start || S.padKeys.up) startAudio();
  }

  function applyKeys() {
    if (!S.e) return;
    var m = S.mod;
    m._set_joyp_up(S.e, !!(S.kbKeys.up || S.padKeys.up));
    m._set_joyp_down(S.e, !!(S.kbKeys.down || S.padKeys.down));
    m._set_joyp_left(S.e, !!(S.kbKeys.left || S.padKeys.left));
    m._set_joyp_right(S.e, !!(S.kbKeys.right || S.padKeys.right));
    m._set_joyp_A(S.e, !!(S.kbKeys.a || S.padKeys.a));
    m._set_joyp_B(S.e, !!(S.kbKeys.b || S.padKeys.b));
    m._set_joyp_start(S.e, !!(S.kbKeys.start || S.padKeys.start));
    m._set_joyp_select(S.e, !!(S.kbKeys.select || S.padKeys.select));
  }

  function setPalette(name) {
    if (name in PALETTES) S.palette = name;
    if (S.mod && S.e) {
      var p = PALETTES[S.palette];
      for (var t = 0; t < 3; t++) S.mod._emulator_set_bw_palette_simple(S.e, t, p[0], p[1], p[2], p[3]);
    }
  }

  function setVolume(v) {
    S.volume = Math.max(0, Math.min(1, Number(v)));
    if (S.gainNode && S.audioCtx) {
      S.gainNode.gain.setValueAtTime(S.volume, S.audioCtx.currentTime);
    }
    return S.volume;
  }

  function setSpeed(mult) {
    S.speed = Math.max(0.5, Math.min(4.0, Number(mult) || 1.0));
  }

  function setBinds(newBinds) {
    if (!newBinds) return;
    S.binds = Object.assign({}, DEFAULT_BINDS, newBinds);
  }

  function setCapturingKey(flag) {
    S.capturingKey = !!flag;
  }

  function startAudio() {
    ensureAudio();
    if (!S.audioCtx) return;
    S.audioStarted = true;
    if (S.audioCtx.state === "suspended") S.audioCtx.resume();
  }

  function pushAudio() {
    if (!S.audioStarted || !S.audioCtx || !S.gainNode) return;
    // Skip piling up audio buffers during fast-forward
    var effSpeed = S.ffHeld || S.padKeys.ff ? Math.max(S.speed, 2.5) : S.speed;
    if (effSpeed > 1.25 && S.startSec > S.audioCtx.currentTime + 0.14) return;

    var sr = S.audioCtx.sampleRate;
    var now = S.audioCtx.currentTime;
    var plus = now + AUDIO_LATENCY;
    S.startSec = S.startSec || plus;
    if (S.startSec >= now) {
      var buf = S.audioCtx.createBuffer(2, AUDIO_FRAMES, sr);
      var c0 = buf.getChannelData(0), c1 = buf.getChannelData(1);
      for (var i = 0; i < AUDIO_FRAMES; i++) {
        c0[i] = (S.audioBuf[2 * i] - 128) / 128;
        c1[i] = (S.audioBuf[2 * i + 1] - 128) / 128;
      }
      var src = S.audioCtx.createBufferSource();
      src.buffer = buf;
      src.connect(S.gainNode);
      src.start(S.startSec);
      S.startSec += AUDIO_FRAMES / sr;
    } else {
      S.startSec = plus;
    }
  }

  function runUntil(ticks) {
    while (true) {
      var ev = S.mod._emulator_run_until_f64(S.e, ticks);
      if (ev & EVENT_NEW_FRAME) blit();
      if (ev & EVENT_AUDIO) pushAudio();
      if (ev & EVENT_UNTIL) break;
    }
  }

  function blit() {
    S.img.data.set(S.fb);
    S.g2d.putImageData(S.img, 0, 0);
    S.fpsFrames++;
    var now = performance.now();
    if (!S.fpsLastMs) S.fpsLastMs = now;
    else if (now - S.fpsLastMs >= 500) {
      S.fps = Math.round((S.fpsFrames * 1000) / (now - S.fpsLastMs));
      S.fpsFrames = 0;
      S.fpsLastMs = now;
    }
    if (++S.rewindTick >= 45) {
      S.rewindTick = 0;
      var snap = exportState();
      if (snap) {
        if (S.rewindRing.length >= 24) S.rewindRing.shift();
        S.rewindRing.push(snap);
      }
    }
  }

  function frame() {
    if (!S.running || !S.e) return;
    S.raf = requestAnimationFrame(frame);
    pollGamepad();
    applyKeys();
    var nowSec = performance.now() / 1000;
    if (!S.lastSec) S.lastSec = nowSec;
    var delta = Math.min(Math.max(nowSec - S.lastSec, 0), MAX_UPDATE_SEC);
    var effSpeed = (S.ffHeld || S.padKeys.ff) ? Math.max(S.speed, 2.5) : S.speed;
    var deltaTicks = delta * CPU_TICKS * effSpeed;
    var target = S.mod._emulator_get_ticks_f64(S.e) + deltaTicks - S.leftoverTicks;
    runUntil(target);
    S.leftoverTicks = (S.mod._emulator_get_ticks_f64(S.e) - target) | 0;
    S.lastSec = nowSec;
  }

  function init(canvas) {
    S.canvas = canvas;
    canvas.width = 160;
    canvas.height = 144;
    S.g2d = canvas.getContext("2d");
    S.img = S.g2d.createImageData(160, 144);
    ensureAudio();
  }

  function destroy() {
    if (S.e && S.mod) {
      S.mod._emulator_delete(S.e);
      S.mod._free(S.romPtr);
      S.e = 0; S.romPtr = 0;
    }
  }

  function loadROM(bytes) {
    return (async function () {
      if (!window.Binjgb) { console.error("Omnis: binjgb core not found"); return false; }
      if (!S.mod) S.mod = await window.Binjgb();
      stop();
      destroy();
      var rom = new Uint8Array(bytes);
      S.lastRomBytes = rom.slice();
      var size = (rom.byteLength + 0x7fff) & ~0x7fff;
      S.romPtr = S.mod._malloc(size);
      new Uint8Array(S.mod.HEAP8.buffer, S.romPtr, size).fill(0).set(rom);
      ensureAudio();
      var rate = S.audioCtx ? S.audioCtx.sampleRate : 44100;
      S.e = S.mod._emulator_new_simple(S.romPtr, size, rate, AUDIO_FRAMES, 2);
      if (S.e === 0) return false;
      S.fbPtr = S.mod._get_frame_buffer_ptr(S.e);
      S.fb = new Uint8Array(S.mod.HEAP8.buffer, S.fbPtr, 160 * 144 * 4);
      var abPtr = S.mod._get_audio_buffer_ptr(S.e);
      var abCap = S.mod._get_audio_buffer_capacity(S.e);
      S.audioBuf = new Uint8Array(S.mod.HEAP8.buffer, abPtr, abCap);
      S.lastSec = 0; S.leftoverTicks = 0; S.startSec = 0;
      S.rewindRing = []; S.rewindTick = 0; S.fps = 0; S.fpsFrames = 0; S.fpsLastMs = 0;
      S.running = false;
      setPalette(S.palette);
      applyKeys();
      return true;
    })();
  }

  function reset() {
    if (!S.lastRomBytes) return Promise.resolve(false);
    return loadROM(S.lastRomBytes).then(function (ok) {
      if (ok) start();
      return ok;
    });
  }

  function start() {
    if (!S.e) return;
    startAudio();
    if (!S.running) { S.running = true; S.lastSec = 0; S.raf = requestAnimationFrame(frame); }
  }

  function stop() {
    S.running = false;
    S.ffHeld = false;
    if (S.raf) { cancelAnimationFrame(S.raf); S.raf = 0; }
  }

  function actionForCode(code) {
    for (var act in S.binds) {
      if (S.binds[act] === code) return act;
    }
    // Convenience fallback: Backspace / ShiftLeft also work for Select if bound to ShiftRight
    if (S.binds.select === "ShiftRight" && (code === "Backspace" || code === "ShiftLeft")) return "select";
    return null;
  }

  document.addEventListener("keydown", function (e) {
    if (!S.running || S.capturingKey) return;
    var act = actionForCode(e.code);
    if (!act) return;
    e.preventDefault();
    startAudio();
    if (act === "fastForward") { S.ffHeld = true; return; }
    S.kbKeys[act] = true;
    applyKeys();
  });

  document.addEventListener("keyup", function (e) {
    if (S.capturingKey) return;
    var act = actionForCode(e.code);
    if (!act) return;
    if (act === "fastForward") { S.ffHeld = false; return; }
    S.kbKeys[act] = false;
    applyKeys();
  });

  function exportState() {
    if (!S.e || !S.mod || !S.mod._state_file_data_new) return null;
    var fd = S.mod._state_file_data_new();
    if (!fd) return null;
    var res = S.mod._emulator_write_state(S.e, fd);
    var ptr = S.mod._get_file_data_ptr(fd);
    var sz = S.mod._get_file_data_size(fd);
    var out = (res === 0 && ptr && sz > 0) ? new Uint8Array(S.mod.HEAPU8.buffer, ptr, sz).slice() : null;
    S.mod._file_data_delete(fd);
    return out;
  }

  function importState(bytes) {
    if (!S.e || !S.mod || !S.mod._state_file_data_new || !bytes || !bytes.length) return false;
    var fd = S.mod._state_file_data_new();
    if (!fd) return false;
    var ptr = S.mod._get_file_data_ptr(fd);
    var sz = S.mod._get_file_data_size(fd);
    if (!ptr || bytes.length !== sz) { S.mod._file_data_delete(fd); return false; }
    new Uint8Array(S.mod.HEAPU8.buffer, ptr, sz).set(bytes);
    var ok = S.mod._emulator_read_state(S.e, fd) === 0;
    S.mod._file_data_delete(fd);
    if (ok) { S.lastSec = 0; S.leftoverTicks = 0; }
    return ok;
  }

  function exportSram() {
    if (!S.e || !S.mod || !S.mod._ext_ram_file_data_new) return null;
    var fd = S.mod._ext_ram_file_data_new();
    if (!fd) return null;
    var res = S.mod._emulator_write_ext_ram(S.e, fd);
    var ptr = S.mod._get_file_data_ptr(fd);
    var sz = S.mod._get_file_data_size(fd);
    var out = (res === 0 && ptr && sz > 0) ? new Uint8Array(S.mod.HEAPU8.buffer, ptr, sz).slice() : null;
    S.mod._file_data_delete(fd);
    return out;
  }

  function importSram(bytes) {
    if (!S.e || !S.mod || !S.mod._ext_ram_file_data_new || !bytes || !bytes.length) return false;
    var fd = S.mod._ext_ram_file_data_new();
    if (!fd) return false;
    var ptr = S.mod._get_file_data_ptr(fd);
    var sz = S.mod._get_file_data_size(fd);
    if (!ptr || sz <= 0) { S.mod._file_data_delete(fd); return false; }
    var dst = new Uint8Array(S.mod.HEAPU8.buffer, ptr, sz);
    dst.fill(0);
    dst.set(bytes.subarray(0, Math.min(bytes.length, sz)));
    var ok = S.mod._emulator_read_ext_ram(S.e, fd) === 0;
    S.mod._file_data_delete(fd);
    return ok;
  }

  function isSramDirty() {
    return !!(S.e && S.mod && S.mod._emulator_was_ext_ram_updated && S.mod._emulator_was_ext_ram_updated(S.e));
  }

  function readRaRam() {
    if (!S.e || !S.mod || !S.mod._emulator_get_wram_ptr) return null;
    // RetroAchievements GB/GBC linear map: 0x0000..0xFFFF (we populate WRAM 0xC000..0xDFFF + HRAM 0xFF80..0xFFFE)
    var buf = new Uint8Array(0x10000);
    var wramPtr = S.mod._emulator_get_wram_ptr(S.e);
    if (wramPtr) {
      buf.set(new Uint8Array(S.mod.HEAPU8.buffer, wramPtr, 0x2000), 0xC000);
    }
    if (S.mod._emulator_get_hram_ptr) {
      var hramPtr = S.mod._emulator_get_hram_ptr(S.e);
      if (hramPtr) buf.set(new Uint8Array(S.mod.HEAPU8.buffer, hramPtr, 0x7F), 0xFF80);
    }
    return buf;
  }

  function rewind() {
    if (!S.rewindRing.length) return Promise.resolve({ ok: false });
    var snap = S.rewindRing.pop();
    return Promise.resolve({ ok: importState(snap) });
  }

  window.OmnisGB = {
    init: init, loadROM: loadROM, start: start, stop: stop, reset: reset,
    exportState: exportState, importState: importState, rewind: rewind,
    getStats: function () { return { fps: S.fps, w: 160, h: 144 }; },
    exportSram: exportSram, importSram: importSram, isSramDirty: isSramDirty,
    readRaRam: readRaRam,
    setPalette: setPalette, setVolume: setVolume, getVolume: function () { return S.volume; },
    setSpeed: setSpeed, setBinds: setBinds, setPadBinds: function (pb) { S.padBinds = pb || null; },
    setCapturingKey: setCapturingKey,
    DEFAULT_BINDS: DEFAULT_BINDS, PALETTES: PALETTES
  };
})();
