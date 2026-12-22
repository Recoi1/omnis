/* Omnis Wave 6 Flagship UI Suite:
 *   #1  1-Click Verified Cheat Database Fetcher (libretro-database)
 *   #2  Streamer & OBS Studio + Zero-OAuth Twitch Chat Plays / Chaos
 *   #3  Branching Save Vault & Auto-Checkpoints ("Git for Game Saves")
 *   #4  MD5-Smart BIOS Doctor & Auto-Renamer
 *   #5  Interactive 3D Spinning Game Box + Multi-Source Art Picker
 *   #6  Built-In Seeded Game Randomizer Studio (OMN-SEED-XXXXXX)
 *   #7  One-Click Steam Library Sync (shortcuts.vdf + grid covers)
 *   #9  Home Wi-Fi AirDrop Portal (PC <-> iPhone Delta / Android)
 *   #13 Switch-Style Multi-User & Guest Profiles
 *   #16 Built-In IPS / BPS Patch Creator (Replaces Lunar IPS / Flips)
 */
(function () {
  "use strict";

  var $ = function (id) { return document.getElementById(id); };
  var H = null;
  var obsTimer = 0;
  var twitchTimer = 0;
  var autoCpTimer = 0;

  function invoke(cmd, args) {
    if (typeof window.__TAURI__ === "undefined" || !window.__TAURI__.core) return Promise.reject(new Error("Desktop mode required"));
    return window.__TAURI__.core.invoke(cmd, args || {});
  }

  function esc(s) {
    return String(s == null ? "" : s).replace(/[&<>"']/g, function (c) {
      return { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c];
    });
  }

  function fmtSize(b) {
    b = Number(b) || 0;
    if (b >= 1048576) return (b / 1048576).toFixed(1) + " MB";
    if (b >= 1024) return Math.round(b / 1024) + " KB";
    return b + " B";
  }

  function fmtTime(ep) {
    if (!ep) return "";
    try { return new Date(ep * 1000).toLocaleString(); } catch (e) { return ""; }
  }

  /* ---------- #1 1-Click Verified Cheat Database Fetcher ---------- */
  async function fetchCheatsForGame(g) {
    if (!g || !H) return;
    H.showToast("Searching verified cheat database for " + H.displayTitleFor(g) + "…");
    var res = await invoke("cheat_db_fetch", { gameName: H.displayTitleFor(g), sys: g.sys }).catch(function (e) { return { ok: false, error: String(e) }; });
    if (!res || !res.ok || !res.cheats || !res.cheats.length) {
      H.showToast((res && res.error) || "No verified cheats found for this title");
      return;
    }
    var cur = H.getGameCfg(g.path, g.sys);
    var existing = Array.isArray(cur.cheats) ? cur.cheats : [];
    var existingCodes = new Set(existing.map(function (c) { return c.code; }));
    var added = 0;
    var merged = existing.slice();
    res.cheats.slice(0, 60).forEach(function (ch) {
      if (!existingCodes.has(ch.code)) {
        merged.push({ name: ch.name, code: ch.code, enabled: false });
        existingCodes.add(ch.code);
        added++;
      }
    });
    H.applyGameSettingPatch(g, { cheats: merged });
    H.showToast("Imported " + added + " verified cheat(s) from " + res.matched_file + "!");
  }

  /* ---------- #2 OBS Overlay + Zero-OAuth Twitch Chat Plays / Chaos ---------- */
  function startStreamerLoops() {
    if (!obsTimer) {
      obsTimer = setInterval(async function () {
        if (!H) return;
        try {
          var st = await invoke("streamer_status");
          if (!st.obs_active) { clearInterval(obsTimer); obsTimer = 0; return; }
          var ag = H.getActiveGame();
          var btns = window.OmnisGameplay ? window.OmnisGameplay.getLastButtons() : 0;
          var clock = $("sr-clock") && !$("speedrun-hud").hidden ? $("sr-clock").textContent : "";
          var raTxt = $("btn-ra-drawer") ? $("btn-ra-drawer").textContent : "";
          var json = JSON.stringify({
            game: ag ? H.displayTitleFor(ag) : null,
            sys: ag ? ag.sys : "",
            cover: ag ? H.coverUrlFor(ag) : "",
            playtime: "",
            ra_text: raTxt && raTxt.indexOf("/") >= 0 ? raTxt : "",
            split_time: clock,
            buttons: btns
          });
          invoke("streamer_obs_update", { json: json }).catch(function () {});
        } catch (e) {}
      }, 150);
    }
    if (!twitchTimer) {
      twitchTimer = setInterval(async function () {
        if (!H) return;
        try {
          var evs = await invoke("streamer_twitch_poll");
          if (!evs || !evs.length) return;
          evs.forEach(function (ev) { handleTwitchEvent(ev); });
        } catch (e) {}
      }, 220);
    }
  }

  function handleTwitchEvent(ev) {
    var ag = H && H.getActiveGame();
    if (!ag) return;
    if (ev.kind === "input" && window.OmnisGameplay) {
      window.OmnisGameplay.enqueueTwitchInput(ev.command);
      return;
    }
    if (ev.kind === "chaos") {
      H.showToast("Twitch [" + ev.user + "] triggered !" + ev.command + "!");
      if (ev.command === "mirror") H.applyGameSettingPatch(ag, { mutMirror: !H.getGameCfg(ag.path, ag.sys).mutMirror });
      else if (ev.command === "noir") H.applyGameSettingPatch(ag, { mutVisual: "noir" });
      else if (ev.command === "acid") H.applyGameSettingPatch(ag, { mutVisual: "acid" });
      else if (ev.command === "crimson") H.applyGameSettingPatch(ag, { mutVisual: "crimson" });
      else if (ev.command === "normal") H.applyGameSettingPatch(ag, { mutMirror: false, mutVisual: "none", speed: 1 });
      else if (ev.command === "turbo") { var d = H.getActiveDriver(); if (d && d.setSpeed) d.setSpeed(2); }
      else if (ev.command === "swap" && $("chaos-skip")) $("chaos-skip").click();
    }
  }

  async function openStreamerModal() {
    if (!H) return;
    H.openModal("STREAMER & OBS STUDIO + TWITCH CHAT", '<div id="str-body">Loading…</div>');
    async function render() {
      var body = $("str-body");
      if (!body) return;
      var st = await invoke("streamer_status").catch(function () { return {}; });
      body.innerHTML =
        '<div class="data-card" style="margin-bottom:12px;">' +
          '<div style="display:flex;justify-content:space-between;align-items:center;">' +
            '<div class="data-card-title">&#127909; One-URL OBS Browser Source Overlay</div>' +
            '<span class="netplay-pill' + (st.obs_active ? " live" : "") + '">' + (st.obs_active ? "LIVE" : "OFF") + '</span>' +
          '</div>' +
          '<div class="data-card-sub">Paste ONE transparent URL into OBS for live Now Playing box art, RetroAchievements, Speedrun Splits &amp; Controller Input Visualizer.</div>' +
          (st.obs_active
            ? '<div style="display:flex;gap:8px;align-items:center;margin-top:8px;">' +
                '<code style="flex:1;padding:6px 8px;background:#12060b;border:1px solid var(--border-accent);border-radius:4px;">' + esc(st.obs_url) + '</code>' +
                '<button class="btn-primary btn-sm" id="str-obs-copy">Copy URL</button>' +
                '<button class="btn-ghost btn-sm" id="str-obs-stop">Stop</button>' +
              '</div>'
            : '<button class="btn-primary btn-sm" id="str-obs-start" style="margin-top:8px;">Start OBS Overlay (Port 55438)</button>') +
        '</div>' +
        '<div class="data-card">' +
          '<div style="display:flex;justify-content:space-between;align-items:center;">' +
            '<div class="data-card-title">&#128172; Zero-OAuth Twitch Chat Plays &amp; Chat Chaos</div>' +
            '<span class="netplay-pill' + (st.twitch_connected ? " live" : "") + '">' + (st.twitch_connected ? ("#" + esc(st.twitch_channel)) : "OFF") + '</span>' +
          '</div>' +
          '<div class="data-card-sub">No login or API key! Viewers type <code>!mirror</code>, <code>!noir</code>, <code>!acid</code>, <code>!turbo</code>, <code>!normal</code> (Chaos) or <code>!up/!down/!left/!right/!a/!b/!start</code> (Chat Plays).</div>' +
          '<div style="display:flex;gap:8px;flex-wrap:wrap;margin-top:10px;">' +
            '<input type="text" id="tw-chan" class="s-input" placeholder="Twitch channel name" value="' + esc(st.twitch_channel || "") + '" style="flex:1;min-width:160px;">' +
            '<select id="tw-mode" class="s-select">' +
              '<option value="both"' + (st.twitch_mode === "both" ? " selected" : "") + '>Chaos + Chat Plays</option>' +
              '<option value="chaos"' + (st.twitch_mode === "chaos" ? " selected" : "") + '>Chat Chaos Only</option>' +
              '<option value="plays"' + (st.twitch_mode === "plays" ? " selected" : "") + '>Chat Plays Only</option>' +
            '</select>' +
            (st.twitch_active
              ? '<button class="btn-ghost btn-sm" id="tw-stop">Disconnect</button>'
              : '<button class="btn-primary btn-sm" id="tw-go">Connect Chat</button>') +
          '</div>' +
          (st.twitch_active ? '<div class="s-help" style="margin-top:6px;">Events received this session: <strong>' + (st.twitch_events || 0) + '</strong></div>' : '') +
        '</div>';

      var obsStart = $("str-obs-start");
      if (obsStart) obsStart.addEventListener("click", async function () {
        var r = await invoke("streamer_obs_start", { port: 55438 });
        if (r && r.ok) { startStreamerLoops(); H.showToast("OBS Overlay live at " + r.url); render(); }
      });
      var obsStop = $("str-obs-stop");
      if (obsStop) obsStop.addEventListener("click", async function () { await invoke("streamer_obs_stop"); render(); });
      var obsCopy = $("str-obs-copy");
      if (obsCopy) obsCopy.addEventListener("click", function () {
        if (navigator.clipboard) navigator.clipboard.writeText(st.obs_url).catch(function () {});
        H.showToast("Copied OBS URL!");
      });
      var twGo = $("tw-go");
      if (twGo) twGo.addEventListener("click", async function () {
        var r = await invoke("streamer_twitch_connect", { channel: $("tw-chan").value, mode: $("tw-mode").value, cooldownSec: 10 });
        if (r && r.ok) { startStreamerLoops(); H.showToast("Connected to Twitch #" + r.channel + "!"); setTimeout(render, 600); }
        else H.showToast((r && r.error) || "Connect failed");
      });
      var twStop = $("tw-stop");
      if (twStop) twStop.addEventListener("click", async function () { await invoke("streamer_twitch_disconnect"); render(); });
    }
    render();
  }

  /* ---------- #3 Branching Save Vault ("Git for Game Saves") ---------- */
  async function openSaveVaultModal() {
    var g = H && H.getActiveGame();
    if (!g) { H && H.showToast("Launch a game first to open its Save Vault"); return; }
    H.openModal("SAVE VAULT & BRANCHES — " + H.displayTitleFor(g).toUpperCase(), '<div id="sv-body">Loading…</div>');

    async function render() {
      var body = $("sv-body");
      if (!body) return;
      var cps = await invoke("vault_list", { romPath: g.path }).catch(function () { return []; });
      body.innerHTML =
        '<div style="display:flex;gap:8px;margin-bottom:12px;">' +
          '<input type="text" id="sv-lbl" class="s-input" placeholder="Checkpoint name (e.g. Before Elite Four, Shiny Hunt)" style="flex:1;">' +
          '<input type="text" id="sv-note" class="s-input" placeholder="Note (optional)" style="flex:0.8;">' +
          '<button class="btn-primary btn-sm" id="sv-add">+ Save Checkpoint</button>' +
        '</div>' +
        '<div class="s-help" style="margin-bottom:10px;">Unlimited named checkpoints + automatic rolling Auto-Checkpoints every 10 minutes. Clone any point to branch your playthrough!</div>' +
        (cps.length === 0
          ? '<div class="v3-empty-box">No checkpoints saved for this game yet. Click <strong>+ Save Checkpoint</strong> above!</div>'
          : '<div class="cm-list" style="max-height:360px;overflow-y:auto;">' +
              cps.map(function (c) {
                return (
                  '<div class="cm-card">' +
                    (c.thumb_data_url ? '<img src="' + c.thumb_data_url + '" style="width:68px;height:50px;object-fit:cover;border-radius:4px;border:1px solid var(--border-strong);">' : '') +
                    '<div class="cm-card-main">' +
                      '<div class="cm-card-top"><strong>' + esc(c.label) + '</strong>' + (c.auto ? '<span class="cm-mode-tag">AUTO</span>' : '<span class="cm-active-pill">NAMED</span>') + '</div>' +
                      '<div class="cm-card-note">' + esc(fmtTime(c.created_epoch)) + ' \u00B7 ' + fmtSize(c.bytes) + (c.note ? (' \u00B7 ' + esc(c.note)) : '') + '</div>' +
                    '</div>' +
                    '<div class="cm-card-acts">' +
                      '<button class="btn-primary btn-sm" data-sv-load="' + esc(c.id) + '">Load</button>' +
                      '<button class="btn-ghost btn-sm" data-sv-clone="' + esc(c.id) + '">Branch</button>' +
                      '<button class="btn-ghost btn-sm" data-sv-del="' + esc(c.id) + '">Del</button>' +
                    '</div>' +
                  '</div>'
                );
              }).join("") +
            '</div>'
        );

      $("sv-add").addEventListener("click", async function () {
        var thumb = null;
        var cv = $("emu-screen");
        if (cv && cv.width) { try { thumb = cv.toDataURL("image/png"); } catch (e) {} }
        var r = await invoke("vault_create", { romPath: g.path, label: $("sv-lbl").value, note: $("sv-note").value, auto: false, thumbDataUrl: thumb });
        if (r && r.ok) { H.showToast("Saved checkpoint to Vault!"); render(); }
        else H.showToast((r && r.error) || "Checkpoint failed");
      });
      body.querySelectorAll("[data-sv-load]").forEach(function (b) {
        b.addEventListener("click", async function () {
          var r = await invoke("vault_restore", { romPath: g.path, id: b.dataset.svLoad });
          if (r && r.ok) { H.showToast("Loaded Vault checkpoint!"); H.closeModal(); }
          else H.showToast((r && r.error) || "Restore failed");
        });
      });
      body.querySelectorAll("[data-sv-clone]").forEach(function (b) {
        b.addEventListener("click", async function () {
          await invoke("vault_clone", { romPath: g.path, id: b.dataset.svClone, newLabel: "" });
          H.showToast("Cloned save branch!");
          render();
        });
      });
      body.querySelectorAll("[data-sv-del]").forEach(function (b) {
        b.addEventListener("click", async function () {
          await invoke("vault_delete", { romPath: g.path, id: b.dataset.svDel });
          render();
        });
      });
    }
    render();
  }

  /* ---------- #4 MD5-Smart BIOS Doctor & Auto-Renamer ---------- */
  async function openBiosDoctorModal() {
    if (!H) return;
    H.openModal("MD5-SMART BIOS DOCTOR & AUTO-RENAMER", '<div id="bd-body">Checking MD5 hashes…</div>');
    async function render() {
      var body = $("bd-body");
      if (!body) return;
      var items = await invoke("bios_doctor_check").catch(function () { return []; });
      var verCount = items.filter(function (x) { return x.status === "verified"; }).length;
      body.innerHTML =
        '<div class="v3-bar-row" style="margin-bottom:10px;">' +
          '<div class="s-help"><strong>' + verCount + ' / ' + items.length + '</strong> verified by exact MD5 hash. Pick any messy BIOS folder or .zip collection — Omnis identifies files by MD5 content, renames them automatically, and installs them!</div>' +
          '<button class="btn-primary btn-sm" id="bd-auto">&#128269; Auto-Import &amp; Rename Folder</button>' +
        '</div>' +
        '<div id="bd-rep" class="v3-report" hidden></div>' +
        '<div class="cm-list" style="max-height:380px;overflow-y:auto;margin-top:8px;">' +
        items.map(function (b) {
          var badge = b.status === "verified" ? '<span class="cm-active-pill">&#10003; Verified</span>'
                    : b.status === "mismatch" ? '<span class="cm-lic lic-gpl">&#9888; Wrong MD5</span>'
                    : '<span class="cm-mode-tag">' + (b.required ? "Required" : "Optional") + '</span>';
          return (
            '<div class="cm-card">' +
              '<div class="cm-card-main">' +
                '<div class="cm-card-top"><strong>' + esc(b.filename) + '</strong><span class="cm-sys-tag">' + esc(b.sys) + '</span>' + badge + '</div>' +
                '<div class="cm-card-note">' + esc(b.label) + ' \u00B7 MD5: <code>' + esc(b.expected_md5) + '</code></div>' +
              '</div>' +
            '</div>'
          );
        }).join("") +
        '</div>';
      $("bd-auto").addEventListener("click", async function () {
        var r = await invoke("bios_doctor_auto_import");
        if (r && r.ok) {
          var box = $("bd-rep");
          box.hidden = false;
          box.innerHTML = 'Scanned <strong>' + r.scanned + '</strong> file(s) \u00B7 Auto-identified &amp; installed <strong>' + r.installed.length + '</strong> verified BIOS: ' + esc(r.installed.join(", ") || "none matched");
          H.showToast("Installed " + r.installed.length + " verified BIOS file(s)!");
          render();
        }
      });
    }
    render();
  }

  /* ---------- #5 Interactive 3D Spinning Game Box + Multi-Art Picker ---------- */
  async function open3DBoxModal(g) {
    if (!g || !H) return;
    var cov = H.coverUrlFor(g) || "assets/icon-crimson.jpg";
    var title = H.displayTitleFor(g);
    var arts = await invoke("multi_art_urls", { name: g.name, sys: g.sys }).catch(function () { return {}; });
    var tall = ["ps1", "ps2", "gc", "psp", "wiiu", "switch", "x360"].indexOf(g.sys) >= 0;

    H.openModal(
      "3D COLLECTOR SHOWCASE & ART PICKER",
      '<div class="box3d-stage" id="box3d-stage">' +
        '<div class="box3d-wrap' + (tall ? " tall" : "") + '" id="box3d-wrap">' +
          '<div class="box3d-face box3d-front"><img id="box3d-img" src="' + esc(cov) + '" alt=""><div class="box3d-gloss"></div></div>' +
          '<div class="box3d-face box3d-back"><div class="box3d-back-inner"><div class="box3d-back-sys">' + esc(g.sys.toUpperCase()) + '</div><strong>' + esc(title) + '</strong><p>OMNIS COLLECTOR EDITION</p></div></div>' +
          '<div class="box3d-face box3d-spine"><span>' + esc(g.sys.toUpperCase()) + ' · ' + esc(title.slice(0, 26)) + '</span></div>' +
          '<div class="box3d-face box3d-right"></div>' +
        '</div>' +
      '</div>' +
      '<div class="s-help" style="text-align:center;margin:8px 0;">Drag left/right or up/down to spin the 3D game case!</div>' +
      '<div class="s-actions" style="justify-content:center;gap:8px;flex-wrap:wrap;">' +
        (arts.boxart ? '<button class="btn-ghost btn-sm" data-art-pick="' + esc(arts.boxart) + '">Use Box Art</button>' : '') +
        (arts.title ? '<button class="btn-ghost btn-sm" data-art-pick="' + esc(arts.title) + '">Use Title Screen</button>' : '') +
        (arts.snap ? '<button class="btn-ghost btn-sm" data-art-pick="' + esc(arts.snap) + '">Use Gameplay Snap</button>' : '') +
      '</div>'
    );

    var stage = $("box3d-stage"), wrap = $("box3d-wrap");
    var rx = -6, ry = -22, dragging = false, lx = 0, ly = 0;
    function applyRot() { if (wrap) wrap.style.transform = "rotateX(" + rx + "deg) rotateY(" + ry + "deg)"; }
    applyRot();
    stage.addEventListener("pointerdown", function (e) { dragging = true; lx = e.clientX; ly = e.clientY; stage.setPointerCapture(e.pointerId); });
    stage.addEventListener("pointermove", function (e) {
      if (!dragging) return;
      ry += (e.clientX - lx) * 0.7;
      rx = Math.max(-35, Math.min(35, rx - (e.clientY - ly) * 0.5));
      lx = e.clientX; ly = e.clientY;
      applyRot();
    });
    stage.addEventListener("pointerup", function () { dragging = false; });

    document.querySelectorAll("[data-art-pick]").forEach(function (b) {
      b.addEventListener("click", function () {
        var u = b.dataset.artPick;
        $("box3d-img").src = u;
        H.applyGameSettingPatch(g, { customImage: u });
        H.showToast("Updated cover art!");
      });
    });
  }

  /* ---------- #6 Built-In Seeded Game Randomizer Studio ---------- */
  async function openRandomizerModal() {
    if (!H) return;
    var games = (H.getGames() || []).filter(function (g) { return ["gb", "gbc", "gba", "nes", "snes", "gen"].indexOf(g.sys) >= 0; });
    var seed = await invoke("randomizer_new_seed").catch(function () { return "OMN-SEED-777777"; });

    H.openModal(
      "SEEDED GAME RANDOMIZER STUDIO",
      '<div class="s-help" style="margin-bottom:10px;">Creates a non-destructive randomized copy in <code>Documents\\Omnis\\Randomized\\</code> with automatic hardware checksum repair — share your Seed Code to race friends!</div>' +
      '<div class="setting-row"><div class="s-label">Choose Classic ROM</div>' +
        '<select id="rnd-game" class="s-select" style="max-width:300px;">' +
          (games.length ? games.map(function (g, i) { return '<option value="' + i + '">[' + g.sys.toUpperCase() + '] ' + esc(H.displayTitleFor(g)) + '</option>'; }).join("") : '<option value="-1">No GB/GBC/GBA/NES/SNES/GEN ROMs in library</option>') +
        '</select>' +
      '</div>' +
      '<div class="setting-row"><div class="s-label">Randomizer Mode</div>' +
        '<select id="rnd-mode" class="s-select">' +
          '<option value="palette_chaos">Palette &amp; Hue Chaos (Crash-Safe)</option>' +
          '<option value="full_remix">Full Seeded Remix + Checksum Repair</option>' +
        '</select>' +
      '</div>' +
      '<div class="setting-row"><div class="s-label">Shareable Seed Code</div>' +
        '<div style="display:flex;gap:6px;"><input type="text" id="rnd-seed" class="s-input" value="' + esc(seed) + '" style="width:180px;"><button class="btn-ghost btn-sm" id="rnd-roll">&#127922; Roll</button></div>' +
      '</div>' +
      '<div class="s-actions" style="margin-top:12px;"><button class="btn-primary" id="rnd-go">&#9889; Generate &amp; Play Seed</button></div>' +
      '<div id="rnd-out" class="v3-report" hidden></div>'
    );

    $("rnd-roll").addEventListener("click", async function () {
      $("rnd-seed").value = await invoke("randomizer_new_seed");
    });
    $("rnd-go").addEventListener("click", async function () {
      var g = games[Number($("rnd-game").value)];
      if (!g) { H.showToast("Add a GB/GBC/GBA/NES/SNES/Genesis ROM first"); return; }
      var res = await invoke("randomizer_run", { romPath: g.path, sys: g.sys, mode: $("rnd-mode").value, seed: $("rnd-seed").value });
      if (res && res.ok) {
        if (res.out_folder && H.addFolderPath) H.addFolderPath(res.out_folder);
        H.showToast("Generated " + res.seed_code + "!");
        H.closeModal();
        H.openGame({ name: H.displayTitleFor(g) + " [" + res.seed_code + "]", path: res.out_path, sys: g.sys });
      } else {
        $("rnd-out").hidden = false;
        $("rnd-out").textContent = (res && res.error) || "Randomizer error";
      }
    });
  }

  /* ---------- #7 One-Click Steam Library Sync ---------- */
  async function openSteamSyncModal() {
    if (!H) return;
    var users = await invoke("steam_detect_users").catch(function () { return []; });
    var games = H.getGames() || [];
    var favs = games.filter(function (g) { return !!H.getGameCfg(g.path, g.sys).favorite; });

    H.openModal(
      "ONE-CLICK STEAM LIBRARY SYNC",
      '<div class="s-help" style="margin-bottom:10px;">Adds direct-launch Omnis shortcuts + official portrait cover art straight into your Steam Big Picture library (auto-backs up <code>shortcuts.vdf</code> first!). Restart Steam afterward to see your games.</div>' +
      (users.length === 0
        ? '<div class="v3-empty-box">No Steam <code>userdata</code> folder detected at standard paths.</div>'
        : '<div class="setting-row"><div class="s-label">Steam Account ID</div>' +
            '<select id="st-user" class="s-select">' + users.map(function (u) { return '<option value="' + esc(u.config_dir) + '">Steam User ' + esc(u.user_id) + '</option>'; }).join("") + '</select>' +
          '</div>' +
          '<div class="setting-row"><div class="s-label">Games to Add</div>' +
            '<select id="st-scope" class="s-select"><option value="fav">Favorites (' + favs.length + ')</option><option value="all"' + (favs.length === 0 ? " selected" : "") + '>Entire Library (' + games.length + ')</option></select>' +
          '</div>' +
          '<div class="s-actions" style="margin-top:12px;"><button class="btn-primary" id="st-run">&#128640; Sync to Steam Now</button></div>' +
          '<div id="st-out" class="v3-report" hidden></div>'
      )
    );
    var btn = $("st-run");
    if (btn) btn.addEventListener("click", async function () {
      var list = $("st-scope").value === "fav" ? favs : games;
      if (!list.length) { H.showToast("No games selected"); return; }
      btn.disabled = true; btn.textContent = "Syncing to Steam…";
      var rep = await invoke("steam_sync_library", {
        configDir: $("st-user").value,
        games: list.map(function (g) { return { title: H.displayTitleFor(g), path: g.path, sys: g.sys, image_url: H.coverUrlFor(g) || null }; })
      });
      btn.disabled = false; btn.textContent = "\u2713 Synced";
      $("st-out").hidden = false;
      $("st-out").innerHTML = rep.ok
        ? ('Added <strong>' + rep.added + '</strong> Steam shortcut(s) &amp; <strong>' + rep.art_saved + '</strong> grid cover(s)! Restart Steam to see them in your Omnis collection.')
        : ('Error: ' + esc(rep.error));
      H.showToast("Synced " + rep.added + " game(s) to Steam!");
    });
  }

  /* ---------- #9 Home Wi-Fi AirDrop Portal (PC <-> iPhone Delta / Android) ---------- */
  async function openAirDropModal() {
    if (!H) return;
    H.openModal("WI-FI AIRDROP (iPHONE DELTA / ANDROID / STEAM DECK)", '<div id="ad-body">Loading…</div>');
    async function render() {
      var body = $("ad-body");
      if (!body) return;
      var st = await invoke("airdrop_status").catch(function () { return { active: false }; });
      body.innerHTML =
        '<div class="netplay-status-box">' +
          '<div><div class="s-label">' + (st.active ? "Wi-Fi AirDrop Portal Live" : "Send ROMs &amp; Sync .sav Files Over Wi-Fi") + '</div>' +
          '<div class="s-help">' + (st.active ? ("Serving " + st.games + " games \u00B7 Transfers: " + st.transfers) : "Open on your iPhone (Delta/Provenance), Android handheld, or Steam Deck browser to grab ROMs + saves or upload saves back to PC.") + '</div></div>' +
          '<span class="netplay-pill' + (st.active ? " live" : "") + '">' + (st.active ? "LIVE" : "OFF") + '</span>' +
        '</div>' +
        (st.active
          ? '<div class="v3-room-code-box">' +
              '<div class="s-label">OPEN ON PHONE OR HANDHELD BROWSER</div>' +
              '<div class="v3-room-code" style="font-size:15px;letter-spacing:.03em;word-break:break-all;">' + esc(st.url) + '</div>' +
              '<div style="display:flex;gap:8px;margin-top:8px;"><button class="btn-primary btn-sm" id="ad-copy">Copy URL</button><button class="btn-ghost btn-sm" id="ad-stop">Stop Portal</button></div>' +
            '</div>'
          : '<div class="s-actions" style="margin-top:12px;"><button class="btn-primary" id="ad-start">&#128246; Start Wi-Fi AirDrop (Port 55439)</button></div>'
        );
      var sBtn = $("ad-start");
      if (sBtn) sBtn.addEventListener("click", async function () {
        var list = (H.getGames() || []).map(function (g) { return { title: H.displayTitleFor(g), path: g.path, sys: g.sys }; });
        var r = await invoke("airdrop_start", { port: 55439, games: list });
        if (r && r.ok) { H.showToast("Wi-Fi AirDrop Live!"); render(); }
      });
      var stBtn = $("ad-stop");
      if (stBtn) stBtn.addEventListener("click", async function () { await invoke("airdrop_stop"); render(); });
      var cpBtn = $("ad-copy");
      if (cpBtn) cpBtn.addEventListener("click", function () {
        if (navigator.clipboard) navigator.clipboard.writeText(st.url).catch(function () {});
        H.showToast("Copied AirDrop URL!");
      });
    }
    render();
  }

  /* ---------- #13 Switch-Style Multi-User & Guest Profiles ---------- */
  async function refreshProfilePill() {
    var btn = $("btn-profile-switch");
    if (!btn) return;
    try {
      var st = await invoke("profiles_get");
      var cur = (st.profiles || []).find(function (p) { return p.id === st.active_id; }) || { name: "Main", avatar: "M" };
      btn.textContent = cur.avatar + " " + cur.name;
    } catch (e) {}
  }

  async function openProfilesModal() {
    if (!H) return;
    H.openModal("USER PROFILES (ISOLATED SAVES PER PERSON)", '<div id="prof-body">Loading…</div>');
    async function render() {
      var body = $("prof-body");
      if (!body) return;
      var st = await invoke("profiles_get").catch(function () { return { active_id: "main", profiles: [] }; });
      body.innerHTML =
        '<div class="s-help" style="margin-bottom:10px;">Every profile gets its own isolated battery saves &amp; save states directory so family members or guests never overwrite your progress!</div>' +
        '<div class="cm-list">' +
        (st.profiles || []).map(function (p) {
          var active = p.id === st.active_id;
          return (
            '<div class="cm-card">' +
              '<div style="width:36px;height:36px;border-radius:50%;display:flex;align-items:center;justify-content:center;font-weight:800;color:#fff;background:' + esc(p.color) + ';">' + esc(p.avatar) + '</div>' +
              '<div class="cm-card-main"><strong>' + esc(p.name) + '</strong> ' + (active ? '<span class="cm-active-pill">Active</span>' : '') + '<div class="cm-card-note">Saves isolated in ' + (p.id === "main" ? "saves/" : ("saves_profiles/" + esc(p.id) + "/")) + '</div></div>' +
              '<div class="cm-card-acts">' +
                (!active ? '<button class="btn-primary btn-sm" data-p-sw="' + esc(p.id) + '">Switch</button>' : '') +
                (p.id !== "main" ? '<button class="btn-ghost btn-sm" data-p-del="' + esc(p.id) + '">Delete</button>' : '') +
              '</div>' +
            '</div>'
          );
        }).join("") +
        '</div>' +
        '<div style="display:flex;gap:8px;margin-top:12px;">' +
          '<input type="text" id="prof-new-name" class="s-input" placeholder="New profile name (e.g. Player 2, Kids)" style="flex:1;">' +
          '<button class="btn-primary btn-sm" id="prof-new-add">+ Add Profile</button>' +
        '</div>';

      body.querySelectorAll("[data-p-sw]").forEach(function (b) {
        b.addEventListener("click", async function () {
          var r = await invoke("profiles_switch", { id: b.dataset.pSw });
          if (r && r.ok) { await refreshProfilePill(); H.showToast("Switched user profile!"); render(); }
        });
      });
      body.querySelectorAll("[data-p-del]").forEach(function (b) {
        b.addEventListener("click", async function () {
          await invoke("profiles_delete", { id: b.dataset.pDel });
          await refreshProfilePill();
          render();
        });
      });
      $("prof-new-add").addEventListener("click", async function () {
        var r = await invoke("profiles_create", { name: $("prof-new-name").value, color: "#9b2c5c" });
        if (r && r.ok) { await refreshProfilePill(); H.showToast("Created & switched to new profile!"); render(); }
      });
    }
    render();
  }

  /* ---------- #16 Built-In IPS / BPS Patch Creator ---------- */
  function openPatchCreatorModal() {
    if (!H) return;
    var origP = "", modP = "";
    H.openModal(
      "ROM PATCH CREATOR (.BPS / .IPS)",
      '<div class="s-help" style="margin-bottom:10px;">Legally create verified <code>.bps</code> or <code>.ips</code> ROM hack patches directly inside Omnis — replaces Lunar IPS &amp; Flips!</div>' +
      '<div class="setting-row"><div><div class="s-label">1. Original Clean ROM</div><div class="s-help" id="pc-orig-lbl">Not selected</div></div><button class="btn-ghost btn-sm" id="pc-pick-orig">Browse…</button></div>' +
      '<div class="setting-row"><div><div class="s-label">2. Modified / Hacked ROM</div><div class="s-help" id="pc-mod-lbl">Not selected</div></div><button class="btn-ghost btn-sm" id="pc-pick-mod">Browse…</button></div>' +
      '<div class="setting-row"><div class="s-label">Patch Format</div><select id="pc-fmt" class="s-select"><option value="bps">BPS (Recommended — Full CRC32 Verification)</option><option value="ips">IPS (Classic &lt;16 MB ROMs)</option></select></div>' +
      '<div class="s-actions" style="margin-top:12px;"><button class="btn-primary" id="pc-build">&#128295; Create Patch File…</button></div>' +
      '<div id="pc-out" class="v3-report" hidden></div>'
    );
    $("pc-pick-orig").addEventListener("click", async function () {
      var p = await invoke("pick_file");
      if (p) { origP = p; $("pc-orig-lbl").textContent = p; }
    });
    $("pc-pick-mod").addEventListener("click", async function () {
      var p = await invoke("pick_file");
      if (p) { modP = p; $("pc-mod-lbl").textContent = p; }
    });
    $("pc-build").addEventListener("click", async function () {
      if (!origP || !modP) { H.showToast("Select both Original and Modified ROMs first"); return; }
      var r = await invoke("patch_creator_build", { origPath: origP, modPath: modP, format: $("pc-fmt").value });
      var out = $("pc-out");
      if (r && r.ok) {
        out.hidden = false;
        out.innerHTML = '<strong>Patch Created!</strong> Saved ' + fmtSize(r.bytes) + ' to <code>' + esc(r.path) + '</code>';
        H.showToast("Created verified patch file!");
      } else if (r && !r.cancelled) {
        out.hidden = false;
        out.textContent = "Error: " + (r.error || "failed");
      }
    });
  }

  /* ---------- Rolling 10-Minute Auto-Checkpoints ---------- */
  function onGameStart(g) {
    if (autoCpTimer) clearInterval(autoCpTimer);
    autoCpTimer = setInterval(function () {
      if (!H || !H.isPlaying || !H.isPlaying() || !g) return;
      var cv = $("emu-screen");
      var thumb = null;
      if (cv && cv.width) { try { thumb = cv.toDataURL("image/png"); } catch (e) {} }
      invoke("vault_create", { romPath: g.path, label: "Auto-Checkpoint", note: "", auto: true, thumbDataUrl: thumb }).catch(function () {});
    }, 600000);
  }
  function onGameStop() {
    if (autoCpTimer) { clearInterval(autoCpTimer); autoCpTimer = 0; }
  }

  window.OmnisV6 = {
    init: function (host) {
      H = host;
      refreshProfilePill();
      var vBtn = $("btn-save-vault");
      if (vBtn) vBtn.addEventListener("click", openSaveVaultModal);
      var gBtn = $("btn-gameplay-lab");
      if (gBtn) gBtn.addEventListener("click", function () { if (window.OmnisGameplay) window.OmnisGameplay.openGameplayLabModal(); });
    },
    fetchCheatsForGame: fetchCheatsForGame,
    openStreamerModal: openStreamerModal,
    openSaveVaultModal: openSaveVaultModal,
    openBiosDoctorModal: openBiosDoctorModal,
    open3DBoxModal: open3DBoxModal,
    openRandomizerModal: openRandomizerModal,
    openSteamSyncModal: openSteamSyncModal,
    openAirDropModal: openAirDropModal,
    openProfilesModal: openProfilesModal,
    openPatchCreatorModal: openPatchCreatorModal,
    onGameStart: onGameStart,
    onGameStop: onGameStop
  };
})();
