/* Omnis v3.0 — Flagship Platform Features:
 * 1. Built-In Cloud Save Sync (Synced Folder & GitHub Private Repo + Snapshot Rollback)
 * 2. One-Click "Switch to Omnis" Migration Wizard (RetroArch, Dolphin, PCSX2, PPSSPP, melonDS, etc.)
 * 3. Zero-Config Room-Code Netplay (OMN-XXXX-XXXX + Auto UPnP + Spectator + In-Game Chat)
 * 4. One-Hotkey Live Screen Translator (F7 — Windows WinRT OCR + Fast Translation + Subtitle Overlay)
 * 5. Native PC Recomp & Decomp Hub (+ "PC Recomp Available!" ROM Detector)
 * 6. Per-Game Auto-Optimizer Curated Compatibility DB
 * 7. Instant-Play Legal Homebrew Store (Featured + Live Homebrew Hub 1,000+ Games)
 */
(function () {
  "use strict";

  var $ = function (id) { return document.getElementById(id); };
  var H = null;
  var trConfig = { source_lang: "ja", target_lang: "en", auto_pause: true, provider: "free", api_url: "", api_key: "", api_model: "" };
  var trCropMode = "bottom"; // "bottom" | "full"
  var trPausedByMe = false;
  var trBusy = false;
  var npChatTimer = 0;
  var npModalTimer = 0;
  var customMigrateSources = [];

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

  function fmtTime(epoch) {
    if (!epoch) return "Never";
    try { return new Date(epoch * 1000).toLocaleString(); } catch (e) { return String(epoch); }
  }

  /* ========================================================================
   * UNIFIED HUB MODAL: DISCOVER HOMEBREW | PC RECOMPS | MIGRATE | CLOUD SYNC
   * ====================================================================== */
  function openHubModal(initialTab) {
    if (!H) return;
    var tab = initialTab || "discover";
    var card = document.querySelector("#modal .modal-card");
    if (card) card.classList.add("modal-hub");

    H.openModal(
      "OMNIS HUB",
      '<div class="hub-shell">' +
        '<aside class="hub-sidebar">' +
          '<div class="hub-group">DISCOVER &amp; PLAY</div>' +
          '<button class="hub-nav-btn" data-v3-tab="discover">Free Homebrew Store</button>' +
          '<button class="hub-nav-btn" data-v3-tab="recomps">Native PC Recomps</button>' +
          '<button class="hub-nav-btn" data-v3-act="rando">Seeded Randomizer</button>' +
          '<button class="hub-nav-btn" data-v3-act="chaos">Chaos Shuffler</button>' +
          '<div class="hub-group">LIBRARY &amp; TOOLS</div>' +
          '<button class="hub-nav-btn" data-v3-tab="migrate">Switch to Omnis</button>' +
          '<button class="hub-nav-btn" data-v3-act="doctor">Library Doctor</button>' +
          '<button class="hub-nav-btn" data-v3-act="biosdoc">MD5 BIOS Doctor</button>' +
          '<button class="hub-nav-btn" data-v3-act="patcher">Patch Creator (.bps/.ips)</button>' +
          '<button class="hub-nav-btn" data-v3-act="steam">Steam Library Sync</button>' +
          '<button class="hub-nav-btn" data-v3-act="handheld">Handheld SD Export</button>' +
          '<div class="hub-group">SYNC &amp; DEVICES</div>' +
          '<button class="hub-nav-btn" data-v3-tab="cloud">Cloud Save Sync</button>' +
          '<button class="hub-nav-btn" data-v3-act="companion">Phone Companion (QR)</button>' +
          '<button class="hub-nav-btn" data-v3-act="airdrop">Wi-Fi AirDrop</button>' +
          '<button class="hub-nav-btn" data-v3-act="saveconv">Save Converter</button>' +
          '<div class="hub-group">STREAMING &amp; SOCIAL</div>' +
          '<button class="hub-nav-btn" data-v3-act="streamer">OBS &amp; Twitch Studio</button>' +
          '<button class="hub-nav-btn" data-v3-act="challenge">Load .omnis-challenge</button>' +
          '<div class="hub-group">v4.0 POWER SUITE (100)</div>' +
          '<button class="hub-nav-btn" data-v3-tab="v4_gameplay">1. Gameplay &amp; Quick Resume</button>' +
          '<button class="hub-nav-btn" data-v3-tab="v4_speedrun">2. Speedrun, TAS &amp; Pokémon</button>' +
          '<button class="hub-nav-btn" data-v3-tab="v4_visuals">3. HDR, BFI &amp; Dual-Screen</button>' +
          '<button class="hub-nav-btn" data-v3-tab="v4_library">4. Roulette, Hacks &amp; Shelf</button>' +
          '<button class="hub-nav-btn" data-v3-tab="v4_social">5. Lobbies, Theater &amp; Cup</button>' +
          '<button class="hub-nav-btn" data-v3-tab="v4_hardware">6. Triggers, RGB &amp; Voice</button>' +
          '<button class="hub-nav-btn" data-v3-tab="v4_audio">7. Chiptune Jukebox &amp; MSU-1</button>' +
          '<button class="hub-nav-btn" data-v3-tab="v4_devtools">8. Hex, Disasm &amp; Ghidra</button>' +
          '<button class="hub-nav-btn" data-v3-tab="v4_system">9. Shell, Battery &amp; Capsule</button>' +
          '<button class="hub-nav-btn" data-v3-tab="v4_qol">10. Quests, Themes &amp; Museum</button>' +
        '</aside>' +
        '<section class="hub-main" id="v3-hub-body">Loading\u2026</section>' +
      '</div>'
    );

    function renderTab() {
      document.querySelectorAll("[data-v3-tab]").forEach(function (b) {
        b.classList.toggle("active", b.dataset.v3Tab === tab);
      });
      if (tab === "discover") renderDiscoverTab();
      else if (tab === "recomps") renderRecompsTab(false);
      else if (tab === "migrate") renderMigrateTab();
      else if (tab === "cloud") renderCloudTab();
      else if (tab.indexOf("v4_") === 0 && window.OmnisV4_100) window.OmnisV4_100.renderHubTab(tab, $("v3-hub-body"));
    }

    document.querySelectorAll("[data-v3-tab]").forEach(function (b) {
      b.addEventListener("click", function () {
        tab = b.dataset.v3Tab;
        renderTab();
      });
    });

    document.querySelectorAll("[data-v3-act]").forEach(function (b) {
      b.addEventListener("click", function () {
        var a = b.dataset.v3Act;
        if (card) card.classList.remove("modal-hub");
        if (a === "doctor" && window.OmnisV4) window.OmnisV4.openDoctorModal();
        else if (a === "challenge" && window.OmnisV4) window.OmnisV4.importAndLaunchChallenge();
        else if (a === "companion" && window.OmnisV5) window.OmnisV5.openCompanionModal();
        else if (a === "saveconv" && window.OmnisV5) window.OmnisV5.openSaveConverterModal();
        else if (a === "handheld" && window.OmnisV5) window.OmnisV5.openHandheldExportModal();
        else if (a === "streamer" && window.OmnisV6) window.OmnisV6.openStreamerModal();
        else if (a === "biosdoc" && window.OmnisV6) window.OmnisV6.openBiosDoctorModal();
        else if (a === "rando" && window.OmnisV6) window.OmnisV6.openRandomizerModal();
        else if (a === "steam" && window.OmnisV6) window.OmnisV6.openSteamSyncModal();
        else if (a === "airdrop" && window.OmnisV6) window.OmnisV6.openAirDropModal();
        else if (a === "patcher" && window.OmnisV6) window.OmnisV6.openPatchCreatorModal();
        else if (a === "chaos" && window.OmnisV2) window.OmnisV2.openShufflerModal();
      });
    });
    renderTab();
  }

  /* ---------- 1. INSTANT-PLAY LEGAL HOMEBREW STORE ---------- */
  var hbSearchQuery = "";
  var hbPlatform = "";

  async function renderDiscoverTab() {
    var body = $("v3-hub-body");
    if (!body) return;
    body.innerHTML =
      '<div class="s-help" style="margin-bottom:10px;">Play 100% legal, free open-source homebrew games in one click — no ROMs required. Downloads into <code>Documents\\Omnis\\Homebrew\\</code> and launches immediately.</div>' +
      '<div class="v3-search-bar">' +
        '<input type="text" id="hb-search-in" class="s-input" placeholder="Search 1,000+ community homebrew games (Homebrew Hub)…" value="' + esc(hbSearchQuery) + '" style="flex:1;">' +
        '<select id="hb-plat-sel" class="s-select" style="width:110px;">' +
          '<option value="">All Systems</option>' +
          '<option value="GB"' + (hbPlatform === "GB" ? " selected" : "") + '>GB</option>' +
          '<option value="GBC"' + (hbPlatform === "GBC" ? " selected" : "") + '>GBC</option>' +
          '<option value="GBA"' + (hbPlatform === "GBA" ? " selected" : "") + '>GBA</option>' +
          '<option value="NES"' + (hbPlatform === "NES" ? " selected" : "") + '>NES</option>' +
        '</select>' +
        '<button class="btn-primary btn-sm" id="hb-btn-search">Search Hub</button>' +
        '<button class="btn-ghost btn-sm" id="hb-btn-featured">Featured</button>' +
      '</div>' +
      '<div id="hb-grid" class="v3-hb-grid">Loading catalog\u2026</div>';

    async function loadItems(mode) {
      var grid = $("hb-grid");
      if (!grid) return;
      grid.innerHTML = '<div class="s-help">Loading legal homebrew games\u2026</div>';
      var items = [];
      try {
        if (mode === "search") {
          var res = await invoke("homebrew_search", { query: hbSearchQuery, platform: hbPlatform, page: 1 });
          if (res && res.ok) items = res.items || [];
          else {
            grid.innerHTML = '<div class="s-help">Search error: ' + esc((res && res.error) || "offline") + '</div>';
            return;
          }
        } else {
          items = await invoke("homebrew_featured");
          if (hbPlatform) {
            var pLow = hbPlatform.toLowerCase();
            items = items.filter(function (x) { return x.sys === pLow; });
          }
        }
      } catch (e) {
        grid.innerHTML = '<div class="s-help">Could not load catalog: ' + esc(e) + '</div>';
        return;
      }

      if (!items.length) {
        grid.innerHTML = '<div class="s-help">No matching homebrew games found. Try another search or click Featured.</div>';
        return;
      }

      grid.innerHTML = items.map(function (it, idx) {
        var btnLbl = it.installed_path ? "\u25B6 Play Now" : "\u2B07 Download & Play";
        var btnCls = it.installed_path ? "btn-ghost btn-sm" : "btn-primary btn-sm";
        var imgHtml = it.image_url
          ? '<img class="v3-hb-thumb" src="' + esc(it.image_url) + '" alt="" loading="lazy">'
          : '<div class="v3-hb-thumb v3-hb-thumb-empty">' + esc((it.sys || "?").toUpperCase()) + '</div>';
        return (
          '<div class="v3-hb-card">' +
            imgHtml +
            '<div class="v3-hb-info">' +
              '<div class="v3-hb-top">' +
                '<strong>' + esc(it.title) + '</strong>' +
                '<span class="cm-sys-tag">' + esc((it.sys || "").toUpperCase()) + '</span>' +
              '</div>' +
              '<div class="v3-hb-meta">' + esc(it.author) + ' \u00B7 ' + esc(it.genre) + ' \u00B7 ' + esc(it.license) + '</div>' +
              '<div class="v3-hb-desc">' + esc(it.desc) + '</div>' +
              '<div class="v3-hb-acts">' +
                '<button class="' + btnCls + '" data-hb-idx="' + idx + '">' + btnLbl + '</button>' +
              '</div>' +
            '</div>' +
          '</div>'
        );
      }).join("");

      grid.querySelectorAll("[data-hb-idx]").forEach(function (btn) {
        btn.addEventListener("click", async function () {
          var it = items[Number(btn.dataset.hbIdx)];
          if (!it) return;
          if (it.installed_path) {
            H.closeModal();
            await H.openGame({ name: it.title, path: it.installed_path, sys: it.sys });
            return;
          }
          btn.disabled = true;
          btn.textContent = "Downloading\u2026";
          try {
            var r = await invoke("homebrew_install", { downloadUrl: it.download_url, filename: it.filename });
            if (r && r.ok && r.path) {
              it.installed_path = r.path;
              if (r.folder) H.addFolderPath(r.folder);
              H.showToast("Installed " + it.title + "!");
              H.closeModal();
              await H.openGame({ name: it.title, path: r.path, sys: it.sys });
            } else {
              btn.disabled = false;
              btn.textContent = "Retry";
              H.showToast("Download failed: " + ((r && r.error) || "error"));
            }
          } catch (e) {
            btn.disabled = false;
            btn.textContent = "Retry";
            H.showToast("Download failed: " + e);
          }
        });
      });
    }

    $("hb-btn-search").addEventListener("click", function () {
      hbSearchQuery = ($("hb-search-in").value || "").trim();
      hbPlatform = $("hb-plat-sel").value || "";
      loadItems("search");
    });
    $("hb-search-in").addEventListener("keydown", function (e) {
      if (e.key === "Enter") $("hb-btn-search").click();
    });
    $("hb-btn-featured").addEventListener("click", function () {
      hbSearchQuery = "";
      $("hb-search-in").value = "";
      hbPlatform = $("hb-plat-sel").value || "";
      loadItems("featured");
    });
    $("hb-plat-sel").addEventListener("change", function () {
      hbPlatform = $("hb-plat-sel").value || "";
      loadItems(hbSearchQuery ? "search" : "featured");
    });
    await loadItems(hbSearchQuery ? "search" : "featured");
  }

  /* ---------- 2. NATIVE PC RECOMP & DECOMP HUB ---------- */
  async function renderRecompsTab(autoScan) {
    var body = $("v3-hub-body");
    if (!body) return;
    body.innerHTML = '<div class="s-help">' + (autoScan ? "Scanning drives for native PC recomps &amp; decomps\u2026" : "Loading PC Recomp Hub\u2026") + '</div>';

    var list = [];
    try { list = await invoke("recomp_list", { autoScan: !!autoScan }); } catch (e) {}

    var installedCount = list.filter(function (x) { return x.installed; }).length;
    body.innerHTML =
      '<div class="v3-bar-row">' +
        '<div class="s-help">Launch native 4K/120fps PC static recompilations &amp; decomps right alongside your ROM library (' + installedCount + ' ready).</div>' +
        '<div style="display:flex;gap:6px;flex-shrink:0;">' +
          '<button class="btn-primary btn-sm" id="rc-btn-scan">&#128269; Auto-Scan PC</button>' +
          '<button class="btn-ghost btn-sm" id="rc-btn-add">+ Add Custom .exe</button>' +
        '</div>' +
      '</div>' +
      '<div class="cm-list" style="margin-top:10px;">' +
      list.map(function (it) {
        var acts = "";
        if (it.installed) {
          acts += '<button class="btn-primary btn-sm" data-rc-play="' + esc(it.exe_path) + '" data-rc-name="' + esc(it.name) + '">&#9654; Play</button>';
        } else {
          acts += '<button class="btn-ghost btn-sm" data-rc-locate="' + esc(it.id) + '">Locate .exe</button>';
        }
        if (it.github_url) {
          acts += '<button class="btn-ghost btn-sm" data-rc-url="' + esc(it.github_url) + '">GitHub &#8599;</button>';
        }
        if (it.custom || it.installed) {
          acts += '<button class="btn-ghost btn-sm" data-rc-rm="' + esc(it.id) + '" title="Unlink">Remove</button>';
        }
        return (
          '<div class="cm-card">' +
            '<div class="cm-card-main">' +
              '<div class="cm-card-top">' +
                '<strong>' + esc(it.name) + '</strong>' +
                '<span class="cm-sys-tag">' + esc((it.orig_sys || "PC").toUpperCase()) + ' \u2192 PC</span>' +
                (it.installed ? '<span class="cm-active-pill">Installed</span>' : '<span class="cm-mode-tag">Not Linked</span>') +
              '</div>' +
              '<div class="cm-card-note">' + esc(it.original_game) + ' \u2014 ' + esc(it.tagline) + '</div>' +
              (it.installed ? '<div class="s-help" style="font-size:10.5px;margin-top:2px;opacity:.75;">' + esc(it.exe_path) + '</div>' : '') +
            '</div>' +
            '<div class="cm-card-acts">' + acts + '</div>' +
          '</div>'
        );
      }).join("") +
      '</div>';

    $("rc-btn-scan").addEventListener("click", function () { renderRecompsTab(true); });
    $("rc-btn-add").addEventListener("click", async function () {
      var res = await invoke("recomp_add_custom", { name: "", origSys: "pc" });
      if (res && res.ok) {
        H.showToast("Added " + res.entry.name + " to PC Recomp Hub!");
        renderRecompsTab(false);
      }
    });
    body.querySelectorAll("[data-rc-play]").forEach(function (b) {
      b.addEventListener("click", async function () {
        var r = await invoke("recomp_launch", { exePath: b.dataset.rcPlay });
        if (r && r.ok) H.showToast("Launched " + b.dataset.rcName + "!");
        else H.showToast("Launch error: " + ((r && r.error) || "failed"));
      });
    });
    body.querySelectorAll("[data-rc-locate]").forEach(function (b) {
      b.addEventListener("click", async function () {
        var r = await invoke("recomp_pick_exe", { id: b.dataset.rcLocate });
        if (r && r.ok) {
          H.showToast("Linked " + r.entry.name + "!");
          renderRecompsTab(false);
        }
      });
    });
    body.querySelectorAll("[data-rc-url]").forEach(function (b) {
      b.addEventListener("click", function () { invoke("open_external_url", { url: b.dataset.rcUrl }).catch(function () {}); });
    });
    body.querySelectorAll("[data-rc-rm]").forEach(function (b) {
      b.addEventListener("click", async function () {
        await invoke("recomp_remove", { id: b.dataset.rcRm });
        renderRecompsTab(false);
      });
    });
  }

  /* ---------- 3. ONE-CLICK "SWITCH TO OMNIS" MIGRATION WIZARD ---------- */
  async function renderMigrateTab() {
    var body = $("v3-hub-body");
    if (!body) return;
    body.innerHTML = '<div class="s-help">Scanning Windows for RetroArch, Dolphin, PCSX2, PPSSPP, melonDS, Azahar/Citra, Ryujinx &amp; Playnite\u2026</div>';

    var sources = [];
    try { sources = await invoke("migrator_scan"); } catch (e) {}
    var allSources = sources.concat(customMigrateSources);

    body.innerHTML =
      '<div class="v3-bar-row">' +
        '<div class="s-help">Safely <strong>copies</strong> (never deletes) your existing BIOS, battery saves, and ROM folders into Omnis in one click.</div>' +
        '<div style="display:flex;gap:6px;flex-shrink:0;">' +
          '<button class="btn-ghost btn-sm" id="mig-btn-browse">+ Browse Folder</button>' +
          '<button class="btn-ghost btn-sm" id="mig-btn-rescan">&#8635; Rescan</button>' +
        '</div>' +
      '</div>' +
      (allSources.length === 0
        ? '<div class="v3-empty-box">No standard RetroArch / Dolphin / PCSX2 / PPSSPP / melonDS installs auto-detected yet.<br>Click <strong>+ Browse Folder</strong> to point at any portable emulator folder (e.g. <code>D:\\RetroArch</code>).</div>'
        : '<div class="cm-list" style="margin-top:10px;">' +
            allSources.map(function (s) {
              var badges = [];
              if (s.bios_files.length) badges.push(s.bios_files.length + " BIOS (" + fmtSize(s.bios_bytes) + ")");
              if (s.save_files.length) badges.push(s.save_files.length + " Saves (" + fmtSize(s.save_bytes) + ")");
              if (s.rom_folders.length) badges.push(s.rom_folders.length + " ROM Folder(s)");
              return (
                '<label class="cm-card v3-mig-row">' +
                  '<input type="checkbox" class="ra-check mig-src-chk" value="' + esc(s.id) + '" checked>' +
                  '<div class="cm-card-main">' +
                    '<div class="cm-card-top"><strong>' + esc(s.name) + '</strong><span class="cm-active-pill">' + esc(badges.join(" \u00B7 ")) + '</span></div>' +
                    '<div class="cm-card-note">' + esc(s.root_path) + (s.sample_names.length ? (' \u00B7 e.g. ' + esc(s.sample_names.slice(0, 3).join(", "))) : '') + '</div>' +
                  '</div>' +
                '</label>'
              );
            }).join("") +
          '</div>' +
          '<div class="v3-mig-opts">' +
            '<label class="turbo-chk"><input type="checkbox" id="mig-opt-bios" class="ra-check" checked> Copy BIOS / Firmware</label>' +
            '<label class="turbo-chk"><input type="checkbox" id="mig-opt-saves" class="ra-check" checked> Copy Battery Saves</label>' +
            '<label class="turbo-chk"><input type="checkbox" id="mig-opt-roms" class="ra-check" checked> Add Detected ROM Folders</label>' +
          '</div>' +
          '<div class="s-actions" style="margin-top:12px;">' +
            '<button class="btn-primary" id="mig-btn-run">&#128230; Import Selected Into Omnis</button>' +
          '</div>' +
          '<div id="mig-report" class="v3-report" hidden></div>'
      );

    $("mig-btn-rescan").addEventListener("click", function () { renderMigrateTab(); });
    $("mig-btn-browse").addEventListener("click", async function () {
      var found = await invoke("migrator_pick_custom");
      if (found) {
        customMigrateSources.push(found);
        H.showToast("Found " + found.name);
        renderMigrateTab();
      } else {
        H.showToast("No saves, BIOS, or playlists found in that folder");
      }
    });
    var runBtn = $("mig-btn-run");
    if (runBtn) {
      runBtn.addEventListener("click", async function () {
        var ids = [];
        body.querySelectorAll(".mig-src-chk:checked").forEach(function (c) { ids.push(c.value); });
        if (!ids.length) { H.showToast("Select at least one source to import"); return; }
        runBtn.disabled = true;
        runBtn.textContent = "Importing safely\u2026";
        var rep = await invoke("migrator_import", {
          opts: {
            source_ids: ids,
            custom_paths: customMigrateSources.map(function (c) { return c.root_path; }),
            import_bios: !!$("mig-opt-bios").checked,
            import_saves: !!$("mig-opt-saves").checked,
            import_rom_folders: !!$("mig-opt-roms").checked
          }
        });
        runBtn.disabled = false;
        runBtn.textContent = "\u2713 Import Complete";
        if (rep && rep.rom_folders && rep.rom_folders.length) {
          rep.rom_folders.forEach(function (f) { H.addFolderPath(f); });
          H.rescanLibrary();
        }
        var box = $("mig-report");
        if (box) {
          box.hidden = false;
          box.innerHTML =
            '<strong>Migration Complete!</strong><br>' +
            'Copied <strong>' + rep.bios_copied + '</strong> BIOS file(s), <strong>' + rep.saves_copied + '</strong> save file(s) (' + fmtSize(rep.bytes_copied) + '), added <strong>' + rep.rom_folders.length + '</strong> ROM folder(s)' +
            (rep.skipped_identical ? (' \u00B7 skipped ' + rep.skipped_identical + ' already identical') : '') +
            (rep.backups_created ? (' \u00B7 ' + rep.backups_created + ' conflict backup(s) preserved') : '') + '.';
        }
        H.showToast("Imported " + rep.saves_copied + " saves & " + rep.bios_copied + " BIOS!");
      });
    }
  }

  /* ---------- 4. BUILT-IN CLOUD SAVE SYNC + SNAPSHOT ROLLBACK ---------- */
  async function renderCloudTab() {
    var body = $("v3-hub-body");
    if (!body) return;
    var cfg = await invoke("cloud_sync_get_config").catch(function () {
      return { enabled: false, provider: "folder", folder_path: "", has_token: false, gh_repo: "", gh_branch: "main", include_states: false, auto_sync: true, last_sync_epoch: 0, last_summary: "Never synced" };
    });
    var snaps = await invoke("cloud_sync_snapshots").catch(function () { return []; });

    body.innerHTML =
      '<div class="netplay-status-box">' +
        '<div>' +
          '<div class="s-label">Cloud Save Sync ' + (cfg.enabled ? 'Enabled' : 'Disabled') + '</div>' +
          '<div class="s-help">' + esc(cfg.last_summary || "Never synced") + ' \u00B7 Last sync: ' + esc(fmtTime(cfg.last_sync_epoch)) + '</div>' +
        '</div>' +
        '<span class="netplay-pill' + (cfg.enabled ? ' live' : '') + '">' + (cfg.enabled ? (cfg.provider === "github" ? "GITHUB" : "FOLDER") : "OFF") + '</span>' +
      '</div>' +
      '<div class="setting-row">' +
        '<div><div class="s-label">Enable Cloud Save Sync</div><div class="s-help">Sync battery saves, playtime &amp; per-game configs across PCs and handhelds.</div></div>' +
        '<input type="checkbox" id="cs-enabled" class="ra-check"' + (cfg.enabled ? ' checked' : '') + '>' +
      '</div>' +
      '<div class="setting-row">' +
        '<div><div class="s-label">Sync Backend</div><div class="s-help">Synced Folder works with OneDrive / Google Drive / Dropbox / Syncthing / NAS. GitHub uses a private repo via API.</div></div>' +
        '<select id="cs-provider" class="s-select">' +
          '<option value="folder"' + (cfg.provider !== "github" ? " selected" : "") + '>Synced Folder (OneDrive / Drive / Syncthing)</option>' +
          '<option value="github"' + (cfg.provider === "github" ? " selected" : "") + '>GitHub Private Repo (Zero Server)</option>' +
        '</select>' +
      '</div>' +
      '<div id="cs-pane-folder"' + (cfg.provider === "github" ? ' hidden' : '') + '>' +
        '<div class="setting-row" style="flex-direction:column;align-items:stretch;gap:6px;">' +
          '<div style="display:flex;justify-content:space-between;align-items:center;"><div class="s-label">Cloud Folder Path</div><button class="btn-ghost btn-sm" id="cs-pick-folder">Browse\u2026</button></div>' +
          '<input type="text" id="cs-folder" class="s-input" value="' + esc(cfg.folder_path || "") + '" placeholder="e.g. C:\\Users\\You\\OneDrive\\OmnisCloud">' +
        '</div>' +
      '</div>' +
      '<div id="cs-pane-github"' + (cfg.provider !== "github" ? ' hidden' : '') + '>' +
        '<div class="setting-row" style="flex-direction:column;align-items:stretch;gap:6px;">' +
          '<div class="s-label">Private GitHub Repository (<code>owner/repo</code>)</div>' +
          '<input type="text" id="cs-gh-repo" class="s-input" value="' + esc(cfg.gh_repo || "") + '" placeholder="Recoi1/omnis-cloud-saves (auto-created private if missing)">' +
        '</div>' +
        '<div class="setting-row" style="flex-direction:column;align-items:stretch;gap:6px;">' +
          '<div class="s-label">GitHub Personal Access Token (<code>repo</code> scope) ' + (cfg.has_token ? '<span class="cm-active-pill">Saved</span>' : '') + '</div>' +
          '<input type="password" id="cs-gh-token" class="s-input" placeholder="' + (cfg.has_token ? "Leave blank to keep saved token" : "ghp_xxxxxxxxxxxxxxxxxxxx") + '">' +
        '</div>' +
      '</div>' +
      '<div class="v3-mig-opts">' +
        '<label class="turbo-chk"><input type="checkbox" id="cs-auto" class="ra-check"' + (cfg.auto_sync ? ' checked' : '') + '> Auto-Sync on App Launch &amp; Game Exit</label>' +
        '<label class="turbo-chk"><input type="checkbox" id="cs-states" class="ra-check"' + (cfg.include_states ? ' checked' : '') + '> Also Sync Save States (larger files)</label>' +
      '</div>' +
      '<div class="s-actions" style="margin-top:12px;justify-content:space-between;">' +
        '<button class="btn-ghost btn-sm" id="cs-btn-save">Save Sync Config</button>' +
        '<div style="display:flex;gap:6px;">' +
          '<button class="btn-ghost btn-sm" id="cs-btn-pull">&#8595; Pull</button>' +
          '<button class="btn-ghost btn-sm" id="cs-btn-push">&#8593; Push</button>' +
          '<button class="btn-primary btn-sm" id="cs-btn-sync">&#8635; Sync Now</button>' +
        '</div>' +
      '</div>' +
      '<div id="cs-report" class="v3-report" hidden></div>' +
      '<div class="s-section-title" style="margin-top:16px;">CONFLICT &amp; ROLLBACK SNAPSHOTS (' + snaps.length + ')</div>' +
      (snaps.length === 0
        ? '<div class="s-help">No conflict snapshots yet. Before Cloud Sync ever overwrites a modified save, it automatically keeps a timestamped rollback copy here.</div>'
        : '<div class="cm-list">' + snaps.slice(0, 12).map(function (sn) {
            return (
              '<div class="cm-card">' +
                '<div class="cm-card-main"><strong>' + esc(sn.original_name) + '</strong><div class="cm-card-note">' + esc(fmtTime(sn.created_epoch)) + ' \u00B7 ' + fmtSize(sn.bytes) + '</div></div>' +
                '<div class="cm-card-acts"><button class="btn-ghost btn-sm" data-cs-restore="' + esc(sn.id) + '">Restore</button></div>' +
              '</div>'
            );
          }).join("") + '</div>'
      );

    $("cs-provider").addEventListener("change", function () {
      var gh = $("cs-provider").value === "github";
      $("cs-pane-folder").hidden = gh;
      $("cs-pane-github").hidden = !gh;
    });
    $("cs-pick-folder").addEventListener("click", async function () {
      var f = await invoke("cloud_sync_pick_folder");
      if (f) $("cs-folder").value = f;
    });

    async function saveCfg() {
      var res = await invoke("cloud_sync_save_config", {
        cfg: {
          enabled: !!$("cs-enabled").checked,
          provider: $("cs-provider").value,
          folder_path: $("cs-folder").value.trim(),
          gh_token: ($("cs-gh-token").value || "").trim() || null,
          gh_repo: $("cs-gh-repo").value.trim(),
          gh_branch: "main",
          include_states: !!$("cs-states").checked,
          auto_sync: !!$("cs-auto").checked
        }
      });
      return res && res.ok;
    }

    $("cs-btn-save").addEventListener("click", async function () {
      if (await saveCfg()) {
        H.showToast("Cloud Sync settings saved");
        renderCloudTab();
      }
    });

    async function doSync(dir) {
      await saveCfg();
      var box = $("cs-report");
      if (box) { box.hidden = false; box.textContent = "Syncing saves\u2026"; }
      var settingsJson = H.exportSettingsJson ? H.exportSettingsJson() : null;
      var rep = await invoke("cloud_sync_run", { direction: dir, settingsJson: settingsJson });
      if (rep && rep.settings_pulled && H.importSettingsJson) {
        H.importSettingsJson(rep.settings_pulled);
      }
      if (box) {
        box.hidden = false;
        box.innerHTML = '<strong>' + (rep.ok ? "Sync Complete" : "Sync Notice") + ':</strong> ' + esc(rep.summary) +
          (rep.errors && rep.errors.length ? ('<br><span style="color:#ff8a96;">' + esc(rep.errors[0]) + '</span>') : '');
      }
      H.showToast(rep.summary || "Cloud sync finished");
    }

    $("cs-btn-sync").addEventListener("click", function () { doSync("auto"); });
    $("cs-btn-push").addEventListener("click", function () { doSync("push"); });
    $("cs-btn-pull").addEventListener("click", function () { doSync("pull"); });

    body.querySelectorAll("[data-cs-restore]").forEach(function (btn) {
      btn.addEventListener("click", async function () {
        var r = await invoke("cloud_sync_restore_snapshot", { snapshotId: btn.dataset.csRestore });
        if (r && r.ok) H.showToast("Restored save snapshot!");
        else H.showToast("Restore failed: " + ((r && r.error) || "error"));
      });
    });
  }

  async function autoCloudSync(direction) {
    try {
      var cfg = await invoke("cloud_sync_get_config");
      if (!cfg || !cfg.enabled || !cfg.auto_sync) return;
      var settingsJson = direction === "push" && H && H.exportSettingsJson ? H.exportSettingsJson() : null;
      var rep = await invoke("cloud_sync_run", { direction: direction, settingsJson: settingsJson });
      if (rep && rep.ok) {
        if (rep.settings_pulled && H && H.importSettingsJson) H.importSettingsJson(rep.settings_pulled);
        if (rep.pushed > 0 || rep.pulled > 0) {
          H.showToast("Cloud Sync: \u2191" + rep.pushed + " \u2193" + rep.pulled);
        }
      }
    } catch (e) {}
  }

  /* ========================================================================
   * 5. ZERO-CONFIG ROOM-CODE NETPLAY (OMN-XXXX-XXXX + UPnP + SPECTATOR + CHAT)
   * ====================================================================== */
  function openNetplayModal() {
    if (!H) return;
    if (npModalTimer) { clearInterval(npModalTimer); npModalTimer = 0; }
    H.openModal("NETPLAY — ROOM CODES & ONLINE CO-OP", '<div id="np-content">Loading\u2026</div>');

    async function renderNp() {
      var wrap = $("np-content");
      if (!wrap || $("modal").hidden) {
        if (npModalTimer) { clearInterval(npModalTimer); npModalTimer = 0; }
        return;
      }
      var st = await invoke("netplay_status").catch(function () { return { role: "off", connected: false }; });
      var live = !!st.connected;
      var pillTxt = st.role === "off" ? "OFFLINE" : (live ? (st.spectator ? "SPECTATING" : (st.role.toUpperCase() + " LIVE")) : "WAITING FOR FRIEND");

      var roomCard = "";
      if (st.role === "host") {
        var upnpBadge = st.upnp_status === "ready"
          ? '<span class="cm-active-pill">UPnP Open &#10003;</span>'
          : st.upnp_status === "mapping"
            ? '<span class="cm-mode-tag">Mapping UPnP\u2026</span>'
            : '<span class="cm-mode-tag">LAN Mode</span>';
        var primaryCode = st.online_code || st.lan_code || st.local_addr;
        roomCard =
          '<div class="v3-room-code-box">' +
            '<div style="display:flex;justify-content:space-between;align-items:center;gap:8px;">' +
              '<span class="s-label">SHARE THIS ROOM CODE ' + upnpBadge + '</span>' +
              '<button class="btn-primary btn-sm" id="np-copy-code">Copy Code</button>' +
            '</div>' +
            '<div class="v3-room-code" id="np-code-val">' + esc(primaryCode) + '</div>' +
            '<div class="s-help">' +
              (st.online_code
                ? ('Online UPnP Ready (' + esc(st.online_addr) + ') \u00B7 LAN Code: <code>' + esc(st.lan_code) + '</code>')
                : ('LAN Code: <code>' + esc(st.lan_code || st.local_addr) + '</code> \u00B7 ' + esc(st.upnp_status || ""))) +
            '</div>' +
          '</div>';
      }

      var chatBox = live
        ? '<div class="v3-chat-bar">' +
            '<input type="text" id="np-chat-in" class="s-input" placeholder="Send quick message to peer (appears live in-game)\u2026" style="flex:1;">' +
            '<button class="btn-primary btn-sm" id="np-chat-send">Send</button>' +
          '</div>'
        : '';

      wrap.innerHTML =
        '<div class="netplay-status-box">' +
          '<div>' +
            '<div class="s-label">' + (st.role === "host" ? "Hosting Netplay Room" : st.role === "client" ? ("Connected to " + esc(st.peer_addr || "")) : "Play 2-Player Games Online or on LAN") + '</div>' +
            '<div class="s-help">' + (live ? ("Peer: " + esc(st.peer_addr) + " \u00B7 " + (st.frames || 0) + " frames synced") : "Host auto-maps your router via UPnP and gives you a short Room Code to send a friend.") + '</div>' +
          '</div>' +
          '<span class="netplay-pill' + (live ? ' live' : '') + '">' + pillTxt + '</span>' +
        '</div>' +
        roomCard +
        '<div class="data-tools-grid">' +
          '<div class="data-card">' +
            '<div class="data-card-title">Host Room (Player 1)</div>' +
            '<div class="data-card-sub">Auto-opens port via UPnP IGD and generates a shareable <code>OMN-XXXX-XXXX</code> code.</div>' +
            '<div class="netplay-row">' +
              '<input type="number" id="np-port" class="s-input" value="55435" style="width:92px;">' +
              '<button class="btn-primary btn-sm" id="np-btn-host">Host Room</button>' +
              (st.role === "host" && live ? '<button class="btn-ghost btn-sm" id="np-btn-sync">Sync State</button>' : '') +
            '</div>' +
          '</div>' +
          '<div class="data-card">' +
            '<div class="data-card-title">Join Room (Player 2 / Spectator)</div>' +
            '<div class="data-card-sub">Paste your friend\'s Room Code (<code>OMN-XXXX-XXXX</code>) or direct IP:PORT.</div>' +
            '<div class="netplay-row">' +
              '<input type="text" id="np-addr" class="s-input" placeholder="OMN-XXXX-XXXX or IP:55435" style="flex:1;">' +
              '<button class="btn-primary btn-sm" id="np-btn-join">Join</button>' +
            '</div>' +
            '<label class="turbo-chk" style="margin-top:6px;"><input type="checkbox" id="np-spec" class="ra-check"> Join as Spectator (watch only)</label>' +
          '</div>' +
        '</div>' +
        chatBox +
        '<div class="v3-recomp-callout" style="margin-top:12px;">' +
          '<div><div class="v3-callout-title">&#128225; Browser Remote Co-Op (Parsec-Lite — Zero Install, Zero ROM Needed)</div><div class="s-help">Stream your game live to a friend\'s phone or browser so they play as Player 2 on ANY core (including GameCube &amp; PS2)!</div></div>' +
          '<button class="btn-primary btn-sm" id="np-open-rcoop">Open Stream Co-Op</button>' +
        '</div>' +
        (st.role !== "off" ? '<div class="s-actions" style="margin-top:14px;"><button class="btn-ghost btn-sm" id="np-btn-disc">Disconnect Netplay</button></div>' : '');

      var copyBtn = $("np-copy-code");
      if (copyBtn) copyBtn.addEventListener("click", function () {
        var txt = $("np-code-val") ? $("np-code-val").textContent : "";
        if (navigator.clipboard && txt) navigator.clipboard.writeText(txt).catch(function () {});
        H.showToast("Copied Room Code: " + txt);
      });
      $("np-btn-host").addEventListener("click", async function () {
        var port = Number($("np-port").value) || 55435;
        var r = await invoke("netplay_host", { port: port });
        if (r && r.ok) {
          H.showToast("Hosting Room " + (r.lan_code || r.local_addr));
          renderNp();
        } else {
          H.showToast("Host failed: " + ((r && r.error) || "error"));
        }
      });
      $("np-btn-join").addEventListener("click", async function () {
        var addr = ($("np-addr").value || "").trim();
        var spec = !!($("np-spec") && $("np-spec").checked);
        var r = await invoke("netplay_join", { addr: addr, spectator: spec });
        if (r && r.ok) {
          H.showToast((spec ? "Spectating " : "Connected to ") + r.peer_addr);
          renderNp();
        } else {
          H.showToast("Join failed: " + ((r && r.error) || "error"));
        }
      });
      var syncBtn = $("np-btn-sync");
      if (syncBtn) syncBtn.addEventListener("click", async function () {
        var r = await invoke("netplay_sync");
        H.showToast(r && r.ok ? "State snapshot sent to peer" : "Connect a peer first");
      });
      var rcoopBtn = $("np-open-rcoop");
      if (rcoopBtn) rcoopBtn.addEventListener("click", function () {
        if (npModalTimer) { clearInterval(npModalTimer); npModalTimer = 0; }
        if (window.OmnisV4) window.OmnisV4.openRemoteCoopModal();
      });
      var discBtn = $("np-btn-disc");
      if (discBtn) discBtn.addEventListener("click", async function () {
        await invoke("netplay_disconnect");
        H.showToast("Netplay disconnected");
        renderNp();
      });
      var chatSend = $("np-chat-send");
      if (chatSend) chatSend.addEventListener("click", async function () {
        var inp = $("np-chat-in");
        var txt = inp ? inp.value.trim() : "";
        if (!txt) return;
        await invoke("netplay_send_chat", { text: txt });
        inp.value = "";
        H.showToast("You: " + txt);
      });
    }

    renderNp();
    npModalTimer = setInterval(function () {
      if ($("modal").hidden) { clearInterval(npModalTimer); npModalTimer = 0; return; }
      // Only auto-refresh if user isn't typing in an input
      var ae = document.activeElement;
      if (ae && (ae.id === "np-addr" || ae.id === "np-chat-in" || ae.id === "np-port")) return;
      renderNp();
    }, 1500);
  }

  function startNetplayChatPoller() {
    if (npChatTimer) clearInterval(npChatTimer);
    npChatTimer = setInterval(async function () {
      try {
        var lines = await invoke("netplay_poll_chat");
        if (lines && lines.length && H) {
          lines.forEach(function (l) {
            H.showToast("\uD83D\uDCAC " + l.from + ": " + l.text);
          });
        }
      } catch (e) {}
    }, 1000);
  }

  /* ========================================================================
   * 6. ONE-HOTKEY LIVE SCREEN TRANSLATOR (F7 — WINDOWS WINRT OCR + SUBTITLES)
   * ====================================================================== */
  function captureFrameDataUrl() {
    var src = $("emu-screen");
    if (!src || !src.width || !src.height) return null;
    // Upscale low-res retro frames 2x-3x cleanly so Windows WinRT OCR reads crisp glyphs!
    var cropY = trCropMode === "bottom" ? Math.floor(src.height * 0.52) : 0;
    var cropH = src.height - cropY;
    var scale = src.width < 420 ? 3 : (src.width < 720 ? 2 : 1);
    var out = document.createElement("canvas");
    out.width = src.width * scale;
    out.height = cropH * scale;
    var ctx = out.getContext("2d");
    ctx.imageSmoothingEnabled = false;
    ctx.drawImage(src, 0, cropY, src.width, cropH, 0, 0, out.width, out.height);
    return out.toDataURL("image/png");
  }

  function closeTranslatorOverlay(resumeGame) {
    var ov = $("tr-overlay");
    if (ov) ov.hidden = true;
    if (resumeGame && trPausedByMe && H && H.resumeFromOverlay) {
      trPausedByMe = false;
      H.resumeFromOverlay();
    } else {
      trPausedByMe = false;
    }
  }

  async function triggerScreenTranslate(forceKeepOpen) {
    if (!H || !H.getActiveGame() || $("play").hidden) return;
    var ov = $("tr-overlay");
    if (!ov) return;
    if (!forceKeepOpen && !ov.hidden && !trBusy) {
      closeTranslatorOverlay(true);
      return;
    }
    if (trBusy) return;
    trBusy = true;

    try { trConfig = await invoke("translator_get_config"); } catch (e) {}
    if (trConfig.auto_pause && H.isPlaying && H.isPlaying() && H.pauseForOverlay) {
      H.pauseForOverlay();
      trPausedByMe = true;
    }

    ov.hidden = false;
    var txtEl = $("tr-text");
    var origEl = $("tr-orig");
    var metaEl = $("tr-meta");
    if (txtEl) txtEl.textContent = "Scanning screen text & translating\u2026";
    if (origEl) origEl.textContent = "";
    if (metaEl) metaEl.textContent = (trCropMode === "bottom" ? "Bottom Dialogue Box" : "Full Frame") + " \u00B7 " + (trConfig.source_lang || "ja").toUpperCase() + " \u2192 " + (trConfig.target_lang || "en").toUpperCase();
    var langSel = $("tr-lang-sel");
    if (langSel) langSel.value = trConfig.source_lang || "ja";
    var cropBtn = $("tr-crop-btn");
    if (cropBtn) cropBtn.textContent = trCropMode === "bottom" ? "Box: Bottom" : "Box: Full";

    var dataUrl = captureFrameDataUrl();
    if (!dataUrl) {
      if (txtEl) txtEl.textContent = "No game frame available to scan.";
      trBusy = false;
      return;
    }

    try {
      var res = await invoke("translator_translate_frame", {
        dataUrl: dataUrl,
        sourceLang: trConfig.source_lang || "ja"
      });
      if (res && res.ok) {
        if (txtEl) txtEl.textContent = res.translated || "(No text detected)";
        if (origEl) origEl.textContent = res.original ? ("OCR (" + (res.ocr_lang || "?") + "): " + res.original) : "";
        if (metaEl) metaEl.textContent = (res.cached ? "Cached " : "") + res.elapsed_ms + " ms \u00B7 " + (res.ocr_lang || "OCR") + " \u2192 " + (trConfig.target_lang || "en").toUpperCase();
      } else {
        if (txtEl) txtEl.textContent = "Translation error: " + ((res && res.error) || "unknown error");
      }
    } catch (e) {
      if (txtEl) txtEl.textContent = "Translation failed: " + e;
    } finally {
      trBusy = false;
    }
  }

  async function openTranslatorSettingsModal() {
    var cfg = await invoke("translator_get_config").catch(function () { return trConfig; });
    var langs = await invoke("translator_ocr_languages").catch(function () { return []; });
    H.openModal(
      "LIVE SCREEN TRANSLATOR SETTINGS (F7)",
      '<div class="s-help" style="margin-bottom:10px;">Press <strong>F7</strong> in any game to OCR &amp; translate dialogue on screen. Installed Windows OCR packs: <code>' + esc(langs.length ? langs.join(", ") : "None detected") + '</code></div>' +
      '<div class="setting-row">' +
        '<div><div class="s-label">Source Game Language</div><div class="s-help">For Japanese games, install the Japanese language pack in Windows Settings \u2192 Time &amp; Language, or use an OpenAI/Ollama Vision endpoint below.</div></div>' +
        '<select id="trs-src" class="s-select">' +
          '<option value="ja"' + (cfg.source_lang === "ja" ? " selected" : "") + '>Japanese (JA)</option>' +
          '<option value="ko"' + (cfg.source_lang === "ko" ? " selected" : "") + '>Korean (KO)</option>' +
          '<option value="zh-CN"' + (cfg.source_lang === "zh-CN" ? " selected" : "") + '>Chinese (ZH)</option>' +
          '<option value="es"' + (cfg.source_lang === "es" ? " selected" : "") + '>Spanish (ES)</option>' +
          '<option value="fr"' + (cfg.source_lang === "fr" ? " selected" : "") + '>French (FR)</option>' +
          '<option value="de"' + (cfg.source_lang === "de" ? " selected" : "") + '>German (DE)</option>' +
          '<option value="auto"' + (cfg.source_lang === "auto" ? " selected" : "") + '>Auto-Detect</option>' +
        '</select>' +
      '</div>' +
      '<div class="setting-row">' +
        '<div><div class="s-label">Auto-Pause Game While Reading</div><div class="s-help">Pauses emulation when F7 is pressed and resumes when dismissed.</div></div>' +
        '<input type="checkbox" id="trs-pause" class="ra-check"' + (cfg.auto_pause ? " checked" : "") + '>' +
      '</div>' +
      '<div class="setting-row">' +
        '<div><div class="s-label">Translation Engine</div><div class="s-help">Built-in uses Windows WinRT OCR + free HTTPS translate (no key). Vision AI works with local Ollama or OpenAI.</div></div>' +
        '<select id="trs-prov" class="s-select">' +
          '<option value="free"' + (cfg.provider !== "openai" ? " selected" : "") + '>Built-in Windows OCR + Free Translate</option>' +
          '<option value="openai"' + (cfg.provider === "openai" ? " selected" : "") + '>Custom Vision AI (Ollama / OpenAI)</option>' +
        '</select>' +
      '</div>' +
      '<div id="trs-ai-fields"' + (cfg.provider !== "openai" ? " hidden" : "") + '>' +
        '<div class="setting-row" style="flex-direction:column;align-items:stretch;gap:6px;">' +
          '<div class="s-label">Chat Completions URL</div>' +
          '<input type="text" id="trs-url" class="s-input" value="' + esc(cfg.api_url || "") + '" placeholder="http://localhost:11434/v1/chat/completions">' +
        '</div>' +
        '<div class="setting-row" style="flex-direction:column;align-items:stretch;gap:6px;">' +
          '<div class="s-label">Model Name</div>' +
          '<input type="text" id="trs-model" class="s-input" value="' + esc(cfg.api_model || "") + '" placeholder="llama3.2-vision or gpt-4o-mini">' +
        '</div>' +
        '<div class="setting-row" style="flex-direction:column;align-items:stretch;gap:6px;">' +
          '<div class="s-label">API Key (leave blank for local Ollama)</div>' +
          '<input type="password" id="trs-key" class="s-input" value="' + esc(cfg.api_key || "") + '" placeholder="sk-…">' +
        '</div>' +
      '</div>' +
      '<div class="s-actions" style="margin-top:12px;"><button class="btn-primary btn-sm" id="trs-save">Save Translator Settings</button></div>'
    );
    $("trs-prov").addEventListener("change", function () {
      $("trs-ai-fields").hidden = $("trs-prov").value !== "openai";
    });
    $("trs-save").addEventListener("click", async function () {
      var next = {
        source_lang: $("trs-src").value,
        target_lang: "en",
        auto_pause: !!$("trs-pause").checked,
        provider: $("trs-prov").value,
        api_url: ($("trs-url").value || "").trim(),
        api_key: ($("trs-key").value || "").trim(),
        api_model: ($("trs-model").value || "").trim()
      };
      await invoke("translator_save_config", { cfg: next });
      trConfig = next;
      H.showToast("Translator settings saved");
      H.closeModal();
    });
  }

  /* ========================================================================
   * 7. PER-GAME AUTO-OPTIMIZER & "NATIVE PC RECOMP AVAILABLE!" DETECTOR
   * ====================================================================== */
  async function onOpenGameSettings(g) {
    var slot = $("gs-v3-banner-slot");
    if (!slot || !g || !H) return;
    slot.innerHTML = "";

    try {
      var prof = await invoke("optimizer_profile", { title: g.name, sys: g.sys });
      var rec = await invoke("recomp_match_rom", { title: g.name, sys: g.sys });
      var html = "";

      if (rec && rec.matched) {
        html +=
          '<div class="v3-recomp-callout">' +
            '<div>' +
              '<div class="v3-callout-title">&#9889; Native 4K/120fps PC Recomp Available: ' + esc(rec.name) + '</div>' +
              '<div class="s-help">' + esc(rec.tagline) + '</div>' +
            '</div>' +
            '<div style="display:flex;gap:6px;flex-shrink:0;">' +
              (rec.installed
                ? '<button class="btn-primary btn-sm" id="gs-rc-launch">&#9654; Play PC Port</button>'
                : '<button class="btn-primary btn-sm" id="gs-rc-github">Get on GitHub &#8599;</button>') +
            '</div>' +
          '</div>';
      }

      if (prof) {
        var curCfg = H.getGameCfg(g.path, g.sys);
        var isOpt = !!curCfg.omnisOptimized;
        html +=
          '<div class="v3-opt-callout">' +
            '<div style="flex:1;min-width:0;">' +
              '<div class="v3-callout-title">' + (prof.matched ? "&#10024; Curated Profile: " : "&#9889; Auto-Optimize: ") + esc(prof.label) + '</div>' +
              '<div class="s-help">' + esc(prof.summary) + '</div>' +
              (prof.tips && prof.tips.length ? ('<div class="v3-opt-tip">Tip: ' + esc(prof.tips[0]) + '</div>') : '') +
            '</div>' +
            '<button class="' + (isOpt ? "btn-ghost" : "btn-primary") + ' btn-sm" id="gs-opt-toggle">' +
              (isOpt ? "Reset to Vanilla" : "Apply Optimized") +
            '</button>' +
          '</div>';
      }

      slot.innerHTML = html;

      var rcLaunch = $("gs-rc-launch");
      if (rcLaunch && rec) rcLaunch.addEventListener("click", async function () {
        var r = await invoke("recomp_launch", { exePath: rec.exe_path });
        if (r && r.ok) H.showToast("Launched " + rec.name + "!");
      });
      var rcGh = $("gs-rc-github");
      if (rcGh && rec) rcGh.addEventListener("click", function () {
        invoke("open_external_url", { url: rec.github_url }).catch(function () {});
      });
      var optBtn = $("gs-opt-toggle");
      if (optBtn && prof) optBtn.addEventListener("click", function () {
        var cur = H.getGameCfg(g.path, g.sys);
        if (cur.omnisOptimized) {
          H.applyGameSettingPatch(g, {
            omnisOptimized: false,
            filter: "pixelated",
            shader: "none",
            scale: "fit",
            res3d: 1,
            widescreen: false,
            dsLayout: "stacked",
            runAhead: 0
          });
          H.showToast("Reverted to Vanilla defaults");
        } else {
          H.applyGameSettingPatch(g, {
            omnisOptimized: true,
            filter: prof.cfg.filter,
            shader: prof.cfg.shader,
            scale: prof.cfg.scale,
            res3d: prof.cfg.res3d,
            widescreen: prof.cfg.widescreen,
            dsLayout: prof.cfg.ds_layout,
            runAhead: prof.cfg.run_ahead,
            autoSave: prof.cfg.auto_save
          });
          H.showToast("Applied Omnis Optimized profile!");
        }
        onOpenGameSettings(g);
      });
    } catch (e) {}
  }

  /* ========================================================================
   * INIT & EVENT WIRING
   * ====================================================================== */
  function wireTranslatorOverlay() {
    var closeBtn = $("tr-close-btn");
    if (closeBtn) closeBtn.addEventListener("click", function () { closeTranslatorOverlay(true); });
    var rescanBtn = $("tr-rescan-btn");
    if (rescanBtn) rescanBtn.addEventListener("click", function () { triggerScreenTranslate(true); });
    var cfgBtn = $("tr-cfg-btn");
    if (cfgBtn) cfgBtn.addEventListener("click", function () { openTranslatorSettingsModal(); });
    var cropBtn = $("tr-crop-btn");
    if (cropBtn) cropBtn.addEventListener("click", function () {
      trCropMode = trCropMode === "bottom" ? "full" : "bottom";
      cropBtn.textContent = trCropMode === "bottom" ? "Box: Bottom" : "Box: Full";
      triggerScreenTranslate(true);
    });
    var langSel = $("tr-lang-sel");
    if (langSel) langSel.addEventListener("change", async function () {
      trConfig.source_lang = langSel.value;
      await invoke("translator_save_config", { cfg: trConfig }).catch(function () {});
      triggerScreenTranslate(true);
    });
    var playTrBtn = $("btn-translate-hud");
    if (playTrBtn) playTrBtn.addEventListener("click", function () { triggerScreenTranslate(false); });
  }

  window.OmnisV3 = {
    init: function (host) {
      H = host;
      wireTranslatorOverlay();
      startNetplayChatPoller();
      setTimeout(function () { autoCloudSync("pull"); }, 1800);
    },
    openHubModal: openHubModal,
    openNetplayModal: openNetplayModal,
    triggerScreenTranslate: triggerScreenTranslate,
    closeTranslatorOverlay: closeTranslatorOverlay,
    onOpenGameSettings: onOpenGameSettings,
    onGameStop: function () {
      closeTranslatorOverlay(false);
      autoCloudSync("push");
    },
    isTranslatorOpen: function () {
      var ov = $("tr-overlay");
      return !!(ov && !ov.hidden);
    }
  };
})();
