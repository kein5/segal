// Small excerpts of the controls in examples/templates, in both supported styles.
const extracts = {
  shell: [["sidebar-group","dropdown-menu","table","toggle","bottom-bar"],
`<row class="w-full h-full">
  <sidebar label="Workspace"
    width={sidebar_width(theme)}>
    <sidebar_group title="Projects">
      <sidebar_item
        value={&mut self.nav}
        id={0}
        label="Studio session" />
    </sidebar_group>
  </sidebar>
  <vertical_separator />
</row>`,
`sidebar(ui, theme, "Workspace",
    sidebar_width(theme), |ui| {
    sidebar_group(ui, theme,
        "Projects", |ui| {
        sidebar_item(ui, theme,
            &mut self.nav, 0,
            "Studio session", None);
    });
});
vertical_separator(ui, theme);`],
  settings: [["theme-preview","select","segmented","switch"],
`<segmented
  label="Motion"
  value={&mut self.motion_mode}
  items={&items} compact />`,
`segmented(ui, theme, "Motion",
    &mut self.motion_mode,
    &items, true);`],
  setup: [["step-meter","field","input","segmented"],
`<field label="Workspace name"
  required>
  <input label="Workspace name"
    value={&mut self.workspace_name} />
</field>`,
`field(ui, theme, "Workspace name",
    FieldOptions {
        required: true,
        ..Default::default()
    }, |ui| {
    input(ui, theme, "Workspace name",
        &mut self.workspace_name,
        EditMode::Editable);
});`],
  profiles: [["items","tabs","sheet","empty","progress"],
`<tabs
  label="Profile sections"
  value={&mut self.tab}
  items={&tab_items} />`,
`tabs(ui, theme,
    "Profile sections",
    &mut self.tab, &tab_items);`],
  dashboard: [["segmented","popover","waterfall","table"],
`<waterfall
  label="Pipeline timing"
  lanes={&lanes}
  least={400}
  format={&|ms| format!("{ms} ms")} />`,
`Waterfall {
    label: "Pipeline timing",
    lanes: &lanes,
    least: 400,
    format: &|ms| format!("{ms} ms"),
}.show(ui, theme);`]
};

const bench = {template:0, mode:0, pane:1};
function selectedTemplate() {
  return templates[bench.template][0];
}

// Keep leading spaces in the copied source. Give soft wraps an extra indent.
function homeCode(source) {
  return source.split("\n").map(line => {
    const spaces = line.length - line.trimStart().length;
    return `<span class="source-line" style="--hang:${1.25 + spaces * 0.25}em">${highlight(line)}</span>`;
  }).join("\n");
}

function benchCode() {
  const [parts,view,rust] = extracts[selectedTemplate()];
  const code = bench.mode ? rust : "view!(ui, theme, {\n  " + view.replaceAll("\n","\n  ") + "\n});";
  main.querySelector(".bench code").innerHTML = homeCode(code);
  main.querySelector(".used").innerHTML = parts.map(id =>
    `<a href="#components/${id}" data-frame="surface">${id.replaceAll("-","_")}</a>`).join("");
  main.querySelector(".bench-file").textContent = "examples/templates/" + selectedTemplate() + ".rs";
  main.querySelector(".open-template").href = "#templates/" + selectedTemplate();
}

function mountTemplate() {
  const stage = main.querySelector(".bench .stage");
  stage.querySelector("iframe")?.remove();
  const id = selectedTemplate();
  const frame = livePreview("template-"+id, t("template."+id), false, main.querySelector(".open-template"), stage);
  stage.querySelector("p").hidden = !!frame;
}

function refreshBench() {
  const host = main.querySelector(".bench");
  if (!host) return;
  const narrow = host.clientWidth < 960;
  host.dataset.active = bench.template;
  host.dataset.choice = bench.pane;
  // A frame resize can run before this observer updates which slots are visible.
  if (host.dataset.narrow !== String(narrow)) host.querySelector(":scope > .chrome")?.removeAttribute("data-key");
  host.dataset.narrow = narrow;
  host.querySelectorAll("[data-pane]").forEach(el => {
    el.hidden = el.dataset.pane === "tabs" ? !narrow : narrow && +el.dataset.pane !== bench.pane;
  });
  for (const button of host.querySelectorAll("[data-template]")) {
    button.setAttribute("aria-pressed",+button.dataset.template === bench.template);
  }
  for (const button of host.querySelectorAll("[data-theme]")) {
    button.setAttribute("aria-pressed",button.dataset.theme === theme.id);
  }
  host.querySelector(".session-name").textContent = theme.name + " · 960 × 600";
  const grid = main.querySelector(".evidence");
  grid.dataset.choice = grid.clientWidth < 880 ? 1 : 2;
  // CPUI divides this grid into equal rows. Leave space for wrapped examples.
  const examples = grid.querySelector("article > div");
  if (grid.classList.contains("painted")) {
    const bottom = parseFloat(getComputedStyle(examples.parentElement).paddingBottom);
    const row = examples.offsetTop + examples.offsetHeight + bottom + 1;
    grid.style.minHeight = row * (4 / grid.dataset.choice) + "px";
  }
  paintFrame(grid);
  paintFrame(host);
}

function home() {
  const loading = main.querySelector(".home-shell .loading-frame");
  const title = t("homeTitle").replace("\n","");
  const intro = t("homeIntro")
    .replace("{n}", components.length)
    .replace("{m}", themes.length)
    .replace("{templates}", templates.length)
    .replace(/ ([·・]) /g, "</span> $1 <span>");
  const metrics = ["0.1 ms","0.2 ms","28 MB","3 MB"];
  const source = "https://docs.rs/crate/cpui/0.5.0/source/README.md";
  const metric = i => `<a href="${source}" data-frame="metrics" title="CPUI 0.5.0 · README"><strong>${metrics[i]}</strong> ${t("metric"+i)}</a>`;
  const comparison = (id,preset) => {
    const label = preset ? preset.name+" · "+preset.roles.canvas : t("template."+id);
    return `<a href="#templates/${id}"><div class="stage">
      <canvas width="960" height="600" data-id="template-${id}" data-name="${label}" data-preset="${preset?.id || ""}" role="img" aria-label="${label}"></canvas>
      <p class="wasm-fallback" hidden>${t("previewFailed")}</p></div>${label} ↗</a>`;
  };
  const slider = components.find(row => row[0] === "slider");
  const tag = sampleLine(slider);
  const buttons = components.find(row => row[0]==="buttons");
  // Rust's stringify! can break a tag or put several controls on one line.
  // Restore the row and closure boundaries before counting the display lines.
  const declarative = buttons[4].replace(/\n\s*/g, " ")
    .replace(" <row", "\n  <row").replace(" </row> ", "\n  </row>\n")
    .replaceAll("> <", ">\n    <");
  const imperative = buttons[3].replace(/\n\s*/g, " ")
    .replace("; ui.container", ";\nui.container").replace("{ ui.", "{\n  ui.")
    .replace("; });", ";\n});").replaceAll("; ", ";\n  ");
  const listing = (name,source) => `<div data-frame="code"><b>${name} · ${t("lines").replace("{n}",source.trim().split("\n").length)}</b>
    <pre><code lang="en">${homeCode(source.trim())}</code></pre></div>`;
  document.title = "SEGAL · "+title;
  main.innerHTML = `<div class="intro">
      <div><h1 tabindex="-1">${title}</h1><p><span>${intro}</span></p></div>
      <div class="actions">
        <a data-frame="primary" href="#components">${t("browse")} →</a>
        <a data-frame="button" href="#api">${t("api")} →</a>
      </div>
    </div>
    <section class="bench" data-frame="workbench" aria-label="SEGAL Live Workbench">
      <button data-slot data-window="min" aria-label="${t("minimize")}"></button>
      <button data-slot data-window="max" aria-label="${t("maximize")}"></button>
      <button data-slot data-window="close" aria-label="${t("close")}"></button>
      <span class="bench-file"></span>
      <div data-slot data-pane="tabs">${segments("layoutMode",[t("templates"),t("demo"),"Rust"],bench.pane)}</div>
      <h2 data-slot data-pane="0">${t("templates")} · ${templates.length}</h2>
      ${templates.map(([id],i)=>`<button data-slot data-pane="0" data-template="${i}">${t("template."+id)}<small>0${i+1}</small></button>`).join("")}
      <h2 data-slot data-pane="0">${t("theme")} · ${themes.length}</h2>
      ${themes.map(item=>`<button data-slot data-pane="0" data-theme="${item.id}">${item.name}</button>`).join("")}
      <div data-slot data-pane="1" class="viewport"><div class="stage">
        <p class="wasm-fallback" hidden>${t(canUseWasm() ? "previewFailed" : "wasm")}</p></div></div>
      <div data-slot data-pane="2" class="source-head">${t("example")}${segments("style",["view!",t("imperative")],bench.mode)}</div>
      <pre data-slot data-pane="2"><code lang="en"></code></pre>
      <div data-slot data-pane="2" class="parts">${t("components")}<div class="used"></div></div>
      <div data-slot class="session">
        <span>WebAssembly · CPUI 0.5.0</span><span class="session-name"></span>
        <a class="open-template">${t("templates")} ↗</a>
        <button data-frame="button" class="restart">${t("resetTemplate")}</button>
      </div>
    </section>
    <button hidden data-frame="button" class="reopen">SEGAL Live Workbench</button>
    <p class="preview-note">${t("wasmSpeed")}
      <a class="inline" href="https://github.com/kein5/segal/blob/main/examples/gallery.rs">${t("nativeDemo")} ↗</a></p>
    <section class="home-try">
      <div class="starter tile">
        <div><h2><a href="#components/slider">${t("quickStart")}</a></h2>
          <p>${t("quickHelp")}</p></div>
        <pre><code lang="en">${highlight("view!(ui, theme, {\n  " + tag.replace(" range=", "\n    range=") + "\n});")}</code></pre>
        <div class="stage" data-id="slider" data-declarative="true" data-height="${slider[5]}">
          <p class="wasm-fallback" hidden>${t(canUseWasm() ? "previewFailed" : "wasm")}</p>
        </div>
      </div>
      <div class="explore">
        <div class="explore-card explore-theme">
          <div class="explore-head">
            <span class="explore-title"><span class="preset-dot" aria-hidden="true"></span>${t("theme")} · <strong class="active-theme-name">${theme.name}</strong></span>
            <a class="inline" href="#tokens/custom">${t("customTheme")} →</a>
          </div>
          <div class="swatches">${swatches(theme.roles)}</div>
        </div>
        <div class="explore-card explore-motion">
          <div class="explore-head">
            <a class="inline" href="#motion">${t("tryMotion")} →</a>
          </div>
          <p>${t("motionIntro")}</p>
        </div>
      </div>
    </section>
    <section class="evidence" data-frame="grid" data-choice="2">
      <article data-slot><h2>${t("compareCode")}</h2><div>${listing("view!",declarative)}${listing("style! + "+t("imperative"),imperative)}</div></article>
      <article data-slot><h2>${t("compareThemes")}</h2><div>${["forest","tabloid"].map(id=>comparison("dashboard",themes.find(item=>item.id===id))).join("")}</div></article>
      <article data-slot><h2><a href="${source}">${t("perf")} ↗</a></h2><div class="numbers">${metrics.map((_,i)=>metric(i)).join("")}</div></article>
      <article data-slot><h2><a href="#templates">${t("templates")} ↗</a></h2><div>${comparison("profiles")}${comparison("settings")}</div></article>
    </section>`;
  const host=main.querySelector(".bench");
  if (loading && canUseWasm()) {
    host.append(loading);
    loadWasm().then(mod => { if (!mod) loading.remove(); });
  }
  const view=host.querySelector(".viewport");
  const tabs=host.querySelector('[data-pane="tabs"] .segments');
  function pane(i) {
    bench.pane=i;
    selectSegment(tabs,i);
    refreshBench();
  }
  tabs.querySelectorAll("button").forEach((b,i)=>b.onclick=()=>pane(i));
  host.querySelectorAll("[data-template]").forEach(button=>button.onclick=()=>{
    bench.template=+button.dataset.template;
    benchCode();
    mountTemplate();
    pane(1);
    bindFrames();
  });
  host.querySelectorAll("[data-theme]").forEach(button=>button.onclick=()=>{
    picker.value=button.dataset.theme;
    changeTheme();
  });
  host.querySelectorAll('[data-axis="style"]').forEach((b,i)=>b.onclick=()=>{
    bench.mode=i;
    selectSegment(b.parentElement,i);
    benchCode();
    bindFrames();
  });
  host.querySelector(".restart").onclick=mountTemplate;
  const open=main.querySelector(".reopen");
  host.querySelector('[data-window="min"]').onclick=()=>host.classList.toggle("minimized");
  host.querySelector('[data-window="max"]').onclick=()=>{
    host.classList.remove("minimized");
    host.classList.toggle("expanded");
  };
  host.querySelector('[data-window="close"]').onclick=()=>{
    host.classList.remove("expanded");
    host.hidden=true; open.hidden=false; open.focus();
  };
  open.onclick=()=>{open.hidden=true;host.hidden=false;host.classList.remove("minimized");refreshBench();};
  benchCode();
  refreshBench();
  templateResize=new ResizeObserver(()=>{
    refreshBench();
    const scale=Math.min((view.clientWidth-20)/960,(view.clientHeight-20)/600);
    if (scale > 0) view.style.setProperty("--fit",scale);
  });
  templateResize.observe(host);
  templateResize.observe(view);
  templateResize.observe(main.querySelector(".evidence"));
  templateResize.observe(main.querySelector(".evidence article > div"));
  bindFrames();
  observePreviews();
  mountTemplate();
  mountCatalog();
}
