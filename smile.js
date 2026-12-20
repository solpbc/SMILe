// SPDX-License-Identifier: MIT
// Copyright (c) 2026 sol pbc
// One module can back many independent players. Keep pointers inside this file.
const encode = new TextEncoder(),
  decode = new TextDecoder();
export const properties = Object.freeze([
  "begin",
  "rotate",
  "fillOpacity",
  "strokeOpacity",
  "scale",
  "translateX",
  "translateY",
  "opacity",
  "fill",
  "stroke",
  "x",
  "y",
  "radius",
  "width",
  "height",
  "strokeWidth",
  "end",
  "scaleLocal",
]);
const fail = (message) => {
  throw new Error(message);
};
const time = (ms) => {
  if (!Number.isInteger(ms) || ms < 0 || ms > 1e12)
    fail("use whole milliseconds from 0 through 10¹².");
  return BigInt(ms);
};
export async function compile(bytes) {
  if (bytes === undefined) {
    const response = await fetch(new URL("smile.wasm", import.meta.url));
    if (!response.ok) fail("could not load smile.wasm");
    bytes = await response.arrayBuffer();
  }
  const module = bytes instanceof WebAssembly.Module ? bytes : await WebAssembly.compile(bytes);
  return (xml, options) => new Player(module, xml, options);
}

function pathFrom(a) {
  const path = new Path2D();
  for (let i = 0; i < a.length;) {
    switch (a[i++]) {
      case 0:
        path.moveTo(a[i++], a[i++]);
        break;
      case 1:
        path.lineTo(a[i++], a[i++]);
        break;
      case 2:
        path.bezierCurveTo(a[i++], a[i++], a[i++], a[i++], a[i++], a[i++]);
        break;
      case 3:
        path.quadraticCurveTo(a[i++], a[i++], a[i++], a[i++]);
        break;
      case 4:
        path.closePath();
        break;
      default:
        fail("unknown path command");
    }
  }
  return path;
}
function surface(w, h) {
  const c = document.createElement("canvas");
  c.width = w;
  c.height = h;
  return c.getContext("2d") ?? fail("Canvas 2D unavailable");
}
function bitmap(pixels, w, h) {
  const c = surface(w, h),
    image = c.createImageData(w, h);
  // The native layer is premultiplied. ImageData wants straight RGBA.
  for (let i = 0; i < pixels.length; i += 4) {
    const a = pixels[i + 3];
    if (!a) continue;
    for (let j = i; j < i + 3; j++) image.data[j] = (pixels[j] * 255) / a;
    image.data[i + 3] = a;
  }
  c.putImageData(image, 0, 0);
  return c.canvas;
}
function ink(c, r, k, rows) {
  const rgb = r[k];
  c.globalCompositeOperation = rgb === -2 ? "destination-out" : "source-over";
  c.globalAlpha = r[k + 1];
  if (rgb <= -3) {
    const first = -3 - rgb, g = rows[first], box = g[17], rect = r[6] === 4;
    const rx = r[9], ry = r[6] === 1 ? rx : r[10];
    const x = box ? r[7] - (rect ? 0 : rx) : 0, y = box ? r[8] - (rect ? 0 : ry) : 0;
    const w = box ? rx * (rect ? 1 : 2) : 1, h = box ? ry * (rect ? 1 : 2) : 1;
    const a = x + g[7] * w, b = y + g[8] * h;
    const gradient = g[16]
      ? c.createRadialGradient(a, b, 0, a, b, g[9] * w)
      : c.createLinearGradient(a, b, x + g[9] * w, y + g[10] * h);
    for (let i = first + 1; i < g[23]; i++) {
      const stop = rows[i], color = stop[11];
      gradient.addColorStop(stop[7], `rgba(${color >> 16},${color >> 8 & 255},${color & 255},${stop[12]})`);
    }
    return gradient;
  }
  return "#" + Math.max(rgb, 0).toString(16).padStart(6, "0");
}
function mark(c, r, item, rows) {
  const kind = r[6],
    x = r[7],
    y = r[8],
    w = r[9],
    h = r[10];
  if (kind === 5) {
    c.drawImage(item, x, y, w, h);
    return;
  }
  if (kind === 6) {
    if (r[11] < 0) return;
    c.fillStyle = ink(c, r, 11, rows);
    c.font =
      (r[18] ? "italic " : "") +
      (r[17] ? "bold " : "") +
      w +
      "px " +
      ['"Times New Roman", "Liberation Serif", serif', "sans-serif", "monospace"][r[16]];
    c.textAlign = ["left", "center", "right"][h];
    c.textBaseline = "alphabetic";
    c.fillText(item, x, y);
    return;
  }
  if (kind !== 2) {
    if (!w || (!h && kind !== 1)) return;
    item = new Path2D();
    if (kind === 4)
      item.roundRect(x, y, w, h, [{ x: Math.min(r[23], w / 2), y: Math.min(r[23], h / 2) }]);
    else item.ellipse(x, y, w, kind === 1 ? w : h, 0, 0, Math.PI * 2);
  }
  if (r[11] !== -1 && r[12] > 0) {
    c.fillStyle = ink(c, r, 11, rows);
    c.fill(item, r[18] ? "evenodd" : "nonzero");
  }
  if (r[13] !== -1 && r[14] > 0 && r[15] > 0) {
    c.strokeStyle = ink(c, r, 13, rows);
    c.lineWidth = r[15];
    c.lineCap = ["butt", "round", "square"][r[16]];
    c.lineJoin = ["miter", "round", "bevel"][r[17]];
    c.miterLimit = r[22];
    c.setLineDash(r[19] + r[20] > 0 ? [r[19], r[20]] : []);
    c.lineDashOffset = r[21];
    c.stroke(item);
  }
}

class Player {
  #m;
  #h;
  #size;
  #cache = [];
  #pool = [];
  #labels = new Map();
  constructor(module, xml, { mode = "strict", color = 0 } = {}) {
    if (!["strict", "loose"].includes(mode)) fail("choose strict or loose.");
    if (!Number.isInteger(color) || color < 0 || color > 0xffffff) fail("expected RGB color");
    if (typeof xml !== "string" && !(xml instanceof Uint8Array)) fail("expected SVG text or bytes");
    if (xml.length > 65536) fail("expected up to 65536 bytes");
    const bytes = typeof xml === "string" ? encode.encode(xml) : xml;
    if (bytes.length > 65536) fail("expected up to 65536 bytes");
    const m = (this.#m = new WebAssembly.Instance(module).exports);
    this.#size = m.smile_transfer();
    this.#h = m.smile_open_with(this.#write(bytes), bytes.length, Number(mode === "loose"), color);
    try {
      this.#check();
      [this.title, this.description, this.warnings] = [0, 1, 2].map((i) =>
        decode.decode(this.#view("info", i)),
      );
      this.#rows().forEach((r, i) => {
        if (r[6] === 2 && !r[23]) this.#cache[i] = pathFrom(this.#view("span", i));
        if (r[6] === 5) this.#cache[i] = bitmap(this.#view("pixels", i), r[16], r[17]);
        if (r[6] === 6) {
          this.#cache[i] = decode.decode(this.#view("text", i));
          this.#labels.set(i, this.#cache[i]);
        }
      });
    } catch (e) {
      this.close();
      throw e;
    }
  }
  #live() {
    if (!this.#h) fail("player closed");
  }
  #check() {
    const p = this.#m.smile_error(this.#h);
    const bytes = new Uint8Array(this.#m.memory.buffer, p);
    if (bytes[0]) fail(decode.decode(bytes.subarray(0, bytes.indexOf(0))));
  }
  #write(bytes) {
    const p = this.#size + 4;
    new Uint8Array(this.#m.memory.buffer, p, bytes.length).set(bytes);
    return p;
  }
  #view(key, i) {
    const p = this.#m["smile_" + key](this.#h, i, this.#size);
    const memory = this.#m.memory.buffer,
      n = new Uint32Array(memory, this.#size, 1)[0];
    return key === "span" ? new Float32Array(memory, p, n) : new Uint8Array(memory, p, n);
  }
  #rows() {
    const data = this.#view("span", -1);
    return Array.from({ length: data.length / 24 }, (_, i) => data.subarray(i * 24, i * 24 + 24));
  }
  reset() {
    this.#live();
    this.#m.smile_reset(this.#h);
    for (const [i, text] of this.#labels) this.#cache[i] = text;
  }
  setText(id, text) {
    this.#live();
    if (typeof id !== "string" || !/^[a-zA-Z0-9_-]{1,63}$/.test(id) ||
        typeof text !== "string" || text.length > 256 || /[\uD800-\uDFFF]/u.test(text))
      fail("invalid label");
    const name = encode.encode(id + "\0"), value = encode.encode(text);
    const p = this.#write(name);
    new Uint8Array(this.#m.memory.buffer, p + name.length, value.length).set(value);
    const i = this.#m.smile_set_text(this.#h, p, p + name.length, value.length);
    if (i < 0) this.#check();
    this.#cache[i] = text;
  }
  close() {
    if (this.#h) this.#m.smile_close(this.#h);
    this.#h = 0;
    this.#m = null;
    this.#cache = [];
    this.#labels.clear();
    this.#pool = [];
  }
  snapshot() {
    this.#live();
    return this.#rows().map((row, i) => ({
      row: Array.from(row),
      path: row[6] === 2 ? Array.from(this.#view("span", i)) : [],
    }));
  }
  sample(ms, width, height, events = []) {
    this.#live();
    const at = time(ms);
    if (![width, height].every((x) => Number.isFinite(x) && x > 0 && x <= 8192))
      fail("invalid drawing size");
    if (!Array.isArray(events) || events.length > 64 || !events.every(Array.isArray))
      fail("use up to 64 inputs.");
    const batch = events.map(([t, id, k, v = 0]) => {
      if (typeof id !== "string" || !/^[\x21-\x7e]{1,63}$/.test(id)) fail("invalid input ID");
      if (typeof k === "string") k = properties.indexOf(k);
      if (
        !Number.isInteger(k) ||
        !properties[k] ||
        !Number.isFinite(Math.fround(v)) ||
        typeof v !== "number"
      )
        fail("invalid input");
      return [time(t), encode.encode(id + "\0"), k, v];
    });
    const m = this.#m;
    for (const [t, id, k, v] of batch)
      if (m.smile_queue(this.#h, t, this.#write(id), k, v)) this.#check();
    const wake = Number(m.smile_draw(this.#h, at, width, height));
    if (wake < -1) this.#check();
    return wake;
  }
  draw(canvas, ms, events = [], side = Math.min(canvas.width, canvas.height)) {
    const { width, height } = canvas;
    if (!width || !height || width > 2048 || height > 2048 || side > Math.min(width, height))
      fail("expected a canvas up to 2048 pixels per side.");
    const c = canvas.getContext("2d") ?? fail("Canvas 2D unavailable");
    const wake = this.sample(ms, side, side, events);
    const rows = this.#rows(),
      x = (width - side) / 2,
      y = (height - side) / 2;
    const render = (ctx, start, end, depth) => {
      for (let i = start; i < end;) {
        const index = i++,
          r = rows[index],
          kind = r[6];
        if (kind === 11 || (kind === 0 && !r[7])) {
          i = r[23];
          continue;
        }
        ctx.save();
        ctx.setTransform(r[0], r[1], r[2], r[3], r[4] + x, r[5] + y);
        if (kind > 0 && kind < 7) {
          const item =
            kind === 2 && r[23] ? pathFrom(this.#view("span", index)) : this.#cache[index];
          mark(ctx, r, item, rows);
        } else {
          if (kind >= 7 && kind <= 9) {
            ctx.beginPath();
            if (kind === 8) ctx.arc(r[7], r[8], r[9], 0, Math.PI * 2);
            else ctx.rect(r[7], r[8], r[9], r[10]);
            ctx.clip();
          } else if (r[9] > 0) {
            ctx.beginPath();
            ctx.rect(0, 0, r[9], r[10]);
            ctx.clip();
          }
          if (kind === 9 || kind === 10 || (kind === 0 && r[7] < 1)) {
            let layer = this.#pool[depth];
            if (!layer || layer.canvas.width !== width || layer.canvas.height !== height)
              layer = this.#pool[depth] = surface(width, height);
            layer.clearRect(0, 0, width, height);
            render(layer, i, r[23], depth + 1);
            ctx.resetTransform();
            if (kind === 10) ctx.globalCompositeOperation = "destination-out";
            ctx.globalAlpha = kind === 9 ? 1 : r[7];
            ctx.drawImage(layer.canvas, 0, 0);
          } else render(ctx, i, r[23], depth);
          i = r[23];
        }
        ctx.restore();
      }
    };
    c.save();
    try {
      c.resetTransform();
      c.clearRect(0, 0, width, height);
      c.beginPath();
      c.rect(x, y, side, side);
      c.clip();
      render(c, 0, rows.length, 0);
    } finally {
      c.restore();
    }
    return wake;
  }
}

// One clock for the component and the playground. The transport owns its player.
export class Transport {
  #player;
  #canvas;
  #frame;
  #timeout;
  #watch;
  #last = null;
  #cursor = 0;
  #trace = [];
  #visible = true;
  #playing = false;
  #rate = 1;
  #fps = 60;
  #ms = 0;
  #side;
  #notify;
  #fault;
  #wake = 0;
  #disposed = false;
  constructor(player, canvas, notify = () => {}, fault = console.error) {
    this.#player = player;
    this.#canvas = canvas;
    this.#notify = notify;
    this.#fault = fault;
    this.#watch = new IntersectionObserver(([entry]) => {
      this.#settle();
      this.#visible = entry.isIntersecting;
      this.#resume();
    });
    this.#watch.observe(canvas);
    document.addEventListener("visibilitychange", this.#visibility);
  }
  get playing() {
    return this.#playing;
  }
  get ms() {
    return this.#ms;
  }
  get wake() {
    return this.#wake;
  }
  get events() {
    return this.#trace.map((e) => e.slice());
  }
  get rate() {
    return this.#rate;
  }
  set rate(v) {
    if (!(v > 0 && v <= 16)) fail("invalid speed");
    this.#settle();
    this.#rate = v;
    this.#resume();
  }
  get fps() {
    return this.#fps;
  }
  set fps(v) {
    if (!(v >= 1 && v <= 120)) fail("invalid frame rate");
    this.#settle();
    this.#fps = v;
    this.#resume();
  }
  fit(side) {
    this.#side = side;
    this.#settle();
    this.seek(this.#ms);
  }
  #cancel() {
    cancelAnimationFrame(this.#frame);
    clearTimeout(this.#timeout);
  }
  // Null means the clock was suspended. Until the visibility callback fires
  // the previous interval counts, even when no draw was requested.
  #settle() {
    if (this.#last === null) return;
    const elapsed = Math.floor((performance.now() - this.#last) * this.#rate);
    if (elapsed > 0) {
      this.#last += elapsed / this.#rate;
      this.#paint(Math.min(1e12, this.#ms + elapsed));
    }
  }
  #visibility = () => {
    this.#settle();
    this.#resume();
  };
  #resume = () => {
    this.#cancel();
    this.#last = this.#playing && this.#visible && !document.hidden ? performance.now() : null;
    this.#schedule();
  };
  #schedule() {
    if (this.#last === null || this.#disposed) return;
    const next = this.#trace[this.#cursor]?.[0] ?? Infinity;
    const due =
      this.#wake === -1 ? this.#ms + (1000 * this.#rate) / this.#fps : this.#wake || Infinity;
    const delay = (Math.min(next, due) - this.#ms) / this.#rate;
    if (!Number.isFinite(delay)) return;
    const request = () => {
      this.#frame = requestAnimationFrame(this.#tick);
    };
    if (delay > 25) this.#timeout = setTimeout(request, Math.min(delay - 12, 2e9));
    else request();
  }
  #tick = (now) => {
    if (this.#last === null || this.#disposed || document.hidden || !this.#visible) return;
    const delta = now - this.#last;
    if (delta < 1000 / this.#fps - 0.5) {
      this.#frame = requestAnimationFrame(this.#tick);
      return;
    }
    const step = Math.floor(delta * this.#rate);
    if (!step) {
      this.#frame = requestAnimationFrame(this.#tick);
      return;
    }
    this.#last += step / this.#rate;
    try {
      this.#paint(this.#ms + step);
      this.#schedule();
    } catch (e) {
      this.#last = null;
      this.pause();
      this.#fault(e);
    }
  };
  #paint(ms) {
    let end = this.#cursor;
    while (end < this.#trace.length && this.#trace[end][0] <= ms) end++;
    this.#wake = this.#player.draw(
      this.#canvas,
      ms,
      this.#trace.slice(this.#cursor, end),
      this.#side,
    );
    this.#ms = ms;
    this.#cursor = end;
    this.#notify(this);
  }
  seek(ms) {
    time(ms);
    if (ms < this.#ms) {
      this.#player.reset();
      this.#cursor = 0;
    }
    this.#paint(ms);
    this.#resume();
  }
  play() {
    if (this.#playing) return;
    this.#playing = true;
    this.#resume();
  }
  pause() {
    this.#settle();
    this.#last = null;
    this.#playing = false;
    this.#cancel();
  }
  // Validate a complete trace before replacing the current one, including future
  // events. Restore the old state on failure. Ties retain insertion order.
  replace(events) {
    if (!Array.isArray(events) || events.length > 64 || !events.every(Array.isArray))
      fail("a watch trace holds at most 64 inputs.");
    const list = events.map((e) => e.slice());
    this.#player.reset();
    try {
      this.#player.sample(list.at(-1)?.[0] ?? 0, 200, 200, list);
    } finally {
      this.#player.reset();
      this.#cursor = 0;
      this.#paint(this.#ms);
    }
    this.#trace = list;
    this.#player.reset();
    this.#cursor = 0;
    this.seek(0);
  }
  input(id, key, value = 0) {
    if (this.#trace.length >= 64)
      fail("trace full. save the trace if you want to keep it, then clear it.");
    this.#settle();
    const event = [this.#ms, id, key, value];
    this.#wake = this.#player.draw(this.#canvas, this.#ms, [event], this.#side);
    this.#trace.splice(this.#cursor++, 0, event);
    this.#notify(this);
    this.#resume();
  }
  close() {
    this.#last = null;
    this.pause();
    this.#disposed = true;
    this.#watch.disconnect();
    document.removeEventListener("visibilitychange", this.#visibility);
    this.#player.close();
  }
}

let defaultEngine;
export class SmilePlayer extends HTMLElement {
  static observedAttributes = ["src", "mode", "color", "size", "shape", "autoplay"];
  #canvas = document.createElement("canvas");
  #request;
  #clock;
  #loading;
  constructor() {
    super();
    const style = document.createElement("style");
    style.textContent = ":host{display:inline-block;width:240px;max-width:100%}";
    this.attachShadow({ mode: "open" }).append(style, this.#canvas);
    this.#canvas.style.cssText = "display:block;width:100%;height:auto;background:black";
  }
  get clock() {
    return this.#clock;
  }
  get ready() {
    return this.#loading;
  }
  connectedCallback() {
    this.#load();
  }
  disconnectedCallback() {
    this.#request?.abort();
    this.#clock?.close();
    this.#clock = undefined;
    this.#loading = undefined;
    this.#canvas.width = this.#canvas.width;
  }
  attributeChangedCallback(name, old, v) {
    if (!this.isConnected || old === v) return;
    if (name === "autoplay") {
      if (v === null) this.pause();
      else if (!matchMedia("(prefers-reduced-motion: reduce)").matches) this.play();
    } else this.#load();
  }
  #error = (e) => this.dispatchEvent(new CustomEvent("smile-error", { detail: e.message }));
  #load() {
    this.disconnectedCallback();
    if (!this.hasAttribute("src")) return;
    const request = (this.#request = new AbortController());
    this.#loading = this.#start(request);
    this.#loading.catch((e) => {
      if (!request.signal.aborted) this.#error(e);
    });
  }
  async #start(request) {
    const size = Number(this.getAttribute("size") ?? 360);
    const color = this.getAttribute("color") ?? "#000000";
    if (!Number.isInteger(size) || size < 1 || size > 2048 || !/^#[\da-f]{6}$/i.test(color))
      fail("use a size from 1 to 2048 and a six-digit hex color.");
    const url = new URL(this.getAttribute("src"), this.baseURI);
    if (!["http:", "https:", "blob:"].includes(url.protocol)) fail("expected an HTTP or blob URL");
    const response = await fetch(url, { signal: request.signal });
    if (!response.ok) fail("could not load SVG");
    const reader = response.body.getReader(),
      bytes = new Uint8Array(65536);
    let n = 0;
    for (;;) {
      const { done, value } = await reader.read();
      if (done) break;
      if (n + value.length > bytes.length) {
        await reader.cancel();
        fail("expected up to 65536 bytes");
      }
      bytes.set(value, n);
      n += value.length;
    }
    defaultEngine ??= compile().catch((e) => {
      defaultEngine = undefined;
      throw e;
    });
    const create = await defaultEngine;
    request.signal.throwIfAborted();
    const p = create(bytes.subarray(0, n), {
      mode: this.getAttribute("mode") ?? "strict",
      color: parseInt(color.slice(1), 16),
    });
    this.#canvas.width = this.#canvas.height = size;
    this.#canvas.style.borderRadius = this.getAttribute("shape") === "round" ? "50%" : "0";
    this.#canvas.setAttribute("role", "img");
    this.#canvas.setAttribute("aria-label", p.title || p.description || "SVG animation");
    const clock = (this.#clock = new Transport(p, this.#canvas, undefined, this.#error));
    try {
      clock.seek(0);
    } catch (e) {
      clock.close();
      this.#clock = undefined;
      throw e;
    }
    if (this.hasAttribute("autoplay") && !matchMedia("(prefers-reduced-motion: reduce)").matches)
      this.play();
    this.dispatchEvent(
      new CustomEvent("smile-ready", {
        detail: { title: p.title, description: p.description, warnings: p.warnings },
      }),
    );
    return clock;
  }
  play() {
    this.#clock?.play();
  }
  pause() {
    this.#clock?.pause();
  }
}
if (!customElements.get("smile-player")) customElements.define("smile-player", SmilePlayer);
