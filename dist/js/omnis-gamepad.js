/* Omnis — Universal Controller Hub (SDL3 Native + Browser Gamepad API fallback).
 * Supports Xbox 360/One/Series, PS3/PS4 DualShock 4, PS5 DualSense/Edge,
 * Nintendo Switch Pro/Joy-Con, GameCube, 8BitDo, Stadia, Luna, & generic HID/DirectInput pads.
 */
(function () {
  "use strict";

  var TAURI = typeof window.__TAURI__ !== "undefined" && window.__TAURI__.core;

  var PHYS_BIT = {
    dpadUp: 0, dpadDown: 1, dpadLeft: 2, dpadRight: 3,
    south: 4, east: 5, west: 6, north: 7,
    l1: 8, r1: 9, l2: 10, r2: 11,
    start: 12, select: 13, l3: 14, r3: 15,
    guide: 16, touchpad: 17
  };

  var ALL_INPUT_IDS = [
    "dpadUp", "dpadDown", "dpadLeft", "dpadRight",
    "south", "east", "west", "north",
    "l1", "r1", "l2", "r2",
    "start", "select", "l3", "r3", "touchpad",
    "lsUp", "lsDown", "lsLeft", "lsRight",
    "rsUp", "rsDown", "rsLeft", "rsRight"
  ];

  var DEFAULT_PAD_BINDS = {
    gb:   { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "east",  b: "south", start: "start", select: "select", fastForward: "r2" },
    gbc:  { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "east",  b: "south", start: "start", select: "select", fastForward: "r2" },
    nes:  { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "east",  b: "south", start: "start", select: "select", fastForward: "r2" },
    snes: { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "east",  b: "south", x: "north", y: "west", l: "l1", r: "r1", start: "start", select: "select", fastForward: "r2" },
    gba:  { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "east",  b: "south", l: "l1", r: "r1", start: "start", select: "select", fastForward: "r2" },
    nds:  { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "east",  b: "south", x: "north", y: "west", l: "l1", r: "r1", start: "start", select: "select", fastForward: "r2" },
    gen:  { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", b: "west",  a: "south", x: "east", l: "l1", y: "north", r: "r1", start: "start", select: "select", fastForward: "r2" },
    pce:  { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "south", b: "east",  x: "west", l: "l1", y: "north", r: "r1", start: "start", select: "select", fastForward: "r2" },
    ps1:  { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "south", b: "west",  x: "east", y: "north", l: "l1", r: "r1", l2: "l2", r2: "r2", start: "start", select: "select", fastForward: "r3" },
    ps2:  { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "south", b: "west",  x: "east", y: "north", l: "l1", r: "r1", l2: "l2", r2: "r2", start: "start", select: "select", fastForward: "r3" },
    n64:    { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "south", b: "west", l: "l1", r: "r1", l2: "l2", cUp: "rsUp", cDown: "rsDown", cLeft: "rsLeft", cRight: "rsRight", start: "start", fastForward: "r2" },
    ws:     { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "east",  b: "south", l: "rsUp", r: "rsRight", l2: "rsDown", r2: "rsLeft", start: "start", fastForward: "r2" },
    a26:    { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "south", start: "start", select: "select", fastForward: "r2" },
    a52:    { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "south", b: "east", start: "start", select: "select", fastForward: "r2" },
    cv:     { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "south", b: "east", start: "start", select: "select", fastForward: "r2" },
    msx:    { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "south", b: "east", start: "start", select: "select", fastForward: "r2" },
    neogeo:   { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "south", b: "east", x: "west", y: "north", start: "start", select: "select", fastForward: "r2" },
    ngp:      { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "east",  b: "south", start: "start", fastForward: "r2" },
    lynx:     { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "east",  b: "south", l: "l1", r: "r1", start: "start", fastForward: "r2" },
    sv:       { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "east",  b: "south", start: "start", select: "select", fastForward: "r2" },
    gw:       { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "east",  b: "south", start: "start", select: "select", fastForward: "r2" },
    o2:       { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "south", b: "east", x: "west", start: "start", select: "select", fastForward: "r2" },
    chip8:    { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "south", b: "east", x: "west", y: "north", l: "l1", r: "r1", l2: "l2", r2: "r2", start: "start", select: "select", cUp: "rsUp", cDown: "rsDown", fastForward: "r3" },
    spec:     { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "south", b: "east", start: "start", select: "select", fastForward: "r2" },
    sc3000:   { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "south", b: "east", start: "start", fastForward: "r2" },
    myvision: { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "south", b: "east", x: "west", y: "north", start: "start", fastForward: "r2" },
    pcv2:     { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "east",  b: "south", x: "west", y: "north", start: "start", fastForward: "r2" },
    mcd:      { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", b: "west",  a: "south", x: "east", l: "l1", y: "north", r: "r1", start: "start", select: "select", fastForward: "r2" },
    c64:      { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "south", b: "east", start: "start", select: "select", fastForward: "r2" },
    a78:      { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "south", b: "east", start: "start", select: "select", fastForward: "r2" },
    vb:       { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "east",  b: "south", x: "l1", y: "r1", l: "rsUp", r: "rsDown", l2: "rsLeft", r2: "rsRight", start: "start", select: "select", fastForward: "r2" },
    pokemini: { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "east",  b: "south", x: "r1", start: "start", fastForward: "r2" },
    cpc:      { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "south", b: "east", start: "start", select: "select", fastForward: "r2" },
    vic20:    { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "south", b: "east", start: "start", select: "select", fastForward: "r2" },
    gc:       { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "south", b: "west", x: "east", y: "north", l: "l2", r: "r2", l2: "r1", start: "start", fastForward: "r3" },
    "3ds":    { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "east",  b: "south", x: "north", y: "west", l: "l1", r: "r1", start: "start", select: "select", fastForward: "r2" },
    psp:      { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "south", b: "west", x: "east", y: "north", l: "l1", r: "r1", start: "start", select: "select", fastForward: "r2" },
    dc:       { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "south", b: "east", x: "west", y: "north", l: "l2", r: "r2", start: "start", fastForward: "r3" },
    sat:      { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", b: "west", a: "south", x: "east", l: "l1", y: "north", r: "r1", l2: "l2", r2: "r2", start: "start", fastForward: "r3" },
    x360:     { up: "dpadUp", down: "dpadDown", left: "dpadLeft", right: "dpadRight", a: "south", b: "east", x: "west", y: "north", l: "l1", r: "r1", l2: "l2", r2: "r2", start: "start", select: "select", fastForward: "r3" }
  };

  var state = {
    count: 0,
    name: "",
    kind: "NONE",
    buttons: 0,
    lx: 0, ly: 0,
    rx: 0, ry: 0,
    lt: 0, rt: 0,
    devices: []
  };

  var preferredIndex = -1;
  var stickDeadzone = 4000;
  var fastMode = false;
  var polling = false;
  var lastListMs = 0;
  var listeners = [];
  var captureCb = null;
  var capturePrevPressed = {};

  function classifyBrowserId(id) {
    var s = (id || "").toLowerCase();
    if (s.includes("054c") && (s.includes("0ce6") || s.includes("0df2") || s.includes("dualsense"))) return "PS5";
    if (s.includes("054c") || s.includes("dualshock") || s.includes("wireless controller")) return "PS4";
    if (s.includes("045e") || s.includes("xbox") || s.includes("xinput")) return "XBOX";
    if (s.includes("057e") || s.includes("nintendo") || s.includes("pro controller") || s.includes("joy-con")) return "SWITCH";
    return "PAD";
  }

  function decodeBrowserHat(axVal) {
    // Standard DirectInput hat switch on axis 9 (-1.0 = Up, clockwise in 2/7 steps, >1.1 = center)
    if (axVal == null || axVal > 1.15) return 0;
    var step = Math.round(((axVal + 1.0) / 2.0) * 7.0);
    var m = 0;
    if (step === 0 || step === 1 || step === 7) m |= (1 << 0); // Up
    if (step === 1 || step === 2 || step === 3) m |= (1 << 3); // Right
    if (step === 3 || step === 4 || step === 5) m |= (1 << 1); // Down
    if (step === 5 || step === 6 || step === 7) m |= (1 << 2); // Left
    return m;
  }

  function pollBrowserPads() {
    if (!navigator.getGamepads) return null;
    var pads = navigator.getGamepads();
    var out = { count: 0, name: "", kind: "NONE", buttons: 0, lx: 0, ly: 0, rx: 0, ry: 0, lt: 0, rt: 0 };
    var mergeAxis = function (cur, f) {
      var v = Math.max(-32767, Math.min(32767, Math.round((f || 0) * 32767)));
      return Math.abs(v) > Math.abs(cur) ? v : cur;
    };

    for (var i = 0; i < pads.length; i++) {
      var p = pads[i];
      if (!p || !p.connected) continue;
      out.count++;
      if (!out.name) {
        out.name = p.id || "Controller";
        out.kind = classifyBrowserId(p.id);
      }
      var btn = function (idx) { return !!(p.buttons[idx] && (p.buttons[idx].pressed || p.buttons[idx].value > 0.5)); };
      if (p.mapping === "standard") {
        if (btn(12)) out.buttons |= (1 << 0);
        if (btn(13)) out.buttons |= (1 << 1);
        if (btn(14)) out.buttons |= (1 << 2);
        if (btn(15)) out.buttons |= (1 << 3);
        if (btn(0))  out.buttons |= (1 << 4);  // South
        if (btn(1))  out.buttons |= (1 << 5);  // East
        if (btn(2))  out.buttons |= (1 << 6);  // West
        if (btn(3))  out.buttons |= (1 << 7);  // North
        if (btn(4))  out.buttons |= (1 << 8);  // L1
        if (btn(5))  out.buttons |= (1 << 9);  // R1
        if (btn(6))  out.buttons |= (1 << 10); // L2
        if (btn(7))  out.buttons |= (1 << 11); // R2
        if (btn(9))  out.buttons |= (1 << 12); // Start
        if (btn(8))  out.buttons |= (1 << 13); // Select
        if (btn(10)) out.buttons |= (1 << 14); // L3
        if (btn(11)) out.buttons |= (1 << 15); // R3
        if (btn(16)) out.buttons |= (1 << 16); // Guide
        if (btn(17)) out.buttons |= (1 << 17); // Touchpad
        out.lx = mergeAxis(out.lx, p.axes[0]);
        out.ly = mergeAxis(out.ly, p.axes[1]);
        out.rx = mergeAxis(out.rx, p.axes[2]);
        out.ry = mergeAxis(out.ry, p.axes[3]);
        var ltV = p.buttons[6] ? Math.round((p.buttons[6].value || 0) * 32767) : 0;
        var rtV = p.buttons[7] ? Math.round((p.buttons[7].value || 0) * 32767) : 0;
        if (ltV > out.lt) out.lt = ltV;
        if (rtV > out.rt) out.rt = rtV;
      } else {
        // Non-standard DirectInput / Sony raw HID fallback (PS4/PS5 BT, Switch, generic USB)
        var isSony = out.kind === "PS4" || out.kind === "PS5";
        if (isSony) {
          // Raw DS4/DualSense HID: 0=Square, 1=Cross, 2=Circle, 3=Triangle, 4=L1, 5=R1, 6=L2, 7=R2, 8=Share, 9=Options
          if (btn(1))  out.buttons |= (1 << 4);
          if (btn(2))  out.buttons |= (1 << 5);
          if (btn(0))  out.buttons |= (1 << 6);
          if (btn(3))  out.buttons |= (1 << 7);
          if (btn(4))  out.buttons |= (1 << 8);
          if (btn(5))  out.buttons |= (1 << 9);
          if (btn(6))  out.buttons |= (1 << 10);
          if (btn(7))  out.buttons |= (1 << 11);
          if (btn(9))  out.buttons |= (1 << 12);
          if (btn(8))  out.buttons |= (1 << 13);
          if (btn(10)) out.buttons |= (1 << 14);
          if (btn(11)) out.buttons |= (1 << 15);
          if (btn(13)) out.buttons |= (1 << 17);
          if (p.axes.length >= 10) out.buttons |= decodeBrowserHat(p.axes[9]);
          out.lx = mergeAxis(out.lx, p.axes[0]);
          out.ly = mergeAxis(out.ly, p.axes[1]);
          out.rx = mergeAxis(out.rx, p.axes[2]);
          out.ry = mergeAxis(out.ry, p.axes[5] !== undefined ? p.axes[5] : p.axes[3]);
        } else {
          if (btn(0)) out.buttons |= (1 << 4);
          if (btn(1)) out.buttons |= (1 << 5);
          if (btn(2)) out.buttons |= (1 << 6);
          if (btn(3)) out.buttons |= (1 << 7);
          if (btn(4)) out.buttons |= (1 << 8);
          if (btn(5)) out.buttons |= (1 << 9);
          if (btn(6)) out.buttons |= (1 << 10);
          if (btn(7)) out.buttons |= (1 << 11);
          if (btn(9)) out.buttons |= (1 << 12);
          if (btn(8)) out.buttons |= (1 << 13);
          if (p.axes.length >= 10) out.buttons |= decodeBrowserHat(p.axes[9]);
          out.lx = mergeAxis(out.lx, p.axes[0]);
          out.ly = mergeAxis(out.ly, p.axes[1]);
          out.rx = mergeAxis(out.rx, p.axes[2]);
          out.ry = mergeAxis(out.ry, p.axes[3]);
        }
      }
    }
    return out;
  }

  function isInputActive(id, st) {
    if (!id) return false;
    if (id in PHYS_BIT) return !!(st.buttons & (1 << PHYS_BIT[id]));
    var dead = 14500;
    if (id === "lsUp")    return st.ly < -dead;
    if (id === "lsDown")  return st.ly > dead;
    if (id === "lsLeft")  return st.lx < -dead;
    if (id === "lsRight") return st.lx > dead;
    if (id === "rsUp")    return st.ry < -dead;
    if (id === "rsDown")  return st.ry > dead;
    if (id === "rsLeft")  return st.rx < -dead;
    if (id === "rsRight") return st.rx > dead;
    return false;
  }

  function activeInputIds(st) {
    var out = [];
    for (var i = 0; i < ALL_INPUT_IDS.length; i++) {
      var id = ALL_INPUT_IDS[i];
      if (isInputActive(id, st)) out.push(id);
    }
    return out;
  }

  function prettyPadInput(id, kind) {
    if (!id) return "—";
    var k = (kind || state.kind || "PAD").toUpperCase();
    var isPS = k === "PS5" || k === "PS4" || k === "PS3";
    var isSwitch = k === "SWITCH";
    var map = {
      dpadUp: "D-Pad ↑",
      dpadDown: "D-Pad ↓",
      dpadLeft: "D-Pad ←",
      dpadRight: "D-Pad →",
      south: isPS ? "Cross ✕" : (isSwitch ? "B (South)" : "A"),
      east:  isPS ? "Circle ○" : (isSwitch ? "A (East)" : "B"),
      west:  isPS ? "Square □" : (isSwitch ? "Y (West)" : "X"),
      north: isPS ? "Triangle △" : (isSwitch ? "X (North)" : "Y"),
      l1: isPS ? "L1" : (isSwitch ? "L" : "LB"),
      r1: isPS ? "R1" : (isSwitch ? "R" : "RB"),
      l2: isPS ? "L2" : (isSwitch ? "ZL" : "LT"),
      r2: isPS ? "R2" : (isSwitch ? "ZR" : "RT"),
      start: isPS ? "Options" : (isSwitch ? "Plus (+)" : "Menu / Start"),
      select: isPS ? "Create / Share" : (isSwitch ? "Minus (-)" : "View / Back"),
      l3: "L3",
      r3: "R3",
      guide: isPS ? "PS" : "Home",
      touchpad: isPS ? "Touchpad" : "Misc",
      lsUp: "L-Stick ↑",
      lsDown: "L-Stick ↓",
      lsLeft: "L-Stick ←",
      lsRight: "L-Stick →",
      rsUp: "R-Stick ↑",
      rsDown: "R-Stick ↓",
      rsLeft: "R-Stick ←",
      rsRight: "R-Stick →"
    };
    return map[id] || id;
  }

  function checkCapture() {
    if (!captureCb) return;
    for (var i = 0; i < ALL_INPUT_IDS.length; i++) {
      var id = ALL_INPUT_IDS[i];
      var now = isInputActive(id, state);
      if (now && !capturePrevPressed[id]) {
        var cb = captureCb;
        captureCb = null;
        capturePrevPressed = {};
        cb(id);
        return;
      }
      capturePrevPressed[id] = now;
    }
  }

  function notify() {
    for (var i = 0; i < listeners.length; i++) {
      try { listeners[i](state); } catch (e) {}
    }
  }

  async function pollOnce() {
    if (polling) return;
    polling = true;
    try {
      var merged = { count: 0, name: "", kind: "NONE", buttons: 0, lx: 0, ly: 0, rx: 0, ry: 0, lt: 0, rt: 0 };
      if (TAURI) {
        var nat = await window.__TAURI__.core.invoke("gamepad_poll", { index: preferredIndex });
        if (nat && nat.count > 0) {
          merged.count = nat.count;
          merged.name = nat.name || "Controller";
          merged.kind = nat.kind || "PAD";
          merged.buttons = nat.buttons >>> 0;
          merged.lx = nat.lx || 0;
          merged.ly = nat.ly || 0;
          merged.rx = nat.rx || 0;
          merged.ry = nat.ry || 0;
          merged.lt = nat.lt || 0;
          merged.rt = nat.rt || 0;
        }
        var now = Date.now();
        if (now - lastListMs > 1200 || nat.count !== state.count) {
          lastListMs = now;
          var list = await window.__TAURI__.core.invoke("gamepad_list");
          if (Array.isArray(list)) state.devices = list;
        }
      }

      // Fallback / merge browser Gamepad API if native SDL3 didn't report a pad
      var web = pollBrowserPads();
      if (web && web.count > 0 && merged.count === 0) {
        merged = web;
        state.devices = [{ index: 0, name: web.name, kind: web.kind }];
      }

      var changed = (
        merged.count !== state.count ||
        merged.name !== state.name ||
        merged.kind !== state.kind ||
        merged.buttons !== state.buttons ||
        Math.abs(merged.lx - state.lx) > 3000 ||
        Math.abs(merged.ly - state.ly) > 3000 ||
        Math.abs(merged.rx - state.rx) > 3000 ||
        Math.abs(merged.ry - state.ry) > 3000
      );

      state.count = merged.count;
      state.name = merged.name;
      state.kind = merged.kind;
      state.buttons = merged.buttons;
      state.lx = merged.lx;
      state.ly = merged.ly;
      state.rx = merged.rx;
      state.ry = merged.ry;
      state.lt = merged.lt;
      state.rt = merged.rt;

      checkCapture();
      if (changed) notify();
    } catch (e) {
      // Ignore transient poll errors
    } finally {
      polling = false;
    }
  }

  function loop() {
    pollOnce();
    setTimeout(loop, fastMode ? 16 : 250);
  }
  loop();

  window.OmnisGamepad = {
    DEFAULT_PAD_BINDS: DEFAULT_PAD_BINDS,
    getState: function () { return state; },
    setFastMode: function (on) { fastMode = !!on; },
    setPreferredIndex: function (idx) {
      preferredIndex = (idx == null || isNaN(Number(idx))) ? -1 : Number(idx);
    },
    setDeadzone: function (pct) {
      var p = Math.max(5, Math.min(35, Number(pct) || 12));
      stickDeadzone = Math.round((p / 100) * 32767);
    },
    onChange: function (fn) { listeners.push(fn); },
    prettyInput: prettyPadInput,
    activeInputs: function () { return activeInputIds(state); },
    startCapture: function (cb) {
      capturePrevPressed = {};
      for (var i = 0; i < ALL_INPUT_IDS.length; i++) {
        capturePrevPressed[ALL_INPUT_IDS[i]] = isInputActive(ALL_INPUT_IDS[i], state);
      }
      captureCb = cb;
      fastMode = true;
    },
    cancelCapture: function () { captureCb = null; capturePrevPressed = {}; },
    defaultBindsFor: function (sys) {
      return Object.assign({}, DEFAULT_PAD_BINDS[sys] || DEFAULT_PAD_BINDS.nds);
    },
    mapActions: function (sys, padBinds) {
      var binds = Object.assign({}, DEFAULT_PAD_BINDS[sys] || DEFAULT_PAD_BINDS.nds, padBinds || {});
      var res = { lx: 0, ly: 0, rx: 0, ry: 0, lt: 0, rt: 0 };
      if (state.count === 0) return res;

      var dead = stickDeadzone;
      res.lx = Math.abs(state.lx) > dead ? state.lx : 0;
      res.ly = Math.abs(state.ly) > dead ? state.ly : 0;
      res.rx = Math.abs(state.rx) > dead ? state.rx : 0;
      res.ry = Math.abs(state.ry) > dead ? state.ry : 0;
      res.lt = state.lt > 1200 ? state.lt : ((state.buttons & (1 << PHYS_BIT.l2)) ? 32767 : 0);
      res.rt = state.rt > 1200 ? state.rt : ((state.buttons & (1 << PHYS_BIT.r2)) ? 32767 : 0);

      for (var act in binds) {
        res[act] = isInputActive(binds[act], state);
      }
      // For non-N64/GC systems, also allow Left Stick to steer D-Pad naturally
      if (sys !== "n64" && sys !== "gc") {
        if (state.ly < -14500) res.up = true;
        if (state.ly >  14500) res.down = true;
        if (state.lx < -14500) res.left = true;
        if (state.lx >  14500) res.right = true;
      }
      res.ff = !!res.fastForward;
      return res;
    }
  };
})();
