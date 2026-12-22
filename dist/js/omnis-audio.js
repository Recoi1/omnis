/* Omnis Real-Time Retro Audio Studio (WebAudio 5-Band EQ + Spatial Reverb + OST Track Recorder)
 *
 * Splices cleanly between omnis-native.js `gainNode` and `audioCtx.destination`:
 *   - 5-Band Parametric EQ (80Hz, 250Hz, 1kHz, 4kHz, 10kHz)
 *   - Presets: Flat Original, Warm CRT Speaker, Headphone Spatial, Arcade Bass Boost, Crisp Chiptune
 *   - 1-Click OST Track Recorder (captures clean lossless-grade audio straight to Documents\Omnis\soundtracks\*.webm)
 */
(function () {
  "use strict";

  var PRESETS = {
    flat:     { label: "Flat Original",     bands: [0, 0, 0, 0, 0],     reverb: 0.0  },
    crt:      { label: "Warm CRT Speaker",  bands: [4, 3, 1, -2, -5],   reverb: 0.08 },
    spatial:  { label: "Headphone Spatial", bands: [2, 1, 0, 2, 3],     reverb: 0.28 },
    arcade:   { label: "Arcade Bass Boost", bands: [7, 4, 0, 2, 4],     reverb: 0.14 },
    chiptune: { label: "Crisp Chiptune",    bands: [1, -2, 2, 4, 3],    reverb: 0.04 }
  };
  var FREQS = [80, 250, 1000, 4000, 10000];

  var ctx = null;
  var filters = [];
  var dryGain = null;
  var wetGain = null;
  var convolver = null;
  var recDest = null;
  var ostRec = null;
  var ostChunks = [];
  var ostGameName = "Game";
  var curPreset = "flat";
  var curBands = [0, 0, 0, 0, 0];
  var curReverb = 0;

  try {
    var saved = JSON.parse(localStorage.getItem("omnis.audioStudio.v1") || "null");
    if (saved && saved.preset) {
      curPreset = saved.preset;
      curBands = Array.isArray(saved.bands) && saved.bands.length === 5 ? saved.bands : [0, 0, 0, 0, 0];
      curReverb = Number(saved.reverb) || 0;
    }
  } catch (e) {}

  function save() {
    try { localStorage.setItem("omnis.audioStudio.v1", JSON.stringify({ preset: curPreset, bands: curBands, reverb: curReverb })); } catch (e) {}
  }

  function makeImpulse(audioCtx) {
    var len = Math.floor(audioCtx.sampleRate * 0.45);
    var buf = audioCtx.createBuffer(2, len, audioCtx.sampleRate);
    for (var ch = 0; ch < 2; ch++) {
      var d = buf.getChannelData(ch);
      for (var i = 0; i < len; i++) {
        var decay = Math.pow(1 - i / len, 2.8);
        d[i] = (Math.random() * 2 - 1) * decay * 0.45;
      }
    }
    return buf;
  }

  function applyNodes() {
    if (!ctx || !filters.length) return;
    var now = ctx.currentTime;
    for (var i = 0; i < 5; i++) {
      filters[i].gain.setTargetAtTime(Number(curBands[i]) || 0, now, 0.02);
    }
    if (wetGain && dryGain) {
      wetGain.gain.setTargetAtTime(curReverb, now, 0.03);
      dryGain.gain.setTargetAtTime(Math.max(0.5, 1.0 - curReverb * 0.4), now, 0.03);
    }
  }

  function attach(audioCtx, sourceGain) {
    if (!audioCtx || !sourceGain || ctx === audioCtx) return false;
    try {
      ctx = audioCtx;
      filters = FREQS.map(function (f, i) {
        var biq = ctx.createBiquadFilter();
        biq.type = i === 0 ? "lowshelf" : (i === 4 ? "highshelf" : "peaking");
        biq.frequency.value = f;
        biq.Q.value = 1.1;
        biq.gain.value = curBands[i] || 0;
        return biq;
      });
      dryGain = ctx.createGain();
      wetGain = ctx.createGain();
      convolver = ctx.createConvolver();
      convolver.buffer = makeImpulse(ctx);
      recDest = ctx.createMediaStreamDestination();

      sourceGain.disconnect();
      var node = sourceGain;
      filters.forEach(function (f) { node.connect(f); node = f; });
      node.connect(dryGain);
      node.connect(convolver);
      convolver.connect(wetGain);

      dryGain.connect(ctx.destination);
      wetGain.connect(ctx.destination);
      dryGain.connect(recDest);
      wetGain.connect(recDest);
      applyNodes();
      return true;
    } catch (e) {
      try { sourceGain.connect(audioCtx.destination); } catch (e2) {}
      return false;
    }
  }

  function setPreset(id) {
    var p = PRESETS[id];
    if (!p) return;
    curPreset = id;
    curBands = p.bands.slice();
    curReverb = p.reverb;
    applyNodes();
    save();
  }

  function setBand(idx, db) {
    curPreset = "custom";
    curBands[idx] = Math.max(-12, Math.min(12, Number(db) || 0));
    applyNodes();
    save();
  }

  function setReverb(v) {
    curPreset = "custom";
    curReverb = Math.max(0, Math.min(0.6, Number(v) || 0));
    applyNodes();
    save();
  }

  function toggleOstRecord(gameName, onDone) {
    if (ostRec && ostRec.state === "recording") {
      ostRec.stop();
      return false;
    }
    if (!recDest || typeof MediaRecorder === "undefined") {
      if (onDone) onDone({ ok: false, error: "Start a game with audio first" });
      return false;
    }
    ostGameName = gameName || "Game";
    ostChunks = [];
    try {
      var mime = MediaRecorder.isTypeSupported("audio/webm;codecs=opus") ? "audio/webm;codecs=opus" : "audio/webm";
      ostRec = new MediaRecorder(recDest.stream, { mimeType: mime });
      ostRec.ondataavailable = function (e) { if (e.data && e.data.size) ostChunks.push(e.data); };
      ostRec.onstop = async function () {
        var blob = new Blob(ostChunks, { type: "audio/webm" });
        ostChunks = [];
        ostRec = null;
        var ab = await blob.arrayBuffer();
        var bytes = Array.from(new Uint8Array(ab));
        if (typeof window.__TAURI__ !== "undefined" && window.__TAURI__.core) {
          var res = await window.__TAURI__.core.invoke("save_ost_audio", { gameName: ostGameName, data: bytes });
          if (onDone) onDone(res);
        }
      };
      ostRec.start(500);
      return true;
    } catch (e) {
      if (onDone) onDone({ ok: false, error: String(e) });
      return false;
    }
  }

  window.OmnisAudio = {
    PRESETS: PRESETS,
    FREQS: FREQS,
    attach: attach,
    getState: function () { return { preset: curPreset, bands: curBands.slice(), reverb: curReverb, recording: !!(ostRec && ostRec.state === "recording") }; },
    setPreset: setPreset,
    setBand: setBand,
    setReverb: setReverb,
    toggleOstRecord: toggleOstRecord
  };
})();
