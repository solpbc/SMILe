// SPDX-License-Identifier: MIT
// Copyright (c) 2026 sol pbc
const [groups, examples] = BUNDLED_EXAMPLES;
const $ = (id) => document.getElementById(id);
const source = $("xml"),
  screenView = $("screen"),
  editor = $("syntax");
const originalPage = "<!doctype html>\n" + document.documentElement.outerHTML;
const reduced = matchMedia("(prefers-reduced-motion: reduce)");
const sizes = { apple: [416, 496], wear: [454, 454], square: [360, 360] };
let create,
  clock,
  example = "",
  revision = 0,
  delay,
  baseline = "",
  reference;
let wantsPlay = !reduced.matches,
  activeTrace = [];
let side = 360;

function element(tag, text) {
  const e = document.createElement(tag);
  if (text !== undefined) e.textContent = text;
  return e;
}
function message(text = "") {
  $("message").textContent = text;
  $("message").hidden = !text;
}
function guard(fn) {
  return (...args) => {
    message();
    try {
      return fn(...args);
    } catch (e) {
      message(e.message);
    }
  };
}
function download(name, text, type) {
  const a = element("a");
  a.href = URL.createObjectURL(new Blob([text], { type }));
  a.download = name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 30000);
}
function format(text) {
  editor.replaceChildren();
  // All source and diagnostics stay plain text, including markup in metadata.
  if (text.length <= 65536) {
    const token = /<\/?[\w:-]+|"[^"]*"|'[^']*'/g;
    let offset = 0;
    for (const m of text.matchAll(token)) {
      editor.append(text.slice(offset, m.index), element(m[0][0] === "<" ? "b" : "i", m[0]));
      offset = m.index + m[0].length;
    }
    editor.append(text.slice(offset) + "\n");
  }
  source.style.color = text.length > 65536 ? "white" : "";
  source.onscroll();
}
source.onscroll = () => {
  editor.scrollTop = source.scrollTop;
  editor.scrollLeft = source.scrollLeft;
};
function parseTrace(text) {
  if (!text.trim()) return [];
  return text
    .trim()
    .split(/\r?\n/)
    .map((line, i) => {
      const fields = line.trim().split(/\s+/),
        [ms, id, k, v] = fields;
      if (fields.length !== 4 || !/^\d+$/.test(ms) || !/^\d+$/.test(k) || !Number.isFinite(+v))
        fail("invalid trace row " + (i + 1));
      return [+ms, id, +k, +v];
    });
}
function traceText() {
  return activeTrace.map((e) => e.join(" ") + "\n").join("");
}
function showTrace() {
  if (clock) activeTrace = clock.events;
  $("count").textContent = activeTrace.length + " / 64";
  $("trace").textContent = traceText();
  $("export").disabled = $("clear").disabled = !activeTrace.length;
  $("replay").disabled = !clock || !activeTrace.length;
  $("hostTab").textContent =
    "host inputs" + (activeTrace.length ? " (" + activeTrace.length + ")" : "");
  $("end").value = Math.min(
    1e9,
    Math.max(+$("end").value, Math.ceil((activeTrace.at(-1)?.[0] ?? 0) / 1000) + 1),
  );
}
function status() {
  $("play").textContent = clock?.playing ? "pause" : "play";
}
function frame(c) {
  const ms = c.ms;
  if (document.activeElement !== $("end") && ms > +$("end").value * 1000)
    $("end").value = Math.ceil(ms / 1000) + 5;
  $("seek").max = Math.max(1000, +$("end").value * 1000);
  $("seek").value = ms;
  $("time").textContent = (ms / 1000).toFixed(3) + " s";
  $("wake").textContent =
    c.wake < 0 ? "animating" : c.wake === 0 ? "idle" : "wake " + c.wake + " ms";
  if (reference) reference.setCurrentTime(ms / 1000);
}
function playing(run) {
  wantsPlay = run;
  if (clock) run ? clock.play() : clock.pause();
  status();
}
function seek(ms) {
  if (!clock) return;
  playing(false);
  clock.seek(Math.max(0, ms));
}
function changeFit() {
  const name = $("device").value,
    [w, h] = sizes[name];
  screenView.width = w;
  screenView.height = h;
  $("case").className = $("browser").className = name;
  const space = Math.min(w, h) - 2 * Math.max(0, Math.min(150, +$("inset").value));
  side = Math.floor(space / ($("safe").checked && name === "wear" ? Math.SQRT2 : 1));
  $("state").textContent = side + " px";
  const zoom = $("zoom").value;
  $("stage").classList.toggle("zoom", zoom !== "fit");
  if (zoom === "fit") $("stage").style.removeProperty("--diameter");
  else
    $("stage").style.setProperty(
      "--diameter",
      (w * (zoom === "large" ? 2 : 1)) / devicePixelRatio + "px",
    );
  for (const box of [$("case"), $("browser")]) {
    box.style.width = zoom === "fit" ? "100%" : "var(--diameter)";
  }
  const view = $("browser").firstElementChild;
  view.style.width = (side / w) * 100 + "%";
  view.style.height = (side / h) * 100 + "%";
  view.style.left = (1 - side / w) * 50 + "%";
  view.style.top = (1 - side / h) * 50 + "%";
  clock?.fit(side);
}
function comparison(on) {
  reference = null;
  const view = $("browser").firstElementChild;
  view.onload = null;
  view.removeAttribute("srcdoc");
  // Only the immutable bundle reaches the DOM reference renderer.
  const trusted = examples[example]?.[0];
  const allowed = !!trusted && trusted === source.value && !!clock;
  $("compare").disabled = !allowed;
  $("compare").title = allowed
    ? "compare the bundled drawing"
    : "comparison needs an unedited example";
  on = on && allowed;
  $("compare").setAttribute("aria-pressed", String(on));
  $("stage").classList.toggle("comparing", on);
  $("browserUnit").hidden = $("refNote").hidden = !on;
  if (!on) return;
  $("refNote").textContent =
    "the browser follows the playhead without host inputs. compare uses bundled examples only.";
  view.onload = () => {
    const svg = view.contentDocument?.querySelector("svg");
    if (!svg || !clock) return;
    if (!svg.hasAttribute("viewBox")) {
      svg.setAttribute(
        "viewBox",
        "0 0 " +
          parseFloat(svg.getAttribute("width")) +
          " " +
          parseFloat(svg.getAttribute("height")),
      );
    }
    reference = svg;
    svg.pauseAnimations();
    svg.setCurrentTime(clock.ms / 1000);
  };
  view.srcdoc =
    "<style>body{margin:0;background:black;color:" +
    $("ink").value +
    "}svg{display:block;width:100%;height:100%}</style>" +
    trusted;
}
function reveal() {
  screenView.scrollIntoView({ block: "nearest", inline: "nearest" });
}
function send(id, k, v) {
  clock.input(id, k, v);
  showTrace();
  if (k === 0 || k === 16) {
    reveal();
    playing(true);
  }
}
function action(title, fn) {
  const b = element("button", title);
  b.onclick = guard(fn);
  return b;
}
function controls(probe, events) {
  const defaults = new Map(events.map((e) => [e[1], e[2]]));
  const root = $("inputs");
  root.replaceChildren();
  // IDs are hints only. Ask the real player which operations are legal.
  const ids = new Set(
    Array.from(source.value.matchAll(/\bid\s*=\s*["']([^"']{1,63})["']/g), (m) => m[1]),
  );
  for (const id of Array.from(ids).slice(0, 384)) {
    const choices = [];
    for (let k = 0; k < properties.length; k++) {
      try {
        probe.sample(0, 200, 200, [[0, id, k, 1]]);
        choices.push(k);
      } catch {}
      probe.reset();
    }
    if (!choices.length) continue;
    const block = element("div");
    block.append(element("strong", id));
    if (choices.includes(0)) {
      block.append(
        action("begin", () => send(id, 0, 0)),
        " ",
        action("end", () => send(id, 16, 0)),
      );
    } else {
      const pick = element("select"),
        fields = element("label");
      pick.setAttribute("aria-label", id + " property");
      for (const k of choices) pick.append(new Option(properties[k], k));
      if (choices.includes(defaults.get(id))) pick.value = defaults.get(id);
      function show() {
        const k = +pick.value;
        fields.replaceChildren();
        if (k === 8 || k === 9) {
          const input = element("input");
          input.type = "color";
          input.value = $("ink").value;
          input.onchange = guard(() => send(id, k, parseInt(input.value.slice(1), 16)));
          fields.append("color", input);
          return;
        }
        const slider = element("input"),
          value = element("input");
        const [min, max, step] =
          k === 1
            ? [-180, 180, 1]
            : [2, 3, 7].includes(k)
              ? [0, 1, 0.01]
              : k === 4 || k === 17
                ? [0, 4, 0.01]
                : k >= 12
                  ? [0, 256, 1]
                  : [-200, 200, 1];
        slider.type = "range";
        value.type = "number";
        slider.setAttribute("aria-label", id + " " + properties[k]);
        value.setAttribute("aria-label", id + " value");
        Object.assign(slider, { min, max, step });
        value.step = "any";
        value.value = slider.value = [2, 3, 4, 7, 17].includes(k) ? 1 : 0;
        slider.oninput = () => (value.value = slider.value);
        slider.onchange = guard(() => send(id, k, +slider.value));
        value.onchange = guard(() => {
          slider.value = value.value;
          send(id, k, value.valueAsNumber);
        });
        fields.append(slider, value);
      }
      pick.onchange = show;
      show();
      block.append(pick, fields);
    }
    root.append(block);
  }
  if (!root.children.length)
    root.append(
      element("p", "add an ID to a shape, a group or a manual animation to control it here."),
    );
}
function dispose() {
  clock?.close();
  clock = null;
  reference = null;
  screenView.getContext("2d").clearRect(0, 0, screenView.width, screenView.height);
  $("inputs").replaceChildren();
  $("wake").textContent = "";
  $("time").textContent = "0.000 s";
  $("seek").value = 0;
  for (const id of ["play", "back", "next", "start", "seek", "import"]) $(id).disabled = true;
  showTrace();
  status();
}
function load(events = [], at = 0) {
  clearTimeout(delay);
  const compare = $("compare").getAttribute("aria-pressed") === "true";
  activeTrace = events;
  dispose();
  message();
  const xml = source.value;
  format(xml);
  $("bytes").textContent = encode.encode(xml).length.toLocaleString() + " B";
  const options = { mode: $("mode").value, color: parseInt($("ink").value.slice(1), 16) };
  try {
    const player = create(xml, options);
    controls(player, events);
    const nodes = player.snapshot().length;
    clock = new Transport(player, screenView, frame, (e) => {
      status();
      message(e.message);
    });
    clock.rate = parseFloat($("rate").value);
    clock.fps = parseInt($("fps").value);
    changeFit();
    try {
      clock.replace(events);
    } catch (e) {
      clock.close();
      clock = null;
      fail(
        "the recorded inputs no longer fit. in host inputs, save the trace if you want to keep it, then clear it. " +
          e.message,
      );
    }
    clock.seek(at);
    $("result").textContent =
      player.warnings ||
      [
        options.mode === "strict" ? "strict passed" : "loose loaded",
        nodes + " drawing rows",
        player.title,
        player.description,
      ]
        .filter(Boolean)
        .join(" · ");
    $("result").classList.toggle("warn", !!player.warnings);
    for (const id of ["play", "back", "next", "start", "seek", "import"]) $(id).disabled = false;
    showTrace();
    playing(wantsPlay);
  } catch (e) {
    dispose();
    $("result").textContent = e.message;
    $("result").classList.add("warn");
  }
  comparison(compare);
}
function tab(host) {
  $("hostTab").setAttribute("aria-pressed", String(host));
  $("sourceTab").setAttribute("aria-pressed", String(!host));
  $("hostPanel").hidden = !host;
  $("sourcePanel").hidden = host;
}
function choose(name) {
  revision++;
  example = name;
  $("examples").value = name;
  const [xml, events] = examples[name];
  baseline = source.value = xml;
  source.scrollTop = source.scrollLeft = 0;
  $("end").value = 6;
  load(parseTrace(events));
  tab(!!events);
}
async function read(file, trace) {
  if (!file) return;
  const rev = ++revision;
  try {
    if (file.size > 65536) fail("choose a file up to 65536 bytes.");
    const text = decodeFile.decode(await file.arrayBuffer());
    if (rev !== revision) return;
    message();
    if (trace) {
      clock.replace(parseTrace(text));
      showTrace();
      playing(false);
    } else {
      example = "";
      $("examples").value = "";
      baseline = source.value = text;
      load();
      tab(false);
    }
  } catch (e) {
    if (rev === revision) message(e.message);
  }
}
const decodeFile = new TextDecoder("utf-8", { fatal: true });
async function boot() {
  const bytes = Uint8Array.from(atob("@@BINARY@@"), (c) => c.charCodeAt(0));
  const stream = new Blob([bytes]).stream().pipeThrough(new DecompressionStream("gzip"));
  create = await compile(await new Response(stream).arrayBuffer());
  $("examples").append(new Option("custom SVG", ""));
  $("examples").firstChild.disabled = true;
  for (const [name, items] of Object.entries({
    featured: { smile: 1, voyage: 1, gauge: 1, trail: 1, dial: 1, stencil: 1, linked: 1 },
    ...groups,
  })) {
    const g = element("optgroup");
    g.label = name;
    for (const key of Object.keys(items)) {
      if ($("examples").querySelector('option[value="' + key + '"]')) continue;
      g.append(new Option(key.replaceAll("-", " "), key));
    }
    if (g.children.length) $("examples").append(g);
  }
  $("hostTab").onclick = () => tab(true);
  $("sourceTab").onclick = () => tab(false);
  $("examples").onchange = (e) => choose(e.target.value);
  $("gauge").onclick = () => {
    choose("gauge");
    $("workspace").scrollIntoView();
  };
  $("reset").onclick = () => {
    revision++;
    source.value = baseline;
    load(parseTrace(examples[example]?.[1] ?? ""));
  };
  $("compare").onclick = () => comparison($("browserUnit").hidden);
  for (const id of ["device", "safe", "inset", "zoom"]) $(id).onchange = changeFit;
  for (const id of ["ink", "mode"]) $(id).onchange = () => load(activeTrace, clock?.ms ?? 0);
  for (const [id, trace] of [
    ["file", false],
    ["tracefile", true],
  ])
    $(id).onchange = (e) => {
      read(e.target.files[0], trace);
      e.target.value = "";
    };
  $("open").onclick = () => $("file").click();
  $("import").onclick = () => $("tracefile").click();
  $("export").onclick = () => download("input.txt", traceText(), "text/plain");
  $("save").onclick = () =>
    download((example || "drawing") + ".svg", source.value, "image/svg+xml");
  $("offline").onclick = () => download("smile.html", originalPage, "text/html");
  $("license").onclick = () => document.querySelector("dialog").showModal();
  $("dismiss").onclick = () => document.querySelector("dialog").close();
  window.ondragover = (e) => e.preventDefault();
  window.ondrop = (e) => {
    e.preventDefault();
    read(e.dataTransfer.files[0], false);
  };
  source.oninput = () => {
    revision++;
    clearTimeout(delay);
    dispose();
    comparison(false);
    format(source.value);
    $("result").textContent = "checking…";
    delay = setTimeout(() => load(activeTrace), 180);
  };
  $("play").onclick = () => {
    if (!clock.playing) reveal();
    playing(!clock.playing);
  };
  $("start").onclick = () => seek(0);
  $("seek").oninput = (e) => seek(+e.target.value);
  $("end").onchange = () => {
    $("end").value = Math.min(1e9, Math.max(1, Math.round(+$("end").value)));
    $("seek").max = +$("end").value * 1000;
    if (clock && clock.ms > +$("seek").max) seek(+$("seek").max);
  };
  for (const [id, sign] of [
    ["next", 1],
    ["back", -1],
  ])
    $(id).onclick = () => seek(clock.ms + sign * Math.round(1000 / clock.fps));
  $("rate").onchange = (e) => {
    if (clock) clock.rate = parseFloat(e.target.value);
  };
  $("fps").onchange = (e) => {
    if (clock) clock.fps = parseInt(e.target.value);
  };
  $("clear").onclick = () => {
    playing(false);
    load([]);
  };
  $("replay").onclick = () => {
    reveal();
    clock.seek(0);
    playing(true);
  };
  $("workspace").hidden = false;
  $("load").hidden = true;
  const requested = location.hash.slice(1);
  choose(Object.hasOwn(examples, requested) ? requested : "smile");
}
boot().catch((e) => {
  $("load").textContent = e.message;
});
