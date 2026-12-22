/* Omnis — NES driver backed by binjnes (MIT, by Ben Smith).
 * Unified OmnisCore interface: 256x240 2D canvas blit via 512-entry NES palette,
 * Web Audio GainNode, Fast-Forward, rebindable keys, and automatic Gamepad support.
 */
(function () {
  "use strict";

  var SCREEN_W = 256, SCREEN_H = 240;
  var AUDIO_FRAMES = 4096;
  var AUDIO_LATENCY = 0.1;
  var MAX_UPDATE_SEC = 5 / 60;
  var EVENT_NEW_FRAME = 1, EVENT_AUDIO = 2, EVENT_UNTIL = 4;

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
    mod: null, e: 0, jp: 0, romPtr: 0, lastRomBytes: null,
    fb16: null, pal32: null, audioBuf: null,
    canvas: null, g2d: null, img: null, img32: null,
    audioCtx: null, gainNode: null,
    running: false, raf: 0,
    kbKeys: {}, padKeys: {},
    binds: Object.assign({}, DEFAULT_BINDS),
    volume: 1.0, speed: 1.0, ffHeld: false, capturingKey: false,
    lastSec: 0, startSec: 0, audioStarted: false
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

  function startAudio() {
    ensureAudio();
    if (!S.audioCtx) return;
    S.audioStarted = true;
    if (S.audioCtx.state === "suspended") S.audioCtx.resume();
  }

  function pollGamepad() {
    if (!window.OmnisGamepad) return;
    S.padKeys = window.OmnisGamepad.mapActions("nes", S.padBinds);
    if (S.padKeys.a || S.padKeys.b || S.padKeys.start || S.padKeys.up) startAudio();
  }

  function applyKeys() {
    if (!S.e || !S.mod) return;
    var m = S.mod;
    m._set_joyp_up(S.e, 0, !!(S.kbKeys.up || S.padKeys.up));
    m._set_joyp_down(S.e, 0, !!(S.kbKeys.down || S.padKeys.down));
    m._set_joyp_left(S.e, 0, !!(S.kbKeys.left || S.padKeys.left));
    m._set_joyp_right(S.e, 0, !!(S.kbKeys.right || S.padKeys.right));
    m._set_joyp_A(S.e, 0, !!(S.kbKeys.a || S.padKeys.a));
    m._set_joyp_B(S.e, 0, !!(S.kbKeys.b || S.padKeys.b));
    m._set_joyp_start(S.e, 0, !!(S.kbKeys.start || S.padKeys.start));
    m._set_joyp_select(S.e, 0, !!(S.kbKeys.select || S.padKeys.select));
  }

  function pushAudio() {
    if (!S.audioStarted || !S.audioCtx || !S.gainNode) return;
    var effSpeed = (S.ffHeld || S.padKeys.ff) ? Math.max(S.speed, 2.5) : S.speed;
    if (effSpeed > 1.25 && S.startSec > S.audioCtx.currentTime + 0.14) return;
    var sr = S.audioCtx.sampleRate;
    var now = S.audioCtx.currentTime;
    var plus = now + AUDIO_LATENCY;
    S.startSec = S.startSec || plus;
    if (S.startSec >= now) {
      var buf = S.audioCtx.createBuffer(1, AUDIO_FRAMES, sr);
      var c0 = buf.getChannelData(0);
      for (var i = 0; i < AUDIO_FRAMES; i++) c0[i] = S.audioBuf[i];
      var src = S.audioCtx.createBufferSource();
      src.buffer = buf;
      src.connect(S.gainNode);
      src.start(S.startSec);
      S.startSec += AUDIO_FRAMES / sr;
    } else {
      S.startSec = plus;
    }
  }

  function blit() {
    var src = S.fb16, pal = S.pal32, dst = S.img32;
    var n = SCREEN_W * SCREEN_H;
    for (var i = 0; i < n; i++) {
      dst[i] = (pal[src[i] & 511] | 0xff000000) >>> 0;
    }
    S.g2d.putImageData(S.img, 0, 0);
  }

  function frame() {
    if (!S.running || !S.e) return;
    S.raf = requestAnimationFrame(frame);
    pollGamepad();
    applyKeys();
    var nowSec = performance.now() / 1000;
    if (!S.lastSec) S.lastSec = nowSec;
    var delta = Math.min(Math.max(nowSec - S.lastSec, 0), MAX_UPDATE_SEC);
    S.lastSec = nowSec;
    var effSpeed = (S.ffHeld || S.padKeys.ff) ? Math.max(S.speed, 2.5) : S.speed;
    var target = S.mod._emulator_get_secs(S.e) + delta * effSpeed;
    while (true) {
      var ev = S.mod._emulator_run_until_secs(S.e, target);
      if (ev & EVENT_NEW_FRAME) blit();
      if (ev & EVENT_AUDIO) pushAudio();
      if (ev & EVENT_UNTIL) break;
    }
  }

  function init(canvas) {
    S.canvas = canvas;
    canvas.width = SCREEN_W;
    canvas.height = SCREEN_H;
    S.g2d = canvas.getContext("2d");
    S.img = S.g2d.createImageData(SCREEN_W, SCREEN_H);
    S.img32 = new Uint32Array(S.img.data.buffer);
    ensureAudio();
  }

  function destroy() {
    if (S.mod) {
      if (S.jp) { S.mod._joypad_delete(S.jp); S.jp = 0; }
      if (S.e) { S.mod._emulator_delete(S.e); S.e = 0; }
      if (S.romPtr) { S.mod._free(S.romPtr); S.romPtr = 0; }
    }
  }

  function loadROM(bytes) {
    return (async function () {
      if (!window.Binjnes) { console.error("Omnis: binjnes core not found"); return false; }
      if (!S.mod) {
        S.mod = await window.Binjnes({
          locateFile: function (p) { return "js/nes/" + p; }
        });
      }
      stop();
      destroy();
      var rom = new Uint8Array(bytes);
      S.lastRomBytes = rom.slice();
      var size = (rom.byteLength + 0x7fff) & ~0x7fff;
      S.romPtr = S.mod._malloc(size);
      new Uint8Array(S.mod.HEAP8.buffer, S.romPtr, size).fill(0).set(rom);
      ensureAudio();
      var rate = S.audioCtx ? S.audioCtx.sampleRate : 44100;
      S.e = S.mod._emulator_new_simple(S.romPtr, size, rate, AUDIO_FRAMES);
      if (S.e === 0) return false;
      S.jp = S.mod._joypad_new_simple(S.e);
      S.fb16 = new Uint16Array(S.mod.HEAP16.buffer, S.mod._get_frame_buffer_ptr(S.e), S.mod._get_frame_buffer_size(S.e) >> 1);
      S.pal32 = new Uint32Array(S.mod.HEAP32.buffer, S.mod._get_palette_ptr(S.e), S.mod._get_palette_size(S.e) >> 2);
      S.audioBuf = new Float32Array(S.mod.HEAP8.buffer, S.mod._get_audio_buffer_ptr(S.e), S.mod._get_audio_buffer_capacity(S.e));
      S.lastSec = 0; S.startSec = 0; S.running = false;
      applyKeys();
      return true;
    })();
  }

  function reset() {
    if (!S.lastRomBytes) return Promise.resolve(false);
    return loadROM(S.lastRomBytes).then(function (ok) { if (ok) start(); return ok; });
  }

  function start() {
    if (!S.e) return;
    startAudio();
    if (!S.running) { S.running = true; S.lastSec = 0; S.raf = requestAnimationFrame(frame); }
  }

  function stop() {
    S.running = false; S.ffHeld = false;
    if (S.raf) { cancelAnimationFrame(S.raf); S.raf = 0; }
  }

  function setVolume(v) {
    S.volume = Math.max(0, Math.min(1, Number(v)));
    if (S.gainNode && S.audioCtx) S.gainNode.gain.setValueAtTime(S.volume, S.audioCtx.currentTime);
    return S.volume;
  }

  function setSpeed(mult) { S.speed = Math.max(0.5, Math.min(4.0, Number(mult) || 1.0)); }
  function setBinds(b) { if (b) S.binds = Object.assign({}, DEFAULT_BINDS, b); }
  function setCapturingKey(f) { S.capturingKey = !!f; }

  function actionForCode(code) {
    for (var act in S.binds) { if (S.binds[act] === code) return act; }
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
    if (ok) S.lastSec = 0;
    return ok;
  }

  function exportSram() {
    if (!S.e || !S.mod || !S.mod._prg_ram_file_data_new) return null;
    var fd = S.mod._prg_ram_file_data_new();
    if (!fd) return null;
    var res = S.mod._emulator_write_prg_ram(S.e, fd);
    var ptr = S.mod._get_file_data_ptr(fd);
    var sz = S.mod._get_file_data_size(fd);
    var out = (res === 0 && ptr && sz > 0) ? new Uint8Array(S.mod.HEAPU8.buffer, ptr, sz).slice() : null;
    S.mod._file_data_delete(fd);
    return out;
  }

  function importSram(bytes) {
    if (!S.e || !S.mod || !S.mod._prg_ram_file_data_new || !bytes || !bytes.length) return false;
    var fd = S.mod._prg_ram_file_data_new();
    if (!fd) return false;
    var ptr = S.mod._get_file_data_ptr(fd);
    var sz = S.mod._get_file_data_size(fd);
    if (!ptr || sz <= 0) { S.mod._file_data_delete(fd); return false; }
    var dst = new Uint8Array(S.mod.HEAPU8.buffer, ptr, sz);
    dst.fill(0);
    dst.set(bytes.subarray(0, Math.min(bytes.length, sz)));
    var ok = S.mod._emulator_read_prg_ram(S.e, fd) === 0;
    S.mod._file_data_delete(fd);
    return ok;
  }

  function isSramDirty() {
    return !!(S.e && S.mod && S.mod._emulator_was_prg_ram_updated && S.mod._emulator_was_prg_ram_updated(S.e));
  }

  window.OmnisNES = {
    init: init, loadROM: loadROM, start: start, stop: stop, reset: reset,
    exportState: exportState, importState: importState,
    exportSram: exportSram, importSram: importSram, isSramDirty: isSramDirty,
    setVolume: setVolume, setSpeed: setSpeed, setBinds: setBinds,
    setPadBinds: function (pb) { S.padBinds = pb || null; },
    setCapturingKey: setCapturingKey, DEFAULT_BINDS: DEFAULT_BINDS
  };
})();
