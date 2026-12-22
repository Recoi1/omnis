/* Omnis — Unified Native C/C++ Core Driver (omnis_native.dll).
 * Runs SkyEmu (GBA/NDS, MIT) and ares (Genesis/32X/SMS/GG/SG-1000, PCE/SGX, PS1, N64, ISC)
 * natively on a dedicated Rust/C++ OS thread so ROMs NEVER enter WebView2 memory.
 * Exposes: OmnisNativeGBA, OmnisNativeNDS, OmnisGEN, OmnisPCE, OmnisPS1, OmnisN64.
 */
(function () {
  "use strict";

  var AUDIO_LATENCY = 0.08;

  var BIT = {
    up: 0, down: 1, left: 2, right: 3,
    a: 4, b: 5, x: 6, y: 7,
    l: 8, r: 9, l2: 10, r2: 11,
    start: 12, select: 13,
    cUp: 14, cDown: 15, cLeft: 16, cRight: 17
  };

  var BIND_PROFILES = {
    gb: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyX", b: "KeyZ", start: "Enter", select: "ShiftRight", fastForward: "Tab"
    },
    gbc: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyX", b: "KeyZ", start: "Enter", select: "ShiftRight", fastForward: "Tab"
    },
    gba: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyX", b: "KeyZ", l: "KeyA", r: "KeyS",
      start: "Enter", select: "ShiftRight", fastForward: "Tab"
    },
    nes: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyX", b: "KeyZ", start: "Enter", select: "ShiftRight", fastForward: "Tab"
    },
    snes: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyX", b: "KeyZ", x: "KeyS", y: "KeyA", l: "KeyQ", r: "KeyW",
      start: "Enter", select: "ShiftRight", fastForward: "Tab"
    },
    nds: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyX", b: "KeyZ", x: "KeyS", y: "KeyA", l: "KeyQ", r: "KeyW",
      start: "Enter", select: "ShiftRight", fastForward: "Tab"
    },
    gen: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      b: "KeyZ", a: "KeyX", x: "KeyC", l: "KeyA", y: "KeyS", r: "KeyD",
      start: "Enter", select: "ShiftRight", fastForward: "Tab"
    },
    pce: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyX", b: "KeyZ", x: "KeyC", l: "KeyA", y: "KeyS", r: "KeyD",
      start: "Enter", select: "ShiftRight", fastForward: "Tab"
    },
    ps1: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyZ", b: "KeyA", x: "KeyX", y: "KeyS",
      l: "KeyQ", r: "KeyW", l2: "Digit1", r2: "Digit2",
      start: "Enter", select: "ShiftRight", fastForward: "Tab"
    },
    ps2: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyZ", b: "KeyA", x: "KeyX", y: "KeyS",
      l: "KeyQ", r: "KeyW", l2: "Digit1", r2: "Digit2",
      start: "Enter", select: "ShiftRight", fastForward: "Tab"
    },
    n64: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyX", b: "KeyZ", l: "KeyQ", r: "KeyW", l2: "KeyA",
      cUp: "KeyI", cDown: "KeyK", cLeft: "KeyJ", cRight: "KeyL",
      start: "Enter", fastForward: "Tab"
    },
    ws: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyX", b: "KeyZ", l: "KeyW", r: "KeyD", l2: "KeyS", r2: "KeyA",
      start: "Enter", fastForward: "Tab"
    },
    a26: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyZ", start: "Enter", select: "ShiftRight", fastForward: "Tab"
    },
    a52: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyZ", b: "KeyX", start: "Enter", select: "ShiftRight", fastForward: "Tab"
    },
    cv: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyZ", b: "KeyX", start: "Enter", select: "ShiftRight", fastForward: "Tab"
    },
    msx: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyZ", b: "KeyX", start: "Enter", select: "ShiftRight", fastForward: "Tab"
    },
    neogeo: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyZ", b: "KeyX", x: "KeyA", y: "KeyS",
      start: "Enter", select: "ShiftRight", fastForward: "Tab"
    },
    ngp: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyX", b: "KeyZ", start: "Enter", fastForward: "Tab"
    },
    lynx: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyX", b: "KeyZ", l: "KeyA", r: "KeyS", start: "Enter", fastForward: "Tab"
    },
    sv: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyX", b: "KeyZ", start: "Enter", select: "ShiftRight", fastForward: "Tab"
    },
    gw: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyX", b: "KeyZ", start: "Enter", select: "ShiftRight", fastForward: "Tab"
    },
    o2: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyZ", b: "KeyX", x: "KeyC", start: "Enter", select: "ShiftRight", fastForward: "Tab"
    },
    chip8: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyZ", b: "KeyX", x: "KeyC", y: "KeyQ",
      l: "KeyE", r: "KeyR", l2: "KeyA", r2: "KeyS",
      start: "Enter", select: "ShiftRight", cUp: "KeyF", cDown: "KeyV", fastForward: "Tab"
    },
    spec: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyZ", b: "Space", start: "Enter", select: "ShiftRight", fastForward: "Tab"
    },
    sc3000: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyZ", b: "KeyX", start: "Enter", fastForward: "Tab"
    },
    myvision: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyZ", b: "KeyX", x: "KeyC", y: "KeyA", start: "Enter", fastForward: "Tab"
    },
    pcv2: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyX", b: "KeyZ", x: "KeyA", y: "KeyS", start: "Enter", fastForward: "Tab"
    },
    mcd: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      b: "KeyZ", a: "KeyX", x: "KeyC", l: "KeyA", y: "KeyS", r: "KeyD",
      start: "Enter", select: "ShiftRight", fastForward: "Tab"
    },
    c64: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyZ", b: "Space", start: "Enter", select: "ShiftRight", fastForward: "Tab"
    },
    a78: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyZ", b: "KeyX", start: "Enter", select: "ShiftRight", fastForward: "Tab"
    },
    vb: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyX", b: "KeyZ", x: "KeyQ", y: "KeyW",
      l: "KeyI", r: "KeyK", l2: "KeyJ", r2: "KeyL",
      start: "Enter", select: "ShiftRight", fastForward: "Tab"
    },
    pokemini: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyX", b: "KeyZ", x: "KeyC", start: "Enter", fastForward: "Tab"
    },
    cpc: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyZ", b: "Space", start: "Enter", select: "ShiftRight", fastForward: "Tab"
    },
    vic20: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyZ", b: "Space", start: "Enter", select: "ShiftRight", fastForward: "Tab"
    },
    gc: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyX", b: "KeyZ", x: "KeyS", y: "KeyA", l: "KeyQ", r: "KeyW", l2: "KeyE",
      start: "Enter", fastForward: "Tab"
    },
    "3ds": {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyX", b: "KeyZ", x: "KeyS", y: "KeyA", l: "KeyQ", r: "KeyW",
      start: "Enter", select: "ShiftRight", fastForward: "Tab"
    },
    psp: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyZ", b: "KeyA", x: "KeyX", y: "KeyS", l: "KeyQ", r: "KeyW",
      start: "Enter", select: "ShiftRight", fastForward: "Tab"
    },
    dc: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyX", b: "KeyZ", x: "KeyS", y: "KeyA", l: "KeyQ", r: "KeyW",
      start: "Enter", fastForward: "Tab"
    },
    sat: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      b: "KeyZ", a: "KeyX", x: "KeyC", l: "KeyA", y: "KeyS", r: "KeyD", l2: "KeyQ", r2: "KeyW",
      start: "Enter", fastForward: "Tab"
    },
    x360: {
      up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
      a: "KeyZ", b: "KeyX", x: "KeyA", y: "KeyS", l: "KeyQ", r: "KeyW", l2: "Digit1", r2: "Digit2",
      start: "Enter", select: "ShiftRight", fastForward: "Tab"
    }
  };

  var S = {
    sys: "",
    loaded: false,
    running: false,
    stepping: false,
    raf: 0,
    lastMs: 0,
    accumMs: 0,
    w: 320,
    h: 240,
    sampleRate: 48000,
    canvas: null,
    g2d: null,
    img: null,
    audioCtx: null,
    gainNode: null,
    startSec: 0,
    audioStarted: false,
    kbKeys: {},
    padKeys: {},
    padBinds: null,
    padLx: 0,
    padLy: 0,
    padRx: 0,
    padRy: 0,
    padLt: 0,
    padRt: 0,
    binds: Object.assign({}, BIND_PROFILES.nds),
    volume: 1.0,
    audioLatencySec: 0.06,
    speed: 1.0,
    ffHeld: false,
    capturingKey: false,
    touchDown: false,
    touchX: 0,
    touchY: 0,
    touchBound: false,
    fpsFrames: 0,
    fpsLastMs: 0,
    fps: 0,
    turboA: false,
    turboB: false,
    turboHz: 0,
    turboTick: 0,
    mirrorControls: false,
    dsLayout: "stacked",
    dsSrcCanvas: null,
    dsSrcCtx: null,
    dsSrcImg: null,
    dsSrcW: 0,
    dsSrcH: 0,
    mediaDest: null,
    lastPatched: null,
    lastError: ""
  };

  function invoke(cmd, args) {
    if (typeof window.__TAURI__ === "undefined" || !window.__TAURI__.core) {
      return Promise.reject(new Error("Native cores require Omnis desktop app"));
    }
    return window.__TAURI__.core.invoke(cmd, args || {});
  }

  function ensureAudio() {
    if (!S.audioCtx) {
      var AC = window.AudioContext || window.webkitAudioContext;
      if (AC) {
        S.audioCtx = new AC();
        S.gainNode = S.audioCtx.createGain();
        S.gainNode.gain.value = S.volume;
        if (!(window.OmnisAudio && window.OmnisAudio.attach(S.audioCtx, S.gainNode))) {
          S.gainNode.connect(S.audioCtx.destination);
        }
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
    var mapped = window.OmnisGamepad.mapActions(S.sys || "nds", S.padBinds);
    S.padKeys = mapped;
    S.padLx = mapped.lx || 0;
    S.padLy = mapped.ly || 0;
    S.padRx = mapped.rx || 0;
    S.padRy = mapped.ry || 0;
    S.padLt = mapped.lt || 0;
    S.padRt = mapped.rt || 0;
    if (S.padKeys.a || S.padKeys.b || S.padKeys.start || S.padKeys.up) startAudio();
  }

  function buildInput() {
    S.turboTick = (S.turboTick + 1) & 0x7FFFFFFF;
    var mask = 0;
    for (var k in BIT) {
      if (S.kbKeys[k] || S.padKeys[k]) mask |= (1 << BIT[k]);
    }
    if (S.turboHz > 0) {
      var halfPeriod = Math.max(1, Math.round(30 / S.turboHz));
      var pulseOn = ((Math.floor(S.turboTick / halfPeriod)) & 1) === 0;
      if (!pulseOn) {
        if (S.turboA) mask &= ~(1 << BIT.a);
        if (S.turboB) mask &= ~(1 << BIT.b);
      }
    }
    var lx = S.padLx;
    var ly = S.padLy;
    var rx = S.padRx;
    var ry = S.padRy;
    var lt = S.padLt;
    var rt = S.padRt;
    // Mirror keyboard directions onto left analog stick for 3D analog consoles
    if ((S.sys === "n64" || S.sys === "ps2" || S.sys === "gc" || S.sys === "3ds" || S.sys === "psp" || S.sys === "dc" || S.sys === "x360") && lx === 0 && ly === 0) {
      if (S.kbKeys.left) lx = -32000;
      else if (S.kbKeys.right) lx = 32000;
      if (S.kbKeys.up) ly = -32000;
      else if (S.kbKeys.down) ly = 32000;
    }
    // Mirror keyboard L/R onto analog triggers for GameCube / Dreamcast / Xbox 360 when no controller trigger pressed
    if (S.sys === "gc" || S.sys === "dc" || S.sys === "x360") {
      if (lt === 0 && (S.kbKeys.l || S.kbKeys.l2)) lt = 32767;
      if (rt === 0 && (S.kbKeys.r || S.kbKeys.r2)) rt = 32767;
    }
    if (S.mirrorControls) {
      var swapBits = function (m, b1, b2) {
        var v1 = (m >> b1) & 1, v2 = (m >> b2) & 1;
        m &= ~((1 << b1) | (1 << b2));
        if (v1) m |= (1 << b2);
        if (v2) m |= (1 << b1);
        return m;
      };
      mask = swapBits(mask, BIT.left, BIT.right);
      mask = swapBits(mask, BIT.l, BIT.r);
      mask = swapBits(mask, BIT.l2, BIT.r2);
      mask = swapBits(mask, BIT.cLeft, BIT.cRight);
      lx = -lx;
      rx = -rx;
      var tmpT = lt; lt = rt; rt = tmpT;
    }
    var outInp = {
      buttons: mask >>> 0,
      lx: lx,
      ly: ly,
      rx: rx,
      ry: ry,
      lt: lt,
      rt: rt,
      tx: S.touchX,
      ty: S.touchY,
      touchDown: (S.sys === "nds" || S.sys === "3ds" || S.sys === "gw") && S.touchDown
    };
    return (window.OmnisGameplay && window.OmnisGameplay.filterInput) ? window.OmnisGameplay.filterInput(outInp) : outInp;
  }

  function pushAudio(pcm, frames) {
    if (!S.audioStarted || !S.audioCtx || !S.gainNode || frames <= 0) return;
    var effSpeed = (S.ffHeld || S.padKeys.ff) ? Math.max(S.speed, 2.0) : S.speed;
    if (effSpeed > 1.25 && S.startSec > S.audioCtx.currentTime + 0.14) return;
    var sr = S.sampleRate || 48000;
    var lat = S.audioLatencySec || AUDIO_LATENCY;
    var now = S.audioCtx.currentTime;
    var plus = now + lat;
    S.startSec = S.startSec || plus;
    if (S.startSec < now - 0.04) S.startSec = plus;
    if (S.startSec > now + Math.max(0.22, lat * 3)) return;

    var buf = S.audioCtx.createBuffer(2, frames, sr);
    var c0 = buf.getChannelData(0), c1 = buf.getChannelData(1);
    for (var i = 0; i < frames; i++) {
      c0[i] = pcm[i * 2] / 32768;
      c1[i] = pcm[i * 2 + 1] / 32768;
    }
    var src = S.audioCtx.createBufferSource();
    src.buffer = buf;
    src.connect(S.gainNode);
    src.start(S.startSec);
    S.startSec += frames / sr;
  }

  function presentFrame(buf) {
    if (!buf || buf.byteLength < 16 || !S.canvas || !S.g2d) return;
    var hdr = new Uint32Array(buf, 0, 4);
    var w = hdr[0], h = hdr[1], af = hdr[2];
    var fbBytes = w * h * 4;
    if (w > 0 && h > 0 && 16 + fbBytes <= buf.byteLength) {
      var fb = new Uint8Array(buf, 16, fbBytes);
      var isDual = (S.sys === "nds" || S.sys === "3ds") && S.dsLayout && S.dsLayout !== "stacked" && h >= 2;
      if (isDual) {
        if (!S.dsSrcCanvas) {
          S.dsSrcCanvas = document.createElement("canvas");
          S.dsSrcCtx = S.dsSrcCanvas.getContext("2d");
        }
        if (S.dsSrcW !== w || S.dsSrcH !== h || !S.dsSrcImg) {
          S.dsSrcW = w; S.dsSrcH = h;
          S.dsSrcCanvas.width = w;
          S.dsSrcCanvas.height = h;
          S.dsSrcImg = S.dsSrcCtx.createImageData(w, h);
        }
        S.dsSrcImg.data.set(fb);
        S.dsSrcCtx.putImageData(S.dsSrcImg, 0, 0);
        var halfH = h >> 1;
        var outW = w, outH = h;
        if (S.dsLayout === "side") { outW = w * 2; outH = halfH; }
        else if (S.dsLayout === "hybrid") { outW = w * 3; outH = h; }
        if (S.canvas.width !== outW || S.canvas.height !== outH) {
          S.w = outW; S.h = outH;
          S.canvas.width = outW;
          S.canvas.height = outH;
          S.g2d = S.canvas.getContext("2d");
          S.g2d.imageSmoothingEnabled = false;
        }
        if (S.dsLayout === "side") {
          S.g2d.drawImage(S.dsSrcCanvas, 0, 0, w, halfH, 0, 0, w, halfH);
          S.g2d.drawImage(S.dsSrcCanvas, 0, halfH, w, halfH, w, 0, w, halfH);
        } else if (S.dsLayout === "hybrid") {
          S.g2d.fillStyle = "#080305";
          S.g2d.fillRect(0, 0, outW, outH);
          S.g2d.drawImage(S.dsSrcCanvas, 0, 0, w, halfH, 0, 0, w * 2, h);
          S.g2d.drawImage(S.dsSrcCanvas, 0, halfH, w, halfH, w * 2, halfH, w, halfH);
        } else if (S.dsLayout === "swap") {
          S.g2d.drawImage(S.dsSrcCanvas, 0, halfH, w, halfH, 0, 0, w, halfH);
          S.g2d.drawImage(S.dsSrcCanvas, 0, 0, w, halfH, 0, halfH, w, halfH);
        }
      } else {
        if (S.w !== w || S.h !== h || S.canvas.width !== w || S.canvas.height !== h || !S.img) {
          S.w = w; S.h = h;
          S.canvas.width = w;
          S.canvas.height = h;
          S.g2d = S.canvas.getContext("2d");
          S.img = S.g2d.createImageData(w, h);
        }
        S.img.data.set(fb);
        S.g2d.putImageData(S.img, 0, 0);
      }
      S.fpsFrames++;
      var now = performance.now();
      if (!S.fpsLastMs) S.fpsLastMs = now;
      else if (now - S.fpsLastMs >= 500) {
        S.fps = Math.round((S.fpsFrames * 1000) / (now - S.fpsLastMs));
        S.fpsFrames = 0;
        S.fpsLastMs = now;
      }
    }
    var audOff = 16 + fbBytes;
    if (af > 0 && audOff + af * 4 <= buf.byteLength) {
      var pcm = new Int16Array(buf, audOff, af * 2);
      pushAudio(pcm, af);
    }
  }

  function tick(nowMs) {
    if (!S.running || !S.loaded) return;
    S.raf = requestAnimationFrame(tick);

    if (!S.lastMs) S.lastMs = nowMs;
    var dt = Math.min(Math.max(nowMs - S.lastMs, 0), 60);
    S.lastMs = nowMs;

    var frameMs = 1000 / 60;
    var effSpeed = (S.ffHeld || S.padKeys.ff) ? Math.max(S.speed, 2.0) : S.speed;
    S.accumMs += dt * effSpeed;

    if (S.stepping || S.accumMs < frameMs) return;
    var steps = Math.min(Math.floor(S.accumMs / frameMs), (S.speed > 1.2 || S.ffHeld || S.padKeys.ff) ? 2 : 1);
    S.accumMs -= steps * frameMs;
    if (S.accumMs > frameMs * 2) S.accumMs = 0;

    S.stepping = true;
    pollGamepad();
    var inp = buildInput();

    (async function () {
      try {
        var lastBuf = null;
        for (var i = 0; i < steps; i++) {
          if (!S.running || !S.loaded) break;
          lastBuf = await invoke("native_step", inp);
        }
        if (lastBuf && S.running && S.loaded) {
          var ab = lastBuf instanceof ArrayBuffer ? lastBuf : (lastBuf.buffer || null);
          if (ab) presentFrame(ab);
        }
      } catch (e) {
        console.error("Omnis native step error:", e);
      } finally {
        S.stepping = false;
      }
    })();
  }

  function updateTouchFromEvent(e) {
    if (!S.canvas || (S.sys !== "nds" && S.sys !== "3ds")) return;
    var rect = S.canvas.getBoundingClientRect();
    var nx = (e.clientX - rect.left) / rect.width;
    var ny = (e.clientY - rect.top) / rect.height;
    var r = { x: 0, y: 0.5, w: 1, h: 0.5 };
    if (S.dsLayout === "side") r = { x: 0.5, y: 0, w: 0.5, h: 1.0 };
    else if (S.dsLayout === "hybrid") r = { x: 2 / 3, y: 0.5, w: 1 / 3, h: 0.5 };
    else if (S.dsLayout === "swap") r = { x: 0, y: 0, w: 1, h: 0.5 };
    if (nx >= r.x && nx <= r.x + r.w && ny >= r.y && ny <= r.y + r.h) {
      S.touchX = (nx - r.x) / r.w;
      S.touchY = (ny - r.y) / r.h;
      S.touchDown = true;
    } else {
      S.touchDown = false;
    }
  }

  function bindTouch(canvas) {
    if (S.touchBound) return;
    S.touchBound = true;
    canvas.addEventListener("pointerdown", function (e) {
      if (!S.running || (S.sys !== "nds" && S.sys !== "3ds" && S.sys !== "gw")) return;
      startAudio();
      updateTouchFromEvent(e);
    });
    canvas.addEventListener("pointermove", function (e) {
      if (!S.running || (S.sys !== "nds" && S.sys !== "3ds" && S.sys !== "gw") || !S.touchDown) return;
      updateTouchFromEvent(e);
    });
    window.addEventListener("pointerup", function () { S.touchDown = false; });
  }

  function start() {
    if (!S.loaded) return;
    startAudio();
    if (!S.running) {
      S.running = true;
      S.lastMs = 0;
      S.accumMs = 0;
      S.raf = requestAnimationFrame(tick);
    }
  }

  function stop() {
    S.running = false;
    S.ffHeld = false;
    S.touchDown = false;
    if (S.raf) { cancelAnimationFrame(S.raf); S.raf = 0; }
  }

  function setVolume(v) {
    S.volume = Math.max(0, Math.min(1, Number(v)));
    if (S.gainNode && S.audioCtx) S.gainNode.gain.setValueAtTime(S.volume, S.audioCtx.currentTime);
  }

  function setSpeed(mult) {
    S.speed = Math.max(0.25, Math.min(4.0, Number(mult) || 1.0));
  }

  function stepOneFrame() {
    if (!S.loaded) return;
    stop();
    stepOnce();
  }

  function matchBind(code) {
    for (var k in S.binds) {
      if (S.binds[k] === code) return k;
    }
    return null;
  }

  function onKey(e, down) {
    if (!S.running || S.capturingKey) return;
    var act = matchBind(e.code);
    if (!act) return;
    if (down) startAudio();
    if (act === "fastForward") S.ffHeld = down;
    else S.kbKeys[act] = down;
    e.preventDefault();
  }
  window.addEventListener("keydown", function (e) { onKey(e, true); });
  window.addEventListener("keyup", function (e) { onKey(e, false); });
  window.addEventListener("blur", function () { S.kbKeys = {}; S.ffHeld = false; S.touchDown = false; });

  function makeDriver(sysId, w, h) {
    var defBinds = BIND_PROFILES[sysId] || BIND_PROFILES.nds;
    if (S.mirrorControls) {
      var swapBits = function (m, b1, b2) {
        var v1 = (m >> b1) & 1, v2 = (m >> b2) & 1;
        m &= ~((1 << b1) | (1 << b2));
        if (v1) m |= (1 << b2);
        if (v2) m |= (1 << b1);
        return m;
      };
      mask = swapBits(mask, BIT.left, BIT.right);
      mask = swapBits(mask, BIT.l, BIT.r);
      mask = swapBits(mask, BIT.l2, BIT.r2);
      mask = swapBits(mask, BIT.cLeft, BIT.cRight);
      lx = -lx;
      rx = -rx;
      var tmpT = lt; lt = rt; rt = tmpT;
    }
    return {
      DEFAULT_BINDS: defBinds,
      getLastError: function () { return S.lastError; },
      init: function (canvas) {
        S.canvas = canvas;
        S.w = w; S.h = h;
        canvas.width = w;
        canvas.height = h;
        S.g2d = canvas.getContext("2d");
        S.img = S.g2d.createImageData(w, h);
        ensureAudio();
        bindTouch(canvas);
      },
      loadPath: async function (romPath, optsOrBios) {
        stop();
        S.loaded = false;
        S.stepping = false;
        S.lastError = "";
        S.sys = sysId;
        var biosPath = typeof optsOrBios === "string" ? optsOrBios : (optsOrBios && optsOrBios.biosPath ? optsOrBios.biosPath : null);
        var patchPath = (optsOrBios && typeof optsOrBios === "object" && optsOrBios.patchPath) ? optsOrBios.patchPath : null;
        var resScale = (optsOrBios && typeof optsOrBios === "object" && optsOrBios.resScale) ? Number(optsOrBios.resScale) : 1;
        var widescreen = !!(optsOrBios && typeof optsOrBios === "object" && optsOrBios.widescreen);
        var customTextures = !!(optsOrBios && typeof optsOrBios === "object" && optsOrBios.customTextures);
        var runAhead = (optsOrBios && typeof optsOrBios === "object" && optsOrBios.runAhead) ? Number(optsOrBios.runAhead) : 0;
        S.lastPatched = null;
        try {
          var res = await invoke("native_load", {
            sys: sysId,
            path: romPath,
            biosPath: biosPath || null,
            patchPath: patchPath || null,
            resScale: resScale,
            widescreen: widescreen,
            customTextures: customTextures,
            runAhead: runAhead
          });
          if (!res || !res.ok) {
            S.lastError = (res && res.error) ? res.error : ("failed to boot " + sysId.toUpperCase());
            return false;
          }
          S.lastPatched = res.patched || null;
          S.sampleRate = res.sample_rate || 48000;
          S.loaded = true;
          S.lastMs = 0; S.accumMs = 0; S.startSec = 0; S.touchDown = false;
          S.kbKeys = {}; S.padKeys = {};
          return true;
        } catch (e) {
          S.lastError = String(e && e.message ? e.message : e);
          return false;
        }
      },
      saveState: async function (romPath, slot) {
        if (!S.loaded) return { ok: false, error: "no game loaded" };
        var sl = (slot === 0) ? 0 : (Number(slot) || 1);
        return await invoke("native_save_state", { romPath: romPath, slot: sl });
      },
      loadState: async function (romPath, slot) {
        if (!S.loaded) return { ok: false, error: "no game loaded" };
        var sl = (slot === 0) ? 0 : (Number(slot) || 1);
        return await invoke("native_load_state", { romPath: romPath, slot: sl });
      },
      discInfo: async function () {
        if (!S.loaded) return { count: 0, index: 0 };
        return await invoke("native_disc_info");
      },
      discSwap: async function (index) {
        if (!S.loaded) return { ok: false };
        return await invoke("native_disc_swap", { index: Number(index) || 0 });
      },
      rewind: async function () {
        if (!S.loaded) return { ok: false };
        return await invoke("native_rewind");
      },
      applyCheats: async function (cheats) {
        if (!S.loaded) return { ok: false };
        return await invoke("native_apply_cheats", { cheats: cheats || [] });
      },
      getStats: function () { return { fps: S.fps, w: S.w, h: S.h }; },
      getLastPatched: function () { return S.lastPatched; },
      getAudioMediaStream: function () {
        ensureAudio();
        if (!S.audioCtx || !S.gainNode || !S.audioCtx.createMediaStreamDestination) return null;
        if (!S.mediaDest) {
          S.mediaDest = S.audioCtx.createMediaStreamDestination();
          S.gainNode.connect(S.mediaDest);
        }
        return S.mediaDest.stream;
      },
      reset: async function () {
        if (!S.loaded) return false;
        await invoke("native_reset");
        start();
        return true;
      },
      start: start,
      stepOneFrame: stepOneFrame,
      stop: function () {
        stop();
      },
      unload: function () {
        stop();
        if (S.loaded) {
          S.loaded = false;
          invoke("native_unload").catch(function () {});
        }
      },
      setVolume: setVolume,
      setAudioLatency: function (ms) {
        var clamped = Math.max(30, Math.min(150, Number(ms) || 60));
        S.audioLatencySec = clamped / 1000;
      },
      setSpeed: setSpeed,
      setTurbo: function (opts) {
        S.turboA = !!(opts && opts.a);
        S.turboB = !!(opts && opts.b);
        S.turboHz = (opts && Number(opts.hz)) ? Number(opts.hz) : 0;
      },
      setMirrorControls: function (on) {
        S.mirrorControls = !!on;
      },
      setDsLayout: function (mode) {
        S.dsLayout = mode || "stacked";
      },
      setRunAhead: function (frames) {
        if (S.loaded) invoke("native_set_runahead", { frames: Number(frames) || 0 }).catch(function () {});
      },
      setBinds: function (b) { if (b) S.binds = Object.assign({}, defBinds, b); },
      setPadBinds: function (pb) { S.padBinds = pb || null; },
      setCapturingKey: function (f) { S.capturingKey = !!f; }
    };
  }

  window.OmnisNativeGB   = makeDriver("gb", 160, 144);
  window.OmnisNativeGBC  = makeDriver("gbc", 160, 144);
  window.OmnisNativeGBA  = makeDriver("gba", 240, 160);
  window.OmnisNativeNES  = makeDriver("nes", 256, 240);
  window.OmnisNativeSNES = makeDriver("snes", 256, 224);
  window.OmnisNativeNDS  = makeDriver("nds", 256, 384);
  window.OmnisGEN       = makeDriver("gen", 320, 224);
  window.OmnisPCE       = makeDriver("pce", 256, 240);
  window.OmnisPS1       = makeDriver("ps1", 320, 240);
  window.OmnisPS2       = makeDriver("ps2", 640, 448);
  window.OmnisN64       = makeDriver("n64", 320, 240);
  window.OmnisWS        = makeDriver("ws", 224, 144);
  window.OmnisA26       = makeDriver("a26", 160, 210);
  window.OmnisA52       = makeDriver("a52", 320, 240);
  window.OmnisCV        = makeDriver("cv", 256, 192);
  window.OmnisMSX       = makeDriver("msx", 256, 192);
  window.OmnisNeoGeo    = makeDriver("neogeo", 320, 224);
  window.OmnisNGP       = makeDriver("ngp", 160, 152);
  window.OmnisLynx      = makeDriver("lynx", 160, 102);
  window.OmnisSV        = makeDriver("sv", 160, 160);
  window.OmnisGW        = makeDriver("gw", 320, 240);
  window.OmnisO2        = makeDriver("o2", 340, 250);
  window.OmnisChip8     = makeDriver("chip8", 128, 64);
  window.OmnisSpec      = makeDriver("spec", 352, 296);
  window.OmnisSC3000    = makeDriver("sc3000", 284, 243);
  window.OmnisMyVision  = makeDriver("myvision", 284, 243);
  window.OmnisPCV2      = makeDriver("pcv2", 224, 144);
  window.OmnisMCD       = makeDriver("mcd", 320, 224);
  window.OmnisC64       = makeDriver("c64", 392, 272);
  window.OmnisA78       = makeDriver("a78", 320, 240);
  window.OmnisVB        = makeDriver("vb", 384, 224);
  window.OmnisPokeMini  = makeDriver("pokemini", 96, 64);
  window.OmnisCPC       = makeDriver("cpc", 768, 272);
  window.OmnisVIC20     = makeDriver("vic20", 232, 272);
  window.OmnisGC        = makeDriver("gc", 640, 480);
  window.Omnis3DS       = makeDriver("3ds", 400, 480);
  window.OmnisPSP       = makeDriver("psp", 480, 272);
  window.OmnisDC        = makeDriver("dc", 640, 480);
  window.OmnisSAT       = makeDriver("sat", 320, 224);
  window.OmnisX360      = makeDriver("x360", 1280, 720);
  window.OmnisNativeFor = function (sysId) { return makeDriver(sysId, 320, 240); };
})();
