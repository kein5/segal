const main = document.querySelector("main");
document.querySelector(".skip").onclick = event => {
  event.preventDefault();
  main.focus({preventScroll:true});
  main.scrollIntoView();
};

const preference = matchMedia("(prefers-reduced-motion: reduce)");
let reduced = preference.matches;
const glassSwitch = document.querySelector("#glass");
let glass = false;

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

picker.value = themes.some(theme => theme.id === requestedTheme) ? requestedTheme : "graphite";

let wasmModule = null;
let wasmPromise = null;
let wasmUnavailable = false;

function canUseWasm() {
  return location.protocol === "https:" || location.protocol === "http:";
}

// Each live CPUI canvas needs its own event loop and memory. Share the compiled
// module across frames so scrolling through the catalog only fetches it once.
let compiledShowcase;
const motionCurves = {};
function showcaseModule() {
  return compiledShowcase ??= fetch("./wasm/showcase_bg.wasm").then(response => {
    if (!response.ok) throw new Error("WebAssembly: " + response.status);
    if (WebAssembly.compileStreaming && response.headers.get("Content-Type") === "application/wasm") {
      return WebAssembly.compileStreaming(response);
    }
    return response.arrayBuffer().then(bytes => WebAssembly.compile(bytes));
  });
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
        await mod.default({module_or_path: await showcaseModule()});
        const samples = mod.sample_curves();
        const count = samples.length / curveNames.length;
        curveNames.forEach((name,i) => {
          motionCurves[name] = samples.subarray(i * count, (i + 1) * count);
        });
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
  return `${canvas.dataset.id}|${theme.id}|${glass}|${reduced}|${canvas.dataset.declarative}`;
}

function drawCanvas(canvas) {
  if (!canvas.isConnected) return;
  const key = renderKey(canvas);
  if (canvas.dataset.renderedKey === key) return;
  try {
    const rgba = wasmModule.render_preview(
      canvas.dataset.id,
      canvas.dataset.preset || theme.id,
      reduced,
      canvas.dataset.declarative === "true",
      glass,
    );
    const pixels = new Uint8ClampedArray(rgba);
    const ctx = canvas.getContext("2d");
    if (canvas.dataset.id === "spinner-cycle") {
      const stride = canvas.width * canvas.height * 4;
      canvas.frames = Array.from({length:pixels.length / stride}, (_,i) =>
        new ImageData(pixels.subarray(i * stride, (i + 1) * stride), canvas.width, canvas.height));
      canvas.step = Math.floor((canvas.phase || 0) * canvas.frames.length);
      ctx.putImageData(canvas.frames[canvas.step], 0, 0);
    } else {
      ctx.putImageData(new ImageData(pixels, canvas.width, canvas.height), 0, 0);
    }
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

// Use the same logical pixels as the CPUI previews at 100% scale.
for (const [prefix, values] of Object.entries({space:tokens.Spacing, radius:tokens.Radii, size:metrics})) {
  for (const [name, value] of Object.entries(values)) {
    document.documentElement.style.setProperty(`--${prefix}-${name}`, value + "px");
  }
}

let theme;
function changeTheme() {
  theme = themes.find(item => item.id === picker.value);
  const root = document.documentElement;
  root.dataset.theme = theme.id;
  root.dataset.themeMode = theme.light ? "light" : "dark";
  logo.src = theme.light ? lightLogo : darkLogo;
  const style = root.style;
  for (const [role, value] of Object.entries(theme.roles)) {
    style.setProperty("--" + role.replaceAll("_", "-"), value);
  }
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
  updatePreviews();
  surfaces.clear();
  if (main.querySelector(".bench")) {
    main.querySelector(".swatches").innerHTML = swatches(theme.roles);
    const activeTheme = main.querySelector(".active-theme-name");
    if (activeTheme) activeTheme.textContent = theme.name;
    refreshBench();
  }
  bindFrames();
  if (main.querySelector(".token-groups")) palette();
}

function previewLabel(name) {
  return name + " · " + picker.selectedOptions[0].text;
}

function syncGlass() {
  const enabled = new URL(location).searchParams.get("glass") === "on";
  if (enabled === glass) return;
  glass = enabled;
  glassSwitch.ariaChecked = String(glass);
  document.documentElement.toggleAttribute("data-glass", glass);
  if (!theme) return; // The initial changeTheme paints the first frame.
  observePreviews();
  updatePreviews();
  surfaces.clear();
  bindFrames();
}

glassSwitch.onclick = () => {
  const url = new URL(location);
  if (glass) url.searchParams.delete("glass");
  else url.searchParams.set("glass", "on");
  history.replaceState(history.state, "", url);
  syncGlass();
};
window.addEventListener("popstate", syncGlass);
syncGlass();

picker.onchange = changeTheme;
changeTheme();

function heading(title, summary, tools = "") {
  document.title = title + " · SEGAL";
  return `<div class="heading"><div><h1 tabindex="-1">${title}</h1><p>${summary}</p></div>${tools}</div>`;
}

function preview(id, name, height = 144, declarative = false) {
  return `<div class="stage"><canvas data-id="${id}" data-name="${name}" data-declarative="${declarative}" width="600" height="${height * 2}" role="img" aria-label="${previewLabel(name)}"></canvas><p class="wasm-fallback" hidden>${t(canUseWasm() ? "previewFailed" : "wasm")}</p></div>`;
}

let catalogSearch = "";
let listMode = false;
let category = "all";
let support = "all";
let apiMode = "declarative";
const componentName = ([id, name]) => t("name." + id) || name;
const purposeOf = ([id, , purpose]) => t("purpose." + id) || purpose;

let catalogObserver;
// Size the iframe before CPUI starts its own ResizeObserver. A second resize
// during the same observer delivery can interrupt the first canvas paint.
function fitSample(stage, frame) {
  if (!frame || !stage.clientWidth || !stage.clientHeight) return;
  const fit = Math.min(1, stage.clientWidth / 300, stage.clientHeight / +stage.dataset.height);
  frame.style.width = Math.ceil(stage.clientWidth / fit) + "px";
  frame.style.height = Math.ceil(stage.clientHeight / fit) + "px";
  frame.style.transform = "translate(-50%,-50%) scale(" + fit + ")";
}

const cardSizes = new ResizeObserver(entries => {
  requestAnimationFrame(() => {
    for (const {target} of entries) fitSample(target, target.querySelector("iframe"));
  });
});

function mountCatalog() {
  const stages = main.querySelectorAll(".tile .stage");
  function mount(stage) {
    if (!stage.isConnected || stage.querySelector("iframe")) return;
    const title = stage.closest(".tile").querySelector("h2 a");
    livePreview(stage.dataset.id, title.textContent, stage.dataset.declarative === "true", title, stage);
    cardSizes.unobserve(stage);
    cardSizes.observe(stage);
  }

  if (!canUseWasm()) {
    stages.forEach(stage => stage.querySelector("p").hidden = false);
    return;
  }
  if (!("IntersectionObserver" in window)) {
    stages.forEach(mount);
    return;
  }
  // Release off-screen runtimes, but never interrupt an active keyboard session.
  catalogObserver = new IntersectionObserver(entries => {
    for (const {target, isIntersecting} of entries) {
      if (isIntersecting) mount(target);
      else {
        const frame = target.querySelector("iframe");
        if (frame && (frame !== document.activeElement || target.closest(".tile").hidden)) frame.remove();
      }
    }
  }, {rootMargin:"240px 0px"});
  stages.forEach(stage => catalogObserver.observe(stage));
}

const templates = [
  ["shell"], ["settings"], ["setup", "review"], ["profiles", "rules"], ["dashboard", "filter"]
];

let templateResize;
function templateGallery(id) {
  if (templates.some(([name]) => name === id)) {
    const title = t("template." + id);
    main.innerHTML = `<article class="detail template-detail">
      <a class="back" href="#templates">← ${t("templates")}</a>
      ${heading(title, t("about." + id))}
      <div class="parts-links">${t("usedHere")} ${extracts[id][0].map(part =>
        `<a class="inline" href="#components/${part}">${t("name." + part)}</a>`).join("")}</div>
      <div class="stage"><p class="wasm-fallback" hidden>${t(canUseWasm() ? "previewFailed" : "wasm")}</p></div>
      <div class="bar"><a class="inline" href="https://github.com/kein5/segal/blob/main/examples/templates/${id}.rs">${t("viewRust")} ↗</a>
        <button type="button">${t("resetTemplate")}</button></div></article>`;
    const stage = main.querySelector(".stage");
    const reset = main.querySelector("button");
    const start = () => {
      stage.querySelector("iframe")?.remove();
      stage.querySelector("p").hidden = canUseWasm();
      livePreview("template-" + id, title, false, reset, stage);
    };
    // Keep the CPUI viewport at 960 × 600, including on narrow screens.
    templateResize = new ResizeObserver(([entry]) => {
      stage.style.setProperty("--fit", entry.contentRect.width / 960);
    });
    templateResize.observe(stage);
    reset.onclick = start;
    start();
    return;
  }
  main.innerHTML = heading(t("templates"), t("templatesIntro")) +
    '<div class="templates">' + templates.map(states => {
      const id = states[0];
      const title = t("template." + id);
      return `<article class="tile">
        <div class="caption"><h2><a href="#templates/${id}">${title}</a></h2>
          <p>${t("about." + id)}</p></div>
        <div class="screens">${states.map(state => {
          const name = state === id ? title : title + " · " + t("state." + state);
          return `<div class="stage">
            <canvas data-id="template-${state}" data-name="${name}" width="960" height="600" role="img" aria-label="${previewLabel(name)}"></canvas>
            <p class="wasm-fallback" hidden>${t(canUseWasm() ? "previewFailed" : "wasm")}</p></div>`;
        }).join("")}</div></article>`;
    }).join("") + "</div>";
  observePreviews();
}

function catalog() {
  const groups = ["all", "actions", "navigation", "feedback", "data", "settings", "overlays", "workspace"];
  const filters = {
    all: () => true,
    declarative: row => Boolean(row[4]),
    only: row => !row[4],
    style: row => row[3].includes("style!(")
  };
  const apiLabel = key => ({declarative:"view!", style:"style!"})[key] || t(key);
  const inGroup = (row, key) => key === "all" || row[6] === key;
  const groupLabel = key => key === "all" ? t("allComponents") : t(key);
  const rows = groups.slice(1).flatMap(key => components.filter(row => inGroup(row, key)));
  const badge = label => `<span data-frame="surface">${label}</span>`;
  // Bento size tiers: align heights per row and keep closed overlay triggers compact.
  const tileSpec = {
    calendar: { span: "half", preview: 336, fit: 304 },
    "calendar-range": { span: "half", preview: 336, fit: 304 },
    "date-picker": { preview: 176, fit: 144 },
    "date-range-picker": { preview: 176, fit: 144 },
    popconfirm: { preview: 176, fit: 144 },
    sheet: { preview: 176, fit: 144 },
    "node-card-settings": { preview: 256 },
    "graph-canvas": { span: "wide", preview: 256 },
    "tool-panel": { span: "half", preview: 256 },
    "detail-panel": { span: "half", preview: 256 }
  };
  const macros = Object.keys(filters);
  const label = key => apiLabel(key) + " " + components.filter(filters[key]).length;
  workbench(`<div class="category-rail" data-frame="categories" data-active="${groups.indexOf(category)}">
      <h3 data-slot>${t("categories")}</h3>` + groups.map(key =>
        `<button data-slot data-axis="category" data-key="${key}">${groupLabel(key)}
        <small>${components.filter(row => inGroup(row,key)).length}</small></button>`).join("") +
      `<h3 data-slot>${t("shortcuts")}</h3>` +
      ["filterCards","search","leave"].map((key,i) => `<span data-slot>${t(key)}<kbd>${["/","Ctrl K","Esc"][i]}</kbd></span>`).join("") + "</div>",
    `<div class="catalog-heading">${heading(t("components"),t("tryCards"))}
      ${segments("macros",macros.map(label),macros.indexOf(support),macros)}</div>
      <div class="catalog-tools" data-frame="surface">
        <div data-frame="search"><input type="search" aria-keyshortcuts="/" aria-label="${t("find")}" placeholder="${t("find")}"></div>
        ${segments("layoutMode",[t("gridMode"),t("listMode")],listMode ? 1 : 0)}
        <button id="reset" data-frame="button">${t("reset")}</button></div>
      <div class="grid catalog">` + rows.map((row, index) => {
      const [id, , , imperative, declarative, height, key] = row;
      const spec = tileSpec[id] || {};
      const previewHeight = spec.preview || 176;
      const sampleHeight = spec.fit || height;
      const start = rows[index - 1]?.[6] !== key;
      const intro = start ? `<div class="group-intro" data-group="${key}">
        <h2>${groupLabel(key)}</h2><p>${t("group." + key)}</p></div>` : "";
      return intro + `<article class="tile${spec.span ? " " + spec.span : ""}" data-frame="preview" data-active="${previewHeight}" style="--sample-height:${previewHeight}px">
        <div class="stage" data-id="${id}" data-declarative="${Boolean(declarative)}" data-height="${sampleHeight}">
          <p class="wasm-fallback" hidden>${t(canUseWasm() ? "previewFailed" : "wasm")}</p>
        </div>
        <div class="badges">${badge(declarative ? "view!" : t("imperative"))}
          ${imperative.includes("style!(") ? badge("style!") : ""}</div>
        <div class="caption"><h2><a href="#components/${id}" aria-describedby="purpose-${id}">${componentName(row)}</a></h2>
          <p id="purpose-${id}">${purposeOf(row)}</p></div>
        <code class="one-line" lang="en">${highlight(sampleLine(row))}</code></article>`;
    }).join("") + '</div><div class="tools others" data-frame="surface"></div>', "categories");
  const grid = main.querySelector(".catalog");
  const countLabel = document.createElement("span");
  countLabel.className="result-count";
  countLabel.setAttribute("role","status");
  main.querySelector("h1").after(countLabel);
  main.querySelector(".rail").classList.add("catalog-rail");
  const layout = main.querySelector('[data-axis="layoutMode"]').parentElement;
  grid.classList.toggle("list-mode",listMode);
  layout.querySelectorAll("button").forEach((button,i) => button.onclick = () => {
    listMode = i === 1;
    grid.classList.toggle("list-mode", listMode);
    selectSegment(layout,i);
  });
  const input = main.querySelector("input");
  const others = main.querySelector(".others");
  input.value = catalogSearch;
  function filter() {
    catalogSearch = input.value;
    const outside = [];
    const visible = new Set();
    let count = 0;
    main.querySelector("h1").textContent = category === "all" ? t("components") : groupLabel(category);
    main.querySelector(".heading p").textContent = category === "all" ? t("tryCards") : t("group." + category);
    const rail = main.querySelector(".category-rail");
    rail.dataset.active = groups.indexOf(category);
    rail.querySelectorAll("button").forEach(button => button.setAttribute("aria-pressed",button.dataset.key===category));
    paintFrame(rail);
    selectSegment(main.querySelector('[data-axis="macros"]').parentElement,macros.indexOf(support));
    main.querySelectorAll(".tile").forEach((tile, index) => {
      const row = rows[index];
      const match = filters[support](row) && matches(input.value, componentName(row), purposeOf(row), t("alias." + row[0]), english["alias." + row[0]], ...row.slice(0,5));
      tile.hidden = !match || !inGroup(row, category);
      if (!tile.hidden) {
        count++;
        visible.add(row[6]);
      } else if (input.value && match) outside.push(row);
    });
    grid.querySelectorAll(".group-intro").forEach(intro => {
      intro.hidden = category !== "all" || !visible.has(intro.dataset.group);
    });
    countLabel.textContent = count ? t("results") + " · " + count : t("none");
    others.hidden = !outside.length;
    others.innerHTML = outside.length ? `${t("other")} · ${outside.length} ` +
      outside.slice(0,3).map(row => `<a href="#components/${row[0]}">${componentName(row)} · ${t(row[6])}</a>`).join("") +
      `<button data-frame="button">${t("allComponents")} →</button>` : "";
    if (outside.length) {
      paintFrame(others);
      const button = others.querySelector("button");
      paintFrame(button);
      button.onclick = () => { category = "all"; filter(); input.focus(); };
    }
  }
  main.querySelectorAll('[data-axis="category"],[data-axis="macros"]').forEach(button => button.onclick = () => {
    if (button.dataset.axis === "category") category = button.dataset.key;
    else support = button.dataset.key;
    filter();
    window.scrollTo(0, 0);
  });
  input.oninput = filter;
  main.querySelector("#reset").onclick = () => {
    input.value = "";
    category = support = "all";
    filter();
  };
  filter();
  bindFrames();
  mountCatalog();
}

function updatePreviews() {
  main.querySelectorAll(".stage iframe").forEach(configureFrame);
}

function configureFrame(frame) {
  frame.dataset.theme = theme.id;
  frame.dataset.light = String(Boolean(theme.light));
  frame.dataset.reduced = reduced;
  frame.dataset.glass = glass;
  frame.dispatchEvent(new Event("configure"));
}

function livePreview(id, name, declarative, exitTarget, stage = main.querySelector(".stage")) {
  const frame = canUseWasm() ? document.createElement("iframe") : null;
  if (frame) {
    frame.inert = true;
    frame.title = name + " · " + t("live");
    frame.addEventListener("leave", () => {
      frame.tabIndex = -1;
      exitTarget.addEventListener("blur", () => frame.removeAttribute("tabindex"), {once:true});
      exitTarget.focus();
    });
    frame.dataset.component = id;
    frame.dataset.declarative = String(declarative);
    frame.src = "live.html";
    configureFrame(frame);
    if (stage.dataset.height) fitSample(stage, frame);
    stage.append(frame);
  }
  return frame;
}

function detail(row) {
  const [id, , , imperative, declarative, height] = row;
  const name = componentName(row);
  const purpose = purposeOf(row);
  let mode = declarative && apiMode === "declarative" ? "declarative" : "imperative";
  const currentCode = () => mode === "declarative" && declarative ? declarative : imperative;
  const switcher = declarative
    ? `<div class="api-switch" role="group" aria-label="${t("style")}">
        <button type="button" data-api="declarative" aria-pressed="${mode === "declarative"}">${t("declarative")} (<code>view!</code>)</button>
        <button type="button" data-api="imperative" aria-pressed="${mode === "imperative"}">${t("imperative")}${imperative.includes("style!(") ? " (style!)" : ""}</button>
      </div>`
    : `<span class="api-note">${t("imperative")} API</span>`;
  main.innerHTML = `<article class="detail"><a class="back" href="#components">← ${t("allComponents")}</a>
    ${heading(name, purpose)}${preview(id, name, height, mode === "declarative")}
    <p class="live-hint">${t("live")}</p>
    <div class="bar"><h2>${t("example")}</h2><div class="bar-actions">${switcher}${copyIcon()}</div></div>
    <p>${t("usage")} <a class="inline" href="#api">${t("macroRef")} →</a></p>
    <pre><code></code></pre></article>`;
  const canvas = main.querySelector(".stage canvas");
  observePreviews();
  const frame = livePreview(id, name, mode === "declarative", main.querySelector(".copy"));
  const codeBlock = main.querySelector("pre code");
  const copyButton = main.querySelector(".copy");
  codeBlock.innerHTML = highlight(currentCode());
  bindCopy(copyButton, codeBlock);
  main.querySelectorAll(".api-switch button").forEach(button => {
    button.onclick = () => {
      if (button.dataset.api === mode) return;
      mode = button.dataset.api;
      apiMode = mode;
      main.querySelectorAll(".api-switch button").forEach(other => {
        other.setAttribute("aria-pressed", String(other.dataset.api === mode));
      });
      codeBlock.innerHTML = highlight(currentCode());
      bindCopy(copyButton, codeBlock);
      if (canvas) {
        canvas.dataset.declarative = String(mode === "declarative");
        delete canvas.dataset.renderedKey;
        enqueueCanvas(canvas);
      }
      if (frame) {
        frame.dataset.declarative = String(mode === "declarative");
        updatePreviews();
      }
    };
  });
}

let copyFormat = "utility";
let tokenSearch = "";

function tokenGroups() {
  const utilities = {
    canvas:"bg-canvas", rail:"bg-rail", surface:"bg-surface", primary:"bg-primary",
    surface_elevated:"bg-surface-elevated", dialog:"bg-dialog", dialog_border:"border-dialog-border",
    border:"border-border", primary_hover:"bg-primary-hover", primary_active:"bg-primary-active",
    on_primary:"text-on-primary", selected:"bg-selected", focus:"ring-focus", text:"text-default",
    secondary_text:"text-secondary", field_border:"border-field-border", description_text:"text-muted", state_active:"border-active",
    state_warning:"border-warning", state_failed:"border-failed"
  };
  const groups = {
    roles: Object.entries(theme.roles).map(([role, color]) =>
      [utilities[role], "theme.palette." + role, color])
  };
  ["brand", "neutral"].forEach((scale, i) => {
    groups[scale] = theme.colors.map(row =>
      [`bg-${scale}-${row[0]}`, `theme.palette.${scale}.get(::segal_cpui::Step::S${row[0]})`, row[i+1]]);
  });
  const prefix = {Spacing:"p-", Radii:"rounded-", Typography:"text-"};
  for (const [group, entries] of Object.entries(tokens)) {
    groups[group] = Object.entries(entries).map(([key, value]) => {
      const alias = group === "Radii" && key === "small" ? "sm" : key.replace("body_large", "body-lg");
      return [prefix[group] + alias, "theme." + group.toLowerCase() + "." + key, value + "px"];
    });
  }
  return groups;
}

function swatches(roles) {
  return ["surface", "primary", "text"].map(key =>
    `<code><i style="background:${roles[key]}"></i>${key} ${roles[key]}</code>`).join("");
}

const custom = {base:"#202020", accent:"#9aa8f0", light:false};

async function setupCustomTheme(panel) {
  const mod = await loadWasm();
  if (!panel.isConnected) return;
  if (!mod) {
    panel.querySelector("p").textContent = t(canUseWasm() ? "previewFailed" : "wasm");
    return;
  }
  const demo = panel.querySelector(".color-demo");
  const code = panel.querySelector("pre code");
  function render() {
    const {base, accent, light} = custom;
    const [surface, primary, text, onPrimary] = mod.custom_palette(base, accent, light);
    demo.style.background = surface;
    demo.style.color = text;
    demo.querySelector("span").style.background = primary;
    demo.querySelector("span").style.color = onPrimary;
    panel.querySelector(".swatches").innerHTML = swatches({surface, primary, text});
    code.textContent = `use segal_cpui::{SegalTheme, ThemeColors};

let colors = ThemeColors::from_rgb(0x${base.slice(1)}, 0x${accent.slice(1)})
    .with_light(${light});
let theme = SegalTheme::from_colors(colors);`;
    bindCopy(panel.querySelector(".copy"), code);
  }
  for (const input of panel.querySelectorAll("input")) {
    const key = input.name;
    const prop = key === "light" ? "checked" : "value";
    input[prop] = custom[key];
    const update = () => {
      custom[key] = input[prop];
      if (prop === "value") input.nextElementSibling.textContent = input.value;
    };
    update();
    input.oninput = () => { update(); render(); };
  }
  render();
  panel.querySelector(".theme-editor").hidden = false;
  // The editor expands above bookmarked token sections when WASM finishes loading.
  const anchor = document.activeElement;
  if (anchor?.matches(".token-groups section")) anchor.scrollIntoView();
}

function palette() {
  resetPreviewQueue();
  let customView = location.hash === "#tokens/custom";
  const groups = Object.entries(tokenGroups());
  const link = ([key, items]) => `<a href="#tokens/${key}">${t(key)}<small>${items.length}</small></a>`;
  const modeNav = `<nav class="token-mode" aria-label="${t("tokenViews")}">
    <a href="#tokens"${customView ? "" : ' aria-current="page"'}><span class="preset-dot" aria-hidden="true"></span><span>${t("presetTokens")}</span><small>${theme.name}</small></a>
    <a href="#tokens/custom"${customView ? ' aria-current="page"' : ""}>${t("customTheme")}</a>
  </nav>`;
  workbench(`<div class="rail-views">
      <a href="#tokens"${customView ? "" : ' aria-current="page"'}><span class="rail-view-label"><span class="preset-dot" aria-hidden="true"></span>${t("presetTokens")}</span><small>${theme.name}</small></a>
      <a href="#tokens/custom"${customView ? ' aria-current="page"' : ""}>${t("customTheme")}</a>
    </div>
    <input type="search" placeholder="${t("filterTokens")}" aria-label="${t("filterTokens")}">
    <h3>${t("colors")}</h3>${groups.slice(0,3).map(link).join("")}
    <h3>${t("dimensions")}</h3>${groups.slice(3).map(link).join("")}
    <h3 id="format-label">${t("format")}</h3>
    <div class="formats" data-frame="format-tabs" role="tablist" aria-labelledby="format-label">
      <button data-slot role="tab" aria-controls="token-panel" id="format-utility" data-format="utility">style!</button>
      <button data-slot role="tab" aria-controls="token-panel" id="format-rust" data-format="rust">Rust</button>
    </div>`,
    heading(t("design"), customView ? t("customSandbox") : t("presetHelp"), modeNav) +
    `<section id="tokens-custom" class="custom-workspace">
      <div class="custom-workspace-head">
        <div>
          <span class="workspace-badge">${t("customBadge")}</span>
          <h2>${t("customTheme")}</h2>
          <p>${t("customHelp")}</p>
        </div>
        <a class="inline" href="#tokens">${t("presetTokens")} · ${theme.name} →</a>
      </div>
      <div class="theme-editor" hidden>
        <div class="custom-preview-col">
          <div class="seeds">${["base","accent"].map(key =>
            `<label>${t("seed." + key)} <input type="color" name="${key}"><code></code></label>`).join("")}
            <label><input type="checkbox" name="light"> ${t("light")}</label></div>
          <div class="color-demo"><strong>${t("template.settings")}</strong><span>${t("saveExample")}</span></div>
          <div class="swatches"></div>
        </div>
        <div class="snippet"><div class="bar">${t("useTheme")}${copyIcon()}</div><pre><code lang="en"></code></pre></div>
      </div>
    </section><div class="token-groups" id="token-panel" role="tabpanel">` + groups.map(([key, items]) =>
      `<section id="tokens-${key}"><h2>${t(key)}</h2>
      ${key === "brand" ? `<p>${t("deprecated")}</p>` : ""}
      <div class="token-list">${items.map(([utility, rust, value]) =>
        `<label data-utility="${utility}" data-rust="${rust}">
          ${value.startsWith("#") ? `<i style="background:${value}"></i>` : ""}
          <code></code><small>${value}</small>${copyIcon()}</label>`).join("")}</div></section>`).join("") +
    '</div><p role="status"></p>', "format");
  const input = main.querySelector(".rail input");
  const editor = main.querySelector("#tokens-custom");
  const tokenPanel = main.querySelector(".token-groups");
  const rail = main.querySelector(".rail");
  const summary = main.querySelector(".heading p");
  const formats = main.querySelector(".formats");
  const tabs = [...formats.querySelectorAll("[data-format]")];
  setupCustomTheme(editor);
  input.value = tokenSearch;
  const status = main.querySelector('.token-groups + [role="status"]');
  function syncView() {
    if (tokenSearch && customView) {
      customView = false;
      history.replaceState(history.state, "", "#tokens");
    }
    editor.hidden = !customView;
    tokenPanel.hidden = customView;
    status.hidden = customView;
    rail.classList.toggle("custom-active", customView);
    summary.textContent = customView ? t("customSandbox") : t("presetHelp");
    for (const nav of main.querySelectorAll(".token-mode, .rail-views")) {
      const [presetLink, customLink] = nav.querySelectorAll("a");
      if (customView) {
        presetLink.removeAttribute("aria-current");
        customLink.setAttribute("aria-current", "page");
      } else {
        presetLink.setAttribute("aria-current", "page");
        customLink.removeAttribute("aria-current");
      }
    }
  }
  function update() {
    tokenSearch = input.value;
    tabs.forEach((button, index) => {
      const selected = button.dataset.format === copyFormat;
      button.setAttribute("aria-selected", selected);
      button.tabIndex = selected ? 0 : -1;
      if (selected) formats.dataset.active = index;
    });
    main.querySelector("#token-panel").setAttribute("aria-labelledby", "format-" + copyFormat);
    paintFrame(formats);
    main.querySelectorAll("[data-rust]").forEach(token => {
      const code = token.querySelector("code");
      code.innerHTML = highlight(token.dataset[copyFormat], copyFormat === "utility");
      token.hidden = !matches(tokenSearch, token.dataset.rust, token.dataset.utility, token.querySelector("small").textContent);
      bindCopy(token.querySelector(".copy"), code, t("copy") + " · " + code.textContent);
    });
    syncView();
    main.querySelectorAll(".token-groups section").forEach(section => section.hidden = !section.querySelector("[data-rust]:not([hidden])"));
    status.textContent = customView || main.querySelector(".token-groups section:not([hidden])") ? "" : t("none");
  }
  tabs.forEach(button => button.onclick = () => {
    copyFormat = button.dataset.format;
    update();
  });
  formats.onkeydown = event => {
    const index = tabs.indexOf(event.target);
    const next = {ArrowLeft:index - 1, ArrowRight:index + 1, Home:0, End:tabs.length - 1}[event.key];
    if (next === undefined) return;
    event.preventDefault();
    const tab = tabs[(next + tabs.length) % tabs.length];
    tab.focus();
    tab.click();
  };
  input.oninput = update;
  if (location.hash === "#tokens/custom") input.value = "";
  update();
  bindFrames();
}

preference.onchange = event => {
  if (reduced === event.matches) return;
  reduced = event.matches;
  if (reduced) stopSelections();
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
  updatePreviews();
};

function motionExamples() {
  const example = (id,name,stage,label) =>
    `<section class="motion" id="motion-${id}"><div class="bar"><h2>${name}</h2><small></small></div>
      ${stage}<div class="values">${label}</div></section>`;
  const tabs = `<div class="stage" aria-busy="true"><div class="tab-sample" aria-hidden="true">
    <span>view!</span><span>${t("imperative")}</span></div></div>`;
  const spinner = t("name.spinner");
  return example("Tabs",t("name.tabs"),tabs,"EaseOutQuint") +
    example("Spinner",spinner,preview("spinner-cycle",spinner,56),spinnerPatterns.join(" · "));
}

function curveCard(name) {
  return `<section class="motion curve" id="motion-${name}"><div class="bar"><h2>${name}</h2><small></small></div>
    <div class="stage" aria-busy="true"><svg viewBox="0 0 240 128" aria-hidden="true">
      <path d="M20 28H220M20 96H220M20 28V96M220 28V96"/>
      <polyline/><circle r="4"/><rect x="16" y="110" width="16" height="8" rx="4"/>
    </svg></div></section>`;
}

let motionFrame;
function presets() {
  cancelAnimationFrame(motionFrame);
  const choices = ["buttons", "badge", "alert", "switch", "avatar", "status-card", "slider"];
  const transport = `<div class="transport"><h3>${t("transport")}</h3>
      <div class="timeline"><button disabled>${t("play")}</button><button disabled>${t("restart")}</button>
        <input disabled aria-label="${t("time")}" type="range" min="0" value="0">
        <span></span></div>
      <div class="tools">
        <label>${t("subject")} <select id="subject"></select></label>
        <label>${t("speed")} <select id="speed"><option value=".1">0.1×</option><option value=".25" selected>0.25×</option><option value=".5">0.5×</option><option value="1">1×</option></select></label>
        <label class="filter"><input type="checkbox" id="short">${t("short")}</label>
        <label class="filter"><input type="checkbox" id="loop" ${reduced ? "" : "checked"}>${t("loop")}</label>
        <label class="filter"><input type="checkbox" id="reduce" ${reduced ? "checked" : ""}>${t("reduce")}</label>
      </div></div>`;
  workbench(transport, heading(t("motionTitle"), t("motionIntro")) +
    `<div class="grid comparisons">${motionExamples()}${curveNames.map(curveCard).join("")}
    ${motion.map(([name, intent]) =>
      `<section class="motion preset" id="motion-${name}"><div class="bar"><h2>${name}</h2><small></small></div>
       <p>${t("motion." + name) || intent}</p>${preview("buttons", t("name.buttons"))}<div class="values"></div></section>`).join("")}</div>`, "transport");
  const subject = main.querySelector("#subject");
  for (const id of choices) {
    const name = componentName(components.find(row => row[0] === id));
    subject.add(new Option(name, id));
  }
  const speed = main.querySelector("#speed");
  const short = main.querySelector("#short");
  const loop = main.querySelector("#loop");
  const reduce = main.querySelector("#reduce");
  const [play, restart, slider, clock] = main.querySelector(".timeline").children;
  const cards = [...main.querySelectorAll(".preset")].map(section => ({
    canvas: section.querySelector("canvas"), time: section.querySelector("small"),
    values: section.querySelector(".values")
  }));
  const tabs = main.querySelector("#motion-Tabs .tab-sample");
  const spinner = main.querySelector("#motion-Spinner canvas");
  const curves = [...main.querySelectorAll(".curve")].map((section,i) => ({
    name:curveNames[i], line:section.querySelector("polyline"), dot:section.querySelector("circle"),
    pill:section.querySelector("rect"), time:section.querySelector("small")
  }));
  let elapsed = 0, duration, playing = false, last;
  function paint() {
    const ms = Math.min(elapsed, duration);
    slider.value = Math.round(ms);
    clock.textContent = Math.round(ms) + " ms";
    if (!wasmModule) return;
    const samples = wasmModule.sample_motion(reduced, ms);
    spinner.phase = reduced ? 0 : (ms % 1000) / 1000;
    const step = spinner.frames && Math.floor(spinner.phase * spinner.frames.length);
    if (spinner.frames && spinner.step !== step) {
      spinner.step = step;
      spinner.getContext("2d").putImageData(spinner.frames[step],0,0);
    }
    const fraction = reduced ? 1 : Math.min(1,ms / selectionMs);
    for (const {name,line,dot,pill} of curves) {
      const points = motionCurves[name];
      const end = points.length - 1;
      if (!line.hasAttribute("points")) {
        line.setAttribute("points",Array.from(points,(p,i) => `${20 + 200*i/end},${96 - 68*p}`).join(" "));
      }
      const i = Math.min(end-1,Math.floor(fraction*end));
      const progress = points[i] + (points[i+1] - points[i]) * (fraction*end-i);
      dot.setAttribute("cx",20 + 200*fraction);
      dot.setAttribute("cy",96 - 68*progress);
      pill.setAttribute("x",16 + 164*progress);
      if (name === "EaseOutQuint") tabs.style.setProperty("--slide",progress * 100 + "%");
    }
    cards.forEach(({canvas, values}, i) => {
      const [opacity, scale, x] = samples.subarray(i * 3, i * 3 + 3);
      canvas.style.opacity = opacity;
      canvas.style.transform = `translateX(${x}px) scale(${scale})`;
      const label = `${t("opacity")} ${opacity.toFixed(2)}  ×${scale.toFixed(3)}  x ${x.toFixed(1)}px`;
      if (values.textContent !== label) values.textContent = label;
    });
  }
  function run(active) {
    cancelAnimationFrame(motionFrame);
    playing = active;
    play.textContent = t(active ? "pause" : "play");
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
    const timing = reduced ? t("off") : selectionMs + " ms";
    for (const {time} of curves) time.textContent = timing;
    main.querySelector("#motion-Tabs small").textContent = timing;
    main.querySelector("#motion-Spinner small").textContent = reduced ? t("off") : "1000 ms · " + t("Repeat");
    elapsed = reset ? (reduced ? duration / 2 : 0) : Math.min(elapsed, duration);
    cards.forEach(({canvas, time}, i) => {
      const [ms, playback] = specs[i];
      time.textContent = ms ? `${ms} ms · ${t(playback)}` : t("off");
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
    if (reduced) stopSelections();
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
    if (!play.isConnected) return;
    for (const stage of main.querySelectorAll(".motion .stage[aria-busy]")) {
      stage.removeAttribute("aria-busy");
      if (!mod) stage.textContent = t(canUseWasm() ? "previewFailed" : "wasm");
    }
    if (!mod) return;
    play.disabled = restart.disabled = slider.disabled = false;
    paint();
    if (!reduced) run(true);
  });
}

function route() {
  document.documentElement.classList.remove("booting");
  delete document.documentElement.dataset.bootPage;
  clearFrames();
  templateResize?.disconnect();
  templateResize = null;
  catalogObserver?.disconnect();
  cardSizes.disconnect();
  catalogObserver = null;
  resetPreviewQueue();
  cancelAnimationFrame(motionFrame);
  window.onscroll = null;
  const [tab, section, row] = (location.hash.slice(1) || "home").split("/");
  const component = components.find(([id]) => location.hash === `#components/${id}`);
  const page = ["home", "api", "tokens", "motion", "templates"].includes(tab) ? tab : "components";
  selectPage(page);
  if (page === "home") home();
  else if (page === "templates") templateGallery(section);
  else if (page === "api") reference();
  else if (page === "tokens") palette();
  else if (page === "motion") presets();
  else if (component) detail(component);
  else catalog();
  window.scrollTo(0, 0);
  const target = document.getElementById(page + "-" + section);
  if (target) {
    const item = document.getElementById(section + "-row-" + row);
    const anchor = target.contains(item) ? item : target;
    anchor.scrollIntoView();
    anchor.tabIndex = -1;
    anchor.focus({preventScroll:true});
    window.onscroll?.();
  }
}

window.onhashchange = event => {
  route();
  const previous = new URL(event.oldURL).hash;
  const tile = [...main.querySelectorAll(".tile:not([hidden]) h2 a")].find(link => link.hash === previous);
  if (tile) tile.focus();
  else if (!main.contains(document.activeElement)) main.querySelector("h1").focus({preventScroll:true});
};
start();
