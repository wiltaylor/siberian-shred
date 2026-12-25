// Browser facilities shared by the Pages site and standalone HTML build.
(() => {
  "use strict";
  const boot = document.getElementById("boot");
  const safe = document.getElementById("insets");
  let insets;
  function measureInsets() {
    const css = getComputedStyle(safe);
    insets = [css.paddingTop, css.paddingRight, css.paddingBottom, css.paddingLeft].map(parseFloat);
  }
  measureInsets();
  window.addEventListener("resize", measureInsets);
  const storageKey = "shred.1." + location.pathname.replace(/index\.html$/, "");
  let records;
  try { records = JSON.parse(localStorage.getItem(storageKey)); } catch {}
  let lostFocus = false;
  const held = new Set();
  canvas.addEventListener("keydown", e => held.add(e.code));
  canvas.addEventListener("keyup", e => held.delete(e.code));
  canvas.addEventListener("pointerdown", () => canvas.focus({preventScroll:true}));
  canvas.addEventListener("contextmenu", e => e.preventDefault());
  const release = () => {
    lostFocus = true;
    if (wasm_exports) {
      for (const code of held) wasm_exports.key_up(into_sapp_keycode(code), 0);
      held.clear();
      wasm_exports.mouse_up(0, 0, 0);
    }
  };
  window.addEventListener("blur", release);
  document.addEventListener("visibilitychange", () => {
    if (document.hidden) release();
    if (ctx && document.hidden) ctx.suspend().catch(() => {});
    if (ctx && !document.hidden && unlocked) ctx.resume().catch(() => {});
  });
  // Cap device pixel density on small GPUs. This scale is fixed for the
  // lifetime of the game so touch coordinates also survive an orientation change.
  const scale = Math.min(devicePixelRatio || 1, 2, Math.max(1, 1900 / Math.max(innerWidth, innerHeight)));
  dpi_scale = () => scale;

  let ctx, unlocked = false;
  const effects = [];
  function wake() {
    unlocked = true;
    if (ctx && ctx.state !== "running") ctx.resume().catch(() => {});
  }
  for (const event of ["keydown", "pointerdown", "touchend"]) {
    document.addEventListener(event, wake, {capture:true, passive:true});
  }
  function play(id, volume, loop) {
    const sound = effects[id];
    if (!ctx || !sound) return;
    if (loop) sound.loop = volume;
    if (!sound.clip) return;
    const node = ctx.createBufferSource(), gain = ctx.createGain();
    node.buffer = sound.clip;
    node.loop = !!loop;
    gain.gain.value = volume;
    node.connect(gain).connect(ctx.destination);
    sound.nodes.set(node, gain);
    node.onended = () => {
      node.disconnect();
      gain.disconnect();
      sound.nodes.delete(node);
    };
    node.start();
  }
  function initClip(id, ptr, size) {
    try {
      ctx ??= new (window.AudioContext || window.webkitAudioContext)();
      const item = { nodes:new Map() };
      effects[id] = item;
      ctx.decodeAudioData(wasm_memory.buffer.slice(ptr, ptr + size), clip => {
        item.clip = clip;
        if (item.loop != null) play(id, item.loop, true);
      }, () => console.warn("Game sound unavailable", id));
    } catch { /* Sound is optional on restricted browsers. */ }
  }
  Object.assign(importObject.env, {
    shred_audio_init:initClip,
    shred_play:play,
    shred_gain(id, volume) {
      const item = effects[id];
      if (!item) return;
      if (item.loop != null) item.loop = volume;
      for (const g of item.nodes.values()) g.gain.value = volume;
    },
    shred_stop(id) {
      const item = effects[id];
      if (!item) return;
      item.loop = null;
      for (const node of item.nodes.keys()) node.stop();
    },
    shred_load(i) { return records?.[i] >>> 0; },
    shred_save(ptr) {
      records = Array.from(new Uint32Array(wasm_memory.buffer, ptr, 8));
      try { localStorage.setItem(storageKey, JSON.stringify(records)); } catch {}
    },
    shred_inset(i) { return insets[i] || 0; },
    shred_blur() { const wasBlurred = lostFocus; lostFocus = false; return wasBlurred; },
    shred_touch() { return navigator.maxTouchPoints > 0 && matchMedia("(any-pointer: coarse)").matches; },
    shred_ready() { boot.remove(); },
    shred_fullscreen_available() { return Boolean(document.fullscreenEnabled && canvas.requestFullscreen); },
    shred_fullscreen() {
      if (document.fullscreenElement) document.exitFullscreen().catch(() => {});
      else if (document.fullscreenEnabled) canvas.requestFullscreen().catch(() => {});
    }
  });
  function error(message) {
    boot.textContent = message;
    if (!boot.isConnected) document.body.appendChild(boot);
  }
  async function binary(inline) {
    if (inline) {
      const raw = atob(inline.textContent);
      inline.remove();
      const bytes = new Uint8Array(raw.length);
      for (let i = 0; i < raw.length; i++) bytes[i] = raw.charCodeAt(i);
      return bytes;
    }
    const response = await fetch("./siberian-shred.wasm");
    if (!response.ok) throw Error("Could not load the game");
    return response.arrayBuffer();
  }
  async function start() {
    const inline = document.getElementById("game-data");
    if (!inline && location.protocol === "file:") {
      return error("Serve this folder over HTTP with “just serve”, or open the standalone siberian-shred.html build.");
    }
    if (!window.WebAssembly || !canvas.getContext("webgl", {alpha:false, antialias:true})) {
      return error("Siberian Shred needs WebAssembly and WebGL. Enable graphics acceleration or try another browser.");
    }
    canvas.addEventListener("webglcontextlost", e => {
      e.preventDefault();
      error("Graphics interrupted. Reload the page to restart.");
    });
    const {instance} = await WebAssembly.instantiate(await binary(inline), importObject);
    wasm_exports = instance.exports;
    wasm_memory = wasm_exports.memory;
    if (wasm_exports.crate_version() !== version) throw Error("Mismatched runtime");
    wasm_exports.main();
  }
  start().catch(err => {
    console.error(err);
    error("Could not start Siberian Shred. Reload to try again.");
  });
})();
