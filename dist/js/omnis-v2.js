/* Omnis v2.0 — Signature Unique Features Engine:
 * 1. Multi-Game Chaos Shuffler (WarioWare Roulette)
 * 2. Live RAM Scanner & Cheat Finder ("Cheat Engine Lite")
 * 3. Live Memory Activity Heatmap ("Crimson Matrix RE View")
 * 4. ShadowPlay-Style 30s Instant Replay Buffer (Alt+F10)
 * 5. Built-In Speedrun Split Timer & PB Tracker (LiveSplit-Lite)
 * 6. Challenge Mutators (Mirror World, Speed Escalation, Ironman, Visual Remixes)
 */
(function () {
  "use strict";

  var $ = function (id) { return document.getElementById(id); };
  var H = null; // Host bridge callbacks provided by app.js

  function invoke(cmd, args) {
    if (typeof window.__TAURI__ === "undefined" || !window.__TAURI__.core) {
      return Promise.reject(new Error("Desktop mode required"));
    }
    return window.__TAURI__.core.invoke(cmd, args || {});
  }

  function esc(s) {
    return String(s).replace(/[&<>"']/g, function (c) {
      return { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c];
    });
  }

  function playBeep(freq, durMs) {
    try {
      var AC = window.AudioContext || window.webkitAudioContext;
      if (!AC) return;
      var ctx = new AC();
      var osc = ctx.createOscillator();
      var g = ctx.createGain();
      osc.type = "triangle";
      osc.frequency.value = freq || 660;
      g.gain.value = 0.08;
      osc.connect(g);
      g.connect(ctx.destination);
      osc.start();
      setTimeout(function () {
        osc.stop();
        ctx.close().catch(function () {});
      }, durMs || 90);
    } catch (e) {}
  }

  /* ========================================================================
   * 1. MULTI-GAME CHAOS SHUFFLER (WARIOWARE ROULETTE)
   * ====================================================================== */
  var shuf = {
    active: false,
    pool: [],
    idx: 0,
    mode: "30",       // "15" | "30" | "60" | "rand"
    remainSec: 30,
    totalSec: 30,
    timer: 0,
    swapping: false,
    visited: {},
    beeped: 0
  };

  function pickIntervalSec(mode) {
    if (mode === "rand") return 15 + Math.floor(Math.random() * 31);
    return Math.max(10, Number(mode) || 30);
  }

  function shuffleArray(arr) {
    var a = arr.slice();
    for (var i = a.length - 1; i > 0; i--) {
      var j = Math.floor(Math.random() * (i + 1));
      var tmp = a[i]; a[i] = a[j]; a[j] = tmp;
    }
    return a;
  }

  function updateShufflerHud() {
    var bar = $("chaos-bar");
    if (!bar) return;
    bar.hidden = !shuf.active;
    if (!shuf.active) return;
    var pct = Math.max(0, Math.min(100, (shuf.remainSec / Math.max(1, shuf.totalSec)) * 100));
    var fill = $("chaos-fill");
    if (fill) fill.style.width = pct + "%";
    var txt = $("chaos-txt");
    if (txt) {
      txt.textContent = "CHAOS SHUFFLER \u00B7 Swap in " + shuf.remainSec + "s \u00B7 Game " +
        ((shuf.idx % Math.max(1, shuf.pool.length)) + 1) + "/" + shuf.pool.length;
    }
  }

  async function shufflerSwapNext() {
    if (!shuf.active || shuf.swapping || !shuf.pool.length || !H) return;
    shuf.swapping = true;
    try {
      var cur = H.getActiveGame();
      var drv = H.getActiveDriver();
      if (cur && drv && drv.saveState) {
        try { await drv.saveState(cur.path, 9); } catch (e) {}
        shuf.visited[cur.path] = true;
      }
      shuf.idx = (shuf.idx + 1) % shuf.pool.length;
      if (shuf.idx === 0 && shuf.pool.length > 2) shuf.pool = shuffleArray(shuf.pool);
      var nextGame = shuf.pool[shuf.idx];
      await H.openGame(nextGame, { skipAutoResume: true });
      var nextDrv = H.getActiveDriver();
      if (shuf.visited[nextGame.path] && nextDrv && nextDrv.loadState) {
        try { await nextDrv.loadState(nextGame.path, 9); } catch (e) {}
      }
      shuf.totalSec = pickIntervalSec(shuf.mode);
      shuf.remainSec = shuf.totalSec;
      shuf.beeped = 0;
      playBeep(880, 120);
      H.showToast("CHAOS SWAP \u2192 " + H.displayTitleFor(nextGame));
      updateShufflerHud();
    } finally {
      shuf.swapping = false;
    }
  }

  function stopShuffler() {
    shuf.active = false;
    shuf.swapping = false;
    if (shuf.timer) { clearInterval(shuf.timer); shuf.timer = 0; }
    updateShufflerHud();
  }

  async function startShuffler(poolGames, mode) {
    if (!poolGames || poolGames.length < 2) {
      if (H) H.showToast("Need at least 2 games in the selected pool for Chaos Mode");
      return;
    }
    stopShuffler();
    shuf.pool = shuffleArray(poolGames);
    shuf.idx = 0;
    shuf.mode = mode || "30";
    shuf.visited = {};
    shuf.totalSec = pickIntervalSec(shuf.mode);
    shuf.remainSec = shuf.totalSec;
    shuf.active = true;
    shuf.beeped = 0;

    if (H) H.closeModal();
    await H.openGame(shuf.pool[0], { skipAutoResume: true });
    updateShufflerHud();
    H.showToast("Chaos Shuffler started! (" + shuf.pool.length + " games)");

    shuf.timer = setInterval(function () {
      if (!shuf.active || shuf.swapping || !H || !H.isPlaying()) return;
      shuf.remainSec--;
      if (shuf.remainSec > 0 && shuf.remainSec <= 3 && shuf.beeped !== shuf.remainSec) {
        shuf.beeped = shuf.remainSec;
        playBeep(520 + (4 - shuf.remainSec) * 90, 75);
      }
      updateShufflerHud();
      if (shuf.remainSec <= 0) {
        shufflerSwapNext();
      }
    }, 1000);
  }

  function openShufflerModal() {
    if (!H) return;
    var allGames = H.getGames().filter(function (g) { return H.isBuiltIn(g.sys); });
    var favs = allGames.filter(function (g) { return H.getGameCfg(g.path, g.sys).favorite; });
    var tagMap = {};
    allGames.forEach(function (g) {
      (H.getGameCfg(g.path, g.sys).tags || []).forEach(function (t) {
        var k = String(t || "").trim();
        if (k) { tagMap[k] = tagMap[k] || []; tagMap[k].push(g); }
      });
    });

    var opts = '<option value="__all__">All Built-In Games (' + allGames.length + ')</option>';
    if (favs.length >= 2) opts += '<option value="__fav__">\u2605 Favorites (' + favs.length + ')</option>';
    Object.keys(tagMap).sort().forEach(function (t) {
      if (tagMap[t].length >= 2) opts += '<option value="tag:' + esc(t) + '">#' + esc(t.toUpperCase()) + ' (' + tagMap[t].length + ')</option>';
    });

    H.openModal(
      "CHAOS SHUFFLER (MULTI-GAME ROULETTE)",
      '<p class="s-banner">Omnis automatically hot-swaps you between games mid-play using instant Slot-9 save/resume — your manual slots stay completely untouched!</p>' +
      '<div class="setting-row">' +
        '<div><div class="s-label">Game Pool</div><div class="s-help">Choose which games enter the roulette.</div></div>' +
        '<select id="shuf-pool-sel" class="s-select">' + opts + '</select>' +
      '</div>' +
      '<div class="setting-row">' +
        '<div><div class="s-label">Swap Interval</div><div class="s-help">How often Omnis switches games.</div></div>' +
        '<select id="shuf-mode-sel" class="s-select">' +
          '<option value="15">15 Seconds (WarioWare)</option>' +
          '<option value="30" selected>30 Seconds (Classic)</option>' +
          '<option value="60">60 Seconds (Chill)</option>' +
          '<option value="rand">Random (15\u201345s Chaos)</option>' +
        '</select>' +
      '</div>' +
      '<div class="s-actions" style="margin-top:14px;">' +
        (shuf.active ? '<button class="btn-ghost btn-sm" id="shuf-stop-btn">Stop Active Run</button>' : '') +
        '<button class="btn-primary btn-sm" id="shuf-start-btn">&#9654; Start Chaos Run</button>' +
      '</div>'
    );

    $("shuf-start-btn").addEventListener("click", function () {
      var pVal = $("shuf-pool-sel").value;
      var mVal = $("shuf-mode-sel").value;
      var chosen = allGames;
      if (pVal === "__fav__") chosen = favs;
      else if (pVal.indexOf("tag:") === 0) chosen = tagMap[pVal.slice(4)] || [];
      startShuffler(chosen, mVal);
    });
    if ($("shuf-stop-btn")) {
      $("shuf-stop-btn").addEventListener("click", function () {
        stopShuffler();
        H.closeModal();
        H.showToast("Chaos Shuffler stopped");
      });
    }
  }

  /* ========================================================================
   * 2 & 6. LIVE RAM SCANNER ("CHEAT ENGINE LITE") & MEMORY ACTIVITY HEATMAP
   * ====================================================================== */
  var labOpen = false;
  var labTab = "scan"; // "scan" | "heat"
  var heatTimer = 0;
  var heatDecay = new Float32Array(4096);
  var heatLastMeta = { base: 0, ramSize: 0, stride: 1, vals: new Uint8Array(4096) };
  var heatSelectedCell = -1;

  function renderScanMatches(res) {
    var list = $("ram-matches");
    var stat = $("ram-scan-stat");
    if (!list || !stat) return;
    if (!res || !res.ok) {
      stat.textContent = (res && res.error) ? res.error : "Scan failed";
      return;
    }
    var kb = Math.round((res.ram_size || 0) / 1024);
    stat.textContent = (res.count || 0).toLocaleString() + " matches (" + kb + " KB RAM)";
    list.innerHTML = "";
    var matches = res.matches || [];
    if (!matches.length) {
      list.innerHTML = '<div class="s-help" style="padding:8px;">No matching addresses. Click Reset for a fresh scan.</div>';
      return;
    }
    matches.forEach(function (m) {
      var row = document.createElement("div");
      row.className = "ram-row";
      row.innerHTML =
        '<span class="ram-addr">0x' + esc(m.hex) + '</span>' +
        '<span class="ram-val">' + m.val + ' <small>(0x' + m.val.toString(16).toUpperCase().padStart(2, "0") + ')</small></span>' +
        '<input type="number" class="ram-poke-in" min="0" max="255" value="' + m.val + '">' +
        '<button class="btn-ghost btn-sm ram-btn-poke" title="Write value once">Poke</button>' +
        '<button class="btn-primary btn-sm ram-btn-freeze" title="Freeze & save to Cheats tab">Freeze</button>';
      var inp = row.querySelector(".ram-poke-in");
      row.querySelector(".ram-btn-poke").addEventListener("click", async function () {
        var v = Math.max(0, Math.min(255, Number(inp.value) || 0));
        var pr = await invoke("ram_poke", { offset: m.offset, val: v });
        if (pr && pr.ok && H) H.showToast("Poked 0x" + m.hex + " = " + v);
      });
      row.querySelector(".ram-btn-freeze").addEventListener("click", async function () {
        var v = Math.max(0, Math.min(255, Number(inp.value) || 0));
        await invoke("ram_poke", { offset: m.offset, val: v });
        var code = m.hex + ":" + v.toString(16).toUpperCase().padStart(2, "0");
        if (H && H.addGameCheat) {
          H.addGameCheat("RAM 0x" + m.hex + " = " + v, code);
          H.showToast("Frozen & saved cheat: " + code);
        }
      });
      list.appendChild(row);
    });
  }

  function drawHeatmapCanvas() {
    var cv = $("ram-heat-canvas");
    if (!cv) return;
    var ctx = cv.getContext("2d");
    var img = ctx.createImageData(64, 64);
    var d = img.data;
    var vals = heatLastMeta.vals;
    for (var i = 0; i < 4096; i++) {
      var h = heatDecay[i];
      heatDecay[i] = h * 0.84;
      var v = vals[i] || 0;
      var r, g, b;
      if (h > 0.06) {
        // Hot changing byte: bright crimson -> white flash!
        var t = Math.min(1, h);
        r = Math.min(255, Math.floor(170 + t * 85));
        g = Math.min(255, Math.floor(t > 0.7 ? (t - 0.7) * 780 : 12));
        b = Math.min(255, Math.floor(t > 0.8 ? (t - 0.8) * 900 : 28));
      } else {
        // Idle byte shaded subtly by value
        r = 16 + (v >> 3);
        g = 6 + (v >> 5);
        b = 10 + (v >> 4);
      }
      if (i === heatSelectedCell) { r = 255; g = 255; b = 255; }
      d[i * 4 + 0] = r;
      d[i * 4 + 1] = g;
      d[i * 4 + 2] = b;
      d[i * 4 + 3] = 255;
    }
    ctx.putImageData(img, 0, 0);
  }

  function updateHeatInspector() {
    var info = $("ram-heat-info");
    if (!info) return;
    if (heatSelectedCell < 0) {
      info.textContent = "Click any flashing crimson cell to inspect & poke its live address.";
      return;
    }
    var off = heatSelectedCell * heatLastMeta.stride;
    var addr = (heatLastMeta.base + off) >>> 0;
    var hex = addr.toString(16).toUpperCase().padStart(6, "0");
    var val = heatLastMeta.vals[heatSelectedCell] || 0;
    info.innerHTML =
      '<span>Addr <strong>0x' + hex + '</strong> = <strong>' + val + '</strong> (0x' + val.toString(16).toUpperCase().padStart(2, "0") + ')</span>' +
      '<div style="display:flex;gap:6px;margin-top:6px;">' +
        '<input type="number" id="heat-poke-val" class="ram-poke-in" min="0" max="255" value="' + val + '" style="width:68px;">' +
        '<button class="btn-ghost btn-sm" id="heat-btn-poke">Poke</button>' +
        '<button class="btn-primary btn-sm" id="heat-btn-freeze">Freeze</button>' +
      '</div>';
    $("heat-btn-poke").addEventListener("click", async function () {
      var v = Math.max(0, Math.min(255, Number($("heat-poke-val").value) || 0));
      await invoke("ram_poke", { offset: off, val: v });
      if (H) H.showToast("Poked 0x" + hex + " = " + v);
    });
    $("heat-btn-freeze").addEventListener("click", async function () {
      var v = Math.max(0, Math.min(255, Number($("heat-poke-val").value) || 0));
      await invoke("ram_poke", { offset: off, val: v });
      var code = hex + ":" + v.toString(16).toUpperCase().padStart(2, "0");
      if (H && H.addGameCheat) {
        H.addGameCheat("Matrix 0x" + hex + " = " + v, code);
        H.showToast("Frozen cheat: " + code);
      }
    });
  }

  function startHeatLoop() {
    if (heatTimer) return;
    heatTimer = setInterval(async function () {
      if (!labOpen || labTab !== "heat" || !H || !H.getActiveGame()) return;
      try {
        var raw = await invoke("ram_heatmap");
        var ab = raw instanceof ArrayBuffer ? raw : (raw && raw.buffer ? raw.buffer : null);
        if (!ab || ab.byteLength < 16 + 8192) return;
        var hdr = new Uint32Array(ab, 0, 4);
        heatLastMeta.base = hdr[0];
        heatLastMeta.ramSize = hdr[1];
        heatLastMeta.stride = hdr[2] || 1;
        var heatBytes = new Uint8Array(ab, 16, 4096);
        var valBytes = new Uint8Array(ab, 16 + 4096, 4096);
        heatLastMeta.vals = valBytes;
        for (var i = 0; i < 4096; i++) {
          if (heatBytes[i] > 0) heatDecay[i] = Math.max(heatDecay[i], heatBytes[i] / 255);
        }
        drawHeatmapCanvas();
      } catch (e) {}
    }, 90);
  }

  function stopHeatLoop() {
    if (heatTimer) { clearInterval(heatTimer); heatTimer = 0; }
  }

  function selectLabTab(tab) {
    labTab = tab;
    document.querySelectorAll("[data-lab-tab]").forEach(function (b) {
      b.classList.toggle("active", b.dataset.labTab === tab);
    });
    if ($("lab-pane-scan")) $("lab-pane-scan").hidden = tab !== "scan";
    if ($("lab-pane-heat")) $("lab-pane-heat").hidden = tab !== "heat";
    if (labOpen && tab === "heat") startHeatLoop();
    else stopHeatLoop();
  }

  function toggleLabDrawer(forceOpen) {
    var d = $("lab-drawer");
    if (!d) return;
    labOpen = (typeof forceOpen === "boolean") ? forceOpen : !labOpen;
    d.hidden = !labOpen;
    if (labOpen) {
      selectLabTab(labTab);
    } else {
      stopHeatLoop();
    }
  }

  /* ========================================================================
   * 3. SHADOWPLAY-STYLE "SAVE LAST 30s" INSTANT REPLAY BUFFER (Alt+F10)
   * ====================================================================== */
  var replay = {
    enabled: false,
    rec: null,
    initChunk: null,
    ring: [],
    maxChunks: 15 // 15 * 2s = 30 seconds rolling buffer
  };

  function startReplayBuffer() {
    stopReplayBuffer();
    if (!replay.enabled) return;
    var cv = $("emu-screen");
    if (!cv || !cv.captureStream || typeof MediaRecorder === "undefined") return;
    try {
      var vStream = cv.captureStream(30);
      var tracks = vStream.getVideoTracks().slice();
      var drv = H ? H.getActiveDriver() : null;
      var aStream = (drv && drv.getAudioMediaStream) ? drv.getAudioMediaStream() : null;
      if (aStream) aStream.getAudioTracks().forEach(function (t) { tracks.push(t); });
      var combined = new MediaStream(tracks);
      var mime = MediaRecorder.isTypeSupported("video/webm;codecs=vp8,opus") ? "video/webm;codecs=vp8,opus" : "video/webm";
      replay.initChunk = null;
      replay.ring = [];
      replay.rec = new MediaRecorder(combined, { mimeType: mime, videoBitsPerSecond: 3500000 });
      replay.rec.ondataavailable = function (ev) {
        if (!ev.data || ev.data.size === 0) return;
        if (!replay.initChunk) {
          replay.initChunk = ev.data;
        } else {
          replay.ring.push(ev.data);
          if (replay.ring.length > replay.maxChunks) replay.ring.shift();
        }
      };
      replay.rec.start(2000);
      updateReplayBtnUi();
    } catch (e) {}
  }

  function stopReplayBuffer() {
    if (replay.rec && replay.rec.state !== "inactive") {
      try { replay.rec.stop(); } catch (e) {}
    }
    replay.rec = null;
    replay.initChunk = null;
    replay.ring = [];
    updateReplayBtnUi();
  }

  function updateReplayBtnUi() {
    var b = $("btn-replay-save");
    if (!b) return;
    b.classList.toggle("active-toggle", !!replay.enabled);
    b.title = replay.enabled
      ? "Instant Replay ON — Click or press Alt+F10 to save last 30s!"
      : "Enable 30s ShadowPlay Instant Replay Buffer (Alt+F10)";
  }

  async function saveInstantReplay() {
    if (!H || !H.getActiveGame()) return;
    if (!replay.enabled) {
      replay.enabled = true;
      startReplayBuffer();
      H.showToast("30s Instant Replay buffer armed! Press Alt+F10 anytime to clip.");
      return;
    }
    var parts = [];
    if (replay.initChunk) parts.push(replay.initChunk);
    for (var i = 0; i < replay.ring.length; i++) parts.push(replay.ring[i]);
    if (!parts.length) {
      H.showToast("Buffering replay\u2026 wait 2 seconds then press Alt+F10");
      return;
    }
    var blob = new Blob(parts, { type: "video/webm" });
    var ab = await blob.arrayBuffer();
    var bytes = Array.from(new Uint8Array(ab));
    var gname = H.displayTitleFor(H.getActiveGame()) + "_replay";
    var res = await invoke("save_video_clip", { gameName: gname, webmBytes: bytes });
    if (res && res.ok) {
      var mb = (bytes.length / (1024 * 1024)).toFixed(1);
      H.showToast("Saved Instant Replay (" + mb + " MB) to Documents\\Omnis\\clips!");
    } else {
      H.showToast("Replay save failed");
    }
  }

  /* ========================================================================
   * 4. BUILT-IN SPEEDRUN SPLIT TIMER & PB TRACKER (LIVESPLIT-LITE)
   * ====================================================================== */
  var LS_SPLITS = "omnis.splits.v1";
  var splitsStore = {};
  try { splitsStore = JSON.parse(localStorage.getItem(LS_SPLITS) || "{}"); } catch (e) {}
  function saveSplitsStore() { try { localStorage.setItem(LS_SPLITS, JSON.stringify(splitsStore)); } catch (e) {} }

  var sr = {
    visible: false,
    running: false,
    startMs: 0,
    elapsedMs: 0,
    splitIdx: 0,
    curTimes: [],
    raf: 0,
    gamePath: ""
  };

  function getGameSplits(path) {
    if (!splitsStore[path]) {
      splitsStore[path] = {
        names: ["Start / Area 1", "Midpoint", "Final Boss", "Finish"],
        pbTotal: 0,
        pbSplits: [],
        goldSegs: []
      };
    }
    return splitsStore[path];
  }

  function fmtMs(ms) {
    var neg = ms < 0;
    var a = Math.abs(Math.round(ms));
    var cs = Math.floor((a % 1000) / 10);
    var sec = Math.floor(a / 1000) % 60;
    var min = Math.floor(a / 60000) % 60;
    var hr = Math.floor(a / 3600000);
    var s = (hr > 0 ? (hr + ":" + String(min).padStart(2, "0")) : String(min).padStart(2, "0")) +
            ":" + String(sec).padStart(2, "0") + "." + String(cs).padStart(2, "0");
    return (neg ? "-" : "") + s;
  }

  function fmtDelta(ms) {
    var sign = ms < 0 ? "-" : "+";
    var a = Math.abs(ms) / 1000;
    return sign + a.toFixed(2) + "s";
  }

  function renderSpeedrunHud() {
    var hud = $("speedrun-hud");
    if (!hud) return;
    hud.hidden = !sr.visible;
    if (!sr.visible || !sr.gamePath) return;
    var data = getGameSplits(sr.gamePath);
    var nowElapsed = sr.running ? (sr.elapsedMs + (performance.now() - sr.startMs)) : sr.elapsedMs;
    var clk = $("sr-clock");
    if (clk) clk.textContent = fmtMs(nowElapsed);

    var list = $("sr-splits-list");
    if (list) {
      list.innerHTML = data.names.map(function (name, i) {
        var done = i < sr.curTimes.length;
        var active = i === sr.splitIdx && sr.running;
        var tStr = done ? fmtMs(sr.curTimes[i]) : (data.pbSplits[i] ? fmtMs(data.pbSplits[i]) : "\u2014");
        var deltaHtml = "";
        if (done && data.pbSplits[i]) {
          var diff = sr.curTimes[i] - data.pbSplits[i];
          var prevCur = i > 0 ? sr.curTimes[i - 1] : 0;
          var seg = sr.curTimes[i] - prevCur;
          var isGold = data.goldSegs[i] && seg < data.goldSegs[i];
          var cls = isGold ? "sr-gold" : (diff <= 0 ? "sr-ahead" : "sr-behind");
          deltaHtml = '<span class="' + cls + '">' + fmtDelta(diff) + '</span>';
        }
        return '<div class="sr-row' + (active ? ' sr-active' : '') + '">' +
          '<span class="sr-name">' + esc(name) + '</span>' +
          deltaHtml +
          '<span class="sr-time">' + tStr + '</span>' +
        '</div>';
      }).join("");
    }
    var meta = $("sr-meta");
    if (meta) {
      var sob = data.goldSegs.reduce(function (a, b) { return a + (b || 0); }, 0);
      meta.textContent = "PB: " + (data.pbTotal ? fmtMs(data.pbTotal) : "\u2014") +
        (sob > 0 ? (" \u00B7 SoB: " + fmtMs(sob)) : "");
    }
  }

  function srTick() {
    if (!sr.running || !sr.visible) { sr.raf = 0; return; }
    var clk = $("sr-clock");
    if (clk) clk.textContent = fmtMs(sr.elapsedMs + (performance.now() - sr.startMs));
    sr.raf = requestAnimationFrame(srTick);
  }

  function srReset(autoStart) {
    sr.elapsedMs = 0;
    sr.splitIdx = 0;
    sr.curTimes = [];
    sr.running = !!autoStart;
    sr.startMs = performance.now();
    renderSpeedrunHud();
    if (sr.running && sr.visible && !sr.raf) sr.raf = requestAnimationFrame(srTick);
  }

  function srSplit() {
    if (!sr.gamePath) return;
    if (!sr.running) {
      sr.running = true;
      sr.startMs = performance.now();
      renderSpeedrunHud();
      if (!sr.raf) sr.raf = requestAnimationFrame(srTick);
      return;
    }
    var data = getGameSplits(sr.gamePath);
    var t = sr.elapsedMs + (performance.now() - sr.startMs);
    var prev = sr.curTimes.length ? sr.curTimes[sr.curTimes.length - 1] : 0;
    var seg = t - prev;
    sr.curTimes.push(t);
    if (!data.goldSegs[sr.splitIdx] || seg < data.goldSegs[sr.splitIdx]) {
      data.goldSegs[sr.splitIdx] = seg;
    }
    sr.splitIdx++;
    if (sr.splitIdx >= data.names.length) {
      sr.elapsedMs = t;
      sr.running = false;
      if (!data.pbTotal || t < data.pbTotal) {
        data.pbTotal = t;
        data.pbSplits = sr.curTimes.slice();
        if (H) H.showToast("NEW PERSONAL BEST! " + fmtMs(t));
      }
    }
    saveSplitsStore();
    renderSpeedrunHud();
  }

  function toggleSpeedrunHud() {
    if (!H || !H.getActiveGame()) return;
    sr.gamePath = H.getActiveGame().path;
    sr.visible = !sr.visible;
    if ($("btn-sr-hud")) $("btn-sr-hud").classList.toggle("active-toggle", sr.visible);
    renderSpeedrunHud();
    if (sr.visible && sr.running && !sr.raf) sr.raf = requestAnimationFrame(srTick);
  }

  /* ========================================================================
   * 5. CHALLENGE MUTATORS (MIRROR WORLD, SPEED ESCALATION, IRONMAN, REMIX)
   * ====================================================================== */
  var escTimer = 0;
  var escBonus = 0;

  function stopEscalation() {
    if (escTimer) { clearInterval(escTimer); escTimer = 0; }
    escBonus = 0;
  }

  function applyMutators(game, cfg, drv) {
    var screen = $("emu-screen");
    var inner = $("crt-inner");
    var badge = $("play-mut-badge");
    if (screen) screen.classList.toggle("mut-mirror", !!cfg.mutMirror);
    if (drv && drv.setMirrorControls) drv.setMirrorControls(!!cfg.mutMirror);

    if (inner) {
      inner.classList.remove("mut-vis-nightmare", "mut-vis-noir", "mut-vis-acid");
      if (cfg.mutVisual && cfg.mutVisual !== "none") inner.classList.add("mut-vis-" + cfg.mutVisual);
    }

    // Ironman disables save states & rewind buttons
    var iron = !!cfg.mutIronman;
    var sg = $("state-group");
    if (sg) sg.style.display = iron ? "none" : "";
    var rw = $("btn-rewind");
    if (rw) rw.hidden = iron;

    stopEscalation();
    if (cfg.mutEscalate && game && drv && drv.setSpeed) {
      escTimer = setInterval(function () {
        if (!H || !H.isPlaying()) return;
        escBonus = Math.min(0.65, +(escBonus + 0.05).toFixed(2));
        var mult = +(Math.max(1, Number(cfg.speed) || 1) + escBonus).toFixed(2);
        drv.setSpeed(mult);
        if (badge) { badge.hidden = false; badge.textContent = "ESCALATE " + mult.toFixed(2) + "x"; }
      }, 20000);
    }

    if (badge) {
      var tags = [];
      if (iron) tags.push("IRONMAN");
      if (cfg.mutMirror) tags.push("MIRROR");
      if (cfg.mutEscalate) tags.push("ESCALATE");
      if (cfg.mutVisual && cfg.mutVisual !== "none") tags.push(cfg.mutVisual.toUpperCase());
      badge.hidden = tags.length === 0;
      badge.textContent = tags.join(" \u00B7 ");
    }
  }

  /* ========================================================================
   * INIT & DOM BINDING
   * ====================================================================== */
  function init(bridge) {
    H = bridge;
    if ($("chaos-skip")) $("chaos-skip").addEventListener("click", shufflerSwapNext);
    if ($("chaos-stop")) $("chaos-stop").addEventListener("click", function () { stopShuffler(); H.showToast("Chaos Shuffler stopped"); });

    if ($("btn-lab-drawer")) $("btn-lab-drawer").addEventListener("click", function () { toggleLabDrawer(); });
    if ($("lab-drawer-close")) $("lab-drawer-close").addEventListener("click", function () { toggleLabDrawer(false); });
    document.querySelectorAll("[data-lab-tab]").forEach(function (b) {
      b.addEventListener("click", function () { selectLabTab(b.dataset.labTab); });
    });

    var getVal = function () {
      var v = $("ram-val-in") ? $("ram-val-in").value.trim() : "";
      if (v === "") return null;
      var n = v.indexOf("0x") === 0 ? parseInt(v, 16) : Number(v);
      return Number.isFinite(n) ? Math.max(0, Math.min(255, Math.floor(n))) : null;
    };
    if ($("ram-btn-first")) $("ram-btn-first").addEventListener("click", async function () {
      var v = getVal();
      renderScanMatches(await invoke("ram_scan_first", { mode: v === null ? "any" : "exact", value: v }));
    });
    if ($("ram-btn-unk")) $("ram-btn-unk").addEventListener("click", async function () {
      renderScanMatches(await invoke("ram_scan_first", { mode: "any", value: null }));
    });
    if ($("ram-btn-next-eq")) $("ram-btn-next-eq").addEventListener("click", async function () {
      renderScanMatches(await invoke("ram_scan_next", { mode: "exact", value: getVal() }));
    });
    if ($("ram-btn-next-chg")) $("ram-btn-next-chg").addEventListener("click", async function () {
      renderScanMatches(await invoke("ram_scan_next", { mode: "changed", value: null }));
    });
    if ($("ram-btn-next-inc")) $("ram-btn-next-inc").addEventListener("click", async function () {
      renderScanMatches(await invoke("ram_scan_next", { mode: "increased", value: null }));
    });
    if ($("ram-btn-next-dec")) $("ram-btn-next-dec").addEventListener("click", async function () {
      renderScanMatches(await invoke("ram_scan_next", { mode: "decreased", value: null }));
    });
    if ($("ram-btn-reset")) $("ram-btn-reset").addEventListener("click", async function () {
      await invoke("ram_scan_reset");
      if ($("ram-matches")) $("ram-matches").innerHTML = "";
      if ($("ram-scan-stat")) $("ram-scan-stat").textContent = "Ready — enter a value (e.g. lives/HP) and click First Scan.";
    });

    var heatCv = $("ram-heat-canvas");
    if (heatCv) {
      heatCv.addEventListener("click", function (ev) {
        var r = heatCv.getBoundingClientRect();
        var cx = Math.max(0, Math.min(63, Math.floor(((ev.clientX - r.left) / r.width) * 64)));
        var cy = Math.max(0, Math.min(63, Math.floor(((ev.clientY - r.top) / r.height) * 64)));
        heatSelectedCell = cy * 64 + cx;
        drawHeatmapCanvas();
        updateHeatInspector();
      });
    }

    if ($("btn-replay-save")) $("btn-replay-save").addEventListener("click", saveInstantReplay);
    if ($("btn-sr-hud")) $("btn-sr-hud").addEventListener("click", toggleSpeedrunHud);
    if ($("sr-btn-split")) $("sr-btn-split").addEventListener("click", srSplit);
    if ($("sr-btn-reset")) $("sr-btn-reset").addEventListener("click", function () { srReset(false); });
    if ($("sr-btn-edit")) $("sr-btn-edit").addEventListener("click", function () {
      if (!sr.gamePath) return;
      var data = getGameSplits(sr.gamePath);
      var input = prompt("Edit split names (comma-separated):", data.names.join(", "));
      if (input && input.trim()) {
        data.names = input.split(",").map(function (s) { return s.trim(); }).filter(Boolean);
        data.pbTotal = 0; data.pbSplits = []; data.goldSegs = [];
        saveSplitsStore();
        srReset(false);
      }
    });
  }

  window.OmnisV2 = {
    init: init,
    openShufflerModal: openShufflerModal,
    stopShuffler: stopShuffler,
    isShuffling: function () { return shuf.active; },
    toggleLabDrawer: toggleLabDrawer,
    saveInstantReplay: saveInstantReplay,
    toggleSpeedrunHud: toggleSpeedrunHud,
    srSplit: srSplit,
    applyMutators: applyMutators,
    onGameStart: function (g) {
      sr.gamePath = g.path;
      srReset(true);
      heatSelectedCell = -1;
      heatDecay.fill(0);
      if (replay.enabled) setTimeout(startReplayBuffer, 400);
    },
    onGameReset: function () {
      if (sr.visible) srReset(true);
    },
    onGameStop: function () {
      stopEscalation();
      stopHeatLoop();
      stopReplayBuffer();
      toggleLabDrawer(false);
      sr.running = false;
      sr.visible = false;
      if ($("speedrun-hud")) $("speedrun-hud").hidden = true;
      if ($("btn-sr-hud")) $("btn-sr-hud").classList.remove("active-toggle");
      if (!shuf.swapping) stopShuffler();
    }
  };
})();
