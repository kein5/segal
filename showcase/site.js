const main = document.querySelector("main");
document.querySelector(".skip").onclick = event => {
  event.preventDefault();
  main.focus({preventScroll:true});
  main.scrollIntoView();
};

const preference = matchMedia("(prefers-reduced-motion: reduce)");
let reduced = preference.matches;

const picker = document.querySelector("#theme");
const logo = document.querySelector("header img");
const darkLogo = logo.getAttribute("src");
const lightLogo = darkLogo.replace("logo-horizontal-dark.svg", "logo-horizontal-light.svg");
for (const light of [false, true]) {
  const group = document.createElement("optgroup");
  group.label = light ? "Light" : "Dark";
  for (const theme of themes) {
    if (theme.light === light) group.append(new Option(theme.name, theme.id));
  }
  picker.append(group);
}

let wasmModule = null;
let wasmPromise = null;
let wasmUnavailable = false;

function canUseWasm() {
  return location.protocol === "https:" || location.protocol === "http:";
}

function loadWasm() {
  if (wasmModule) return Promise.resolve(wasmModule);
  if (wasmUnavailable || !canUseWasm()) {
    wasmUnavailable = true;
    return Promise.resolve(null);
  }
  if (!wasmPromise) {
    wasmPromise = import("./wasm/showcase.js")
      .then(async mod => {
        await mod.default();
        wasmModule = mod;
        return mod;
      })
      .catch(error => {
        console.warn("WebAssembly preview unavailable", error);
        wasmUnavailable = true;
        return null;
      });
  }
  return wasmPromise;
}

let previewObserver = null;
const pendingCanvases = new Set();
let flushScheduled = false;

function resetPreviewQueue() {
  if (previewObserver) {
    previewObserver.disconnect();
    previewObserver = null;
  }
  pendingCanvases.clear();
}

function showFallback(canvas) {
  canvas.hidden = true;
  const note = canvas.parentElement?.querySelector(".wasm-fallback");
  if (note) note.hidden = false;
}

function renderKey(canvas) {
  return `${canvas.dataset.id}|${theme.id}|${reduced}|${canvas.dataset.declarative}`;
}

function drawCanvas(canvas) {
  if (!canvas.isConnected) return;
  const key = renderKey(canvas);
  if (canvas.dataset.renderedKey === key) return;
  try {
    const rgba = wasmModule.render_preview(
      canvas.dataset.id,
      theme.id,
      reduced,
      canvas.dataset.declarative === "true",
    );
    const pixels = new Uint8ClampedArray(rgba);
    const ctx = canvas.getContext("2d");
    ctx.putImageData(new ImageData(pixels, canvas.width, canvas.height), 0, 0);
    canvas.dataset.renderedKey = key;
    canvas.hidden = false;
    const note = canvas.parentElement?.querySelector(".wasm-fallback");
    if (note) note.hidden = true;
  } catch (error) {
    console.warn(`Failed to render preview for ${canvas.dataset.id}`, error);
    showFallback(canvas);
  }
}

function flushRenderQueue() {
  flushScheduled = false;
  if (!wasmModule) return;
  let budget = 2;
  for (const canvas of pendingCanvases) {
    pendingCanvases.delete(canvas);
    drawCanvas(canvas);
    if (--budget === 0) break;
  }
  if (pendingCanvases.size > 0) scheduleFlush();
}

function scheduleFlush() {
  if (flushScheduled) return;
  flushScheduled = true;
  requestAnimationFrame(flushRenderQueue);
}

function enqueueCanvas(canvas) {
  if (wasmUnavailable || !canUseWasm()) {
    showFallback(canvas);
    return;
  }
  if (wasmModule) {
    pendingCanvases.add(canvas);
    scheduleFlush();
    return;
  }
  loadWasm().then(mod => {
    if (!canvas.isConnected) return;
    if (!mod) {
      showFallback(canvas);
      return;
    }
    pendingCanvases.add(canvas);
    scheduleFlush();
  });
}

function observePreviews() {
  resetPreviewQueue();
  const canvases = [...main.querySelectorAll(".stage canvas")];
  if (!canvases.length) return;
  if (wasmUnavailable || !canUseWasm()) {
    canvases.forEach(showFallback);
    return;
  }
  if ("IntersectionObserver" in window) {
    previewObserver = new IntersectionObserver(entries => {
      for (const entry of entries) {
        if (!entry.isIntersecting) continue;
        const canvas = entry.target;
        if (canvas.dataset.renderedKey !== renderKey(canvas)) {
          enqueueCanvas(canvas);
        }
      }
    }, {rootMargin: "200px 0px"});
    canvases.forEach(canvas => previewObserver.observe(canvas));
  } else {
    canvases.forEach(enqueueCanvas);
  }
}

let theme;
function changeTheme() {
  theme = themes.find(item => item.id === picker.value);
  const root = document.documentElement;
  root.dataset.themeMode = theme.light ? "light" : "dark";
  logo.src = theme.light ? lightLogo : darkLogo;
  const style = root.style;
  style.setProperty("--canvas", theme.canvas);
  style.setProperty("--primary", theme.primary);
  for (const [step, brand, neutral] of theme.colors) {
    style.setProperty(`--brand-${step}`, brand);
    style.setProperty(`--neutral-${step}`, neutral);
  }
  // Change only the previews so a search, scroll position or playing animation survives.
  for (const canvas of main.querySelectorAll(".stage canvas")) {
    canvas.setAttribute("aria-label", previewLabel(canvas.dataset.name));
    delete canvas.dataset.renderedKey;
  }
  observePreviews();
  updatePreview();
  if (main.querySelector(".swatches")) palette();
}

function previewLabel(name) {
  return name + " in " + picker.selectedOptions[0].text;
}

picker.onchange = changeTheme;
changeTheme();

function heading(title, summary, tools = "") {
  document.title = title + " · SEGAL";
  return `<div class="heading"><div><h1 tabindex="-1">${title}</h1><p>${summary}</p></div>${tools}</div>`;
}

function preview(id, name, height = 144, declarative = false) {
  return `<div class="stage"><canvas data-id="${id}" data-name="${name}" data-declarative="${declarative}" width="600" height="${height * 2}" role="img" aria-label="${previewLabel(name)}"></canvas><p class="wasm-fallback" hidden>WebAssembly preview requires HTTP (open on GitHub Pages or a local HTTP server).</p></div>`;
}

let catalogSearch = "";
let declarativeOnly = false;
let apiMode = "declarative";

function catalog() {
  main.innerHTML = heading("Components", "Live WebAssembly CPUI previews and Rust examples.",
    `<div class="tools"><label class="filter"><input type="checkbox" ${declarativeOnly ? "checked" : ""}>Declarative (<code>view!</code>) only</label>` +
    '<input type="search" aria-label="Find a component" placeholder="Find a component…"></div>') +
    '<p class="results" role="status"></p>' +
    '<div class="grid">' + components.map(([id, name, purpose, imperative, declarative, height]) =>
      `<a class="tile" href="#components/${id}" aria-label="${name}" aria-describedby="purpose-${id}" data-declarative="${Boolean(declarative)}">
        ${preview(id, name, height, Boolean(declarative))}
        <div class="caption"><h2>${name}</h2> <p id="purpose-${id}">${purpose}</p>${declarative ? '<span class="tag">view!</span>' : ""} ${imperative.includes("style!(") ? '<span class="tag">style!</span>' : ""}</div></a>`).join("") +
    '</div>';
  const status = main.querySelector(".results");
  const filterBox = main.querySelector("input[type=checkbox]");
  const input = main.querySelector("input[type=search]");
  input.value = catalogSearch;
  function searchText(text) {
    return text.normalize("NFKC").toLowerCase().replace(/’/g, "'").replace(/[\s_\u2010-]+/g, " ").trim();
  }
  function filter() {
    catalogSearch = input.value;
    declarativeOnly = filterBox.checked;
    const query = searchText(catalogSearch);
    main.querySelectorAll(".tile").forEach((tile, index) => {
      const [, name, purpose, imperative] = components[index];
      const matchesQuery = searchText(`${name} ${purpose} ${imperative.includes("style!(") ? "style!" : ""}`).includes(query);
      const matchesApi = !declarativeOnly || tile.dataset.declarative === "true";
      tile.hidden = !(matchesQuery && matchesApi);
    });
    const count = main.querySelectorAll(".tile:not([hidden])").length;
    let message = "";
    if (query || declarativeOnly) {
      message = count
        ? `${count} component${count === 1 ? "" : "s"} found.`
        : "No components found. Try a different name.";
    }
    if (status.textContent !== message) status.textContent = message;
  }
  input.oninput = filter;
  filterBox.onchange = filter;
  if (catalogSearch || declarativeOnly) filter();
  observePreviews();
}

function updatePreview() {
  const frame = main.querySelector(".stage iframe");
  if (!frame) return;
  frame.dataset.theme = theme.id;
  frame.dataset.light = String(Boolean(theme.light));
  frame.dataset.reduced = reduced;
  frame.dispatchEvent(new Event("configure"));
}

function livePreview(id, name, declarative, exitTarget) {
  const frame = canUseWasm() ? document.createElement("iframe") : null;
  if (frame) {
    frame.inert = true;
    frame.title = name + " live preview. Press Escape to leave.";
    frame.addEventListener("leave", () => {
      frame.tabIndex = -1;
      exitTarget.addEventListener("blur", () => frame.removeAttribute("tabindex"), {once:true});
      exitTarget.focus();
    });
    frame.dataset.component = id;
    frame.dataset.declarative = String(declarative);
    frame.src = "live.html";
    main.querySelector(".stage").append(frame);
    updatePreview();
  }
  return frame;
}

function detail([id, name, purpose, imperative, declarative, height]) {
  let mode = declarative && apiMode === "declarative" ? "declarative" : "imperative";
  const currentCode = () => mode === "declarative" && declarative ? declarative : imperative;
  const switcher = declarative
    ? `<div class="api-switch" role="group" aria-label="API style">
        <button type="button" data-api="declarative" aria-pressed="${mode === "declarative"}">Declarative (<code>view!</code>)</button>
        <button type="button" data-api="imperative" aria-pressed="${mode === "imperative"}">Imperative${imperative.includes("style!(") ? " (style!)" : ""}</button>
      </div>`
    : '<span class="api-note">Imperative API</span>';
  main.innerHTML = `<article class="detail"><a class="back" href="#components">← All components</a>
    ${heading(name, purpose)}${preview(id, name, height, mode === "declarative")}
    <p class="live-hint">Live preview · Press Esc to leave the preview.</p>
    <div class="bar"><h2>Rust example</h2><div class="bar-actions">${switcher}<button type="button" class="copy">Copy code</button></div></div>
    <p>Use inside App::ui with a SegalTheme reference named theme. <a class="inline" href="#api">Macro reference →</a></p>
    <pre><code></code></pre></article>`;
  const canvas = main.querySelector(".stage canvas");
  observePreviews();
  const frame = livePreview(id, name, mode === "declarative", main.querySelector(".copy"));
  const codeBlock = main.querySelector("pre code");
  const copyButton = main.querySelector(".copy");
  codeBlock.textContent = currentCode();
  let resetTimer;
  let latestRequest = 0;
  main.querySelectorAll(".api-switch button").forEach(button => {
    button.onclick = () => {
      if (button.dataset.api === mode) return;
      mode = button.dataset.api;
      apiMode = mode;
      main.querySelectorAll(".api-switch button").forEach(other => {
        other.setAttribute("aria-pressed", String(other.dataset.api === mode));
      });
      codeBlock.textContent = currentCode();
      latestRequest++;
      clearTimeout(resetTimer);
      copyButton.textContent = "Copy code";
      if (canvas) {
        canvas.dataset.declarative = String(mode === "declarative");
        delete canvas.dataset.renderedKey;
        enqueueCanvas(canvas);
      }
      if (frame) {
        frame.dataset.declarative = String(mode === "declarative");
        updatePreview();
      }
    };
  });
  copyButton.onclick = async ({currentTarget: button}) => {
    const request = ++latestRequest;
    const code = currentCode();
    let copied;
    try {
      await navigator.clipboard.writeText(code);
      copied = true;
    } catch {
      copied = false;
    }
    if (request !== latestRequest || !button.isConnected) return;
    if (!copied) {
      const range = document.createRange();
      range.selectNodeContents(codeBlock);
      getSelection().removeAllRanges();
      getSelection().addRange(range);
    }
    button.textContent = copied ? "Copied" : "Code selected";
    clearTimeout(resetTimer);
    resetTimer = setTimeout(() => button.textContent = "Copy code", 2000);
  };
}

function palette() {
  resetPreviewQueue();
  main.innerHTML = heading("Tokens", `${picker.selectedOptions[0].text} colors and logical pixels at 100% UI scale.`) +
    ["Brand", "Neutral"].map((name, i) => `<h2>${name}</h2><div class="swatches">` +
      theme.colors.map(row => `<div><span style="background:${row[i+1]}"></span>${row[0]}<br>${row[i+1]}</div>`).join("") +
      "</div>").join("") +
    '<div class="grid">' + Object.entries(tokens).map(([name, group]) =>
      `<section><h2>${name}</h2><dl>` + Object.entries(group).map(([key, value]) =>
        `<dt>${key}</dt><dd>${value}px</dd>`).join("") + "</dl></section>").join("") + "</div>";
}

preference.onchange = event => {
  if (reduced === event.matches) return;
  reduced = event.matches;
  const reduce = main.querySelector("#reduce");
  if (reduce) {
    reduce.checked = reduced;
    reduce.onchange();
    return;
  }
  for (const canvas of main.querySelectorAll(".stage canvas")) {
    delete canvas.dataset.renderedKey;
  }
  observePreviews();
  updatePreview();
};

function home() {
  document.title = "SEGAL · Design system for CPUI";
  main.innerHTML = `<div class="hero">
    <div><span class="eyebrow">SEGAL / Rust + CPUI</span>
      <h1 tabindex="-1">A design system<br>for CPUI.</h1>
      <p>Build Rust interfaces with shared colors, spacing and motion. Explore ${components.length} components and try them across ${themes.length} themes.</p>
      <div class="tools"><a class="cta" href="#components">Browse components →</a>
      <a href="#api">API reference</a></div>
    </div>
    <section class="demo"><div class="bar"><h2>Try the slider</h2><span class="eyebrow">WebAssembly</span></div>
      ${preview("slider", "Slider")}
      <p class="live-hint">Drag to change the volume. Press Esc to leave.</p>
      <a href="#components/slider">View Rust example →</a>
    </section></div>
    <div class="grid paths">
      <a href="#tokens"><h2>Design tokens →</h2><p>Inspect the current palette, type scale and dimensions.</p>
        <div class="ramp">${theme.colors.map(([step]) => `<span style="background:var(--brand-${step})"></span>`).join("")}</div></a>
      <a href="#motion"><h2>Motion playground →</h2><p>Compare ${motion.length} presets on the same component, frame by frame.</p></a>
      <a href="#api"><h2>Rust macros →</h2><p>Compose a view with <code>view!</code> and reuse container styles with <code>style!</code>.</p></a>
    </div>`;
  observePreviews();
  livePreview("slider", "Slider", false, main.querySelector(".demo a"));
}

function reference() {
  resetPreviewQueue();
  main.innerHTML = heading("API reference", "Use these macros inside App::ui with ui: &mut cpui::Ui and theme: &SegalTheme.") +
    `<article class="reference">
      <pre><code>use cpui::IconName;
use segal_cpui::*;</code></pre>
      <section><h2>view!(ui, theme, { … })</h2>
        <p>Build a CPUI view with nested tags. Put text in quoted strings and Rust expressions in braces. Use a self-closing tag for a leaf such as <code>&lt;round_action /&gt;</code>.</p>
        <p>Set <code>class</code> to a literal utility list. On containers, <code>when={(active, "bg-selected")}</code> adds a style when the condition is true.</p>
        <pre><code id="view-code"></code></pre>
        <a href="#components/buttons">Explore Buttons →</a>
      </section>
      <section><h2>style!(theme, "classes") → cpui::Style</h2>
        <p>Pass a theme and a string literal. The macro starts with a column and checks the utilities at compile time. Pass the result to <code>ui.container</code> to lay out child controls.</p>
        <pre><code id="style-code"></code></pre>
        <a href="#components/badge">Explore Status badge →</a>
        <h3>Container utilities</h3>
        <dl><dt>flex-row</dt><dd>Horizontal layout</dd>
        <dt>items-center</dt><dd>Center on the cross axis</dd>
        <dt>gap-sm</dt><dd>theme.spacing.small</dd>
        <dt>px-md</dt><dd>theme.spacing.medium on both sides</dd>
        <dt>rounded-control</dt><dd>theme.radii.control</dd>
        <dt>bg-surface-elevated</dt><dd>theme.palette.surface_elevated</dd></dl>
        <a href="https://github.com/kein5/segal/tree/main/macros/src">Macro implementation ↗</a>
      </section>
    </article>`;
  main.querySelector("#view-code").textContent = components.find(([id]) => id === "buttons")[4];
  main.querySelector("#style-code").textContent = components.find(([id]) => id === "badge")[3];
}

let motionFrame;
function presets() {
  cancelAnimationFrame(motionFrame);
  const choices = ["buttons", "badge", "alert", "switch", "avatar", "status-card", "slider"];
  main.innerHTML = heading("Motion playground", "Compare all presets on one clock. Drag the timeline to pause and inspect a frame.") +
    `<div class="transport">
      <div class="tools">
        <label>Component <select id="subject"></select></label>
        <label>Speed <select id="speed"><option value=".1">0.1×</option><option value=".25" selected>0.25×</option><option value=".5">0.5×</option><option value="1">1×</option></select></label>
        <label class="filter"><input type="checkbox" id="short">First 250 ms</label>
        <label class="filter"><input type="checkbox" id="loop" ${reduced ? "" : "checked"}>Loop</label>
        <label class="filter"><input type="checkbox" id="reduce" ${reduced ? "checked" : ""}>Reduce motion</label>
      </div>
      <div class="timeline"><button disabled>Play all</button><button disabled>Restart</button>
        <input disabled aria-label="Elapsed milliseconds" type="range" min="0" value="0">
        <span></span></div>
    </div>
    <div class="grid comparisons">${motion.map(([name, intent]) =>
      `<section class="motion"><div class="bar"><h2>${name}</h2><small></small></div>
       <p>${intent}</p>${preview("buttons", "Buttons")}<div class="values"></div></section>`).join("")}</div>`;
  const subject = main.querySelector("#subject");
  for (const id of choices) {
    const [, name] = components.find(row => row[0] === id);
    subject.add(new Option(name, id));
  }
  const speed = main.querySelector("#speed");
  const short = main.querySelector("#short");
  const loop = main.querySelector("#loop");
  const reduce = main.querySelector("#reduce");
  const [play, restart, slider, clock] = main.querySelector(".timeline").children;
  const cards = [...main.querySelectorAll(".motion")].map(section => ({
    canvas: section.querySelector("canvas"), time: section.querySelector("small"),
    values: section.querySelector(".values")
  }));
  let elapsed = 0, duration, playing = false, last;
  function paint() {
    const ms = Math.min(elapsed, duration);
    slider.value = Math.round(ms);
    clock.textContent = Math.round(ms) + " ms";
    if (!wasmModule) return;
    const samples = wasmModule.sample_motion(reduced, ms);
    cards.forEach(({canvas, values}, i) => {
      const [opacity, scale, x] = samples.subarray(i * 3, i * 3 + 3);
      canvas.style.opacity = opacity;
      canvas.style.transform = `translateX(${x}px) scale(${scale})`;
      const label = `Opacity ${opacity.toFixed(2)}  ×${scale.toFixed(3)}  x ${x.toFixed(1)}px`;
      if (values.textContent !== label) values.textContent = label;
    });
  }
  function run(active) {
    cancelAnimationFrame(motionFrame);
    playing = active;
    play.textContent = active ? "Pause" : "Play all";
    if (active) {
      if (elapsed >= duration) elapsed = 0;
      last = performance.now();
      motionFrame = requestAnimationFrame(tick);
    }
  }
  function tick(now) {
    elapsed += Math.max(0, now - last) * Number(speed.value);
    last = now;
    if (loop.checked) elapsed %= duration + 100;
    else if (elapsed >= duration) run(false);
    paint();
    if (playing) motionFrame = requestAnimationFrame(tick);
  }
  function configure(reset = false) {
    const specs = motion.map(row => row[reduced ? 3 : 2]);
    duration = Math.max(...specs.map(([ms]) => ms));
    short.disabled = duration <= 250;
    if (short.checked) duration = Math.min(250, duration);
    slider.max = duration;
    elapsed = reset ? (reduced ? duration / 2 : 0) : Math.min(elapsed, duration);
    cards.forEach(({canvas, time}, i) => {
      const [ms, playback] = specs[i];
      time.textContent = ms ? `${ms} ms · ${playback}` : "Off";
      canvas.dataset.id = subject.value;
      canvas.dataset.name = subject.selectedOptions[0].text;
      canvas.setAttribute("aria-label", previewLabel(canvas.dataset.name));
    });
    observePreviews();
    paint();
  }
  subject.onchange = short.onchange = () => configure();
  reduce.onchange = () => {
    reduced = reduce.checked;
    if (reduced) {
      run(false);
      loop.checked = false;
    }
    configure(true);
  };
  play.onclick = () => run(!playing);
  restart.onclick = () => { elapsed = 0; run(true); };
  slider.oninput = () => { run(false); elapsed = Number(slider.value); paint(); };
  reduce.onchange();
  loadWasm().then(mod => {
    if (!mod || !play.isConnected) return;
    play.disabled = restart.disabled = slider.disabled = false;
    paint();
    if (!reduced) run(true);
  });
}

function route() {
  cancelAnimationFrame(motionFrame);
  const tab = location.hash.slice(1) || "home";
  const component = components.find(([id]) => location.hash === `#components/${id}`);
  const page = ["home", "api", "tokens", "motion"].includes(tab) ? tab : "components";
  document.querySelectorAll("nav a").forEach(link => {
    if (link.hash === "#" + page) link.setAttribute("aria-current", "page");
    else link.removeAttribute("aria-current");
  });
  if (page === "home") home();
  else if (page === "api") reference();
  else if (page === "tokens") palette();
  else if (page === "motion") presets();
  else if (component) detail(component);
  else catalog();
  window.scrollTo(0, 0);
}

window.onhashchange = event => {
  route();
  const previous = new URL(event.oldURL).hash;
  const tile = [...main.querySelectorAll(".tile:not([hidden])")].find(link => link.hash === previous);
  if (tile) tile.focus();
  else main.querySelector("h1").focus({preventScroll:true});
};
route();
