/* Omnis Real WebGL2 GPU Shader & CRT Studio (With Live Before/After Split Preview)
 *
 * Renders museum-grade GLSL shaders directly over the live `#emu-screen` canvas
 * on a dedicated WebGL2 overlay canvas `#emu-gl-screen` at 60 FPS with zero core changes:
 *   - trinitron    : Curved Sony Trinitron Aperture Grille CRT + phosphor bloom + vignette
 *   - arcade-bloom : Vibrant Arcade Shadow-Mask CRT + warm scanline glow
 *   - dmg-lcd      : Authentic Game Boy DMG Dot-Matrix pixel grid
 *   - gba-lcd      : GBA RGB subpixel LCD grid + true-color gamma/saturation fix
 *   - ntsc         : Retro Composite NTSC chroma bleed + soft scanlines
 *   - sharp-pixel  : Sharp Bilinear crisp pixel scaling (zero shimmer on any monitor)
 * Plus interactive Before/After Split Slider (drag across screen to compare raw vs GPU shader!)
 */
(function () {
  "use strict";

  var $ = function (id) { return document.getElementById(id); };
  var GPU_MODES = {
    "trinitron": 1,
    "arcade-bloom": 2,
    "dmg-lcd": 3,
    "gba-lcd": 4,
    "ntsc": 5,
    "sharp-pixel": 6,
    "crt": 1,
    "lcd": 4
  };

  var gl = null;
  var prog = null;
  var tex = null;
  var uniforms = {};
  var activeMode = "none";
  var splitOn = false;
  var splitX = 0.5;
  var rafId = 0;
  var startTime = performance.now();

  var VERT_SRC = `#version 300 es
  in vec2 a_pos;
  out vec2 v_uv;
  void main() {
    v_uv = a_pos * 0.5 + 0.5;
    v_uv.y = 1.0 - v_uv.y;
    gl_Position = vec4(a_pos, 0.0, 1.0);
  }`;

  var FRAG_SRC = `#version 300 es
  precision highp float;
  uniform sampler2D u_tex;
  uniform vec2 u_srcSize;
  uniform vec2 u_dstSize;
  uniform int u_mode;
  uniform float u_split;
  uniform float u_time;
  in vec2 v_uv;
  out vec4 outColor;

  vec2 curveUV(vec2 uv, float amt) {
    vec2 c = uv * 2.0 - 1.0;
    vec2 off = abs(c.yx) / amt;
    c = c + c * off * off;
    return c * 0.5 + 0.5;
  }

  vec3 sampleRaw(vec2 uv) {
    return texture(u_tex, clamp(uv, 0.0, 1.0)).rgb;
  }

  void main() {
    // Before/After live split comparison (left side = raw pixels, right side = GPU shader)
    if (u_split > 0.001 && v_uv.x < u_split) {
      vec3 raw = sampleRaw(v_uv);
      if (abs(v_uv.x - u_split) < 2.0 / max(u_dstSize.x, 1.0)) {
        outColor = vec4(1.0, 0.16, 0.34, 1.0);
      } else {
        outColor = vec4(raw, 1.0);
      }
      return;
    }

    vec2 uv = v_uv;
    if (u_mode == 1) {
      // Sony Trinitron Aperture Grille CRT
      uv = curveUV(uv, 5.2);
      if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0) {
        outColor = vec4(0.015, 0.006, 0.01, 1.0);
        return;
      }
      float px = 1.0 / max(u_srcSize.x, 1.0);
      vec3 col;
      col.r = sampleRaw(uv + vec2(px * 0.35, 0.0)).r;
      col.g = sampleRaw(uv).g;
      col.b = sampleRaw(uv - vec2(px * 0.35, 0.0)).b;

      // Subtle phosphor bloom
      vec3 blur = (
        sampleRaw(uv + vec2(px, 0.0)) +
        sampleRaw(uv - vec2(px, 0.0)) +
        sampleRaw(uv + vec2(0.0, 1.0 / max(u_srcSize.y, 1.0))) +
        sampleRaw(uv - vec2(0.0, 1.0 / max(u_srcSize.y, 1.0)))
      ) * 0.25;
      col = mix(col, max(col, blur * 1.18), 0.28);

      // Dynamic Trinitron scanlines
      float scan = sin(uv.y * u_srcSize.y * 3.14159265) * 0.5 + 0.5;
      float lum = dot(col, vec3(0.299, 0.587, 0.114));
      col *= mix(0.66, 1.08, pow(scan, 0.65) + lum * 0.22);

      // Aperture grille RGB triad mask
      float triad = mod(gl_FragCoord.x, 3.0);
      vec3 mask = triad < 1.0 ? vec3(1.06, 0.93, 0.93)
                : triad < 2.0 ? vec3(0.93, 1.06, 0.93)
                              : vec3(0.93, 0.93, 1.06);
      col *= mask;

      // Subtle glass vignette
      vec2 vig = uv * (1.0 - uv);
      col *= clamp(pow(vig.x * vig.y * 16.0, 0.16), 0.55, 1.0);
      outColor = vec4(col, 1.0);
    } else if (u_mode == 2) {
      // Arcade Bloom Shadow-Mask CRT
      uv = curveUV(uv, 6.2);
      if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0) {
        outColor = vec4(0.01, 0.005, 0.008, 1.0);
        return;
      }
      vec3 col = sampleRaw(uv);
      vec2 texel = 1.0 / max(u_srcSize, vec2(1.0));
      vec3 bloom = (
        sampleRaw(uv + vec2(texel.x * 1.4, 0.0)) +
        sampleRaw(uv - vec2(texel.x * 1.4, 0.0)) +
        sampleRaw(uv + vec2(0.0, texel.y * 1.4)) +
        sampleRaw(uv - vec2(0.0, texel.y * 1.4))
      ) * 0.25;
      col = pow(col, vec3(0.92)) * 1.08 + bloom * 0.22;
      float scan = sin(uv.y * u_srcSize.y * 3.14159265) * 0.5 + 0.5;
      col *= mix(0.72, 1.08, scan);
      float dotMask = (mod(floor(gl_FragCoord.x) + floor(gl_FragCoord.y), 2.0) < 0.5) ? 1.04 : 0.94;
      col *= dotMask;
      outColor = vec4(col, 1.0);
    } else if (u_mode == 3) {
      // Authentic Game Boy DMG Dot-Matrix LCD
      vec3 col = sampleRaw(uv);
      vec2 cell = fract(uv * u_srcSize);
      float grid = smoothstep(0.0, 0.11, cell.x) * smoothstep(1.0, 0.89, cell.x)
                 * smoothstep(0.0, 0.11, cell.y) * smoothstep(1.0, 0.89, cell.y);
      float lum = dot(col, vec3(0.299, 0.587, 0.114));
      vec3 dmgDark = vec3(0.06, 0.22, 0.06);
      vec3 dmgLight = vec3(0.61, 0.74, 0.06);
      vec3 lcd = mix(dmgDark, dmgLight, lum);
      vec3 finalCol = mix(col * 0.92, lcd, 0.65);
      finalCol = mix(finalCol * 0.74, finalCol, grid);
      outColor = vec4(finalCol, 1.0);
    } else if (u_mode == 4) {
      // True-Color GBA RGB Subpixel LCD
      vec3 col = sampleRaw(uv);
      // GBA true-color gamma & desaturation correction (matches real AGB/SP screen)
      col = pow(col, vec3(1.18));
      vec3 trueCol = vec3(
        col.r * 0.86 + col.g * 0.10 + col.b * 0.04,
        col.r * 0.06 + col.g * 0.84 + col.b * 0.10,
        col.r * 0.04 + col.g * 0.12 + col.b * 0.84
      );
      vec2 cell = fract(uv * u_srcSize);
      float grid = smoothstep(0.0, 0.09, cell.x) * smoothstep(1.0, 0.91, cell.x)
                 * smoothstep(0.0, 0.09, cell.y) * smoothstep(1.0, 0.91, cell.y);
      trueCol *= mix(0.82, 1.04, grid);
      outColor = vec4(trueCol, 1.0);
    } else if (u_mode == 5) {
      // Composite NTSC Chroma Bleed + Scanlines
      float px = 1.0 / max(u_srcSize.x, 1.0);
      vec3 c0 = sampleRaw(uv);
      vec3 cl = sampleRaw(uv - vec2(px * 0.9, 0.0));
      vec3 cr = sampleRaw(uv + vec2(px * 0.9, 0.0));
      float y = dot(c0, vec3(0.299, 0.587, 0.114));
      vec3 chroma = ((cl + c0 + cr) / 3.0) - vec3(dot((cl + c0 + cr) / 3.0, vec3(0.299, 0.587, 0.114)));
      vec3 col = vec3(y) + chroma * 1.15;
      float scan = sin(uv.y * u_srcSize.y * 3.14159265) * 0.5 + 0.5;
      col *= mix(0.78, 1.06, scan);
      outColor = vec4(col, 1.0);
    } else {
      // Sharp Bilinear Crisp Pixel Upscaler (zero pixel shimmer on non-integer displays)
      vec2 texel = uv * u_srcSize;
      vec2 fl = floor(texel);
      vec2 fr = fract(texel);
      vec2 scale = max(u_dstSize / max(u_srcSize, vec2(1.0)), vec2(1.0));
      vec2 smoothFr = clamp((fr - 0.5) * scale + 0.5, 0.0, 1.0);
      vec2 sharpUV = (fl + smoothFr) / max(u_srcSize, vec2(1.0));
      outColor = vec4(sampleRaw(sharpUV), 1.0);
    }
  }`;

  function compileShader(type, src) {
    var s = gl.createShader(type);
    gl.shaderSource(s, src);
    gl.compileShader(s);
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) {
      console.error("OmnisShader error:", gl.getShaderInfoLog(s));
      return null;
    }
    return s;
  }

  function initGL() {
    if (gl) return true;
    var glCanvas = $("emu-gl-screen");
    if (!glCanvas) return false;
    gl = glCanvas.getContext("webgl2", { alpha: false, antialias: false, preserveDrawingBuffer: false });
    if (!gl) return false;

    var vs = compileShader(gl.VERTEX_SHADER, VERT_SRC);
    var fs = compileShader(gl.FRAGMENT_SHADER, FRAG_SRC);
    if (!vs || !fs) { gl = null; return false; }

    prog = gl.createProgram();
    gl.attachShader(prog, vs);
    gl.attachShader(prog, fs);
    gl.linkProgram(prog);
    if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) {
      gl = null;
      return false;
    }

    var buf = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, buf);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);
    var loc = gl.getAttribLocation(prog, "a_pos");
    gl.enableVertexAttribArray(loc);
    gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0);

    tex = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);

    uniforms = {
      tex: gl.getUniformLocation(prog, "u_tex"),
      srcSize: gl.getUniformLocation(prog, "u_srcSize"),
      dstSize: gl.getUniformLocation(prog, "u_dstSize"),
      mode: gl.getUniformLocation(prog, "u_mode"),
      split: gl.getUniformLocation(prog, "u_split"),
      time: gl.getUniformLocation(prog, "u_time")
    };
    return true;
  }

  function renderFrame() {
    var modeId = GPU_MODES[activeMode] || 0;
    var glCanvas = $("emu-gl-screen");
    var src = $("emu-screen");
    if (!modeId || !gl || !glCanvas || !src || ($("play") && $("play").hidden)) {
      rafId = 0;
      return;
    }
    rafId = requestAnimationFrame(renderFrame);
    if (!src.width || !src.height) return;

    var rect = glCanvas.getBoundingClientRect();
    var dpr = Math.min(window.devicePixelRatio || 1, 2);
    var dw = Math.max(160, Math.round(rect.width * dpr));
    var dh = Math.max(120, Math.round(rect.height * dpr));
    if (glCanvas.width !== dw || glCanvas.height !== dh) {
      glCanvas.width = dw;
      glCanvas.height = dh;
    }

    gl.viewport(0, 0, dw, dh);
    gl.useProgram(prog);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, src);

    gl.uniform1i(uniforms.tex, 0);
    gl.uniform2f(uniforms.srcSize, src.width, src.height);
    gl.uniform2f(uniforms.dstSize, dw, dh);
    gl.uniform1i(uniforms.mode, modeId);
    gl.uniform1f(uniforms.split, splitOn ? splitX : 0.0);
    gl.uniform1f(uniforms.time, (performance.now() - startTime) * 0.001);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
  }

  function applyShader(mode) {
    activeMode = mode || "none";
    var modeId = GPU_MODES[activeMode] || 0;
    var glCanvas = $("emu-gl-screen");
    var splitBar = $("shader-split-bar");
    if (!glCanvas) return;

    if (!modeId) {
      glCanvas.hidden = true;
      if (splitBar) splitBar.hidden = true;
      if (rafId) { cancelAnimationFrame(rafId); rafId = 0; }
      return;
    }
    if (!initGL()) {
      glCanvas.hidden = true;
      return;
    }
    glCanvas.hidden = false;
    if (splitBar) splitBar.hidden = !splitOn;
    if (!rafId) renderFrame();
  }

  function setSplitPreview(enabled, pos) {
    splitOn = !!enabled;
    if (typeof pos === "number") splitX = Math.max(0.05, Math.min(0.95, pos));
    var splitBar = $("shader-split-bar");
    if (splitBar) splitBar.hidden = !(splitOn && (GPU_MODES[activeMode] || 0));
    var slider = $("shader-split-range");
    if (slider) slider.value = String(Math.round(splitX * 100));
  }

  window.OmnisShaders = {
    apply: applyShader,
    setSplit: setSplitPreview,
    isGpuShader: function (m) { return !!(GPU_MODES[m]); },
    init: function () {
      var sl = $("shader-split-range");
      if (sl) sl.addEventListener("input", function () {
        splitX = Math.max(0.05, Math.min(0.95, Number(sl.value) / 100));
      });
      var close = $("shader-split-close");
      if (close) close.addEventListener("click", function () { setSplitPreview(false); });
      var toggle = $("btn-shader-split");
      if (toggle) toggle.addEventListener("click", function () {
        if (!(GPU_MODES[activeMode])) return;
        setSplitPreview(!splitOn, 0.5);
      });
    }
  };
})();
