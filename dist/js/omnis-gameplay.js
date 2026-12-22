/* Omnis Gameplay Lab Engine:
 *   #10 Copilot / Split-Controller Mode + L3+R3 Radial Quick-Wheel
 *   #11 Deterministic Input Replay & Ghost Racing (.omnis-ghost)
 *   #12 1-Click Modern Control Presets (N64 Twin-Stick FPS, 6-Btn Fight Pad, Mouse Light-Gun)
 *   #14 Console Bezels & Live Dynamic Ambient Glow
 *   #15 Boss Practice Loop Mode (Checkpoint + Attempt Counter + Slow-Mo 0.25x/0.5x + Frame-Step)
 *   #17 Wake-on-Controller Big Picture & Quick-Resume Deck
 */
(function () {
  "use strict";

  var $ = function (id) { return document.getElementById(id); };
  var H = null;

  var copilotMode = "off"; // "off" | "merge" | "split" (P1=move, P2=buttons)
  var lastButtons = 0;
  var twitchInputQueue = []; // [{bit, framesLeft}]

  // Ghost Recording / Playback / Racing
  var ghostRec = { active: false, runs: [], totalFrames: 0, startMs: 0, splits: [] };
  var ghostPlay = { active: false, raceOnly: false, ghost: null, runIdx: 0, frameInRun: 0, frameTotal: 0, startMs: 0 };

  // Boss Practice Loop
  var practice = { active: false, attempts: 0, clears: 0, bestMs: 0, startMs: 0, autoRetryAddr: null };

  // Bezel & Dynamic Ambient Glow
  var ambientTimer = 0;
  var ambCanvas = null;

  // Radial Quick-Wheel (L3+R3)
  var radialOpen = false;
  var radialHoldLatch = false;
  var wakeLatch = false;

  var BIT = { up: 0, down: 1, left: 2, right: 3, a: 4, b: 5, x: 6, y: 7, l: 8, r: 9, l2: 10, r2: 11, start: 12, select: 13 };

  function invoke(cmd, args) {
    if (typeof window.__TAURI__ === "undefined" || !window.__TAURI__.core) return Promise.reject();
    return window.__TAURI__.core.invoke(cmd, args || {});
  }

  /* ---------- Input Pipeline Filter (Copilot + Twitch Plays + Ghost Rec/Replay) ---------- */
  function filterInput(inp) {
    var out = Object.assign({}, inp);

    // 1. Copilot / Split-Controller (combines Gamepad #2 into Player 1!)
    if (copilotMode !== "off" && navigator.getGamepads) {
      var pads = Array.from(navigator.getGamepads() || []).filter(function (p) { return p && p.connected; });
      if (pads.length >= 2) {
        var p2 = pads[1];
        var p2Move = 0, p2Btns = 0;
        if (p2.buttons[12] && p2.buttons[12].pressed) p2Move |= (1 << 0);
        if (p2.buttons[13] && p2.buttons[13].pressed) p2Move |= (1 << 1);
        if (p2.buttons[14] && p2.buttons[14].pressed) p2Move |= (1 << 2);
        if (p2.buttons[15] && p2.buttons[15].pressed) p2Move |= (1 << 3);
        if (p2.buttons[0] && p2.buttons[0].pressed) p2Btns |= (1 << 4);
        if (p2.buttons[1] && p2.buttons[1].pressed) p2Btns |= (1 << 5);
        if (p2.buttons[2] && p2.buttons[2].pressed) p2Btns |= (1 << 6);
        if (p2.buttons[3] && p2.buttons[3].pressed) p2Btns |= (1 << 7);
        if (p2.buttons[4] && p2.buttons[4].pressed) p2Btns |= (1 << 8);
        if (p2.buttons[5] && p2.buttons[5].pressed) p2Btns |= (1 << 9);
        if (p2.buttons[9] && p2.buttons[9].pressed) p2Btns |= (1 << 12);
        if (copilotMode === "merge") {
          out.buttons = (out.buttons | p2Move | p2Btns) >>> 0;
        } else if (copilotMode === "split") {
          // P1 controls D-Pad/Stick movement; P2 controls Face/Shoulder buttons!
          out.buttons = ((out.buttons & 0x0F) | p2Btns) >>> 0;
        }
      }
    }

    // 2. Twitch Chat Plays injected inputs
    if (twitchInputQueue.length) {
      var cur = twitchInputQueue[0];
      out.buttons = (out.buttons | (1 << cur.bit)) >>> 0;
      cur.framesLeft--;
      if (cur.framesLeft <= 0) twitchInputQueue.shift();
    }

    // 3. Deterministic Ghost Playback (overrides inputs during replay mode)
    if (ghostPlay.active && !ghostPlay.raceOnly && ghostPlay.ghost) {
      var runs = ghostPlay.ghost.runs || [];
      if (ghostPlay.runIdx < runs.length) {
        var r = runs[ghostPlay.runIdx];
        out.buttons = r.buttons >>> 0;
        out.lx = r.lx || 0;
        out.ly = r.ly || 0;
        ghostPlay.frameInRun++;
        ghostPlay.frameTotal++;
        if (ghostPlay.frameInRun >= r.frames) {
          ghostPlay.runIdx++;
          ghostPlay.frameInRun = 0;
        }
      } else {
        ghostPlay.active = false;
        if (H) H.showToast("Ghost Replay finished!");
      }
    } else if (ghostPlay.active && ghostPlay.raceOnly && ghostPlay.ghost) {
      ghostPlay.frameTotal++;
      updateGhostRaceHud();
    }

    // 4. Ghost Input Recorder (RLE compressed!)
    if (ghostRec.active) {
      ghostRec.totalFrames++;
      var last = ghostRec.runs.length ? ghostRec.runs[ghostRec.runs.length - 1] : null;
      if (last && last.buttons === out.buttons && last.lx === out.lx && last.ly === out.ly) {
        last.frames++;
      } else {
        ghostRec.runs.push({ buttons: out.buttons >>> 0, lx: out.lx || 0, ly: out.ly || 0, frames: 1 });
      }
    }

    lastButtons = out.buttons >>> 0;
    return out;
  }

  function updateGhostRaceHud() {
    var el = $("ghost-race-hud");
    if (!el) return;
    if (!ghostPlay.active) { el.hidden = true; return; }
    el.hidden = false;
    var elapsed = Date.now() - ghostPlay.startMs;
    var target = (ghostPlay.ghost && ghostPlay.ghost.total_ms) || 0;
    var diff = elapsed - target;
    var pct = target > 0 ? Math.min(100, Math.round((elapsed / target) * 100)) : 0;
    el.innerHTML =
      '<strong>' + (ghostPlay.raceOnly ? "GHOST RACE" : "GHOST REPLAY") + ':</strong> ' +
      (ghostPlay.ghost ? ghostPlay.ghost.title : "") +
      ' \u00B7 ' + (elapsed / 1000).toFixed(2) + 's' +
      (target > 0 ? (' / ' + (target / 1000).toFixed(2) + 's (' + pct + '%)') : '') +
      (diff > 0 && target > 0 ? ' <span style="color:#ff6b86;">+' + (diff / 1000).toFixed(2) + 's</span>' : '');
  }

  /* ---------- #14 Console Bezels & Live Dynamic Ambient Glow ---------- */
  function applyBezel(mode, sys) {
    var vp = $("play-viewport");
    var bz = $("crt-bezel");
    if (!vp || !bz) return;
    bz.classList.remove("bz-dmg", "bz-gbc", "bz-gba", "bz-crt", "bz-nds");
    if (ambientTimer) { clearInterval(ambientTimer); ambientTimer = 0; }
    vp.style.removeProperty("--amb-color");
    vp.classList.remove("ambient-on");

    if (!mode || mode === "none") return;
    if (mode === "ambient") {
      vp.classList.add("ambient-on");
      if (!ambCanvas) { ambCanvas = document.createElement("canvas"); ambCanvas.width = 8; ambCanvas.height = 8; }
      ambientTimer = setInterval(function () {
        var src = $("emu-screen");
        if (!src || !src.width || ($("play") && $("play").hidden)) return;
        try {
          var ctx = ambCanvas.getContext("2d");
          ctx.drawImage(src, 0, 0, 8, 8);
          var d = ctx.getImageData(0, 0, 8, 8).data;
          var r = 0, g = 0, b = 0, n = d.length / 4;
          for (var i = 0; i < d.length; i += 4) { r += d[i]; g += d[i + 1]; b += d[i + 2]; }
          vp.style.setProperty("--amb-color", "rgba(" + Math.round(r / n) + "," + Math.round(g / n) + "," + Math.round(b / n) + ",0.42)");
        } catch (e) {}
      }, 180);
      return;
    }
    var m = mode === "auto"
      ? (sys === "gb" ? "dmg" : sys === "gbc" ? "gbc" : sys === "gba" ? "gba" : (sys === "nds" || sys === "3ds") ? "nds" : "crt")
      : mode;
    bz.classList.add("bz-" + m);
  }

  /* ---------- #15 Boss Practice Loop Mode + Slow-Mo + Frame-Step ---------- */
  function updatePracticeHud() {
    var el = $("practice-hud");
    if (!el) return;
    el.hidden = !practice.active;
    if (!practice.active) return;
    var rate = practice.attempts > 0 ? Math.round((practice.clears / practice.attempts) * 100) : 0;
    var best = practice.bestMs > 0 ? ((practice.bestMs / 1000).toFixed(2) + "s") : "\u2014";
    $("pr-stats").textContent = "Attempts: " + practice.attempts + " \u00B7 Clears: " + practice.clears + " (" + rate + "%) \u00B7 Best: " + best;
  }

  async function practiceSetCheckpoint() {
    var g = H && H.getActiveGame();
    var drv = H && H.getActiveDriver();
    if (!g || !drv || !drv.saveState) { H && H.showToast("Launch a core supporting save states first"); return; }
    await drv.saveState(g.path, 6);
    practice.active = true;
    practice.attempts = 1;
    practice.clears = 0;
    practice.bestMs = 0;
    practice.startMs = Date.now();
    updatePracticeHud();
    H.showToast("Boss Practice Checkpoint armed! Press R or Retry to loop.");
  }

  async function practiceRetry() {
    var g = H && H.getActiveGame();
    var drv = H && H.getActiveDriver();
    if (!practice.active || !g || !drv || !drv.loadState) return;
    await drv.loadState(g.path, 6);
    practice.attempts++;
    practice.startMs = Date.now();
    updatePracticeHud();
  }

  function practiceMarkClear() {
    if (!practice.active) return;
    var dt = Date.now() - practice.startMs;
    practice.clears++;
    if (practice.bestMs === 0 || dt < practice.bestMs) practice.bestMs = dt;
    updatePracticeHud();
    H && H.showToast("CLEAR! " + (dt / 1000).toFixed(2) + "s (Best: " + (practice.bestMs / 1000).toFixed(2) + "s)");
  }

  /* ---------- #12 1-Click Modern Control Presets ---------- */
  function applyControlPreset(g, presetId) {
    if (!g || !H) return;
    if (presetId === "n64_twinstick") {
      H.applyGameSettingPatch(g, {
        binds: {
          cUp: "KeyW", cDown: "KeyS", cLeft: "KeyA", cRight: "KeyD",
          up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
          a: "Space", b: "KeyE", l2: "MouseLeft", r: "ShiftLeft", start: "Enter"
        }
      });
      H.showToast("Applied Modern N64 Twin-Stick FPS preset (WASD move, Arrows aim)!");
    } else if (presetId === "fight_6btn") {
      H.applyGameSettingPatch(g, {
        binds: {
          up: "KeyW", down: "KeyS", left: "KeyA", right: "KeyD",
          a: "KeyU", b: "KeyI", x: "KeyO", y: "KeyJ", l: "KeyK", r: "KeyL",
          start: "Enter", select: "ShiftRight"
        }
      });
      H.showToast("Applied 6-Button Arcade Fight Pad preset (WASD + UIO/JKL)!");
    } else if (presetId === "one_hand_rpg") {
      H.applyGameSettingPatch(g, {
        binds: {
          up: "KeyW", down: "KeyS", left: "KeyA", right: "KeyD",
          a: "Space", b: "KeyF", x: "KeyE", y: "KeyQ", start: "Enter", select: "Tab"
        }
      });
      H.showToast("Applied One-Handed RPG preset (WASD + Space/F)!");
    }
  }

  /* ---------- #10 L3+R3 Radial Quick-Wheel & #17 Wake-on-Controller ---------- */
  function setRadialOpen(on) {
    radialOpen = !!on;
    var el = $("radial-wheel");
    if (el) el.hidden = !radialOpen;
  }

  function pollGlobalControllerCombos() {
    requestAnimationFrame(pollGlobalControllerCombos);
    if (!navigator.getGamepads) return;
    var pads = navigator.getGamepads();
    var p = null;
    for (var i = 0; i < pads.length; i++) { if (pads[i] && pads[i].connected) { p = pads[i]; break; } }
    if (!p) return;

    var inPlay = !!($("play") && !$("play").hidden);
    var l3 = !!(p.buttons[10] && p.buttons[10].pressed);
    var r3 = !!(p.buttons[11] && p.buttons[11].pressed);
    var guide = !!(p.buttons[16] && p.buttons[16].pressed);
    var startSelect = !!(p.buttons[8] && p.buttons[8].pressed && p.buttons[9] && p.buttons[9].pressed);

    // #10 In-Game Radial Quick-Wheel on L3 + R3
    if (inPlay) {
      if (l3 && r3 && !radialHoldLatch) {
        radialHoldLatch = true;
        setRadialOpen(!radialOpen);
      } else if (!l3 && !r3) {
        radialHoldLatch = false;
      }
    } else {
      // #17 Wake-on-Controller into Big Picture Console OS on Guide or Start+Select!
      if ((guide || startSelect) && !wakeLatch) {
        wakeLatch = true;
        if (window.OmnisBigPicture && !window.OmnisBigPicture.isOpen()) {
          window.OmnisBigPicture.open();
        }
      } else if (!guide && !startSelect) {
        wakeLatch = false;
      }
    }
  }

  /* ---------- Gameplay Lab Modal (Copilot, Ghost Racing, Practice Loop, Audio Studio) ---------- */
  function openGameplayLabModal() {
    if (!H) return;
    var au = window.OmnisAudio ? window.OmnisAudio.getState() : { preset: "flat", bands: [0, 0, 0, 0, 0], reverb: 0, recording: false };
    var g = H.getActiveGame();

    H.openModal(
      "GAMEPLAY LAB — AUDIO STUDIO, COPILOT, PRACTICE & GHOST RACING",
      '<div class="cm-tabs">' +
        '<button class="cm-tab active" data-gl-tab="audio">&#127925; Audio Studio</button>' +
        '<button class="cm-tab" data-gl-tab="practice">&#127919; Boss Practice</button>' +
        '<button class="cm-tab" data-gl-tab="ghost">&#128123; Ghost Racing</button>' +
        '<button class="cm-tab" data-gl-tab="copilot">&#127918; Copilot &amp; Controls</button>' +
      '</div>' +
      '<div id="gl-body" style="margin-top:12px;"></div>'
    );

    function renderTab(tab) {
      document.querySelectorAll("[data-gl-tab]").forEach(function (b) { b.classList.toggle("active", b.dataset.glTab === tab); });
      var body = $("gl-body");
      if (!body) return;

      if (tab === "audio") {
        au = window.OmnisAudio ? window.OmnisAudio.getState() : au;
        var presetOpts = Object.keys(window.OmnisAudio ? window.OmnisAudio.PRESETS : { flat: { label: "Flat" } }).map(function (k) {
          return '<option value="' + k + '"' + (au.preset === k ? " selected" : "") + '>' + window.OmnisAudio.PRESETS[k].label + '</option>';
        }).join("");
        body.innerHTML =
          '<div class="setting-row">' +
            '<div><div class="s-label">Mastering Preset</div><div class="s-help">Real-time WebAudio EQ &amp; spatial warmth applied live to every core.</div></div>' +
            '<select id="au-preset" class="s-select">' + presetOpts + '</select>' +
          '</div>' +
          '<div class="eq-grid">' +
            ["80Hz","250Hz","1kHz","4kHz","10kHz"].map(function (lbl, i) {
              return '<div class="eq-band"><span>' + lbl + '</span><input type="range" class="s-range" data-eq="' + i + '" min="-12" max="12" value="' + (au.bands[i] || 0) + '"><strong id="eq-v-' + i + '">' + (au.bands[i] || 0) + 'dB</strong></div>';
            }).join("") +
          '</div>' +
          '<div class="setting-row" style="margin-top:8px;">' +
            '<div><div class="s-label">Spatial Hall Reverb <strong id="au-rev-v">' + Math.round((au.reverb || 0) * 100) + '%</strong></div></div>' +
            '<input type="range" id="au-rev" class="s-range" min="0" max="60" value="' + Math.round((au.reverb || 0) * 100) + '">' +
          '</div>' +
          '<div class="s-actions" style="margin-top:12px;">' +
            '<button class="btn-primary btn-sm" id="au-ost-rec">' + (au.recording ? "\u23F9 Stop & Save OST Track" : "\u23FA Record OST Soundtrack (.webm)") + '</button>' +
          '</div>';

        $("au-preset").addEventListener("change", function () {
          window.OmnisAudio.setPreset($("au-preset").value);
          renderTab("audio");
        });
        body.querySelectorAll("[data-eq]").forEach(function (sl) {
          sl.addEventListener("input", function () {
            var i = Number(sl.dataset.eq);
            window.OmnisAudio.setBand(i, Number(sl.value));
            $("eq-v-" + i).textContent = sl.value + "dB";
          });
        });
        $("au-rev").addEventListener("input", function () {
          var v = Number($("au-rev").value);
          window.OmnisAudio.setReverb(v / 100);
          $("au-rev-v").textContent = v + "%";
        });
        $("au-ost-rec").addEventListener("click", function () {
          var on = window.OmnisAudio.toggleOstRecord(g ? H.displayTitleFor(g) : "OmnisOST", function (res) {
            if (res && res.ok) H.showToast("Saved OST track to Documents\\Omnis\\soundtracks\\!");
            else H.showToast((res && res.error) || "OST recording failed");
          });
          H.showToast(on ? "Recording game soundtrack…" : "Saving OST track…");
          renderTab("audio");
        });
      } else if (tab === "practice") {
        body.innerHTML =
          '<div class="s-help" style="margin-bottom:10px;">Set a Boss / Room Checkpoint, track attempts &amp; best clear times, or step frame-by-frame in slow-motion!</div>' +
          '<div style="display:flex;gap:8px;flex-wrap:wrap;margin-bottom:12px;">' +
            '<button class="btn-primary btn-sm" id="pr-set">&#128204; Set Checkpoint Here</button>' +
            '<button class="btn-ghost btn-sm" id="pr-retry">&#8634; Instant Retry</button>' +
            '<button class="btn-ghost btn-sm" id="pr-clear">&#10003; Mark Clear</button>' +
            '<button class="btn-ghost btn-sm" id="pr-step">&#9197; Step 1 Frame (.)</button>' +
          '</div>' +
          '<div class="setting-row">' +
            '<div><div class="s-label">Practice Slow-Motion Speed</div><div class="s-help">Drop to 0.25x or 0.5x to learn frame-tight boss patterns.</div></div>' +
            '<div style="display:flex;gap:6px;">' +
              '<button class="btn-ghost btn-sm" data-spd="0.25">0.25x</button>' +
              '<button class="btn-ghost btn-sm" data-spd="0.5">0.5x</button>' +
              '<button class="btn-primary btn-sm" data-spd="1">1.0x</button>' +
            '</div>' +
          '</div>';
        $("pr-set").addEventListener("click", function () { practiceSetCheckpoint(); H.closeModal(); });
        $("pr-retry").addEventListener("click", function () { practiceRetry(); H.closeModal(); });
        $("pr-clear").addEventListener("click", practiceMarkClear);
        $("pr-step").addEventListener("click", function () {
          var drv = H.getActiveDriver();
          if (drv && drv.stepOneFrame) { drv.stepOneFrame(); H.showToast("Stepped +1 frame"); }
        });
        body.querySelectorAll("[data-spd]").forEach(function (b) {
          b.addEventListener("click", function () {
            var drv = H.getActiveDriver();
            if (drv && drv.setSpeed) { drv.setSpeed(Number(b.dataset.spd)); H.showToast("Speed set to " + b.dataset.spd + "x"); }
          });
        });
      } else if (tab === "ghost") {
        body.innerHTML =
          '<div class="s-help" style="margin-bottom:10px;">Record compact ~2-10 KB frame-accurate input replays (<code>.omnis-ghost</code>) to play back deterministically or race a friend\'s Ghost!</div>' +
          '<div style="display:flex;gap:8px;flex-wrap:wrap;">' +
            '<button class="btn-primary btn-sm" id="gh-rec">' + (ghostRec.active ? "\u23F9 Stop & Save .omnis-ghost" : "\u23FA Record Input Ghost") + '</button>' +
            '<button class="btn-ghost btn-sm" id="gh-play">&#9654; Play Back Ghost</button>' +
            '<button class="btn-ghost btn-sm" id="gh-race">&#127937; Race Ghost (Timer Delta)</button>' +
            (ghostPlay.active ? '<button class="btn-ghost btn-sm" id="gh-stop">Stop Ghost</button>' : '') +
          '</div>';
        $("gh-rec").addEventListener("click", async function () {
          if (ghostRec.active) {
            ghostRec.active = false;
            var res = await invoke("ghost_save", {
              ghost: {
                version: 1,
                title: (g ? H.displayTitleFor(g) : "Run") + " Ghost",
                author: localStorage.getItem("omnis.gamerTag") || "Player",
                game_name: g ? H.displayTitleFor(g) : "",
                sys: g ? g.sys : "",
                total_frames: ghostRec.totalFrames,
                total_ms: Date.now() - ghostRec.startMs,
                splits_ms: ghostRec.splits,
                runs: ghostRec.runs
              }
            });
            if (res && res.ok) H.showToast("Saved .omnis-ghost (" + res.bytes + " bytes)!");
          } else {
            ghostRec = { active: true, runs: [], totalFrames: 0, startMs: Date.now(), splits: [] };
            H.showToast("Recording exact frame inputs…");
          }
          H.closeModal();
        });
        $("gh-play").addEventListener("click", async function () {
          var r = await invoke("ghost_load");
          if (r && r.ok && r.ghost) {
            ghostPlay = { active: true, raceOnly: false, ghost: r.ghost, runIdx: 0, frameInRun: 0, frameTotal: 0, startMs: Date.now() };
            H.showToast("Playing deterministic Ghost: " + r.ghost.title);
            H.closeModal();
          }
        });
        $("gh-race").addEventListener("click", async function () {
          var r = await invoke("ghost_load");
          if (r && r.ok && r.ghost) {
            ghostPlay = { active: true, raceOnly: true, ghost: r.ghost, runIdx: 0, frameInRun: 0, frameTotal: 0, startMs: Date.now() };
            updateGhostRaceHud();
            H.showToast("Racing Ghost: " + r.ghost.title + "!");
            H.closeModal();
          }
        });
        var stp = $("gh-stop");
        if (stp) stp.addEventListener("click", function () { ghostPlay.active = false; updateGhostRaceHud(); renderTab("ghost"); });
      } else {
        body.innerHTML =
          '<div class="setting-row">' +
            '<div><div class="s-label">Copilot / Split-Controller Mode (2 Pads, 1 Character)</div><div class="s-help">Plug in 2 controllers to play any single-player game together!</div></div>' +
            '<select id="cp-mode" class="s-select">' +
              '<option value="off"' + (copilotMode === "off" ? " selected" : "") + '>Off (Standard)</option>' +
              '<option value="merge"' + (copilotMode === "merge" ? " selected" : "") + '>Full Copilot (Both Control P1)</option>' +
              '<option value="split"' + (copilotMode === "split" ? " selected" : "") + '>Split-Roles (P1 Move · P2 Buttons)</option>' +
            '</select>' +
          '</div>' +
          '<div class="setting-row">' +
            '<div><div class="s-label">1-Click Modern Control Presets</div><div class="s-help">Instantly remap this game for Twin-Stick FPS, 6-Button Fighters, or One-Handed RPGs.</div></div>' +
            '<div style="display:flex;gap:6px;flex-wrap:wrap;">' +
              '<button class="btn-ghost btn-sm" id="cp-p-n64">N64 Twin-Stick</button>' +
              '<button class="btn-ghost btn-sm" id="cp-p-fight">6-Btn Fighter</button>' +
              '<button class="btn-ghost btn-sm" id="cp-p-rpg">One-Hand RPG</button>' +
            '</div>' +
          '</div>' +
          '<div class="s-help" style="margin-top:10px;">Tip: Hold <strong>L3 + R3</strong> on any controller mid-game to pop open the Radial Quick-Wheel, or press <strong>Guide / Start+Select</strong> in the library to wake <strong>Big Picture Console OS</strong>!</div>';
        $("cp-mode").addEventListener("change", function () {
          copilotMode = $("cp-mode").value;
          H.showToast("Copilot mode: " + copilotMode);
        });
        $("cp-p-n64").addEventListener("click", function () { if (g) applyControlPreset(g, "n64_twinstick"); });
        $("cp-p-fight").addEventListener("click", function () { if (g) applyControlPreset(g, "fight_6btn"); });
        $("cp-p-rpg").addEventListener("click", function () { if (g) applyControlPreset(g, "one_hand_rpg"); });
      }
    }

    document.querySelectorAll("[data-gl-tab]").forEach(function (b) {
      b.addEventListener("click", function () { renderTab(b.dataset.glTab); });
    });
    renderTab("audio");
  }

  window.OmnisGameplay = {
    init: function (host) {
      H = host;
      pollGlobalControllerCombos();
      document.addEventListener("keydown", function (e) {
        if ($("play") && !$("play").hidden && e.key === "." && !(document.activeElement && document.activeElement.tagName === "INPUT")) {
          var drv = H.getActiveDriver();
          if (drv && drv.stepOneFrame) { e.preventDefault(); drv.stepOneFrame(); }
        }
      });
      // Wire Radial Quick-Wheel actions
      var rw = $("radial-wheel");
      if (rw) {
        rw.querySelectorAll("[data-rw]").forEach(function (b) {
          b.addEventListener("click", function () {
            var a = b.dataset.rw;
            setRadialOpen(false);
            if (a === "save" && $("btn-state-save")) $("btn-state-save").click();
            else if (a === "load" && $("btn-state-load")) $("btn-state-load").click();
            else if (a === "rewind" && $("btn-rewind")) $("btn-rewind").click();
            else if (a === "ff" && $("btn-ff")) $("btn-ff").click();
            else if (a === "translate" && window.OmnisV3) window.OmnisV3.triggerScreenTranslate(false);
            else if (a === "shot" && $("btn-shot")) $("btn-shot").click();
          });
        });
      }
      var prRetry = $("pr-hud-retry"), prClear = $("pr-hud-clear"), prStop = $("pr-hud-stop");
      if (prRetry) prRetry.addEventListener("click", practiceRetry);
      if (prClear) prClear.addEventListener("click", practiceMarkClear);
      if (prStop) prStop.addEventListener("click", function () { practice.active = false; updatePracticeHud(); });
    },
    filterInput: filterInput,
    getLastButtons: function () { return lastButtons; },
    enqueueTwitchInput: function (cmdName) {
      if (cmdName in BIT) twitchInputQueue.push({ bit: BIT[cmdName], framesLeft: 10 });
    },
    applyBezel: applyBezel,
    openGameplayLabModal: openGameplayLabModal,
    applyControlPreset: applyControlPreset,
    onGameStop: function () {
      setRadialOpen(false);
      applyBezel("none", "");
      practice.active = false;
      updatePracticeHud();
      ghostRec.active = false;
      ghostPlay.active = false;
      updateGhostRaceHud();
    }
  };
})();
