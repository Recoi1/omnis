/* Omnis Wave 5 Flagship Suite:
 * 1. Phone Companion & Live Second Screen (Zero-Install QR Code + Couch Remote)
 * 2. Universal Save Converter (.sav <-> .srm <-> DeSmuME .dsv <-> N64 Swap <-> PS1 .mcr)
 * 3. Retro Stats, Completion Tracker, Screenshot/Clip Gallery & Shareable "Omnis Gamer Card" PNG
 * 4. One-Click Handheld SD Card & Flashcart Exporter (Miyoo OnionOS, Anbernic GarlicOS, ES-DE, Analogue Pocket, EverDrive)
 */
(function () {
  "use strict";

  var $ = function (id) { return document.getElementById(id); };
  var H = null;
  var compPollTimer = 0;

  function invoke(cmd, args) {
    if (typeof window.__TAURI__ === "undefined" || !window.__TAURI__.core) {
      return Promise.reject(new Error("Desktop mode required"));
    }
    return window.__TAURI__.core.invoke(cmd, args || {});
  }

  function esc(s) {
    return String(s == null ? "" : s).replace(/[&<>"']/g, function (c) {
      return { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c];
    });
  }

  function fmtSize(bytes) {
    var b = Number(bytes) || 0;
    if (b >= 1048576) return (b / 1048576).toFixed(1) + " MB";
    if (b >= 1024) return Math.round(b / 1024) + " KB";
    return b + " B";
  }

  function fmtHours(sec) {
    var s = Math.max(0, Number(sec) || 0);
    if (s >= 3600) return (s / 3600).toFixed(1) + "h";
    if (s >= 60) return Math.round(s / 60) + "m";
    return s + "s";
  }

  /* ========================================================================
   * PURE-JS SCANNABLE QR CODE GENERATOR (Version 3-L / 4-L Byte Mode -> SVG)
   * ====================================================================== */
  function makeQrSvg(text) {
    // Minimal QR encoder (Byte mode, ECC Level L, Version 3 = 29x29 up to 53 bytes, Version 4 = 33x33 up to 78 bytes)
    var bytes = [];
    for (var i = 0; i < text.length; i++) bytes.push(text.charCodeAt(i) & 0xFF);
    var ver = bytes.length <= 53 ? 3 : 4;
    var size = 17 + ver * 4;
    var totalCodewords = ver === 3 ? 70 : 100;
    var dataCodewords = ver === 3 ? 55 : 80;
    var eccLen = totalCodewords - dataCodewords;

    // Bit stream: 0100 (Byte mode) + 8-bit length + bytes + terminator + pad
    var bits = [];
    function pushBits(v, len) { for (var b = len - 1; b >= 0; b--) bits.push((v >> b) & 1); }
    pushBits(4, 4);
    pushBits(bytes.length, 8);
    bytes.forEach(function (b) { pushBits(b, 8); });
    pushBits(0, Math.min(4, dataCodewords * 8 - bits.length));
    while (bits.length % 8 !== 0) bits.push(0);
    var dc = [];
    for (var k = 0; k < bits.length; k += 8) {
      var v = 0;
      for (var j = 0; j < 8; j++) v = (v << 1) | bits[k + j];
      dc.push(v);
    }
    var padBytes = [0xEC, 0x11], pi = 0;
    while (dc.length < dataCodewords) { dc.push(padBytes[pi++ & 1]); }

    // GF(256) Reed-Solomon ECC
    var exp = new Array(512), log = new Array(256), x = 1;
    for (var g = 0; g < 255; g++) { exp[g] = x; log[x] = g; x = (x << 1) ^ (x & 0x80 ? 0x11D : 0); }
    for (var g2 = 255; g2 < 512; g2++) exp[g2] = exp[g2 - 255];
    function mul(a, b) { return (a === 0 || b === 0) ? 0 : exp[log[a] + log[b]]; }
    var poly = [1];
    for (var e = 0; e < eccLen; e++) {
      var next = new Array(poly.length + 1).fill(0);
      for (var p = 0; p < poly.length; p++) {
        next[p] ^= poly[p];
        next[p + 1] ^= mul(poly[p], exp[e]);
      }
      poly = next;
    }
    var msg = dc.concat(new Array(eccLen).fill(0));
    for (var m = 0; m < dc.length; m++) {
      var coef = msg[m];
      if (coef !== 0) {
        for (var p2 = 0; p2 < poly.length; p2++) msg[m + p2] ^= mul(poly[p2], coef);
      }
    }
    var all = dc.concat(msg.slice(dc.length));

    // Place modules
    var mat = Array.from({ length: size }, function () { return new Array(size).fill(-1); });
    function setFinder(r, c) {
      for (var dr = -1; dr <= 7; dr++) {
        for (var dc2 = -1; dc2 <= 7; dc2++) {
          var rr = r + dr, cc = c + dc2;
          if (rr < 0 || rr >= size || cc < 0 || cc >= size) continue;
          var on = (dr >= 0 && dr <= 6 && dc2 >= 0 && dc2 <= 6) &&
            (dr === 0 || dr === 6 || dc2 === 0 || dc2 === 6 || (dr >= 2 && dr <= 4 && dc2 >= 2 && dc2 <= 4));
          mat[rr][cc] = on ? 1 : 0;
        }
      }
    }
    setFinder(0, 0); setFinder(0, size - 7); setFinder(size - 7, 0);
    // Alignment pattern
    var ap = ver === 3 ? 22 : 26;
    for (var ar = -2; ar <= 2; ar++) {
      for (var ac = -2; ac <= 2; ac++) {
        mat[ap + ar][ap + ac] = (Math.max(Math.abs(ar), Math.abs(ac)) !== 1) ? 1 : 0;
      }
    }
    // Timing
    for (var t = 8; t < size - 8; t++) {
      mat[6][t] = (t & 1) === 0 ? 1 : 0;
      mat[t][6] = (t & 1) === 0 ? 1 : 0;
    }
    mat[size - 8][8] = 1; // dark module
    // Reserve format info
    for (var fi = 0; fi < 9; fi++) {
      if (mat[8][fi] === -1) mat[8][fi] = 0;
      if (mat[fi][8] === -1) mat[fi][8] = 0;
    }
    for (var fi2 = 0; fi2 < 8; fi2++) {
      mat[8][size - 1 - fi2] = 0;
      mat[size - 1 - fi2][8] = 0;
    }
    // Fill data with mask 0 ((r+c)%2 === 0)
    var bitIdx = 0, dir = -1, col = size - 1;
    while (col > 0) {
      if (col === 6) col--;
      for (var step = 0; step < size; step++) {
        var row = dir === -1 ? (size - 1 - step) : step;
        for (var dx = 0; dx < 2; dx++) {
          var cc = col - dx;
          if (mat[row][cc] !== -1) continue;
          var bit = 0;
          if (bitIdx < all.length * 8) {
            bit = (all[bitIdx >> 3] >> (7 - (bitIdx & 7))) & 1;
          }
          bitIdx++;
          if (((row + cc) & 1) === 0) bit ^= 1;
          mat[row][cc] = bit;
        }
      }
      col -= 2;
      dir = -dir;
    }
    // Format bits for Level L (01) + Mask 0 (000) -> 0x77C4 (111011111000100)
    var fmt = 0x77C4;
    var fCoords1 = [[8,0],[8,1],[8,2],[8,3],[8,4],[8,5],[8,7],[8,8],[7,8],[5,8],[4,8],[3,8],[2,8],[1,8],[0,8]];
    var fCoords2 = [[size-1,8],[size-2,8],[size-3,8],[size-4,8],[size-5,8],[size-6,8],[size-7,8],[8,size-8],[8,size-7],[8,size-6],[8,size-5],[8,size-4],[8,size-3],[8,size-2],[8,size-1]];
    for (var fb = 0; fb < 15; fb++) {
      var bit2 = (fmt >> (14 - fb)) & 1;
      mat[fCoords1[fb][0]][fCoords1[fb][1]] = bit2;
      mat[fCoords2[fb][0]][fCoords2[fb][1]] = bit2;
    }

    var rects = "";
    for (var r = 0; r < size; r++) {
      for (var c = 0; c < size; c++) {
        if (mat[r][c] === 1) rects += '<rect x="' + (c + 2) + '" y="' + (r + 2) + '" width="1" height="1"/>';
      }
    }
    var vb = size + 4;
    return '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ' + vb + ' ' + vb + '" width="152" height="152" style="background:#fff;border-radius:8px;padding:4px;"><g fill="#0a0407">' + rects + '</g></svg>';
  }

  /* ========================================================================
   * 1. PHONE COMPANION & LIVE SECOND SCREEN
   * ====================================================================== */
  function startCompanionLoop() {
    if (compPollTimer) return;
    compPollTimer = setInterval(async function () {
      if (!H) return;
      try {
        var st = await invoke("companion_status");
        if (!st || !st.active) { clearInterval(compPollTimer); compPollTimer = 0; return; }
        // Push latest library + active game + RA state to phone
        var ag = H.getActiveGame();
        var games = (H.getGames() || []).slice(0, 120).map(function (g) {
          return { title: H.displayTitleFor(g), sys: g.sys, path: g.path };
        });
        var achs = (window.OmnisRA && window.OmnisRA.getCachedAchievements) ? window.OmnisRA.getCachedAchievements() : [];
        var vol = ag ? (H.getGameCfg(ag.path, ag.sys).volume || 100) : 100;
        var snap = JSON.stringify({
          active_game: ag ? { title: H.displayTitleFor(ag), sys: ag.sys, path: ag.path } : null,
          playing: H.isPlaying ? H.isPlaying() : false,
          volume: vol,
          games: games,
          achievements: achs
        });
        await invoke("companion_update_state", { snapshotJson: snap });

        // Drain queued phone commands
        var cmds = await invoke("companion_poll_commands");
        if (cmds && cmds.length) {
          cmds.forEach(function (c) { handleCompanionCommand(c); });
        }
      } catch (e) {}
    }, 600);
  }

  function handleCompanionCommand(c) {
    if (!H || !c || !c.action) return;
    switch (c.action) {
      case "launch": {
        var g = (H.getGames() || []).find(function (x) { return x.path === c.path; });
        if (g) H.openGame(g);
        break;
      }
      case "toggle_pause": if ($("btn-play-pause")) $("btn-play-pause").click(); break;
      case "save_state": if ($("btn-state-save")) $("btn-state-save").click(); break;
      case "load_state": if ($("btn-state-load")) $("btn-state-load").click(); break;
      case "rewind": if ($("btn-rewind")) $("btn-rewind").click(); break;
      case "screenshot": if ($("btn-shot")) $("btn-shot").click(); break;
      case "quit_game": if ($("back")) $("back").click(); break;
      case "volume": {
        var ag = H.getActiveGame();
        if (ag) H.applyGameSettingPatch(ag, { volume: Math.max(0, Math.min(100, Number(c.value) || 0)) });
        break;
      }
    }
  }

  async function openCompanionModal() {
    if (!H) return;
    H.openModal("PHONE COMPANION & SECOND SCREEN", '<div id="comp-body">Loading\u2026</div>');
    async function render() {
      var body = $("comp-body");
      if (!body) return;
      var st = await invoke("companion_status").catch(function () { return { active: false }; });
      body.innerHTML =
        '<div class="netplay-status-box">' +
          '<div>' +
            '<div class="s-label">' + (st.active ? "Phone Companion Active" : "Turn Your Phone Into a Couch Remote &amp; Second Screen") + '</div>' +
            '<div class="s-help">' + (st.active ? ("Requests served: " + (st.requests || 0) + " \u00B7 Same Wi-Fi, zero app install needed.") : "Scan a QR code to launch/control games from your couch or view live RetroAchievements &amp; Type Charts on your phone.") + '</div>' +
          '</div>' +
          '<span class="netplay-pill' + (st.active ? " live" : "") + '">' + (st.active ? "LIVE" : "OFF") + '</span>' +
        '</div>' +
        (st.active
          ? '<div class="v3-room-code-box" style="display:flex;gap:16px;align-items:center;flex-wrap:wrap;">' +
              '<div>' + makeQrSvg(st.url) + '</div>' +
              '<div style="flex:1;min-width:220px;">' +
                '<div class="s-label">SCAN WITH PHONE CAMERA</div>' +
                '<div class="v3-room-code" style="font-size:14px;letter-spacing:.02em;word-break:break-all;" id="comp-url">' + esc(st.url) + '</div>' +
                '<div class="s-help" style="margin-bottom:10px;">PIN: <code>' + esc(st.pin) + '</code> \u00B7 Works in Safari &amp; Chrome on any phone or tablet.</div>' +
                '<div style="display:flex;gap:8px;">' +
                  '<button class="btn-primary btn-sm" id="comp-copy">Copy Link</button>' +
                  '<button class="btn-ghost btn-sm" id="comp-stop">Stop Companion</button>' +
                '</div>' +
              '</div>' +
            '</div>'
          : '<div class="s-actions" style="margin-top:12px;"><button class="btn-primary" id="comp-start">&#128241; Start Phone Companion (Port 55437)</button></div>'
        );

      var sBtn = $("comp-start");
      if (sBtn) sBtn.addEventListener("click", async function () {
        var r = await invoke("companion_start", { port: 55437 });
        if (r && r.ok) { startCompanionLoop(); H.showToast("Phone Companion Live!"); render(); }
      });
      var stBtn = $("comp-stop");
      if (stBtn) stBtn.addEventListener("click", async function () {
        await invoke("companion_stop");
        if (compPollTimer) { clearInterval(compPollTimer); compPollTimer = 0; }
        H.showToast("Phone Companion stopped");
        render();
      });
      var cpBtn = $("comp-copy");
      if (cpBtn) cpBtn.addEventListener("click", function () {
        var u = $("comp-url") ? $("comp-url").textContent : "";
        if (navigator.clipboard && u) navigator.clipboard.writeText(u).catch(function () {});
        H.showToast("Copied Companion URL!");
      });
    }
    render();
  }

  /* ========================================================================
   * 2. UNIVERSAL SAVE CONVERTER
   * ====================================================================== */
  function openSaveConverterModal() {
    if (!H) return;
    var curFile = null;
    H.openModal(
      "UNIVERSAL SAVE CONVERTER",
      '<div class="s-help" style="margin-bottom:10px;">Convert battery saves cleanly between <strong>Omnis / Delta iOS / Analogue Pocket / EverDrive</strong> (<code>.sav</code>), <strong>RetroArch</strong> (<code>.srm</code>), <strong>DeSmuME</strong> (<code>.dsv</code> footer), <strong>N64 Endian Swap</strong>, and <strong>PS1 Memory Cards</strong> (<code>.mcr</code>).</div>' +
      '<div style="display:flex;gap:8px;margin-bottom:12px;">' +
        '<button class="btn-primary btn-sm" id="sc-pick">Choose Save File\u2026</button>' +
        '<span class="s-help" id="sc-file-lbl" style="align-self:center;">No save file selected</span>' +
      '</div>' +
      '<div id="sc-inspect" class="v3-report" hidden></div>' +
      '<div id="sc-actions" style="margin-top:12px;" hidden>' +
        '<div class="setting-row">' +
          '<div><div class="s-label">Convert To Format</div><div class="s-help">Original save file is never modified.</div></div>' +
          '<select id="sc-target" class="s-select">' +
            '<option value="raw_sav">Raw .sav (Omnis / Delta / Pocket / EverDrive / mGBA)</option>' +
            '<option value="retroarch">RetroArch SRAM (.srm)</option>' +
            '<option value="desmume">DeSmuME Nintendo DS (.dsv + 122B footer)</option>' +
            '<option value="n64_swap32">N64 32-Bit Byte-Swap (Project64 &#8596; Mupen/ares)</option>' +
            '<option value="n64_swap16">N64 16-Bit Halfword Swap</option>' +
            '<option value="ps1_mcr">PlayStation 1 Memory Card (.mcr, 128 KB)</option>' +
          '</select>' +
        '</div>' +
        '<div class="s-actions" style="margin-top:10px;"><button class="btn-primary" id="sc-convert">Convert &amp; Save As\u2026</button></div>' +
      '</div>' +
      '<div id="sc-out" class="v3-report" hidden></div>'
    );

    $("sc-pick").addEventListener("click", async function () {
      var p = await invoke("save_conv_pick_input");
      if (!p) return;
      curFile = p;
      var info = await invoke("save_conv_inspect", { path: p });
      $("sc-file-lbl").textContent = info.filename || p;
      var box = $("sc-inspect");
      box.hidden = false;
      if (!info.ok) {
        box.textContent = "Error: " + info.error;
        return;
      }
      box.innerHTML =
        '<strong>Detected:</strong> ' + esc(info.detected_format) + '<br>' +
        '<strong>Size:</strong> ' + fmtSize(info.bytes) + ' (' + info.bytes + ' bytes) \u00B7 <strong>CRC32:</strong> <code>' + esc(info.crc32) + '</code>' +
        '<pre style="margin:6px 0 0;font-size:10.5px;opacity:.8;overflow:auto;">' + esc(info.hex_preview) + '</pre>';
      $("sc-actions").hidden = false;
      if (info.has_desmume_footer) $("sc-target").value = "raw_sav";
    });

    $("sc-convert").addEventListener("click", async function () {
      if (!curFile) return;
      var mode = $("sc-target").value;
      var res = await invoke("save_conv_convert", { srcPath: curFile, targetMode: mode });
      var out = $("sc-out");
      if (res && res.ok) {
        out.hidden = false;
        out.innerHTML = '<strong>Converted!</strong> ' + esc(res.summary) + '<br>Saved to: <code>' + esc(res.out_path) + '</code> (' + fmtSize(res.out_bytes) + ')';
        H.showToast("Save converted!");
      } else if (res && res.error !== "cancelled") {
        out.hidden = false;
        out.textContent = "Error: " + res.error;
      }
    });
  }

  /* ========================================================================
   * 3. PROFILE STATS, COMPLETION TRACKER, MEDIA GALLERY & GAMER CARD PNG
   * ====================================================================== */
  async function openProfileGalleryModal(initialTab) {
    if (!H) return;
    var tab = initialTab || "stats";
    H.openModal(
      "PROFILE, STATS & MEDIA GALLERY",
      '<div class="cm-tabs">' +
        '<button class="cm-tab" data-pg-tab="stats">&#128202; Lifetime Stats &amp; Card</button>' +
        '<button class="cm-tab" data-pg-tab="journal">&#128211; Completion Journal</button>' +
        '<button class="cm-tab" data-pg-tab="media">&#127902; Screenshots &amp; Clips</button>' +
      '</div>' +
      '<div id="pg-body" style="margin-top:12px;"></div>'
    );

    function render() {
      document.querySelectorAll("[data-pg-tab]").forEach(function (b) {
        b.classList.toggle("active", b.dataset.pgTab === tab);
      });
      if (tab === "stats") renderStatsTab();
      else if (tab === "journal") renderJournalTab();
      else renderMediaTab();
    }
    document.querySelectorAll("[data-pg-tab]").forEach(function (b) {
      b.addEventListener("click", function () { tab = b.dataset.pgTab; render(); });
    });
    render();
  }

  function collectStats() {
    var games = H.getGames() || [];
    var totalSec = 0, beaten = 0, mastered = 0, favs = 0;
    var bySys = {};
    var ranked = [];
    games.forEach(function (g) {
      var c = H.getGameCfg(g.path, g.sys);
      var sec = Number(c.playtimeSec) || 0;
      totalSec += sec;
      if (c.favorite) favs++;
      if (c.status === "beaten") beaten++;
      if (c.status === "mastered") { beaten++; mastered++; }
      bySys[g.sys] = (bySys[g.sys] || 0) + sec;
      ranked.push({ g: g, sec: sec, cfg: c, title: H.displayTitleFor(g) });
    });
    ranked.sort(function (a, b) { return b.sec - a.sec; });
    var sysBars = Object.keys(bySys)
      .map(function (k) { return { sys: k, sec: bySys[k] }; })
      .sort(function (a, b) { return b.sec - a.sec; })
      .slice(0, 6);
    return { games: games, totalSec: totalSec, beaten: beaten, mastered: mastered, favs: favs, ranked: ranked, sysBars: sysBars };
  }

  function renderStatsTab() {
    var body = $("pg-body");
    if (!body) return;
    var st = collectStats();
    var maxSys = Math.max(1, st.sysBars.length ? st.sysBars[0].sec : 1);

    body.innerHTML =
      '<div class="pg-kpi-grid">' +
        '<div class="pg-kpi"><div class="pg-kpi-val">' + fmtHours(st.totalSec) + '</div><div class="pg-kpi-lbl">Total Playtime</div></div>' +
        '<div class="pg-kpi"><div class="pg-kpi-val">' + st.games.length + '</div><div class="pg-kpi-lbl">Games in Library</div></div>' +
        '<div class="pg-kpi"><div class="pg-kpi-val">' + st.beaten + '</div><div class="pg-kpi-lbl">Beaten</div></div>' +
        '<div class="pg-kpi"><div class="pg-kpi-val">' + st.mastered + '</div><div class="pg-kpi-lbl">100% Mastered</div></div>' +
      '</div>' +
      '<div class="s-section-title" style="margin-top:14px;">PLAYTIME BY CONSOLE</div>' +
      (st.sysBars.length
        ? st.sysBars.map(function (b) {
            var pct = Math.max(4, Math.round((b.sec / maxSys) * 100));
            return '<div class="pg-bar-row"><span class="pg-bar-sys">' + esc(b.sys.toUpperCase()) + '</span><div class="pg-bar-track"><div class="pg-bar-fill" style="width:' + pct + '%;"></div></div><span class="pg-bar-val">' + fmtHours(b.sec) + '</span></div>';
          }).join("")
        : '<div class="s-help">Play some games to build your console playtime chart!</div>') +
      '<div class="s-section-title" style="margin-top:14px;">TOP PLAYED GAMES</div>' +
      '<div class="cm-list">' +
        st.ranked.slice(0, 5).map(function (r, idx) {
          return '<div class="cm-card"><div class="cm-card-main"><strong>#' + (idx + 1) + ' ' + esc(r.title) + '</strong> <span class="cm-sys-tag">' + esc(r.g.sys.toUpperCase()) + '</span></div><div class="cm-card-acts"><span class="cm-active-pill">' + fmtHours(r.sec) + '</span></div></div>';
        }).join("") +
      '</div>' +
      '<div class="s-actions" style="margin-top:14px;justify-content:space-between;">' +
        '<input type="text" id="gc-handle" class="s-input" placeholder="Your Gamer Tag (e.g. Jester)" value="' + esc(localStorage.getItem("omnis.gamerTag") || "Omnis Player") + '" style="max-width:220px;">' +
        '<button class="btn-primary" id="btn-export-card">&#127912; Export Shareable Gamer Card (.png)</button>' +
      '</div>';

    $("btn-export-card").addEventListener("click", async function () {
      var tag = ($("gc-handle").value || "Omnis Player").trim();
      try { localStorage.setItem("omnis.gamerTag", tag); } catch (e) {}
      var url = renderGamerCardPng(tag, st);
      var res = await invoke("media_save_gamer_card", { dataUrl: url });
      if (res && res.ok) {
        H.showToast("Saved Gamer Card to Documents\\Omnis\\Omnis-Gamer-Card.png!");
      }
    });
  }

  function renderGamerCardPng(handle, st) {
    var cv = document.createElement("canvas");
    cv.width = 1200;
    cv.height = 630;
    var ctx = cv.getContext("2d");
    var grad = ctx.createLinearGradient(0, 0, 1200, 630);
    grad.addColorStop(0, "#19060d");
    grad.addColorStop(0.55, "#0b0306");
    grad.addColorStop(1, "#2a0814");
    ctx.fillStyle = grad;
    ctx.fillRect(0, 0, 1200, 630);

    // Subtle crimson accent border & glow
    ctx.strokeStyle = "#dc143c";
    ctx.lineWidth = 4;
    ctx.strokeRect(20, 20, 1160, 590);

    ctx.fillStyle = "#ff2a55";
    ctx.font = "bold 24px Consolas, monospace";
    ctx.fillText("OMNIS · RETRO GAMER CARD", 60, 78);

    ctx.fillStyle = "#ffffff";
    ctx.font = "800 58px Segoe UI, sans-serif";
    ctx.fillText(handle.slice(0, 24), 60, 150);

    // 4 KPI boxes
    var kpis = [
      [fmtHours(st.totalSec), "TOTAL PLAYTIME"],
      [String(st.games.length), "LIBRARY GAMES"],
      [String(st.beaten), "BEATEN"],
      [String(st.mastered), "100% MASTERED"]
    ];
    kpis.forEach(function (k, i) {
      var x = 60 + i * 275;
      ctx.fillStyle = "rgba(220,20,60,0.12)";
      ctx.fillRect(x, 190, 250, 110);
      ctx.strokeStyle = "rgba(220,20,60,0.5)";
      ctx.lineWidth = 2;
      ctx.strokeRect(x, 190, 250, 110);
      ctx.fillStyle = "#ffffff";
      ctx.font = "800 42px Segoe UI, sans-serif";
      ctx.fillText(k[0], x + 22, 248);
      ctx.fillStyle = "#d9a7b5";
      ctx.font = "bold 14px Consolas, monospace";
      ctx.fillText(k[1], x + 22, 280);
    });

    ctx.fillStyle = "#ff5b7c";
    ctx.font = "bold 18px Consolas, monospace";
    ctx.fillText("MOST PLAYED TITLES", 60, 355);

    st.ranked.slice(0, 4).forEach(function (r, idx) {
      var y = 398 + idx * 46;
      ctx.fillStyle = "rgba(255,255,255,0.05)";
      ctx.fillRect(60, y - 30, 1080, 38);
      ctx.fillStyle = "#ff2a55";
      ctx.font = "bold 18px Consolas, monospace";
      ctx.fillText("#" + (idx + 1) + "  [" + r.g.sys.toUpperCase() + "]", 78, y - 4);
      ctx.fillStyle = "#ffffff";
      ctx.font = "bold 20px Segoe UI, sans-serif";
      ctx.fillText(r.title.slice(0, 48), 220, y - 4);
      ctx.fillStyle = "#f6c453";
      ctx.font = "bold 18px Consolas, monospace";
      ctx.fillText(fmtHours(r.sec), 1030, y - 4);
    });

    ctx.fillStyle = "#8a6872";
    ctx.font = "16px Consolas, monospace";
    ctx.fillText("github.com/Recoi1/omnis  ·  46 Systems  ·  100% Native Rust + C/C++", 60, 588);
    return cv.toDataURL("image/png");
  }

  function renderJournalTab() {
    var body = $("pg-body");
    if (!body) return;
    var games = H.getGames() || [];
    body.innerHTML =
      '<div class="s-help" style="margin-bottom:10px;">Track completion status and star ratings across your library.</div>' +
      '<div class="cm-list" style="max-height:400px;overflow-y:auto;">' +
      games.slice(0, 80).map(function (g, i) {
        var c = H.getGameCfg(g.path, g.sys);
        var st = c.status || "backlog";
        var stars = Number(c.rating) || 0;
        return (
          '<div class="cm-card">' +
            '<div class="cm-card-main"><strong>' + esc(H.displayTitleFor(g)) + '</strong> <span class="cm-sys-tag">' + esc(g.sys.toUpperCase()) + '</span></div>' +
            '<div class="cm-card-acts" style="gap:6px;">' +
              '<select class="s-select" data-j-st="' + i + '" style="min-width:116px;padding:4px 6px;font-size:11.5px;">' +
                '<option value="backlog"' + (st === "backlog" ? " selected" : "") + '>Backlog</option>' +
                '<option value="playing"' + (st === "playing" ? " selected" : "") + '>Playing</option>' +
                '<option value="beaten"' + (st === "beaten" ? " selected" : "") + '>Beaten</option>' +
                '<option value="mastered"' + (st === "mastered" ? " selected" : "") + '>100% Mastered</option>' +
                '<option value="dropped"' + (st === "dropped" ? " selected" : "") + '>Dropped</option>' +
              '</select>' +
              '<select class="s-select" data-j-rt="' + i + '" style="min-width:74px;padding:4px 6px;font-size:11.5px;">' +
                '<option value="0"' + (stars === 0 ? " selected" : "") + '>No ★</option>' +
                '<option value="1"' + (stars === 1 ? " selected" : "") + '>1 ★</option>' +
                '<option value="2"' + (stars === 2 ? " selected" : "") + '>2 ★</option>' +
                '<option value="3"' + (stars === 3 ? " selected" : "") + '>3 ★</option>' +
                '<option value="4"' + (stars === 4 ? " selected" : "") + '>4 ★</option>' +
                '<option value="5"' + (stars === 5 ? " selected" : "") + '>5 ★</option>' +
              '</select>' +
            '</div>' +
          '</div>'
        );
      }).join("") +
      '</div>';

    body.querySelectorAll("[data-j-st]").forEach(function (sel) {
      sel.addEventListener("change", function () {
        var g = games[Number(sel.dataset.jSt)];
        if (g) H.applyGameSettingPatch(g, { status: sel.value });
      });
    });
    body.querySelectorAll("[data-j-rt]").forEach(function (sel) {
      sel.addEventListener("change", function () {
        var g = games[Number(sel.dataset.jRt)];
        if (g) H.applyGameSettingPatch(g, { rating: Number(sel.value) || 0 });
      });
    });
  }

  async function renderMediaTab() {
    var body = $("pg-body");
    if (!body) return;
    body.innerHTML = '<div class="s-help">Loading captured screenshots &amp; gameplay clips\u2026</div>';
    var items = await invoke("media_list").catch(function () { return []; });
    if (!items.length) {
      body.innerHTML = '<div class="v3-empty-box">No screenshots or clips yet! Press <code>F12</code> for screenshots, <code>F10</code> to record clips, or <code>Alt+F10</code> for 30s Instant Replay while playing.</div>';
      return;
    }
    body.innerHTML =
      '<div id="media-viewer" style="margin-bottom:12px;" hidden></div>' +
      '<div class="cm-list" style="max-height:360px;overflow-y:auto;">' +
      items.slice(0, 60).map(function (it, i) {
        return (
          '<div class="cm-card">' +
            '<div class="cm-card-main"><strong>' + esc(it.name) + '</strong> <span class="cm-sys-tag">' + (it.kind === "clip" ? "WEBM CLIP" : "PNG") + '</span><div class="cm-card-note">' + fmtSize(it.bytes) + '</div></div>' +
            '<div class="cm-card-acts">' +
              '<button class="btn-primary btn-sm" data-m-view="' + i + '">Preview</button>' +
              '<button class="btn-ghost btn-sm" data-m-del="' + i + '">Delete</button>' +
            '</div>' +
          '</div>'
        );
      }).join("") +
      '</div>';

    body.querySelectorAll("[data-m-view]").forEach(function (b) {
      b.addEventListener("click", async function () {
        var it = items[Number(b.dataset.mView)];
        var r = await invoke("media_read_data_url", { path: it.path });
        var vw = $("media-viewer");
        if (r && r.ok && vw) {
          vw.hidden = false;
          vw.innerHTML = it.kind === "clip"
            ? '<video controls autoplay src="' + r.data_url + '" style="width:100%;max-height:280px;border-radius:6px;border:1px solid var(--border-accent);background:#000;"></video>'
            : '<img src="' + r.data_url + '" style="max-width:100%;max-height:280px;border-radius:6px;border:1px solid var(--border-accent);display:block;margin:0 auto;">';
        }
      });
    });
    body.querySelectorAll("[data-m-del]").forEach(function (b) {
      b.addEventListener("click", async function () {
        var it = items[Number(b.dataset.mDel)];
        await invoke("media_delete", { path: it.path });
        H.showToast("Deleted " + it.name);
        renderMediaTab();
      });
    });
  }

  /* ========================================================================
   * 4. ONE-CLICK HANDHELD SD CARD & FLASHCART EXPORTER
   * ====================================================================== */
  function openHandheldExportModal() {
    if (!H) return;
    var games = H.getGames() || [];
    var favCount = games.filter(function (g) { return !!H.getGameCfg(g.path, g.sys).favorite; }).length;

    H.openModal(
      "HANDHELD SD CARD & FLASHCART EXPORTER",
      '<div class="s-help" style="margin-bottom:10px;">Export your ROMs, battery saves &amp; box art in the exact folder layout for retro handhelds &amp; flashcarts (safe copy — never moves originals).</div>' +
      '<div class="setting-row">' +
        '<div><div class="s-label">Target Device Preset</div><div class="s-help">Automatically maps console folders, save formats &amp; cover art paths.</div></div>' +
        '<select id="he-preset" class="s-select">' +
          '<option value="onion">Miyoo Mini / OnionOS</option>' +
          '<option value="garlic">Anbernic / GarlicOS &amp; MuOS</option>' +
          '<option value="esde">Steam Deck / Retroid (ES-DE)</option>' +
          '<option value="pocket">Analogue Pocket (openFPGA)</option>' +
          '<option value="everdrive">EverDrive / EZ-Flash Flashcart</option>' +
        '</select>' +
      '</div>' +
      '<div class="setting-row">' +
        '<div><div class="s-label">Games to Export</div></div>' +
        '<select id="he-scope" class="s-select">' +
          '<option value="fav">Favorites Only (' + favCount + ' games)</option>' +
          '<option value="all"' + (favCount === 0 ? " selected" : "") + '>Entire Library (' + games.length + ' games)</option>' +
        '</select>' +
      '</div>' +
      '<div class="setting-row" style="flex-direction:column;align-items:stretch;gap:6px;">' +
        '<div style="display:flex;justify-content:space-between;align-items:center;"><div class="s-label">SD Card / Destination Folder</div><button class="btn-ghost btn-sm" id="he-pick">Browse SD Card\u2026</button></div>' +
        '<input type="text" id="he-dest" class="s-input" placeholder="e.g. E:\\ (root of your Miyoo / Anbernic / Pocket SD card)">' +
      '</div>' +
      '<div class="v3-mig-opts">' +
        '<label class="turbo-chk"><input type="checkbox" id="he-saves" class="ra-check" checked> Include Battery Saves</label>' +
        '<label class="turbo-chk"><input type="checkbox" id="he-art" class="ra-check" checked> Download &amp; Format Box Art</label>' +
      '</div>' +
      '<div class="s-actions" style="margin-top:12px;"><button class="btn-primary" id="he-run">&#128190; Export to SD Card</button></div>' +
      '<div id="he-report" class="v3-report" hidden></div>'
    );

    $("he-pick").addEventListener("click", async function () {
      var d = await invoke("handheld_pick_dest");
      if (d) $("he-dest").value = d;
    });
    $("he-run").addEventListener("click", async function () {
      var dest = ($("he-dest").value || "").trim();
      if (!dest) { H.showToast("Choose a destination SD card or folder first"); return; }
      var scope = $("he-scope").value;
      var list = scope === "fav"
        ? games.filter(function (g) { return !!H.getGameCfg(g.path, g.sys).favorite; })
        : games;
      if (!list.length) { H.showToast("No games matched that selection"); return; }

      var btn = $("he-run");
      btn.disabled = true;
      btn.textContent = "Exporting " + list.length + " game(s)\u2026";
      var req = {
        preset: $("he-preset").value,
        dest_root: dest,
        include_saves: !!$("he-saves").checked,
        include_art: !!$("he-art").checked,
        games: list.map(function (g) {
          return { name: H.displayTitleFor(g), path: g.path, sys: g.sys, image_url: H.coverUrlFor(g) || null };
        })
      };
      var rep = await invoke("handheld_export", { req: req });
      btn.disabled = false;
      btn.textContent = "\u2713 Export Complete";
      var box = $("he-report");
      box.hidden = false;
      box.innerHTML =
        '<strong>Handheld Export Ready!</strong><br>' +
        'Copied <strong>' + rep.roms_copied + '</strong> ROM(s), <strong>' + rep.saves_copied + '</strong> save(s), <strong>' + rep.art_saved + '</strong> cover image(s) (' + fmtSize(rep.bytes_copied) + ') into <code>' + esc(rep.dest_root) + '</code>.';
      H.showToast("Exported " + rep.roms_copied + " games to handheld!");
    });
  }

  window.OmnisV5 = {
    init: function (host) { H = host; },
    openCompanionModal: openCompanionModal,
    openSaveConverterModal: openSaveConverterModal,
    openProfileGalleryModal: openProfileGalleryModal,
    openHandheldExportModal: openHandheldExportModal
  };
})();
