// CPUI owns the controls and panel geometry. Align native text, form fields,
// links and live previews with the rectangles it measured in logical pixels.
const surfaces = new Map();
const frameSizes = new ResizeObserver(entries => {
  for (const {target} of entries) paintFrame(target);
});

function clearFrames() {
  frameSizes.disconnect();
  surfaces.clear();
}

function paintFrame(host) {
  if (host.classList.contains("minimized") || !wasmModule || !host.isConnected || !host.clientWidth || !host.clientHeight) return;
  const {frame, active = 0, choice = 0} = host.dataset;
  const w = host.clientWidth, h = host.clientHeight;
  const key = [frame, theme.id, glass, w, h, active, choice].join("/");
  let canvas = host.querySelector(":scope > .chrome");
  if (canvas?.dataset.key === key) return;
  let entry = surfaces.get(key);
  if (!entry) {
    const slots = new Float32Array(128);
    const bytes = wasmModule.render_frame(frame, theme.id, w, h, +active, +choice, glass, slots);
    entry = {slots, pixels:new ImageData(new Uint8ClampedArray(bytes.buffer,bytes.byteOffset,bytes.length), w, h)};
    // Reuse repeated card sizes, without keeping full-page buffers after resize.
    if (w*h < 250000 && surfaces.size < 48) surfaces.set(key,entry);
  }
  if (!canvas) {
    canvas = document.createElement("canvas");
    canvas.className = "chrome";
    canvas.setAttribute("aria-hidden", "true");
    host.prepend(canvas);
  }
  canvas.width = w;
  canvas.height = h;
  canvas.getContext("2d").putImageData(entry.pixels,0,0);
  canvas.dataset.key = key;
  const parts = host.querySelectorAll(":scope > [data-slot]:not([hidden])");
  parts.forEach((part,i) => {
    const [x,y,width,height] = entry.slots.subarray(i*4,i*4+4);
    Object.assign(part.style,{left:x+"px", top:y+"px", width:width+"px", height:height+"px"});
  });
  host.classList.add("painted");
}

function bindFrames() {
  if (!main.querySelector("[data-frame]")) return;
  main.querySelectorAll("[data-frame]").forEach(host => {
    frameSizes.observe(host);
    paintFrame(host);
  });
  if (!wasmModule) loadWasm().then(mod => {
    if (mod) main.querySelectorAll("[data-frame]").forEach(paintFrame);
  });
}

function segments(axis, labels, selected, choices) {
  const frame = axis === "style" ? "code-style" : "segments";
  return `<div class="segments" role="group" aria-label="${t(axis)}" data-frame="${frame}"
    data-active="${selected}" data-choice="${labels.length}">` +
    labels.map((label,i) => `<button data-axis="${axis}" data-key="${choices?.[i] ?? i}"
      aria-pressed="${i === selected}">${label}</button>`).join("") + "</div>";
}

function selectSegment(group,index) {
  group.dataset.active = index;
  group.querySelectorAll("button").forEach((button,i) => button.setAttribute("aria-pressed",i===index));
  paintFrame(group);
}

// One real tag (or an imperative call) from the same source as the detail page.
function sampleLine([id,,,rust,view]) {
  const tags = view?.match(/<[a-z_]\w*(?:\s[^>]*?)?\s*\/?>/gs) || [];
  const tag = tags.find(tag => !/^<(col|row|stack|text)\b/.test(tag));
  if (tag) return tag.replace(/\s+/g," ");
  const calls = {
    items:"list.show::<()>", "status-card":"card.show", table:"table", "node-card-settings":"card.show",
    "tool-panel":"tool_panel", "tool-island":"tool_island", "tool-strip":"strip.show",
    "bottom-bar":"bottom_bar", "window-frame":"window_frame", "detail-panel":"show_with_footer", "command-list":"list.show",
    "icon-controls":"toggle", "state-mark":"mark_turn"
  };
  const name = calls[id];
  const start = name && rust.indexOf(name+"(");
  return (start >= 0 ? rust.slice(start) : rust).replace(/\s+/g," ").split(/[;\n]/)[0];
}
