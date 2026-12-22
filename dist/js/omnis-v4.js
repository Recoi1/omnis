/* Omnis v4 Flagship Extensions:
 * 1. Zero-Install Browser Remote Co-Op ("Parsec-Lite" for ALL Systems)
 * 2. Library Doctor (ROM Deduplicator, Verifier & Safe Space Saver)
 * 3. In-Game Spoiler-Free Guide, PDF Manual Viewer & Quick Reference (F4)
 * 4. Shareable `.omnis-challenge` Snapshots (Boss Rushes & Discord Challenges)
 * 5. Per-Game Multi-Mod & Patch Manager
 */
(function () {
  "use strict";

  var $ = function (id) { return document.getElementById(id); };
  var H = null;
  var coopStreamTimer = 0;
  var coopCanvas = null;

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
    if (b >= 1073741824) return (b / 1073741824).toFixed(2) + " GB";
    if (b >= 1048576) return (b / 1048576).toFixed(1) + " MB";
    if (b >= 1024) return Math.round(b / 1024) + " KB";
    return b + " B";
  }

  /* ========================================================================
   * 1. ZERO-INSTALL BROWSER REMOTE CO-OP ("PARSEC-LITE")
   * ====================================================================== */
  function startCoopFramePump() {
    if (coopStreamTimer) return;
    if (!coopCanvas) coopCanvas = document.createElement("canvas");
    coopStreamTimer = setInterval(function () {
      var src = $("emu-screen");
      if (!src || !src.width || !src.height || ($("play") && $("play").hidden)) return;
      try {
        var maxW = 640;
        var scale = src.width > maxW ? (maxW / src.width) : 1;
        coopCanvas.width = Math.max(160, Math.round(src.width * scale));
        coopCanvas.height = Math.max(120, Math.round(src.height * scale));
        var ctx = coopCanvas.getContext("2d");
        ctx.drawImage(src, 0, 0, coopCanvas.width, coopCanvas.height);
        var jpg = coopCanvas.toDataURL("image/jpeg", 0.65);
        invoke("remote_coop_push_frame", { dataUrl: jpg }).catch(function () {});
      } catch (e) {}
    }, 45); // ~22 FPS crisp low-latency MJPEG stream
  }

  function stopCoopFramePump() {
    if (coopStreamTimer) { clearInterval(coopStreamTimer); coopStreamTimer = 0; }
  }

  async function openRemoteCoopModal() {
    if (!H) return;
    H.openModal("BROWSER REMOTE CO-OP (PARSEC-LITE)", '<div id="rcoop-body">Loading\u2026</div>');
    async function render() {
      var body = $("rcoop-body");
      if (!body) return;
      var st = await invoke("remote_coop_status").catch(function () { return { active: false }; });
      body.innerHTML =
        '<div class="netplay-status-box">' +
          '<div>' +
            '<div class="s-label">' + (st.active ? "Streaming Live for Player 2" : "Play Co-Op With Anyone — Zero Install, Zero ROM Needed") + '</div>' +
            '<div class="s-help">' + (st.active
              ? ("Viewers: " + (st.viewers || 0) + " \u00B7 P2 Pad: " + (st.p2_connected ? "Connected \u2713" : "Waiting") + " \u00B7 Frames: " + (st.frames_sent || 0))
              : "Works on EVERY core (SNES, N64, GameCube, PS2, NDS, Genesis). Your friend opens a browser link on their phone or laptop and plays as Player 2!") + '</div>' +
          '</div>' +
          '<span class="netplay-pill' + (st.active ? " live" : "") + '">' + (st.active ? "LIVE" : "OFF") + '</span>' +
        '</div>' +
        (st.active
          ? '<div class="v3-room-code-box">' +
              '<div style="display:flex;justify-content:space-between;align-items:center;gap:8px;">' +
                '<span class="s-label">SHARE THIS BROWSER LINK (PHONE OR PC)</span>' +
                '<button class="btn-primary btn-sm" id="rcoop-copy">Copy Link</button>' +
              '</div>' +
              '<div class="v3-room-code" style="font-size:15px;letter-spacing:.03em;word-break:break-all;" id="rcoop-url">' + esc(st.url) + '</div>' +
              '<div class="s-help">PIN: <code>' + esc(st.pin) + '</code> \u00B7 Friend can use Touch Controls, Keyboard, or a plugged-in Xbox/PS/Switch controller right in Chrome/Safari!</div>' +
            '</div>' +
            '<div class="s-actions"><button class="btn-ghost btn-sm" id="rcoop-stop">Stop Stream Co-Op</button></div>'
          : '<div class="s-actions" style="margin-top:12px;">' +
              '<button class="btn-primary" id="rcoop-start">&#128225; Start Browser Remote Co-Op (Port 55436)</button>' +
            '</div>'
        );

      var startBtn = $("rcoop-start");
      if (startBtn) startBtn.addEventListener("click", async function () {
        var r = await invoke("remote_coop_start", { port: 55436 });
        if (r && r.ok) {
          startCoopFramePump();
          H.showToast("Remote Co-Op Live! Share the browser link.");
          render();
        } else {
          H.showToast("Failed: " + ((r && r.error) || "error"));
        }
      });
      var stopBtn = $("rcoop-stop");
      if (stopBtn) stopBtn.addEventListener("click", async function () {
        stopCoopFramePump();
        await invoke("remote_coop_stop");
        H.showToast("Remote Co-Op stopped");
        render();
      });
      var copyBtn = $("rcoop-copy");
      if (copyBtn) copyBtn.addEventListener("click", function () {
        var u = $("rcoop-url") ? $("rcoop-url").textContent : "";
        if (navigator.clipboard && u) navigator.clipboard.writeText(u).catch(function () {});
        H.showToast("Copied Remote Co-Op Link!");
      });
    }
    render();
  }

  /* ========================================================================
   * 2. LIBRARY DOCTOR — DEDUPLICATOR, VERIFIER & SAFE SPACE SAVER
   * ====================================================================== */
  async function openDoctorModal() {
    if (!H) return;
    H.openModal("LIBRARY DOCTOR — DEDUPLICATOR & SPACE SAVER", '<div id="doc-body">Scanning your ROM folders\u2026</div>');
    var folders = H.getFolders ? H.getFolders() : [];
    var body = $("doc-body");
    if (!folders.length) {
      body.innerHTML = '<div class="v3-empty-box">Add at least one ROM folder first so Library Doctor can analyze duplicates and compression savings.</div>';
      return;
    }

    async function runScan() {
      body.innerHTML = '<div class="s-help">Hashing &amp; analyzing ROM folders (read-only scan)\u2026</div>';
      var rep = await invoke("doctor_scan", { folders: folders }).catch(function () { return null; });
      if (!rep) { body.innerHTML = '<div class="s-help">Scan failed.</div>'; return; }

      var zippables = (rep.compressible_roms || []).filter(function (c) { return c.mode === "zip"; });
      var discs = (rep.compressible_roms || []).filter(function (c) { return c.mode === "disc"; });
      var allDupePaths = [];
      (rep.exact_dupes || []).forEach(function (g) { allDupePaths = allDupePaths.concat(g.dupe_paths); });
      var regionDupePaths = [];
      (rep.region_dupes || []).forEach(function (g) { regionDupePaths = regionDupePaths.concat(g.dupe_paths); });

      body.innerHTML =
        '<div class="netplay-status-box">' +
          '<div>' +
            '<div class="s-label">Scanned ' + rep.scanned_files + ' ROM files (' + fmtSize(rep.total_bytes) + ')</div>' +
            '<div class="s-help">Recoverable from duplicates: <strong>' + fmtSize(rep.est_reclaim_dupes) + '</strong> \u00B7 Est. compression savings: <strong>' + fmtSize(rep.est_reclaim_compress) + '</strong></div>' +
          '</div>' +
          '<button class="btn-ghost btn-sm" id="doc-rescan">&#8635; Rescan</button>' +
        '</div>' +
        '<div class="data-tools-grid" style="margin-bottom:12px;">' +
          '<div class="data-card">' +
            '<div class="data-card-title">Exact Byte Duplicates (' + rep.exact_dupes.length + ' groups)</div>' +
            '<div class="data-card-sub">Identical ROM copies under different filenames. Safely moved to <code>_Omnis_Quarantine</code> (never deleted).</div>' +
            '<button class="btn-primary btn-sm" id="doc-clean-exact"' + (allDupePaths.length ? '' : ' disabled') + '>Quarantine ' + allDupePaths.length + ' Exact Dupe(s)</button>' +
          '</div>' +
          '<div class="data-card">' +
            '<div class="data-card-title">Region / Rev Duplicates (' + rep.region_dupes.length + ' groups)</div>' +
            '<div class="data-card-sub">Keeps best dump (USA &gt; World &gt; Europe &gt; Japan) and quarantines extra regions/betas.</div>' +
            '<button class="btn-ghost btn-sm" id="doc-clean-region"' + (regionDupePaths.length ? '' : ' disabled') + '>Quarantine ' + regionDupePaths.length + ' Extra Region(s)</button>' +
          '</div>' +
          '<div class="data-card">' +
            '<div class="data-card-title">Compress 2D ROMs to .ZIP (' + zippables.length + ' files)</div>' +
            '<div class="data-card-sub">Pure-Rust ZIP packing (Omnis boots .zip natively!). Moves raw files safely to quarantine.</div>' +
            '<button class="btn-primary btn-sm" id="doc-zip-all"' + (zippables.length ? '' : ' disabled') + '>Compress ' + zippables.length + ' ROM(s)</button>' +
          '</div>' +
          '<div class="data-card">' +
            '<div class="data-card-title">Uncompressed Disc ISOs (' + discs.length + ' files)</div>' +
            '<div class="data-card-sub">' + (discs.length ? ('Est. ' + fmtSize(discs.reduce(function (a, x) { return a + x.est_save_bytes; }, 0)) + ' saveable via .chd / .rvz. ' + (rep.has_chdman ? 'chdman detected!' : 'Tip: chdman / DolphinTool shrink PS1/PS2/GC ISOs by ~50%.')) : 'All your disc images are already compressed!') + '</div>' +
          '</div>' +
        '</div>' +
        '<div id="doc-result" class="v3-report" hidden></div>' +
        (rep.exact_dupes.length || rep.region_dupes.length
          ? '<div class="cm-list" style="max-height:210px;overflow-y:auto;">' +
              rep.exact_dupes.concat(rep.region_dupes).slice(0, 20).map(function (g) {
                return '<div class="cm-card"><div class="cm-card-main"><div class="cm-card-top"><strong>' + esc(g.title) + '</strong><span class="cm-sys-tag">' + esc(g.kind.toUpperCase()) + '</span><span class="cm-active-pill">Save ' + fmtSize(g.reclaim_bytes) + '</span></div><div class="cm-card-note">Keep: ' + esc(g.keep_path) + '<br>Extra: ' + esc(g.dupe_paths.join(", ")) + '</div></div></div>';
              }).join("") +
            '</div>'
          : '<div class="s-help">Your ROM library looks squeaky clean — no duplicates detected!</div>'
        );

      $("doc-rescan").addEventListener("click", runScan);
      $("doc-clean-exact").addEventListener("click", async function () {
        var r = await invoke("doctor_quarantine", { paths: allDupePaths });
        showDocAction("Quarantined " + r.processed + " exact duplicate(s), freed " + fmtSize(r.bytes_saved) + " into " + r.quarantine_dir);
        H.rescanLibrary();
        runScan();
      });
      $("doc-clean-region").addEventListener("click", async function () {
        var r = await invoke("doctor_quarantine", { paths: regionDupePaths });
        showDocAction("Quarantined " + r.processed + " region duplicate(s), freed " + fmtSize(r.bytes_saved));
        H.rescanLibrary();
        runScan();
      });
      $("doc-zip-all").addEventListener("click", async function () {
        var btn = $("doc-zip-all");
        btn.disabled = true;
        btn.textContent = "Compressing\u2026";
        var r = await invoke("doctor_compress_zip", { paths: zippables.map(function (z) { return z.path; }) });
        showDocAction("Compressed " + r.processed + " ROM(s) to .zip, saved " + fmtSize(r.bytes_saved) + "!");
        H.rescanLibrary();
        runScan();
      });
      function showDocAction(msg) {
        H.showToast(msg);
        var box = $("doc-result");
        if (box) { box.hidden = false; box.textContent = msg; }
      }
    }
    runScan();
  }

  /* ========================================================================
   * 3. IN-GAME SPOILER-FREE GUIDE, PDF MANUAL VIEWER & QUICK REFERENCE (F4)
   * ====================================================================== */
  var PKMN_TYPES = {
    Normal:   { weak: ["Fighting"], resist: [], immune: ["Ghost"] },
    Fire:     { weak: ["Water","Ground","Rock"], resist: ["Fire","Grass","Ice","Bug","Steel","Fairy"], immune: [] },
    Water:    { weak: ["Electric","Grass"], resist: ["Fire","Water","Ice","Steel"], immune: [] },
    Electric: { weak: ["Ground"], resist: ["Electric","Flying","Steel"], immune: [] },
    Grass:    { weak: ["Fire","Ice","Poison","Flying","Bug"], resist: ["Water","Electric","Grass","Ground"], immune: [] },
    Ice:      { weak: ["Fire","Fighting","Rock","Steel"], resist: ["Ice"], immune: [] },
    Fighting: { weak: ["Flying","Psychic","Fairy"], resist: ["Bug","Rock","Dark"], immune: [] },
    Poison:   { weak: ["Ground","Psychic"], resist: ["Grass","Fighting","Poison","Bug","Fairy"], immune: [] },
    Ground:   { weak: ["Water","Grass","Ice"], resist: ["Poison","Rock"], immune: ["Electric"] },
    Flying:   { weak: ["Electric","Ice","Rock"], resist: ["Grass","Fighting","Bug"], immune: ["Ground"] },
    Psychic:  { weak: ["Bug","Ghost","Dark"], resist: ["Fighting","Psychic"], immune: [] },
    Bug:      { weak: ["Fire","Flying","Rock"], resist: ["Grass","Fighting","Ground"], immune: [] },
    Rock:     { weak: ["Water","Grass","Fighting","Ground","Steel"], resist: ["Normal","Fire","Poison","Flying"], immune: [] },
    Ghost:    { weak: ["Ghost","Dark"], resist: ["Poison","Bug"], immune: ["Normal","Fighting"] },
    Dragon:   { weak: ["Ice","Dragon","Fairy"], resist: ["Fire","Water","Electric","Grass"], immune: [] },
    Dark:     { weak: ["Fighting","Bug","Fairy"], resist: ["Ghost","Dark"], immune: ["Psychic"] },
    Steel:    { weak: ["Fire","Fighting","Ground"], resist: ["Normal","Grass","Ice","Flying","Psychic","Bug","Rock","Dragon","Steel","Fairy"], immune: ["Poison"] },
    Fairy:    { weak: ["Poison","Steel"], resist: ["Fighting","Bug","Dark"], immune: ["Dragon"] }
  };

  function toggleGuideDrawer(forceState) {
    var dr = $("guide-drawer");
    if (!dr) return;
    var nextOpen = forceState !== undefined ? !!forceState : dr.hidden;
    dr.hidden = !nextOpen;
    if (nextOpen) {
      loadManualPane();
      renderQuickRefPane();
    }
  }

  async function loadManualPane() {
    var box = $("guide-manual-box");
    var g = H ? H.getActiveGame() : null;
    if (!box || !g) return;
    var cfg = H.getGameCfg(g.path, g.sys);
    box.innerHTML = '<div class="s-help">Checking for PDF manual\u2026</div>';
    var res = await invoke("guide_load_manual", { romPath: g.path, customPdf: cfg.manualPdf || null }).catch(function () { return null; });
    if (res && res.ok && res.data_url) {
      box.innerHTML =
        '<div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:6px;">' +
          '<span class="s-help">' + esc(res.name) + '</span>' +
          '<button class="btn-ghost btn-sm" id="guide-pick-pdf">Change PDF</button>' +
        '</div>' +
        '<iframe class="guide-pdf-frame" src="' + res.data_url + '" title="Game Manual"></iframe>';
    } else {
      box.innerHTML =
        '<div class="v3-empty-box" style="margin-top:4px;">' +
          esc((res && res.error) || "No PDF manual found.") +
          '<div style="margin-top:10px;"><button class="btn-primary btn-sm" id="guide-pick-pdf">&#128214; Attach PDF Manual</button></div>' +
        '</div>';
    }
    var btn = $("guide-pick-pdf");
    if (btn) btn.addEventListener("click", async function () {
      var p = await invoke("guide_pick_manual");
      if (p && g) {
        H.applyGameSettingPatch(g, { manualPdf: p });
        loadManualPane();
      }
    });
  }

  function renderQuickRefPane() {
    var box = $("guide-ref-box");
    if (!box) return;
    var types = Object.keys(PKMN_TYPES);
    box.innerHTML =
      '<div class="s-label" style="margin-bottom:6px;">Pok\u00E9mon Defending Type Weakness Lookup</div>' +
      '<div class="pkmn-type-grid">' +
        types.map(function (t) { return '<button class="pkmn-type-btn" data-pt="' + t + '">' + t + '</button>'; }).join("") +
      '</div>' +
      '<div id="pkmn-type-out" class="v3-report" style="margin-top:8px;">Click any defending type above to see 2x Weaknesses, 0.5x Resistances, and 0x Immunities.</div>' +
      '<div class="s-label" style="margin:14px 0 6px;">Omnis In-Game Hotkeys</div>' +
      '<div class="s-help" style="line-height:1.6;">' +
        '<code>F1</code> Big Picture OS \u00B7 <code>F4</code> Guide &amp; Manual \u00B7 <code>F5/F8</code> Save/Load State<br>' +
        '<code>F6</code> Dual-Screen Layout \u00B7 <code>F7</code> Live Screen Translator \u00B7 <code>F9</code> FPS HUD<br>' +
        '<code>F10</code> Record Clip \u00B7 <code>Alt+F10</code> 30s Instant Replay \u00B7 <code>F12</code> Screenshot \u00B7 <code>Backspace</code> Rewind' +
      '</div>';

    box.querySelectorAll("[data-pt]").forEach(function (b) {
      b.addEventListener("click", function () {
        box.querySelectorAll("[data-pt]").forEach(function (x) { x.classList.remove("active"); });
        b.classList.add("active");
        var info = PKMN_TYPES[b.dataset.pt];
        $("pkmn-type-out").innerHTML =
          '<strong>Defending: ' + b.dataset.pt + '</strong><br>' +
          '<span style="color:#ff6b86;">2x Weak to:</span> ' + (info.weak.join(", ") || "None") + '<br>' +
          '<span style="color:#7ef2a9;">0.5x Resists:</span> ' + (info.resist.join(", ") || "None") + '<br>' +
          '<span style="color:#f6c453;">0x Immune to:</span> ' + (info.immune.join(", ") || "None");
      });
    });
  }

  async function askHint(level) {
    var g = H ? H.getActiveGame() : null;
    if (!g) return;
    var q = ($("guide-hint-q") ? $("guide-hint-q").value : "").trim() || "I'm stuck here — what should I do next?";
    var out = $("guide-hint-out");
    if (out) { out.hidden = false; out.textContent = "Thinking (Level " + level + " spoiler-free hint)\u2026"; }
    var shot = null;
    if ($("guide-hint-img") && $("guide-hint-img").checked) {
      var cv = $("emu-screen");
      if (cv && cv.width) { try { shot = cv.toDataURL("image/png"); } catch (e) {} }
    }
    var res = await invoke("guide_ask_hint", {
      gameTitle: H.displayTitleFor(g),
      sys: g.sys,
      question: q,
      level: level,
      screenshotDataUrl: shot
    }).catch(function (e) { return { ok: false, error: String(e) }; });
    if (out) {
      out.hidden = false;
      out.textContent = res.ok ? res.text : ("Notice: " + (res.error || "unavailable"));
    }
  }

  /* ========================================================================
   * 4. SHAREABLE `.omnis-challenge` SNAPSHOTS
   * ====================================================================== */
  function openChallengeExportModal() {
    var g = H ? H.getActiveGame() : null;
    if (!g) { H && H.showToast("Launch a game first to export a challenge snapshot"); return; }
    var cfg = H.getGameCfg(g.path, g.sys);
    H.openModal(
      "EXPORT SHAREABLE CHALLENGE (.omnis-challenge)",
      '<div class="s-help" style="margin-bottom:10px;">Packages your current live Save State + active Mutators + screenshot into a single tiny file anyone can drag into Omnis!</div>' +
      '<div class="setting-row" style="flex-direction:column;align-items:stretch;gap:6px;"><div class="s-label">Challenge Title</div><input type="text" id="ch-title" class="s-input" value="' + esc(H.displayTitleFor(g)) + ' Challenge"></div>' +
      '<div class="setting-row" style="flex-direction:column;align-items:stretch;gap:6px;"><div class="s-label">Your Name / Handle</div><input type="text" id="ch-author" class="s-input" placeholder="e.g. Jester"></div>' +
      '<div class="setting-row" style="flex-direction:column;align-items:stretch;gap:6px;"><div class="s-label">Challenge Goal / Description</div><input type="text" id="ch-desc" class="s-input" placeholder="e.g. Beat this boss without dying in Ironman Mirror mode!"></div>' +
      '<div class="v3-mig-opts">' +
        '<label class="turbo-chk"><input type="checkbox" id="ch-mirror" class="ra-check"' + (cfg.mutMirror ? " checked" : "") + '> Mirror World</label>' +
        '<label class="turbo-chk"><input type="checkbox" id="ch-ironman" class="ra-check"' + (cfg.mutIronman ? " checked" : "") + '> Ironman Lock</label>' +
        '<label class="turbo-chk"><input type="checkbox" id="ch-esc" class="ra-check"' + (cfg.mutEscalate ? " checked" : "") + '> Speed Escalation</label>' +
      '</div>' +
      '<div class="s-actions" style="margin-top:14px;"><button class="btn-primary" id="ch-do-export">&#127942; Export .omnis-challenge</button></div>'
    );
    $("ch-do-export").addEventListener("click", async function () {
      var thumb = null;
      var cv = $("emu-screen");
      if (cv && cv.width) { try { thumb = cv.toDataURL("image/png"); } catch (e) {} }
      var hashes = await invoke("rom_hashes", { path: g.path }).catch(function () { return {}; });
      var manifest = {
        version: 1,
        title: ($("ch-title").value || "Omnis Challenge").trim(),
        author: ($("ch-author").value || "Player").trim(),
        description: ($("ch-desc").value || "").trim(),
        game_name: H.displayTitleFor(g),
        sys: g.sys,
        rom_crc32: (hashes && hashes.crc32) || "",
        mut_mirror: !!$("ch-mirror").checked,
        mut_escalate: !!$("ch-esc").checked,
        mut_ironman: !!$("ch-ironman").checked,
        mut_visual: cfg.mutVisual || "none",
        target_time_ms: 0
      };
      var res = await invoke("challenge_export", { romPath: g.path, manifest: manifest, thumbDataUrl: thumb });
      if (res && res.ok) {
        H.showToast("Exported challenge (" + fmtSize(res.bytes) + ")!");
        H.closeModal();
      } else if (res && !res.cancelled) {
        H.showToast("Export failed: " + (res.error || "error"));
      }
    });
  }

  async function importAndLaunchChallenge(filePath) {
    if (!H) return;
    var path = filePath || await invoke("challenge_pick_file");
    if (!path) return;
    var loaded = await invoke("challenge_import", { path: path });
    if (!loaded || !loaded.ok) {
      H.showToast("Invalid challenge file: " + ((loaded && loaded.error) || "error"));
      return;
    }
    var m = loaded.manifest;
    var games = H.getGames ? H.getGames() : [];
    var normTarget = (m.game_name || "").toLowerCase().replace(/[^a-z0-9]/g, "");
    var match = games.find(function (g) {
      if (g.sys !== m.sys) return false;
      var n = H.displayTitleFor(g).toLowerCase().replace(/[^a-z0-9]/g, "");
      return n === normTarget || n.indexOf(normTarget) >= 0 || normTarget.indexOf(n) >= 0;
    });

    var rules = [];
    if (m.mut_mirror) rules.push("Mirror World");
    if (m.mut_ironman) rules.push("Ironman Lock");
    if (m.mut_escalate) rules.push("Speed Escalation");

    H.openModal(
      "CHALLENGE SNAPSHOT",
      '<div style="display:flex;gap:14px;align-items:flex-start;">' +
        (loaded.thumb_data_url ? '<img src="' + loaded.thumb_data_url + '" style="width:140px;border-radius:6px;border:1px solid var(--border-accent);">' : '') +
        '<div style="flex:1;">' +
          '<div style="font-size:17px;font-weight:800;color:#fff;">' + esc(m.title) + '</div>' +
          '<div class="s-help" style="margin:4px 0;">By ' + esc(m.author || "Player") + ' \u00B7 ' + esc(m.game_name) + ' (' + esc((m.sys || "").toUpperCase()) + ')</div>' +
          '<p style="font-size:12.5px;margin:8px 0;">' + esc(m.description || "Jump straight into this shared save state challenge!") + '</p>' +
          (rules.length ? '<div class="cm-active-pill" style="display:inline-block;">Mutators: ' + esc(rules.join(" + ")) + '</div>' : '') +
        '</div>' +
      '</div>' +
      '<div class="s-actions" style="margin-top:16px;">' +
        (match
          ? '<button class="btn-primary" id="ch-play-now">&#9654; Accept Challenge &amp; Launch</button>'
          : '<div class="s-help">ROM <strong>' + esc(m.game_name) + '</strong> (' + esc(m.sys.toUpperCase()) + ') was not found in your library yet — add its ROM folder first!</div>') +
      '</div>'
    );

    var btn = $("ch-play-now");
    if (btn && match) {
      btn.addEventListener("click", async function () {
        await invoke("challenge_stage_slot", { romPath: match.path, tempStatePath: loaded.state_temp_path, slot: 8 });
        H.applyGameSettingPatch(match, {
          mutMirror: !!m.mut_mirror,
          mutEscalate: !!m.mut_escalate,
          mutIronman: !!m.mut_ironman,
          mutVisual: m.mut_visual || "none"
        });
        H.closeModal();
        await H.openGame(match, { skipAutoResume: true });
        var drv = H.getActiveDriver ? H.getActiveDriver() : null;
        if (drv && drv.loadState) {
          setTimeout(async function () {
            try { await drv.loadState(match.path, 8); H.showToast("CHALLENGE ARMED: " + m.title); } catch (e) {}
          }, 250);
        }
      });
    }
  }

  /* ========================================================================
   * 5. PER-GAME MULTI-MOD & PATCH MANAGER (Inside Game Settings)
   * ====================================================================== */
  function renderModsManager(g) {
    var wrap = $("gs-mods-manager");
    if (!wrap || !g || !H) return;
    var cfg = H.getGameCfg(g.path, g.sys);
    var mods = Array.isArray(cfg.mods) ? cfg.mods : [];
    var activePath = cfg.patchPath || "";

    wrap.innerHTML =
      '<div style="display:flex;align-items:center;justify-content:space-between;margin-bottom:8px;">' +
        '<div><div class="s-label">Mods &amp; Soft-Patches (.bps / .ips / .ups)</div><div class="s-help">Switch between Vanilla, Fan Translations, Randomizers &amp; QoL hacks in one click without duplicating ROMs.</div></div>' +
        '<button class="btn-primary btn-sm" id="mod-btn-add">+ Add Patch</button>' +
      '</div>' +
      '<div class="mod-list">' +
        '<label class="mod-row' + (!activePath ? ' active' : '') + '">' +
          '<input type="radio" name="omnis-mod-sel" value=""' + (!activePath ? ' checked' : '') + '>' +
          '<div class="mod-meta"><strong>Vanilla (Original Unpatched ROM)</strong><div class="s-help">Auto-loads sidecar patch only if present beside ROM.</div></div>' +
        '</label>' +
        mods.map(function (m, idx) {
          var on = activePath === m.path;
          return (
            '<label class="mod-row' + (on ? ' active' : '') + '">' +
              '<input type="radio" name="omnis-mod-sel" value="' + esc(m.path) + '"' + (on ? ' checked' : '') + '>' +
              '<div class="mod-meta"><strong>' + esc(m.name) + '</strong><div class="s-help">' + esc(m.path) + '</div></div>' +
              '<button type="button" class="btn-ghost btn-sm" data-mod-rm="' + idx + '">Remove</button>' +
            '</label>'
          );
        }).join("") +
      '</div>';

    $("mod-btn-add").addEventListener("click", async function () {
      var p = await invoke("pick_patch_file");
      if (!p) return;
      var fname = p.split(/[\\/]/).pop().replace(/\.[^.]+$/, "");
      var next = mods.concat([{ name: fname, path: p }]);
      H.applyGameSettingPatch(g, { mods: next, patchPath: p });
      H.showToast("Activated mod: " + fname);
      renderModsManager(g);
    });
    wrap.querySelectorAll('input[name="omnis-mod-sel"]').forEach(function (r) {
      r.addEventListener("change", function () {
        H.applyGameSettingPatch(g, { patchPath: r.value });
        H.showToast(r.value ? "Switched active patch (re-launch game to apply)" : "Switched to Vanilla ROM");
        renderModsManager(g);
      });
    });
    wrap.querySelectorAll("[data-mod-rm]").forEach(function (b) {
      b.addEventListener("click", function (ev) {
        ev.preventDefault();
        ev.stopPropagation();
        var i = Number(b.dataset.modRm);
        var removed = mods[i];
        var next = mods.filter(function (_, idx) { return idx !== i; });
        var patch = { mods: next };
        if (removed && activePath === removed.path) patch.patchPath = "";
        H.applyGameSettingPatch(g, patch);
        renderModsManager(g);
      });
    });
  }

  /* ========================================================================
   * INIT & EVENT WIRING
   * ====================================================================== */
  function wireGuideDrawer() {
    var close = $("guide-drawer-close");
    if (close) close.addEventListener("click", function () { toggleGuideDrawer(false); });
    var btn = $("btn-guide-hud");
    if (btn) btn.addEventListener("click", function () { toggleGuideDrawer(); });
    document.querySelectorAll("[data-guide-tab]").forEach(function (t) {
      t.addEventListener("click", function () {
        var tab = t.dataset.guideTab;
        document.querySelectorAll("[data-guide-tab]").forEach(function (x) { x.classList.toggle("active", x.dataset.guideTab === tab); });
        $("guide-pane-manual").hidden = tab !== "manual";
        $("guide-pane-ref").hidden = tab !== "ref";
        $("guide-pane-ai").hidden = tab !== "ai";
      });
    });
    var h1 = $("guide-hint-1"), h2 = $("guide-hint-2"), h3 = $("guide-hint-3");
    if (h1) h1.addEventListener("click", function () { askHint(1); });
    if (h2) h2.addEventListener("click", function () { askHint(2); });
    if (h3) h3.addEventListener("click", function () { askHint(3); });
    var chBtn = $("btn-challenge-export");
    if (chBtn) chBtn.addEventListener("click", openChallengeExportModal);
  }

  window.OmnisV4 = {
    init: function (host) {
      H = host;
      wireGuideDrawer();
    },
    openRemoteCoopModal: openRemoteCoopModal,
    openDoctorModal: openDoctorModal,
    toggleGuideDrawer: toggleGuideDrawer,
    openChallengeExportModal: openChallengeExportModal,
    importAndLaunchChallenge: importAndLaunchChallenge,
    renderModsManager: renderModsManager,
    onGameStop: function () {
      toggleGuideDrawer(false);
    }
  };
})();
