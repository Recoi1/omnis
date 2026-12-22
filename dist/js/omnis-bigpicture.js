/* Omnis Big Picture — Free Fullscreen Console / Handheld Dashboard (F1 / TV Button)
 * 100% Controller-First (Xbox / PlayStation / Switch / USB) + Keyboard navigation:
 *   D-Pad / Stick Left-Right : Browse cover carousel
 *   LB / RB                  : Switch system filter
 *   A / Cross / Enter        : Launch selected game directly into fullscreen
 *   X / Square               : Open Game Settings
 *   Y / Triangle             : Open Omnis Hub (Discover / Recomps / Migrate / Cloud)
 *   B / Circle / Esc / F1    : Exit Big Picture back to Desktop
 */
(function () {
  "use strict";

  var $ = function (id) { return document.getElementById(id); };
  var H = null;
  var open = false;
  var activeSys = "all";
  var selIdx = 0;
  var rafId = 0;
  var lastNavMs = 0;
  var prevBtns = {};

  function esc(s) {
    return String(s == null ? "" : s).replace(/[&<>"']/g, function (c) {
      return { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c];
    });
  }

  function filteredGames() {
    if (!H) return [];
    var all = H.getGames() || [];
    if (activeSys === "all") return all;
    if (activeSys === "fav") {
      return all.filter(function (g) { return !!H.getGameCfg(g.path, g.sys).favorite; });
    }
    return all.filter(function (g) { return g.sys === activeSys; });
  }

  function systemList() {
    var all = H ? (H.getGames() || []) : [];
    var set = {};
    all.forEach(function (g) { if (g.sys) set[g.sys] = true; });
    var list = ["all", "fav"].concat(Object.keys(set).sort());
    return list;
  }

  function render() {
    var shell = $("bp-shell");
    if (!shell || !open || !H) return;

    var sysTabs = systemList();
    if (sysTabs.indexOf(activeSys) < 0) activeSys = "all";

    var list = filteredGames();
    if (selIdx >= list.length) selIdx = Math.max(0, list.length - 1);
    if (selIdx < 0) selIdx = 0;

    var tabsEl = $("bp-sys-tabs");
    if (tabsEl) {
      tabsEl.innerHTML = sysTabs.map(function (s) {
        var lbl = s === "all" ? "ALL GAMES" : (s === "fav" ? "\u2605 FAVORITES" : s.toUpperCase());
        return '<button class="bp-tab' + (s === activeSys ? " active" : "") + '" data-bp-sys="' + esc(s) + '">' + esc(lbl) + '</button>';
      }).join("");
      tabsEl.querySelectorAll("[data-bp-sys]").forEach(function (b) {
        b.addEventListener("click", function () {
          activeSys = b.dataset.bpSys;
          selIdx = 0;
          render();
        });
      });
    }

    var track = $("bp-carousel");
    var bg = $("bp-backdrop");
    var titleEl = $("bp-focus-title");
    var metaEl = $("bp-focus-meta");
    var descEl = $("bp-focus-desc");

    if (!list.length) {
      if (bg) bg.style.backgroundImage = "url('assets/hero-crimson.jpg')";
      if (titleEl) titleEl.textContent = "Your Omnis Console Library is Empty";
      if (metaEl) metaEl.textContent = "Add a ROM folder, migrate from RetroArch/Dolphin, or install free Homebrew.";
      if (descEl) descEl.textContent = "";
      if (track) {
        track.innerHTML =
          '<div class="bp-empty">' +
            '<button class="btn-primary" id="bp-empty-hub">&#127918; Open Discover &amp; Homebrew</button>' +
            '<button class="btn-ghost" id="bp-empty-exit">Back to Desktop</button>' +
          '</div>';
        var hb = $("bp-empty-hub");
        if (hb) hb.addEventListener("click", function () { closeBP(); if (window.OmnisV3) window.OmnisV3.openHubModal("discover"); });
        var ex = $("bp-empty-exit");
        if (ex) ex.addEventListener("click", closeBP);
      }
      return;
    }

    var focused = list[selIdx];
    var cover = H.coverUrlFor(focused) || "assets/hero-crimson.jpg";
    var cfg = H.getGameCfg(focused.path, focused.sys);
    var meta = H.getMetaFor ? H.getMetaFor(focused.path) : null;
    if (bg) bg.style.backgroundImage = 'url("' + cover.replace(/"/g, '\\"') + '")';
    if (titleEl) titleEl.textContent = H.displayTitleFor(focused);
    if (metaEl) {
      var pt = H.formatPlaytime ? H.formatPlaytime(cfg.playtimeSec) : "";
      metaEl.textContent = focused.sys.toUpperCase() + (pt ? (" \u00B7 Played " + pt) : " \u00B7 Ready to Play") + " \u00B7 " + (selIdx + 1) + " / " + list.length;
    }
    if (descEl) descEl.textContent = (meta && meta.desc) ? meta.desc.slice(0, 220) : "";

    if (track) {
      track.innerHTML = list.map(function (g, i) {
        var img = H.coverUrlFor(g);
        var cls = "bp-card" + (i === selIdx ? " active" : "");
        return (
          '<div class="' + cls + '" data-bp-idx="' + i + '">' +
            '<div class="bp-card-art">' +
              (img ? ('<img src="' + esc(img) + '" alt="" loading="lazy">') : ('<div class="bp-no-art">' + esc(g.sys.toUpperCase()) + '</div>')) +
              '<span class="bp-sys-pill">' + esc(g.sys.toUpperCase()) + '</span>' +
            '</div>' +
            '<div class="bp-card-title">' + esc(H.displayTitleFor(g)) + '</div>' +
          '</div>'
        );
      }).join("");

      track.querySelectorAll("[data-bp-idx]").forEach(function (card) {
        card.addEventListener("click", function () {
          var i = Number(card.dataset.bpIdx);
          if (i === selIdx) launchSelected();
          else { selIdx = i; render(); }
        });
      });

      var activeEl = track.querySelector(".bp-card.active");
      if (activeEl && activeEl.scrollIntoView) {
        activeEl.scrollIntoView({ behavior: "smooth", block: "nearest", inline: "center" });
      }
    }
  }

  async function launchSelected() {
    var list = filteredGames();
    var g = list[selIdx];
    if (!g || !H) return;
    closeBP(true);
    await H.openGame(g);
    if (!document.fullscreenElement) {
      document.documentElement.requestFullscreen().catch(function () {});
    }
  }

  function stepSel(delta) {
    var list = filteredGames();
    if (!list.length) return;
    selIdx = (selIdx + delta + list.length) % list.length;
    render();
  }

  function stepSys(delta) {
    var tabs = systemList();
    var idx = tabs.indexOf(activeSys);
    activeSys = tabs[(idx + delta + tabs.length) % tabs.length];
    selIdx = 0;
    render();
  }

  function pollPad() {
    if (!open) return;
    rafId = requestAnimationFrame(pollPad);
    var now = performance.now();
    try {
      var pads = navigator.getGamepads ? navigator.getGamepads() : [];
      var p = null;
      for (var i = 0; i < pads.length; i++) { if (pads[i] && pads[i].connected) { p = pads[i]; break; } }
      if (!p) return;
      var ax = p.axes && p.axes.length ? p.axes[0] : 0;
      var left = (p.buttons[14] && p.buttons[14].pressed) || ax < -0.55;
      var right = (p.buttons[15] && p.buttons[15].pressed) || ax > 0.55;
      var lb = !!(p.buttons[4] && p.buttons[4].pressed);
      var rb = !!(p.buttons[5] && p.buttons[5].pressed);
      var a = !!(p.buttons[0] && p.buttons[0].pressed);
      var b = !!(p.buttons[1] && p.buttons[1].pressed);
      var x = !!(p.buttons[2] && p.buttons[2].pressed);
      var y = !!(p.buttons[3] && p.buttons[3].pressed);

      if ((left || right) && now - lastNavMs > 175) {
        lastNavMs = now;
        stepSel(right ? 1 : -1);
      }
      if (lb && !prevBtns.lb) stepSys(-1);
      if (rb && !prevBtns.rb) stepSys(1);
      if (a && !prevBtns.a) launchSelected();
      if (b && !prevBtns.b) closeBP();
      if (x && !prevBtns.x) {
        var list = filteredGames();
        if (list[selIdx]) { closeBP(); H.openGameSettings(list[selIdx]); }
      }
      if (y && !prevBtns.y) {
        closeBP();
        if (window.OmnisV3) window.OmnisV3.openHubModal("discover");
      }
      prevBtns = { lb: lb, rb: rb, a: a, b: b, x: x, y: y };
    } catch (e) {}
  }

  function openBP() {
    if (open || !H) return;
    open = true;
    prevBtns = {};
    var shell = $("bp-shell");
    if (shell) shell.hidden = false;
    if (!document.fullscreenElement) {
      document.documentElement.requestFullscreen().catch(function () {});
    }
    render();
    pollPad();
  }

  function closeBP(keepFullscreen) {
    if (!open) return;
    open = false;
    if (rafId) { cancelAnimationFrame(rafId); rafId = 0; }
    var shell = $("bp-shell");
    if (shell) shell.hidden = true;
    if (!keepFullscreen && document.fullscreenElement) {
      document.exitFullscreen().catch(function () {});
    }
  }

  function onKeyDown(e) {
    if (e.key === "F1") {
      e.preventDefault();
      if (open) closeBP();
      else if ($("play") && $("play").hidden) openBP();
      return;
    }
    if (!open) return;
    if (e.key === "Escape" || e.key === "Backspace") { e.preventDefault(); closeBP(); }
    else if (e.key === "ArrowRight") { e.preventDefault(); stepSel(1); }
    else if (e.key === "ArrowLeft") { e.preventDefault(); stepSel(-1); }
    else if (e.key === "Enter" || e.key === " ") { e.preventDefault(); launchSelected(); }
    else if (e.key === "[") { e.preventDefault(); stepSys(-1); }
    else if (e.key === "]") { e.preventDefault(); stepSys(1); }
  }

  window.OmnisBigPicture = {
    init: function (host) {
      H = host;
      document.addEventListener("keydown", onKeyDown);
      var playBtn = $("bp-btn-play");
      if (playBtn) playBtn.addEventListener("click", launchSelected);
      var setBtn = $("bp-btn-settings");
      if (setBtn) setBtn.addEventListener("click", function () {
        var list = filteredGames();
        if (list[selIdx]) { closeBP(); H.openGameSettings(list[selIdx]); }
      });
      var hubBtn = $("bp-btn-hub");
      if (hubBtn) hubBtn.addEventListener("click", function () {
        closeBP();
        if (window.OmnisV3) window.OmnisV3.openHubModal("discover");
      });
      var exitBtn = $("bp-btn-exit");
      if (exitBtn) exitBtn.addEventListener("click", function () { closeBP(); });
    },
    open: openBP,
    close: closeBP,
    isOpen: function () { return open; }
  };
})();
