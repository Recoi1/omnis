/* Omnis — RetroAchievements Frontend Controller (backed by official MIT rcheevos).
 * Handles token-based login, Hardcore/Encore options, game identification, live Rich Presence,
 * animated unlock toasts with chime, and the in-game Achievements Drawer.
 */
(function () {
  "use strict";

  var LS_RA = "omnis.ra.v1";
  var TAURI = typeof window.__TAURI__ !== "undefined" && window.__TAURI__.core;
  var $ = function (id) { return document.getElementById(id); };

  function esc(s) {
    return String(s || "").replace(/[&<>"']/g, function (c) {
      return ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c];
    });
  }

  function invoke(cmd, args) {
    if (!TAURI) return Promise.resolve({ ok: false, error: "Desktop app required" });
    return window.__TAURI__.core.invoke(cmd, args || {});
  }

  var saved = { username: "", token: "", hardcore: false, encore: false };
  try {
    var raw = JSON.parse(localStorage.getItem(LS_RA) || "{}");
    if (raw && typeof raw === "object") {
      saved.username = raw.username || "";
      saved.token = raw.token || "";
      saved.hardcore = !!raw.hardcore;
      saved.encore = !!raw.encore;
    }
  } catch (e) {}

  function persist() {
    try { localStorage.setItem(LS_RA, JSON.stringify(saved)); } catch (e) {}
  }

  var S = {
    loggedIn: false,
    username: "",
    displayName: "",
    score: 0,
    scoreCasual: 0,
    avatarUrl: "",
    gameLoaded: false,
    gameId: 0,
    gameTitle: "",
    gameHash: "",
    gameBadge: "",
    numAch: 0,
    numUnlocked: 0,
    ptsAvail: 0,
    ptsUnlocked: 0,
    richPresence: "",
    inGame: false,
    drawerOpen: false,
    drawerFilter: "all",
    pollTimer: 0,
    audioCtx: null
  };

  function playChime(isMastered) {
    try {
      var AC = window.AudioContext || window.webkitAudioContext;
      if (!AC) return;
      if (!S.audioCtx) S.audioCtx = new AC();
      if (S.audioCtx.state === "suspended") S.audioCtx.resume();
      var ctx = S.audioCtx;
      var notes = isMastered ? [523.25, 659.25, 783.99, 1046.5, 1318.5] : [587.33, 880.0, 1174.66];
      var t0 = ctx.currentTime + 0.02;
      notes.forEach(function (freq, idx) {
        var osc = ctx.createOscillator();
        var g = ctx.createGain();
        osc.type = "triangle";
        osc.frequency.value = freq;
        g.gain.setValueAtTime(0.0001, t0 + idx * 0.085);
        g.gain.exponentialRampToValueAtTime(0.14, t0 + idx * 0.085 + 0.02);
        g.gain.exponentialRampToValueAtTime(0.0001, t0 + idx * 0.085 + 0.42);
        osc.connect(g);
        g.connect(ctx.destination);
        osc.start(t0 + idx * 0.085);
        osc.stop(t0 + idx * 0.085 + 0.45);
      });
    } catch (e) {}
  }

  function showToast(opts) {
    var stack = $("ra-toast-stack");
    if (!stack) return;
    var el = document.createElement("div");
    el.className = "ra-toast" + (opts.kind ? (" ra-toast-" + opts.kind) : "");
    var img = opts.badgeUrl
      ? '<img class="ra-toast-badge" src="' + esc(opts.badgeUrl) + '" alt="">'
      : '<div class="ra-toast-badge ra-toast-ph">&#127942;</div>';
    var pts = opts.points ? ('<span class="ra-pts">+' + opts.points + ' pts</span>') : "";
    el.innerHTML =
      img +
      '<div class="ra-toast-body">' +
        '<div class="ra-toast-kicker">' + esc(opts.kicker || "RETROACHIEVEMENTS") + pts + '</div>' +
        '<div class="ra-toast-title">' + esc(opts.title || "") + '</div>' +
        (opts.desc ? '<div class="ra-toast-desc">' + esc(opts.desc) + '</div>' : "") +
      '</div>';
    stack.appendChild(el);
    requestAnimationFrame(function () { el.classList.add("show"); });
    var dur = opts.duration || 5200;
    setTimeout(function () {
      el.classList.remove("show");
      setTimeout(function () { if (el.parentNode) el.parentNode.removeChild(el); }, 320);
    }, dur);
  }

  function updateBars() {
    var hdr = $("btn-ra-header");
    if (hdr) {
      if (!S.loggedIn) {
        hdr.textContent = "\uD83C\uDFC6 Sign In";
        hdr.classList.remove("ra-active");
      } else if (S.inGame && S.gameLoaded) {
        hdr.textContent = "\uD83C\uDFC6 " + S.numUnlocked + "/" + S.numAch;
        hdr.classList.add("ra-active");
      } else {
        hdr.textContent = "\uD83C\uDFC6 " + (S.displayName || S.username);
        hdr.classList.add("ra-active");
      }
    }
    var btn = $("btn-ra-drawer");
    if (btn) {
      if (!S.loggedIn) {
        btn.textContent = "\uD83C\uDFC6";
        btn.title = "Sign in to RetroAchievements";
        btn.classList.remove("active-toggle");
      } else if (S.gameLoaded) {
        btn.textContent = "\uD83C\uDFC6 " + S.numUnlocked + "/" + S.numAch;
        btn.title = "View Achievements";
        btn.classList.toggle("active-toggle", saved.hardcore);
      } else {
        btn.textContent = "\uD83C\uDFC6";
        btn.title = "RetroAchievements";
        btn.classList.remove("active-toggle");
      }
    }
  }

  function renderAccountModal() {
    var form = $("ra-login-form");
    var prof = $("ra-profile-view");
    var err = $("ra-login-err");
    if (!form || !prof) return;
    if (err) err.textContent = "";

    form.hidden = S.loggedIn;
    prof.hidden = !S.loggedIn;

    if (!S.loggedIn) {
      $("ra-user-input").value = saved.username || "";
      $("ra-pass-input").value = "";
    } else {
      $("ra-prof-avatar").src = S.avatarUrl || "assets/icon-crimson.jpg";
      $("ra-prof-name").textContent = S.displayName || S.username;
      $("ra-prof-score").textContent = S.score.toLocaleString() + " Hardcore pts" + (S.scoreCasual ? (" \u00B7 " + S.scoreCasual.toLocaleString() + " Softcore") : "");
      var hcBox = $("ra-opt-hardcore");
      if (hcBox) hcBox.checked = !!saved.hardcore;
    }
  }

  async function renderDrawer() {
    var drawer = $("ra-drawer");
    if (!drawer || drawer.hidden) return;

    var head = $("ra-drawer-head-info");
    var listEl = $("ra-drawer-list");
    if (!S.loggedIn) {
      head.innerHTML = '<div class="ra-drawer-empty">Sign in to your RetroAchievements account to track achievements.</div>';
      listEl.innerHTML = '<button class="btn-primary" id="ra-drawer-signin">Sign In to RetroAchievements</button>';
      var b = $("ra-drawer-signin");
      if (b) b.addEventListener("click", function () { closeDrawer(); openAccountModal(); });
      return;
    }
    if (!S.gameLoaded) {
      head.innerHTML =
        '<div class="ra-drawer-title">No Achievement Set Loaded</div>' +
        '<div class="ra-drawer-rp">This ROM hash is either unidentified on RetroAchievements or still loading.</div>';
      listEl.innerHTML = "";
      return;
    }

    head.innerHTML =
      '<div class="ra-drawer-game">' +
        (S.gameBadge ? '<img class="ra-drawer-icon" src="' + esc(S.gameBadge) + '" alt="">' : '') +
        '<div>' +
          '<div class="ra-drawer-title">' + esc(S.gameTitle) + '</div>' +
          '<div class="ra-drawer-sub">' + S.numUnlocked + ' / ' + S.numAch + ' unlocked &middot; ' + S.ptsUnlocked + ' / ' + S.ptsAvail + ' pts &middot; <span class="ra-mode-tag">' + (saved.hardcore ? "HARDCORE" : "SOFTCORE") + '</span></div>' +
          (S.richPresence ? '<div class="ra-drawer-rp">' + esc(S.richPresence) + '</div>' : '') +
        '</div>' +
      '</div>';

    var achs = await invoke("ra_get_achievements");
    if (!Array.isArray(achs)) achs = [];
    var filtered = achs.filter(function (a) {
      if (S.drawerFilter === "unlocked") return !!a.unlocked;
      if (S.drawerFilter === "locked") return !a.unlocked;
      return true;
    });

    if (!filtered.length) {
      listEl.innerHTML = '<div class="ra-drawer-empty">No achievements in this filter.</div>';
      return;
    }

    listEl.innerHTML = filtered.map(function (a) {
      var prog = a.progress
        ? '<div class="ra-ach-prog"><div class="ra-ach-prog-bar" style="width:' + Math.min(100, Math.max(0, a.percent || 0)) + '%"></div><span>' + esc(a.progress) + '</span></div>'
        : "";
      return (
        '<div class="ra-ach-item ' + (a.unlocked ? "unlocked" : "locked") + '">' +
          '<img class="ra-ach-badge" src="' + esc(a.badge_url) + '" alt="" loading="lazy">' +
          '<div class="ra-ach-meta">' +
            '<div class="ra-ach-top"><strong>' + esc(a.title) + '</strong><span class="ra-pts">' + a.points + ' pts</span></div>' +
            '<div class="ra-ach-desc">' + esc(a.desc) + '</div>' +
            prog +
          '</div>' +
        '</div>'
      );
    }).join("");
  }

  function handleEvents(events) {
    if (!Array.isArray(events) || !events.length) return;
    var needDrawerRefresh = false;
    events.forEach(function (ev) {
      if (ev.type === "unlock") {
        var isWarning = (ev.id === 10100001) || /^warning:/i.test(ev.title || "");
        if (isWarning) {
          showToast({
            kind: "warn",
            kicker: "RETROACHIEVEMENTS NOTICE",
            title: ev.title,
            desc: ev.desc,
            badgeUrl: ev.badge_url,
            duration: 6000
          });
          return;
        }
        playChime(false);
        showToast({
          kind: "unlock",
          kicker: saved.hardcore ? "ACHIEVEMENT UNLOCKED · HARDCORE" : "ACHIEVEMENT UNLOCKED",
          title: ev.title,
          desc: ev.desc,
          points: ev.points,
          badgeUrl: ev.badge_url,
          duration: 6000
        });
        needDrawerRefresh = true;
      } else if (ev.type === "mastered") {
        playChime(true);
        showToast({
          kind: "mastered",
          kicker: saved.hardcore ? "GAME MASTERED!" : "GAME COMPLETED!",
          title: ev.title,
          desc: ev.desc,
          badgeUrl: ev.badge_url,
          duration: 7500
        });
        needDrawerRefresh = true;
      } else if (ev.type === "leaderboard") {
        showToast({
          kind: "info",
          kicker: "LEADERBOARD SUBMITTED",
          title: ev.title,
          desc: ev.desc,
          duration: 4500
        });
      } else if (ev.type === "reset") {
        showToast({
          kind: "warn",
          kicker: "HARDCORE MODE",
          title: ev.title,
          desc: ev.desc,
          duration: 5000
        });
      }
    });
    if (needDrawerRefresh && S.drawerOpen) renderDrawer();
  }

  async function pollOnce() {
    if (!S.loggedIn || !S.inGame) return;
    try {
      var st = await invoke("ra_poll_state");
      if (!st) return;
      S.score = st.score || S.score;
      S.gameLoaded = !!st.game_loaded;
      S.numAch = st.num_achievements || 0;
      S.numUnlocked = st.num_unlocked || 0;
      S.ptsAvail = st.points_available || 0;
      S.ptsUnlocked = st.points_unlocked || 0;
      S.richPresence = st.rich_presence || "";
      updateBars();
      handleEvents(st.events);
    } catch (e) {}
  }

  function startPoll() {
    stopPoll();
    S.pollTimer = setInterval(pollOnce, 1000);
  }
  function stopPoll() {
    if (S.pollTimer) { clearInterval(S.pollTimer); S.pollTimer = 0; }
  }

  async function doLogin(username, password, token, silent) {
    await invoke("ra_set_options", { hardcore: !!saved.hardcore, encore: !!saved.encore });
    var res = await invoke("ra_login", {
      username: username,
      password: password || null,
      token: token || null
    });
    if (res && res.ok) {
      S.loggedIn = true;
      S.username = res.username || username;
      S.displayName = res.display_name || S.username;
      S.score = res.score || 0;
      S.scoreCasual = res.score_casual || 0;
      S.avatarUrl = res.avatar_url || "";
      saved.username = S.username;
      if (res.token) saved.token = res.token;
      persist();
      updateBars();
      renderAccountModal();
      if (!silent) {
        showToast({
          kind: "info",
          kicker: "RETROACHIEVEMENTS",
          title: "Signed in as " + S.displayName,
          desc: S.score.toLocaleString() + " points · " + (saved.hardcore ? "Hardcore Mode ON" : "Softcore Mode"),
          badgeUrl: S.avatarUrl,
          duration: 4200
        });
      }
      return { ok: true };
    }
    S.loggedIn = false;
    updateBars();
    return { ok: false, error: (res && res.error) || "Login failed" };
  }

  async function doLogout() {
    await invoke("ra_logout");
    S.loggedIn = false;
    S.gameLoaded = false;
    S.username = "";
    S.displayName = "";
    S.score = 0;
    saved.token = "";
    persist();
    updateBars();
    renderAccountModal();
  }

  async function onGameStart(g, isNative) {
    S.inGame = true;
    S.gameLoaded = false;
    S.numAch = 0; S.numUnlocked = 0;
    S.richPresence = "";
    updateBars();
    if (!S.loggedIn || !g || !g.path) return;
    startPoll();

    var res = await invoke("ra_load_game", {
      sys: g.sys,
      path: g.path,
      useExtRam: !isNative
    });
    if (!S.inGame) return;
    if (res && res.loaded) {
      S.gameLoaded = true;
      S.gameId = res.game_id || 0;
      S.gameTitle = res.title || g.name;
      S.gameHash = res.hash || "";
      S.gameBadge = res.badge_url || "";
      S.numAch = res.num_achievements || 0;
      S.numUnlocked = res.num_unlocked || 0;
      S.ptsAvail = res.points_available || 0;
      S.ptsUnlocked = res.points_unlocked || 0;
      S.richPresence = res.rich_presence || "";
      updateBars();
      showToast({
        kind: "info",
        kicker: saved.hardcore ? "RETROACHIEVEMENTS · HARDCORE" : "RETROACHIEVEMENTS · SOFTCORE",
        title: S.gameTitle,
        desc: S.numUnlocked + " of " + S.numAch + " achievements unlocked (" + S.ptsUnlocked + "/" + S.ptsAvail + " pts)",
        badgeUrl: S.gameBadge,
        duration: 5000
      });
      if (S.drawerOpen) renderDrawer();
    } else {
      S.gameLoaded = false;
      updateBars();
    }
  }

  function onGameStop() {
    S.inGame = false;
    S.gameLoaded = false;
    stopPoll();
    closeDrawer();
    invoke("ra_unload_game").catch(function () {});
    updateBars();
  }

  function openAccountModal() {
    renderAccountModal();
    var m = $("ra-modal");
    if (m) m.hidden = false;
  }
  function closeAccountModal() {
    var m = $("ra-modal");
    if (m) m.hidden = true;
  }

  function openDrawer() {
    if (!S.loggedIn) { openAccountModal(); return; }
    S.drawerOpen = true;
    var d = $("ra-drawer");
    if (d) d.hidden = false;
    renderDrawer();
  }
  function closeDrawer() {
    S.drawerOpen = false;
    var d = $("ra-drawer");
    if (d) d.hidden = true;
  }
  function toggleDrawer() {
    if (S.drawerOpen) closeDrawer();
    else openDrawer();
  }

  function bindUI() {
    var closeBtn = $("ra-modal-close");
    if (closeBtn) closeBtn.addEventListener("click", closeAccountModal);
    var backdrop = $("ra-modal");
    if (backdrop) backdrop.addEventListener("click", function (e) { if (e.target === backdrop) closeAccountModal(); });

    var form = $("ra-login-form");
    if (form) {
      form.addEventListener("submit", async function (e) {
        e.preventDefault();
        var u = $("ra-user-input").value.trim();
        var p = $("ra-pass-input").value;
        var err = $("ra-login-err");
        var btn = $("ra-login-submit");
        if (!u || !p) { err.textContent = "Enter your RetroAchievements username and password."; return; }
        err.textContent = "";
        btn.disabled = true;
        btn.textContent = "Signing in\u2026";
        var res = await doLogin(u, p, null, false);
        btn.disabled = false;
        btn.textContent = "Sign In";
        if (!res.ok) err.textContent = res.error;
      });
    }

    var logoutBtn = $("ra-logout-btn");
    if (logoutBtn) logoutBtn.addEventListener("click", doLogout);

    var hc = $("ra-opt-hardcore");
    if (hc) hc.addEventListener("change", function () {
      saved.hardcore = !!hc.checked;
      persist();
      invoke("ra_set_options", { hardcore: saved.hardcore, encore: false });
      updateBars();
    });

    var drawerClose = $("ra-drawer-close");
    if (drawerClose) drawerClose.addEventListener("click", closeDrawer);

    document.querySelectorAll(".ra-filter-btn").forEach(function (b) {
      b.addEventListener("click", function () {
        S.drawerFilter = b.dataset.raFilter || "all";
        document.querySelectorAll(".ra-filter-btn").forEach(function (x) {
          x.classList.toggle("active", x === b);
        });
        renderDrawer();
      });
    });

    // Silent auto-login if saved token exists
    updateBars();
    if (saved.username && saved.token && TAURI) {
      doLogin(saved.username, null, saved.token, true);
    }
  }

  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", bindUI);
  else bindUI();

  window.OmnisRA = {
    openAccountModal: openAccountModal,
    closeAccountModal: closeAccountModal,
    openDrawer: openDrawer,
    closeDrawer: closeDrawer,
    toggleDrawer: toggleDrawer,
    onGameStart: onGameStart,
    onGameStop: onGameStop,
    showToast: showToast,
    isLoggedIn: function () { return S.loggedIn; }
  };
})();
