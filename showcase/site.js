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
  return `${theme.id}|${reduced}|${canvas.dataset.declarative}`;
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
    '<div class="grid">' + components.map(([id, name, purpose, , declarative, height]) =>
      `<a class="tile" href="#components/${id}" aria-label="${name}" aria-describedby="purpose-${id}" data-declarative="${Boolean(declarative)}">
        ${preview(id, name, height, Boolean(declarative))}
        <div class="caption"><h2>${name}</h2> <p id="purpose-${id}">${purpose}</p>${declarative ? '<span class="tag">view!</span>' : ""}</div></a>`).join("") +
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
      const [, name, purpose] = components[index];
      const matchesQuery = searchText(`${name} ${purpose}`).includes(query);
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

function detail([id, name, purpose, imperative, declarative, height]) {
  let mode = declarative && apiMode === "declarative" ? "declarative" : "imperative";
  const currentCode = () => mode === "declarative" && declarative ? declarative : imperative;
  const switcher = declarative
    ? `<div class="api-switch" role="group" aria-label="API style">
        <button type="button" data-api="declarative" aria-pressed="${mode === "declarative"}">Declarative (<code>view!</code>)</button>
        <button type="button" data-api="imperative" aria-pressed="${mode === "imperative"}">Imperative</button>
      </div>`
    : '<span class="api-note">Imperative API</span>';
  main.innerHTML = `<article class="detail"><a class="back" href="#components">← All components</a>
    ${heading(name, purpose)}${preview(id, name, height, mode === "declarative")}
    <p class="live-hint">Live preview · Press Esc to leave the preview.</p>
    <div class="bar"><h2>Rust example</h2><div class="bar-actions">${switcher}<button type="button" class="copy">Copy code</button></div></div>
    <p>Use inside App::ui with a SegalTheme reference named theme.</p>
    <pre><code></code></pre></article>`;
  const canvas = main.querySelector(".stage canvas");
  observePreviews();
  const frame = canUseWasm() ? document.createElement("iframe") : null;
  if (frame) {
    frame.inert = true;
    frame.title = name + " live preview. Press Escape to leave.";
    frame.addEventListener("leave", () => {
      const copy = main.querySelector(".copy");
      frame.tabIndex = -1;
      copy.addEventListener("blur", () => frame.removeAttribute("tabindex"), {once:true});
      copy.focus();
    });
    frame.dataset.component = id;
    frame.dataset.declarative = String(mode === "declarative");
    frame.src = "live.html";
    main.querySelector(".stage").append(frame);
    updatePreview();
  }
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
  for (const canvas of main.querySelectorAll(".stage canvas")) {
    delete canvas.dataset.renderedKey;
  }
  observePreviews();
  updatePreview();
  if (!main.querySelector(".motion")) return;
  const controls = "h1, input, button";
  const index = [...main.querySelectorAll(controls)].indexOf(document.activeElement);
  presets();
  if (index >= 0) {
    const target = main.querySelectorAll(controls)[index];
    if (target.disabled) main.querySelector("input").focus();
    else target.focus({preventScroll:true});
  }
};

function presets() {
  resetPreviewQueue();
  main.innerHTML = heading("Motion", "Play one cycle sampled from each SEGAL preset.",
    `<label><input type="checkbox" ${reduced ? "checked" : ""}>Reduce motion</label>`) +
    '<div class="grid">' + motion.map(([name, intent, normal, quiet]) => {
      const [ms, playback] = reduced ? quiet : normal;
      const label = ms ? "▶ Play" : "Off";
      const accessibleName = ms ? `Play ${name}` : `${name} ${label}`;
      return `<section class="motion"><div class="bar"><h2>${name}</h2>
        <button aria-label="${accessibleName}" ${ms ? "" : "disabled"}>${label}</button></div>
        <p>${intent} · ${ms} ms${playback === "Repeat" ? " · Repeats" : ""}</p>
        <div class="stage"><div class="mark"></div></div></section>`;
    }).join("") + "</div>";
  main.querySelector("input").onchange = event => {
    reduced = event.target.checked;
    presets();
    main.querySelector("input").focus({preventScroll:true});
  };
  main.querySelectorAll(".motion").forEach((section, i) => {
    section.querySelector("button").onclick = () => {
      const [ms, , samples] = motion[i][reduced ? 3 : 2];
      const mark = section.querySelector(".mark");
      mark.getAnimations().forEach(animation => animation.cancel());
      mark.animate(samples.map(([opacity, scale, x]) => ({
        opacity, transform: `translateX(${x}px) scale(${scale})`
      })), {duration:ms, fill:"forwards"});
    };
  });
}

function route() {
  const tab = location.hash.slice(1);
  const component = components.find(([id]) => location.hash === `#components/${id}`);
  const page = ["tokens", "motion"].includes(tab) ? tab : "components";
  document.querySelectorAll("nav a").forEach(link => {
    if (link.hash === "#" + page) link.setAttribute("aria-current", "page");
    else link.removeAttribute("aria-current");
  });
  if (page === "tokens") palette();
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
