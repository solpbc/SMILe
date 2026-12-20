// SPDX-License-Identifier: MIT
// Copyright (c) 2026 sol pbc
// Display approximations. Keep the original RGB values in every exported file.
const watches = {
  fr970: ["Forerunner 970", 454, 454, "RGB565", 100],
  venux1: ["Venu X1", 448, 486, "RGB565", 100],
  solar: ["fēnix 8 Solar 47", 260, 260, "64 colors", 200],
  fr55: ["Forerunner 55", 208, 208, "8 colors", 500],
  instinct2: ["Instinct 2", 176, 176, "1 bit", 500],
};
function exchange(m, data, seq) {
  const ptr = m.smile_transfer();
  if (data.length > 65536) fail("use up to 65536 bytes");
  new Uint8Array(m.memory.buffer, ptr, data.length).set(data);
  const n = seq === undefined ? m.scene_unpack(data.length) : m.scene_pack(data.length, seq);
  if (!n) fail("scene conversion failed");
  const result = new Uint8Array(m.memory.buffer, ptr, Math.abs(n));
  if (n < 0) fail(decode.decode(result));
  return result.slice();
}

function palette(rgb, device) {
  const [r, g, b] = rgb;
  if (device === "instinct2") return r * 299 + g * 587 + b * 114 >= 128000 ? "#fff" : "#000";
  const levels = device === "fr55" ? 1 : device === "solar" ? 3 : 31;
  return (
    "rgb(" +
    rgb
      .map((c, i) => {
        const n = levels === 31 && i === 1 ? 63 : levels;
        return Math.round((Math.round((c * n) / 255) * 255) / n);
      })
      .join(",") +
    ")"
  );
}

class CompactPlayer {
  constructor(m, xml, seq, device) {
    this.m = m;
    this.bytes = exchange(m, encode.encode(xml), seq);
    const b = this.bytes;
    this.device = device;
    this.ids = [];
    this.reset();
    for (let i = 12 + 14 * b[3]; i < b.length - 2; i += 12)
      if (b[i + 2]) this.ids.push(String.fromCharCode(b[i + 2]));
    const ink = (i) => palette([b[i], b[i + 1], b[i + 2]], device);
    this.bg = ink(8);
    this.colors = Array.from({ length: b[3] }, (_, i) => ink(14 + i * 14));
    this.collision = this.colors.includes(this.bg);
  }
  reset() {
    this.events = [];
  }
  close() {
    this.reset();
  }
  sample(ms, w, h, events) {
    time(ms);
    const list = this.events.concat(events);
    if (list.length > 64) fail("up to 64 presses");
    const m = this.m,
      ptr = m.smile_transfer();
    new Uint8Array(m.memory.buffer, ptr, this.bytes.length).set(this.bytes);
    const data = new Uint32Array(m.memory.buffer, ptr + 2304, 64 * 4);
    let last = 0;
    for (const [i, [at, id, key, xy]] of list.entries()) {
      time(at);
      if (
        at < last ||
        at > ms ||
        !this.ids.includes(id) ||
        key !== 0 ||
        !Number.isInteger(xy) ||
        xy < 0 ||
        xy > 3201 * 3201 - 1
      )
        fail("invalid compact press");
      last = at;
      data.set([at, Math.floor(at / 4294967296), id.charCodeAt(0), xy], 4 * i);
    }
    const interval = m.scene_sample(this.bytes.length, time(ms), list.length);
    if (interval < 0) fail("invalid compact scene");
    this.events = list;
    return interval === 1 ? watches[this.device][4] : interval;
  }
  draw(canvas, ms, events) {
    const { width: w, height: h } = canvas,
      side = Math.min(w, h);
    const delay = this.sample(ms, w, h, events);
    const b = this.bytes,
      ctx = canvas.getContext("2d");
    const pose = new Float32Array(this.m.memory.buffer, this.m.smile_transfer() + 4096, b[3] * 4);
    const px = (n) => Math.round((n * side) / 200);
    ctx.save();
    ctx.fillStyle = this.bg;
    ctx.fillRect(0, 0, w, h);
    ctx.translate((w - side) / 2, (h - side) / 2);
    ctx.beginPath();
    ctx.rect(0, 0, side, side);
    ctx.clip();
    for (let i = 0; i < b[3]; i++) {
      const p = 12 + i * 14,
        k = b[p],
        j = 4 * i,
        x = px(pose[j]),
        y = px(pose[j + 1]),
        v = pose[j + 2];
      if (k !== 3 && !v) continue;
      ctx.beginPath();
      ctx.fillStyle = ctx.strokeStyle = this.colors[i];
      ctx.lineWidth = Math.max(1, px(b[p + 1]));
      if (k === 3) {
        ctx.moveTo(x, y);
        ctx.lineTo(px(v), px(pose[j + 3]));
      } else ctx.arc(x, y, Math.max(1, px(v)), 0, Math.PI * 2);
      if (k === 1) ctx.fill();
      else ctx.stroke();
    }
    ctx.restore();
    if (this.device === "instinct2") {
      ctx.beginPath();
      ctx.arc(144, 31, 40, 0, Math.PI * 2);
      ctx.lineWidth = 6;
      ctx.strokeStyle = "#444";
      ctx.stroke();
    }
    // Apply the palette after antialiasing on indexed displays.
    if (w <= 260) {
      const im = ctx.getImageData(0, 0, w, h),
        d = im.data;
      for (let j = 0; j < d.length; j += 4) {
        if (w === 176)
          d[j] =
            d[j + 1] =
            d[j + 2] =
              d[j] * 299 + d[j + 1] * 587 + d[j + 2] * 114 >= 128000 ? 255 : 0;
        else
          for (let k = j; k < j + 3; k++) {
            const step = w === 260 ? 85 : 255;
            d[k] = Math.round(d[k] / step) * step;
          }
      }
      ctx.putImageData(im, 0, 0);
    }
    return delay ? ms + delay : 0;
  }
}
