/* Omnis — SNES driver backed by LakeSnes (MIT).
 * 512x448 RGBA framebuffer, stereo Web Audio GainNode, full 12-button SNES pad,
 * Fast-Forward, rebindable keys, and automatic Gamepad support.
 */
(function () {
  "use strict";

  var SCREEN_W = 512, SCREEN_H = 448;
  var AUDIO_LATENCY = 0.08;

  // LakeSnes button bit indices: 0=B, 1=Y, 2=Select, 3=Start, 4=Up, 5=Down, 6=Left, 7=Right, 8=A, 9=X, 10=L, 11=R
  var BTN_IDX = { b: 0, y: 1, select: 2, start: 3, up: 4, down: 5, left: 6, right: 7, a: 8, x: 9, l: 10, r: 11 };

  var DEFAULT_BINDS = {
    up: "ArrowUp",
    down: "ArrowDown",
    left: "ArrowLeft",
    right: "ArrowRight",
    a: "KeyX",
    b: "KeyZ",
    x: "KeyS",
    y: "KeyA",
    l: "KeyQ",
    r: "KeyW",
    start: "Enter",
    select: "ShiftRight",
    fastForward: "Tab"
  };

  var S = {
    mod: null, loaded: false, lastRomBytes: null, isPal: false,
    canvas: null, g2d: null, img: null,
    audioCtx: null, gainNode: null, startSec: 0, audioStarted: false,
    running: false, raf: 0, lastMs: 0, accumMs: 0,
    kbKeys: {}, padKeys: {},
    binds: Object.assign({}, DEFAULT_BINDS),
    volume: 1.0, speed: 1.0, ffHeld: false, capturingKey: false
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
    S.padKeys = window.OmnisGamepad.mapActions("snes", S.padBinds);
    if (S.padKeys.a || S.padKeys.b || S.padKeys.start || S.padKeys.up) startAudio();
  }

  function applyKeys() {
    if (!S.loaded || !S.mod) return;
    for (var k in BTN_IDX) {
      S.mod._snes_core_set_button(BTN_IDX[k], (S.kbKeys[k] || S.padKeys[k]) ? 1 : 0);
    }
  }

  function pushAudio(samplesPerFrame) {
    if (!S.audioStarted || !S.audioCtx || !S.gainNode || !samplesPerFrame) return;
    var effSpeed = (S.ffHeld || S.padKeys.ff) ? Math.max(S.speed, 2.5) : S.speed;
    if (effSpeed > 1.25 && S.startSec > S.audioCtx.currentTime + 0.14) return;
    var sr = S.audioCtx.sampleRate;
    var now = S.audioCtx.currentTime;
    var plus = now + AUDIO_LATENCY;
    S.startSec = S.startSec || plus;
    if (S.startSec < now - 0.05) S.startSec = plus;
    if (S.startSec > now + 0.25) return;

    var ptr = S.mod._snes_core_audio_ptr();
    var pcm = new Int16Array(S.mod.HEAP16.buffer, ptr, samplesPerFrame * 2);
    var buf = S.audioCtx.createBuffer(2, samplesPerFrame, sr);
    var c0 = buf.getChannelData(0), c1 = buf.getChannelData(1);
    for (var i = 0; i < samplesPerFrame; i++) {
      c0[i] = pcm[i * 2] / 32768;
      c1[i] = pcm[i * 2 + 1] / 32768;
    }
    var src = S.audioCtx.createBufferSource();
    src.buffer = buf;
    src.connect(S.gainNode);
    src.start(S.startSec);
    S.startSec += samplesPerFrame / sr;
  }

  function blit() {
    var ptr = S.mod._snes_core_fb_ptr();
    var fb = new Uint8Array(S.mod.HEAPU8.buffer, ptr, SCREEN_W * SCREEN_H * 4);
    S.img.data.set(fb);
    S.g2d.putImageData(S.img, 0, 0);
  }

  function frame(nowMs) {
    if (!S.running || !S.loaded) return;
    S.raf = requestAnimationFrame(frame);
    pollGamepad();
    applyKeys();

    if (!S.lastMs) S.lastMs = nowMs;
    var dt = Math.min(Math.max(nowMs - S.lastMs, 0), 80);
    S.lastMs = nowMs;

    var fps = S.isPal ? 50 : 60.0988;
    var frameMs = 1000 / fps;
    var effSpeed = (S.ffHeld || S.padKeys.ff) ? Math.max(S.speed, 2.5) : S.speed;
    S.accumMs += dt * effSpeed;

    var sr = S.audioCtx ? S.audioCtx.sampleRate : 44100;
    var spf = Math.round(sr / fps);
    var steps = 0;
    while (S.accumMs >= frameMs && steps < 4) {
      S.mod._snes_core_run_frame(spf);
      pushAudio(spf);
      S.accumMs -= frameMs;
      steps++;
    }
    if (steps > 0) blit();
  }

  function init(canvas) {
    S.canvas = canvas;
    canvas.width = SCREEN_W;
    canvas.height = SCREEN_H;
    S.g2d = canvas.getContext("2d");
    S.img = S.g2d.createImageData(SCREEN_W, SCREEN_H);
    ensureAudio();
  }

  function loadROM(bytes) {
    return (async function () {
      if (!window.LakeSnes) { console.error("Omnis: LakeSnes core not found"); return false; }
      if (!S.mod) {
        S.mod = await window.LakeSnes({
          locateFile: function (p) { return "js/snes/" + p; }
        });
      }
      stop();
      var rom = new Uint8Array(bytes);
      S.lastRomBytes = rom.slice();
      var ptr = S.mod._malloc(rom.byteLength);
      new Uint8Array(S.mod.HEAP8.buffer, ptr, rom.byteLength).set(rom);
      var ok = S.mod._snes_core_load(ptr, rom.byteLength);
      S.mod._free(ptr);
      if (!ok) { S.loaded = false; return false; }
      S.loaded = true;
      S.isPal = !!S.mod._snes_core_is_pal();
      S.lastMs = 0; S.accumMs = 0; S.startSec = 0;
      applyKeys();
      return true;
    })();
  }

  function reset() {
    if (!S.loaded || !S.mod) return Promise.resolve(false);
    S.mod._snes_core_reset();
    start();
    return Promise.resolve(true);
  }

  function start() {
    if (!S.loaded) return;
    startAudio();
    if (!S.running) { S.running = true; S.lastMs = 0; S.accumMs = 0; S.raf = requestAnimationFrame(frame); }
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

  window.OmnisSNES = {
    init: init, loadROM: loadROM, start: start, stop: stop, reset: reset,
    setVolume: setVolume, setSpeed: setSpeed, setBinds: setBinds,
    setPadBinds: function (pb) { S.padBinds = pb || null; },
    setCapturingKey: setCapturingKey, DEFAULT_BINDS: DEFAULT_BINDS
  };
})();
