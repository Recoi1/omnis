/* Omnis — Interactive Visual Controller Remapper
 * Exact button hotspot maps measured from the 9 custom Crimson Eye controller illustrations.
 */
(function () {
  "use strict";

  var LAYOUTS = {
    gb: {
      img: "assets/controllers/gb.jpg",
      title: "Game Boy / Game Boy Color",
      pins: [
        { act: "up",     label: "D-Pad Up",    x: 42.2, y: 58.6, sm: true },
        { act: "down",   label: "D-Pad Down",  x: 42.2, y: 69.8, sm: true },
        { act: "left",   label: "D-Pad Left",  x: 38.6, y: 64.2, sm: true },
        { act: "right",  label: "D-Pad Right", x: 45.8, y: 64.2, sm: true },
        { act: "b",      label: "B Button",    x: 54.8, y: 65.2 },
        { act: "a",      label: "A Button",    x: 59.6, y: 62.2 },
        { act: "select", label: "Select",      x: 47.4, y: 78.2, sm: true },
        { act: "start",  label: "Start",       x: 52.6, y: 78.2, sm: true }
      ]
    },
    nes: {
      img: "assets/controllers/nes.jpg",
      title: "Nintendo Entertainment System (NES)",
      pins: [
        { act: "up",     label: "D-Pad Up",    x: 29.0, y: 44.5, sm: true },
        { act: "down",   label: "D-Pad Down",  x: 29.0, y: 63.5, sm: true },
        { act: "left",   label: "D-Pad Left",  x: 23.8, y: 54.0, sm: true },
        { act: "right",  label: "D-Pad Right", x: 34.2, y: 54.0, sm: true },
        { act: "select", label: "Select",      x: 44.2, y: 60.0 },
        { act: "start",  label: "Start",       x: 52.8, y: 60.0 },
        { act: "b",      label: "B Button",    x: 64.6, y: 59.8 },
        { act: "a",      label: "A Button",    x: 73.3, y: 59.8 }
      ]
    },
    snes: {
      img: "assets/controllers/snes.jpg",
      title: "Super Nintendo (SNES)",
      pins: [
        { act: "l",      label: "L Shoulder",  x: 27.5, y: 21.8 },
        { act: "r",      label: "R Shoulder",  x: 72.5, y: 21.8 },
        { act: "up",     label: "D-Pad Up",    x: 27.9, y: 41.8, sm: true },
        { act: "down",   label: "D-Pad Down",  x: 27.9, y: 61.2, sm: true },
        { act: "left",   label: "D-Pad Left",  x: 22.3, y: 51.5, sm: true },
        { act: "right",  label: "D-Pad Right", x: 33.5, y: 51.5, sm: true },
        { act: "select", label: "Select",      x: 43.6, y: 55.5 },
        { act: "start",  label: "Start",       x: 51.9, y: 55.5 },
        { act: "x",      label: "X Button",    x: 72.0, y: 41.2 },
        { act: "y",      label: "Y Button",    x: 65.0, y: 51.5 },
        { act: "a",      label: "A Button",    x: 79.0, y: 51.5 },
        { act: "b",      label: "B Button",    x: 72.0, y: 61.8 }
      ]
    },
    gba: {
      img: "assets/controllers/gba.jpg",
      title: "Game Boy Advance (GBA)",
      pins: [
        { act: "l",      label: "L Shoulder",  x: 22.5, y: 19.8 },
        { act: "r",      label: "R Shoulder",  x: 77.5, y: 19.8 },
        { act: "up",     label: "D-Pad Up",    x: 23.3, y: 38.4, sm: true },
        { act: "down",   label: "D-Pad Down",  x: 23.3, y: 52.2, sm: true },
        { act: "left",   label: "D-Pad Left",  x: 19.2, y: 45.3, sm: true },
        { act: "right",  label: "D-Pad Right", x: 27.4, y: 45.3, sm: true },
        { act: "start",  label: "Start",       x: 27.9, y: 62.6, sm: true },
        { act: "select", label: "Select",      x: 27.9, y: 70.2, sm: true },
        { act: "b",      label: "B Button",    x: 73.4, y: 47.0 },
        { act: "a",      label: "A Button",    x: 79.8, y: 43.0 }
      ]
    },
    nds: {
      img: "assets/controllers/nds.jpg",
      title: "Nintendo DS (Touchscreen = Mouse on Bottom Screen)",
      pins: [
        { act: "l",      label: "L Shoulder",  x: 27.5, y: 51.2, sm: true },
        { act: "r",      label: "R Shoulder",  x: 72.5, y: 51.2, sm: true },
        { act: "up",     label: "D-Pad Up",    x: 33.6, y: 61.5, sm: true },
        { act: "down",   label: "D-Pad Down",  x: 33.6, y: 72.2, sm: true },
        { act: "left",   label: "D-Pad Left",  x: 30.2, y: 66.9, sm: true },
        { act: "right",  label: "D-Pad Right", x: 37.0, y: 66.9, sm: true },
        { act: "x",      label: "X Button",    x: 66.4, y: 60.0, sm: true },
        { act: "y",      label: "Y Button",    x: 63.1, y: 65.4, sm: true },
        { act: "a",      label: "A Button",    x: 69.7, y: 65.4, sm: true },
        { act: "b",      label: "B Button",    x: 66.4, y: 70.8, sm: true },
        { act: "select", label: "Select",      x: 64.2, y: 79.4, sm: true },
        { act: "start",  label: "Start",       x: 64.2, y: 84.4, sm: true }
      ]
    },
    gen: {
      img: "assets/controllers/gen.jpg",
      title: "Sega Genesis / Mega Drive / SMS / GG",
      pins: [
        { act: "up",     label: "D-Pad Up",    x: 32.3, y: 41.2, sm: true },
        { act: "down",   label: "D-Pad Down",  x: 32.3, y: 59.0, sm: true },
        { act: "left",   label: "D-Pad Left",  x: 27.0, y: 50.1, sm: true },
        { act: "right",  label: "D-Pad Right", x: 37.6, y: 50.1, sm: true },
        { act: "start",  label: "Start / Pause", x: 50.0, y: 49.4 },
        { act: "select", label: "Mode",        x: 70.5, y: 26.2, sm: true },
        { act: "l",      label: "X Button",    x: 60.7, y: 48.0, sm: true },
        { act: "y",      label: "Y Button",    x: 66.0, y: 43.0, sm: true },
        { act: "r",      label: "Z Button",    x: 71.6, y: 39.2, sm: true },
        { act: "b",      label: "A Button",    x: 62.8, y: 59.6 },
        { act: "a",      label: "B Button",    x: 68.8, y: 53.5 },
        { act: "x",      label: "C Button",    x: 75.3, y: 49.6 }
      ]
    },
    pce: {
      img: "assets/controllers/pce.jpg",
      title: "PC Engine / TurboGrafx-16",
      pins: [
        { act: "up",     label: "D-Pad Up",    x: 33.5, y: 48.2, sm: true },
        { act: "down",   label: "D-Pad Down",  x: 33.5, y: 61.4, sm: true },
        { act: "left",   label: "D-Pad Left",  x: 29.8, y: 54.8, sm: true },
        { act: "right",  label: "D-Pad Right", x: 37.2, y: 54.8, sm: true },
        { act: "select", label: "Select",      x: 46.8, y: 59.0 },
        { act: "start",  label: "Run",         x: 53.2, y: 59.0 },
        { act: "a",      label: "II Button",   x: 62.2, y: 59.0 },
        { act: "b",      label: "I Button",    x: 68.5, y: 59.0 }
      ]
    },
    ps1: {
      img: "assets/controllers/ps1.jpg",
      title: "Sony PlayStation (PS1)",
      pins: [
        { act: "l2",     label: "L2 Trigger",  x: 31.9, y: 15.6, sm: true },
        { act: "l",      label: "L1 Bumper",   x: 31.9, y: 22.4, sm: true },
        { act: "r2",     label: "R2 Trigger",  x: 68.1, y: 15.6, sm: true },
        { act: "r",      label: "R1 Bumper",   x: 68.1, y: 22.4, sm: true },
        { act: "up",     label: "D-Pad Up",    x: 31.9, y: 35.6, sm: true },
        { act: "down",   label: "D-Pad Down",  x: 31.9, y: 50.0, sm: true },
        { act: "left",   label: "D-Pad Left",  x: 27.6, y: 42.8, sm: true },
        { act: "right",  label: "D-Pad Right", x: 36.2, y: 42.8, sm: true },
        { act: "select", label: "Select",      x: 45.9, y: 49.8 },
        { act: "start",  label: "Start",       x: 53.9, y: 49.8 },
        { act: "y",      label: "Triangle",    x: 68.1, y: 33.8 },
        { act: "b",      label: "Square",      x: 62.6, y: 42.8 },
        { act: "x",      label: "Circle",      x: 73.6, y: 42.8 },
        { act: "a",      label: "Cross",       x: 68.1, y: 52.0 }
      ]
    },
    n64: {
      img: "assets/controllers/n64.jpg",
      title: "Nintendo 64 (Left Analog Stick Mapped Automatically)",
      pins: [
        { act: "l",      label: "L Shoulder",  x: 34.0, y: 16.5 },
        { act: "r",      label: "R Shoulder",  x: 66.0, y: 16.5 },
        { act: "up",     label: "Stick / D-Up",    x: 33.9, y: 29.4, sm: true },
        { act: "down",   label: "Stick / D-Down",  x: 33.9, y: 41.2, sm: true },
        { act: "left",   label: "Stick / D-Left",  x: 30.2, y: 35.3, sm: true },
        { act: "right",  label: "Stick / D-Right", x: 37.6, y: 35.3, sm: true },
        { act: "start",  label: "Start",       x: 50.0, y: 37.3 },
        { act: "l2",     label: "Z Trigger (Rear)", x: 50.0, y: 74.5 },
        { act: "b",      label: "B Button",    x: 59.7, y: 37.3 },
        { act: "a",      label: "A Button",    x: 63.5, y: 44.0 },
        { act: "cUp",    label: "C-Up",        x: 67.3, y: 26.2, sm: true },
        { act: "cDown",  label: "C-Down",      x: 67.3, y: 38.0, sm: true },
        { act: "cLeft",  label: "C-Left",      x: 63.8, y: 32.1, sm: true },
        { act: "cRight", label: "C-Right",     x: 70.8, y: 32.1, sm: true }
      ]
    },
    ws: {
      img: "assets/controllers/ws.jpg",
      title: "Bandai WonderSwan / WonderSwan Color",
      pins: [
        { act: "l",     label: "Y1 (Up)",    x: 26.2, y: 30.2, sm: true },
        { act: "r",     label: "Y2 (Right)", x: 29.8, y: 36.2, sm: true },
        { act: "l2",    label: "Y3 (Down)",  x: 26.2, y: 42.0, sm: true },
        { act: "r2",    label: "Y4 (Left)",  x: 22.6, y: 36.2, sm: true },
        { act: "up",    label: "X1 (Up)",    x: 26.2, y: 58.4, sm: true },
        { act: "right", label: "X2 (Right)", x: 29.8, y: 64.2, sm: true },
        { act: "down",  label: "X3 (Down)",  x: 26.2, y: 70.0, sm: true },
        { act: "left",  label: "X4 (Left)",  x: 22.6, y: 64.2, sm: true },
        { act: "start", label: "Start",      x: 50.0, y: 74.8 },
        { act: "b",     label: "B Button",   x: 72.4, y: 40.5 },
        { act: "a",     label: "A Button",   x: 76.0, y: 34.4 }
      ]
    },
    a26: {
      img: "assets/controllers/a26.jpg",
      title: "Atari 2600 CX40 Joystick",
      pins: [
        { act: "a",      label: "Fire Button", x: 38.2, y: 28.8 },
        { act: "up",     label: "Stick Up",    x: 50.0, y: 28.5 },
        { act: "down",   label: "Stick Down",  x: 50.0, y: 71.5 },
        { act: "left",   label: "Stick Left",  x: 38.0, y: 50.0 },
        { act: "right",  label: "Stick Right", x: 62.0, y: 50.0 },
        { act: "start",  label: "Console Reset",  x: 41.0, y: 82.0, sm: true },
        { act: "select", label: "Console Select", x: 59.0, y: 82.0, sm: true }
      ]
    },
    a52: {
      img: "assets/controllers/a26.jpg",
      title: "Atari 5200 Controller",
      pins: [
        { act: "a",      label: "Bottom Fire", x: 38.2, y: 28.8 },
        { act: "b",      label: "Top Fire",    x: 61.8, y: 28.8 },
        { act: "up",     label: "Stick Up",    x: 50.0, y: 28.5 },
        { act: "down",   label: "Stick Down",  x: 50.0, y: 71.5 },
        { act: "left",   label: "Stick Left",  x: 38.0, y: 50.0 },
        { act: "right",  label: "Stick Right", x: 62.0, y: 50.0 },
        { act: "start",  label: "Start",       x: 41.0, y: 82.0, sm: true },
        { act: "select", label: "Pause",       x: 59.0, y: 82.0, sm: true }
      ]
    },
    neogeo: {
      img: "assets/controllers/neogeo.jpg",
      title: "SNK Neo Geo AES Arcade Stick",
      pins: [
        { act: "up",     label: "Stick Up",    x: 34.7, y: 39.8, sm: true },
        { act: "down",   label: "Stick Down",  x: 34.7, y: 60.2, sm: true },
        { act: "left",   label: "Stick Left",  x: 29.0, y: 50.0, sm: true },
        { act: "right",  label: "Stick Right", x: 40.4, y: 50.0, sm: true },
        { act: "select", label: "Select / Coin", x: 46.7, y: 28.5 },
        { act: "start",  label: "Start",       x: 53.3, y: 28.5 },
        { act: "a",      label: "A Button",    x: 53.3, y: 55.2 },
        { act: "b",      label: "B Button",    x: 58.2, y: 44.8 },
        { act: "x",      label: "C Button",    x: 64.6, y: 39.2 },
        { act: "y",      label: "D Button",    x: 71.8, y: 37.5 }
      ]
    },
    ngp: {
      img: "assets/controllers/ngp.jpg",
      title: "SNK Neo Geo Pocket / Color",
      pins: [
        { act: "up",    label: "Stick Up",    x: 27.9, y: 38.8, sm: true },
        { act: "down",  label: "Stick Down",  x: 27.9, y: 54.8, sm: true },
        { act: "left",  label: "Stick Left",  x: 23.2, y: 46.8, sm: true },
        { act: "right", label: "Stick Right", x: 32.6, y: 46.8, sm: true },
        { act: "start", label: "Option",      x: 75.0, y: 29.6 },
        { act: "b",     label: "B Button",    x: 69.4, y: 49.0 },
        { act: "a",     label: "A Button",    x: 75.0, y: 42.2 }
      ]
    },
    cv: {
      img: "assets/controllers/cv.jpg",
      title: "ColecoVision / MSX Controller",
      pins: [
        { act: "up",     label: "D-Pad Up",    x: 32.5, y: 41.2, sm: true },
        { act: "down",   label: "D-Pad Down",  x: 32.5, y: 59.0, sm: true },
        { act: "left",   label: "D-Pad Left",  x: 27.4, y: 50.1, sm: true },
        { act: "right",  label: "D-Pad Right", x: 37.6, y: 50.1, sm: true },
        { act: "select", label: "Select / *",  x: 46.5, y: 53.5 },
        { act: "start",  label: "Start / #",   x: 53.3, y: 53.5 },
        { act: "a",      label: "Button 1 / A", x: 62.5, y: 50.0 },
        { act: "b",      label: "Button 2 / B", x: 71.0, y: 50.0 }
      ]
    },
    lynx: {
      img: "assets/controllers/lynx.jpg",
      title: "Atari Lynx Handheld",
      pins: [
        { act: "up",    label: "D-Pad Up",    x: 23.0, y: 42.0, sm: true },
        { act: "down",  label: "D-Pad Down",  x: 23.0, y: 58.0, sm: true },
        { act: "left",  label: "D-Pad Left",  x: 18.5, y: 50.0, sm: true },
        { act: "right", label: "D-Pad Right", x: 27.5, y: 50.0, sm: true },
        { act: "l",     label: "Option 1",    x: 42.0, y: 72.7, sm: true },
        { act: "start", label: "Pause",       x: 50.0, y: 72.7, sm: true },
        { act: "r",     label: "Option 2",    x: 58.0, y: 72.7, sm: true },
        { act: "b",     label: "B Button",    x: 74.5, y: 56.0 },
        { act: "a",     label: "A Button",    x: 81.5, y: 45.0 }
      ]
    },
    sv: {
      img: "assets/controllers/sv.jpg",
      title: "Watara Supervision Handheld",
      pins: [
        { act: "up",     label: "D-Pad Up",    x: 41.0, y: 59.6, sm: true },
        { act: "down",   label: "D-Pad Down",  x: 41.0, y: 73.4, sm: true },
        { act: "left",   label: "D-Pad Left",  x: 37.1, y: 66.5, sm: true },
        { act: "right",  label: "D-Pad Right", x: 44.9, y: 66.5, sm: true },
        { act: "b",      label: "B Button",    x: 56.5, y: 70.0 },
        { act: "a",      label: "A Button",    x: 62.0, y: 64.5 },
        { act: "select", label: "Select",      x: 46.5, y: 83.5, sm: true },
        { act: "start",  label: "Start",       x: 53.5, y: 83.5, sm: true }
      ]
    },
    gw: {
      img: "assets/controllers/gw.jpg",
      title: "Nintendo Game & Watch (Click Screen for Touch)",
      pins: [
        { act: "up",     label: "D-Pad Up",       x: 24.0, y: 46.4, sm: true },
        { act: "down",   label: "D-Pad Down",     x: 24.0, y: 61.6, sm: true },
        { act: "left",   label: "D-Pad Left",     x: 19.7, y: 54.0, sm: true },
        { act: "right",  label: "D-Pad Right",    x: 28.3, y: 54.0, sm: true },
        { act: "select", label: "Game B / Select",x: 73.5, y: 31.0, sm: true },
        { act: "start",  label: "Game A / Start", x: 79.5, y: 31.0, sm: true },
        { act: "b",      label: "B Button",       x: 72.5, y: 60.0 },
        { act: "a",      label: "A Button",       x: 79.5, y: 54.0 }
      ]
    },
    chip8: {
      img: "assets/controllers/chip8.jpg",
      title: "CHIP-8 / Super-CHIP 16-Key Hex Keypad",
      pins: [
        { act: "y",      label: "Key 1",      x: 35.9, y: 25.0, sm: true },
        { act: "up",     label: "Key 2 (Up)", x: 45.3, y: 25.0, sm: true },
        { act: "l",      label: "Key 3",      x: 54.7, y: 25.0, sm: true },
        { act: "r",      label: "Key C",      x: 64.1, y: 25.0, sm: true },
        { act: "left",   label: "Key 4 (Lt)", x: 35.9, y: 41.7, sm: true },
        { act: "a",      label: "Key 5 (Act)",x: 45.3, y: 41.7, sm: true },
        { act: "right",  label: "Key 6 (Rt)", x: 54.7, y: 41.7, sm: true },
        { act: "cUp",    label: "Key D",      x: 64.1, y: 41.7, sm: true },
        { act: "b",      label: "Key 7",      x: 35.9, y: 58.3, sm: true },
        { act: "down",   label: "Key 8 (Dn)", x: 45.3, y: 58.3, sm: true },
        { act: "x",      label: "Key 9",      x: 54.7, y: 58.3, sm: true },
        { act: "cDown",  label: "Key E",      x: 64.1, y: 58.3, sm: true },
        { act: "l2",     label: "Key A",      x: 35.9, y: 75.0, sm: true },
        { act: "start",  label: "Key 0",      x: 45.3, y: 75.0, sm: true },
        { act: "r2",     label: "Key B",      x: 54.7, y: 75.0, sm: true },
        { act: "select", label: "Key F",      x: 64.1, y: 75.0, sm: true }
      ]
    },
    c64: {
      img: "assets/controllers/c64.jpg",
      title: "Commodore 64 / ZX Spectrum Competition Pro Joystick",
      pins: [
        { act: "a",      label: "Fire Button",   x: 35.5, y: 26.0 },
        { act: "b",      label: "Space / Alt",   x: 64.5, y: 26.0 },
        { act: "up",     label: "Stick Up",      x: 50.0, y: 38.4, sm: true },
        { act: "down",   label: "Stick Down",    x: 50.0, y: 65.3, sm: true },
        { act: "left",   label: "Stick Left",    x: 42.4, y: 51.9, sm: true },
        { act: "right",  label: "Stick Right",   x: 57.6, y: 51.9, sm: true },
        { act: "select", label: "F1 / Select",   x: 38.0, y: 79.5, sm: true },
        { act: "start",  label: "Return / Start",x: 62.0, y: 79.5, sm: true }
      ]
    },
    vb: {
      img: "assets/controllers/vb.jpg",
      title: "Nintendo Virtual Boy Controller (Right D-Pad = Right Stick / I J K L)",
      pins: [
        { act: "x",      label: "L Trigger",     x: 28.0, y: 17.5 },
        { act: "y",      label: "R Trigger",     x: 72.0, y: 17.5 },
        { act: "up",     label: "L-Pad Up",      x: 27.9, y: 31.5, sm: true },
        { act: "down",   label: "L-Pad Down",    x: 27.9, y: 46.3, sm: true },
        { act: "left",   label: "L-Pad Left",    x: 23.7, y: 38.9, sm: true },
        { act: "right",  label: "L-Pad Right",   x: 32.1, y: 38.9, sm: true },
        { act: "l",      label: "R-Pad Up",      x: 72.1, y: 31.5, sm: true },
        { act: "r",      label: "R-Pad Down",    x: 72.1, y: 46.3, sm: true },
        { act: "l2",     label: "R-Pad Left",    x: 67.9, y: 38.9, sm: true },
        { act: "r2",     label: "R-Pad Right",   x: 76.3, y: 38.9, sm: true },
        { act: "select", label: "Select",        x: 37.5, y: 64.0, sm: true },
        { act: "start",  label: "Start",         x: 43.5, y: 69.5, sm: true },
        { act: "b",      label: "B Button",      x: 56.5, y: 69.5 },
        { act: "a",      label: "A Button",      x: 62.5, y: 64.0 }
      ]
    },
    pokemini: {
      img: "assets/controllers/pokemini.jpg",
      title: "Nintendo Pokémon Mini Handheld",
      pins: [
        { act: "x",     label: "C Shoulder",   x: 61.0, y: 11.0 },
        { act: "up",    label: "D-Pad Up",     x: 41.0, y: 60.4, sm: true },
        { act: "down",  label: "D-Pad Down",   x: 41.0, y: 72.6, sm: true },
        { act: "left",  label: "D-Pad Left",   x: 37.6, y: 66.5, sm: true },
        { act: "right", label: "D-Pad Right",  x: 44.4, y: 66.5, sm: true },
        { act: "b",     label: "B Button",     x: 55.5, y: 69.5 },
        { act: "a",     label: "A Button",     x: 61.5, y: 63.5 },
        { act: "start", label: "Power / Menu", x: 50.0, y: 82.5, sm: true }
      ]
    },
    a78: {
      img: "assets/controllers/a78.jpg",
      title: "Atari 7800 ProSystem CX78 Gamepad",
      pins: [
        { act: "up",     label: "D-Pad Up",    x: 31.0, y: 48.2, sm: true },
        { act: "down",   label: "D-Pad Down",  x: 31.0, y: 63.8, sm: true },
        { act: "left",   label: "D-Pad Left",  x: 26.6, y: 56.0, sm: true },
        { act: "right",  label: "D-Pad Right", x: 35.4, y: 56.0, sm: true },
        { act: "select", label: "Select",      x: 46.5, y: 64.0, sm: true },
        { act: "start",  label: "Pause",       x: 53.5, y: 64.0, sm: true },
        { act: "a",      label: "Fire 1",      x: 65.0, y: 58.5 },
        { act: "b",      label: "Fire 2",      x: 73.5, y: 53.5 }
      ]
    }
  };
  LAYOUTS.gbc = LAYOUTS.gb;
  LAYOUTS.ps2 = LAYOUTS.ps1;
  LAYOUTS.msx = LAYOUTS.cv;
  LAYOUTS.sc3000 = LAYOUTS.cv;
  LAYOUTS.myvision = LAYOUTS.cv;
  LAYOUTS.spec = LAYOUTS.c64;
  LAYOUTS.cpc = LAYOUTS.c64;
  LAYOUTS.vic20 = LAYOUTS.c64;
  LAYOUTS.mcd = LAYOUTS.gen;
  LAYOUTS.pcv2 = LAYOUTS.ws;
  LAYOUTS.o2 = LAYOUTS.a26;
  LAYOUTS.sat = {
    img: "assets/controllers/sat.jpg",
    title: "Sega Saturn 6-Button Controller",
    pins: [
      { act: "l2",    label: "L Shoulder", x: 31.8, y: 22.8, sm: true },
      { act: "r2",    label: "R Shoulder", x: 67.8, y: 22.8, sm: true },
      { act: "up",    label: "D-Pad Up",   x: 31.8, y: 41.5, sm: true },
      { act: "down",  label: "D-Pad Down", x: 31.8, y: 59.5, sm: true },
      { act: "left",  label: "D-Pad Left", x: 26.8, y: 50.5, sm: true },
      { act: "right", label: "D-Pad Right",x: 36.8, y: 50.5, sm: true },
      { act: "start", label: "Start",      x: 50.0, y: 60.8 },
      { act: "l",     label: "X Button",   x: 60.0, y: 48.2, sm: true },
      { act: "y",     label: "Y Button",   x: 66.0, y: 41.2, sm: true },
      { act: "r",     label: "Z Button",   x: 72.4, y: 37.2, sm: true },
      { act: "b",     label: "A Button",   x: 62.5, y: 61.5 },
      { act: "a",     label: "B Button",   x: 69.3, y: 54.0 },
      { act: "x",     label: "C Button",   x: 76.6, y: 49.2 }
    ]
  };
  LAYOUTS.gc = {
    img: "assets/controllers/gc.jpg",
    title: "Nintendo GameCube (Left Stick, C-Stick & Analog Triggers Mapped Automatically)",
    pins: [
      { act: "l",     label: "L Trigger",  x: 26.8, y: 13.9 },
      { act: "r",     label: "R Trigger",  x: 73.2, y: 13.9 },
      { act: "l2",    label: "Z Bumper",   x: 73.2, y: 19.6, sm: true },
      { act: "up",    label: "D-Pad Up",   x: 38.5, y: 58.0, sm: true },
      { act: "down",  label: "D-Pad Down", x: 38.5, y: 68.0, sm: true },
      { act: "left",  label: "D-Pad Left", x: 35.5, y: 63.0, sm: true },
      { act: "right", label: "D-Pad Right",x: 41.5, y: 63.0, sm: true },
      { act: "start", label: "Start",      x: 50.0, y: 44.9, sm: true },
      { act: "a",     label: "A Button",   x: 70.1, y: 42.1 },
      { act: "b",     label: "B Button",   x: 64.3, y: 47.7, sm: true },
      { act: "x",     label: "X Button",   x: 75.7, y: 41.6, sm: true },
      { act: "y",     label: "Y Button",   x: 69.6, y: 32.8, sm: true }
    ]
  };
  LAYOUTS.dc = {
    img: "assets/controllers/dc.jpg",
    title: "Sega Dreamcast (Analog Stick & L/R Triggers Mapped Automatically)",
    pins: [
      { act: "l",     label: "L Trigger",  x: 31.0, y: 16.7 },
      { act: "r",     label: "R Trigger",  x: 69.0, y: 16.7 },
      { act: "up",    label: "D-Pad Up",   x: 31.8, y: 49.0, sm: true },
      { act: "down",  label: "D-Pad Down", x: 31.8, y: 59.4, sm: true },
      { act: "left",  label: "D-Pad Left", x: 28.8, y: 54.2, sm: true },
      { act: "right", label: "D-Pad Right",x: 34.8, y: 54.2, sm: true },
      { act: "start", label: "Start",      x: 50.0, y: 53.7 },
      { act: "y",     label: "Y Button",   x: 68.2, y: 34.7 },
      { act: "x",     label: "X Button",   x: 63.5, y: 43.1 },
      { act: "b",     label: "B Button",   x: 72.9, y: 43.1 },
      { act: "a",     label: "A Button",   x: 68.2, y: 51.4 }
    ]
  };
  LAYOUTS.psp = {
    img: "assets/controllers/psp.jpg",
    title: "Sony PlayStation Portable (Analog Nub Mapped Automatically)",
    pins: [
      { act: "l",      label: "L Shoulder", x: 19.8, y: 22.4 },
      { act: "r",      label: "R Shoulder", x: 80.2, y: 22.4 },
      { act: "up",     label: "D-Pad Up",   x: 18.8, y: 37.8, sm: true },
      { act: "down",   label: "D-Pad Down", x: 18.8, y: 49.2, sm: true },
      { act: "left",   label: "D-Pad Left", x: 15.5, y: 43.5, sm: true },
      { act: "right",  label: "D-Pad Right",x: 22.0, y: 43.5, sm: true },
      { act: "y",      label: "Triangle",   x: 81.3, y: 38.4 },
      { act: "b",      label: "Square",     x: 76.3, y: 47.2 },
      { act: "x",      label: "Circle",     x: 86.2, y: 47.2 },
      { act: "a",      label: "Cross",      x: 81.3, y: 56.0 },
      { act: "select", label: "Select",     x: 59.0, y: 74.1, sm: true },
      { act: "start",  label: "Start",      x: 67.0, y: 74.1, sm: true }
    ]
  };
  LAYOUTS.x360 = {
    img: "assets/controllers/x360.jpg",
    title: "Xbox 360 Controller (Dual Sticks & Triggers Mapped Automatically)",
    pins: [
      { act: "l2",     label: "LT Trigger", x: 28.4, y: 13.4, sm: true },
      { act: "r2",     label: "RT Trigger", x: 71.6, y: 13.4, sm: true },
      { act: "l",      label: "LB Bumper",  x: 28.2, y: 20.0, sm: true },
      { act: "r",      label: "RB Bumper",  x: 71.8, y: 20.0, sm: true },
      { act: "up",     label: "D-Pad Up",   x: 38.8, y: 49.8, sm: true },
      { act: "down",   label: "D-Pad Down", x: 38.8, y: 60.4, sm: true },
      { act: "left",   label: "D-Pad Left", x: 35.8, y: 55.1, sm: true },
      { act: "right",  label: "D-Pad Right",x: 41.8, y: 55.1, sm: true },
      { act: "select", label: "Back",       x: 42.6, y: 38.4, sm: true },
      { act: "start",  label: "Start",      x: 57.4, y: 38.4, sm: true },
      { act: "y",      label: "Y Button",   x: 69.8, y: 31.5 },
      { act: "x",      label: "X Button",   x: 65.4, y: 39.4 },
      { act: "b",      label: "B Button",   x: 74.2, y: 39.4 },
      { act: "a",      label: "A Button",   x: 69.8, y: 47.2 }
    ]
  };
  LAYOUTS["3ds"] = LAYOUTS.nds;
  LAYOUTS.wiiu = LAYOUTS.x360;
  LAYOUTS.switch = LAYOUTS.x360;
  LAYOUTS.vita = LAYOUTS.psp;
  LAYOUTS.ps3 = LAYOUTS.ps1;
  LAYOUTS.ps4 = LAYOUTS.ps1;
  LAYOUTS.xbox = LAYOUTS.x360;

  window.OmnisCtrlMap = {
    getLayout: function (sys) {
      return LAYOUTS[sys] || LAYOUTS.snes;
    },
    shortLabel: function (str) {
      if (!str || str === "Unbound") return "—";
      return String(str)
        .replace("D-Pad ↑", "↑").replace("D-Pad ↓", "↓").replace("D-Pad ←", "←").replace("D-Pad →", "→")
        .replace("L-Stick ↑", "L↑").replace("L-Stick ↓", "L↓").replace("L-Stick ←", "L←").replace("L-Stick →", "L→")
        .replace("R-Stick ↑", "R↑").replace("R-Stick ↓", "R↓").replace("R-Stick ←", "R←").replace("R-Stick →", "R→")
        .replace("Cross ✕", "✕").replace("Circle ○", "○").replace("Square □", "□").replace("Triangle △", "△")
        .replace("Menu / Start", "Start").replace("View / Back", "Back").replace("Create / Share", "Share")
        .replace("B (South)", "B").replace("A (East)", "A").replace("Y (West)", "Y").replace("X (North)", "X")
        .replace("ArrowUp", "↑").replace("ArrowDown", "↓").replace("ArrowLeft", "←").replace("ArrowRight", "→")
        .replace(/^Up$/, "↑").replace(/^Down$/, "↓").replace(/^Left$/, "←").replace(/^Right$/, "→")
        .replace("Enter", "Ent").replace("R-Shift", "RSh").replace("L-Shift", "LSh");
    }
  };
})();
