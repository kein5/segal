// CPUI owns the controls and panel geometry. Align native text, form fields,
// links and live previews with the rectangles it measured in logical pixels.
const surfaces = new Map();
const frameSizes = new ResizeObserver(entries => {
  for (const {target} of entries) paintFrame(target);
});

// The Workbench is a cached CPUI snapshot. Move only its selected background
// between snapshots, leaving labels, focus and hit targets in their final slots.
const selections = new Map();

function finishSelection(host) {
  const motion = selections.get(host);
  if (!motion) return;
  const box = motion.marker.getBoundingClientRect();
  motion.animation.cancel();
  motion.marker.remove();
  selections.delete(host);
  motion.restore();
  return box;
}

function stopSelections() {
  for (const host of selections.keys()) finishSelection(host);
}

function moveSelection(host, marker, from, to, restore) {
  const rect = host.getBoundingClientRect();
  const dx = from.left - to.left, dy = from.top - to.top;
  const distance = Math.hypot(dx,dy);
  if (!distance || reduced || !wasmModule) return restore();
  const transformAt = remaining => {
    const scale = 1 + (from.width/to.width - 1) * remaining;
    return `translate(${dx*remaining}px,${dy*remaining}px) scaleX(${scale})`;
  };
  let duration;
  const frames = [];
  if (host.matches("header nav, [data-frame=code-style]")) {
    // EaseOutQuint leaves (1 - t)^5 of the distance at each time fraction t.
    duration = 200;
    for (let i=0; i<=100; i++) {
      frames.push({transform:transformAt((1 - i/100) ** 5)});
    }
  } else {
    const path = wasmModule.selection_path(distance);
    duration = path[6]*1000;
    for (let i=0; i<path.length; i+=2) {
      frames.push({
        offset:path[i]/path[6], easing:"cubic-bezier(.333333,0,.666667,1)",
        transform:transformAt(1 - path[i+1]/distance)
      });
    }
  }
  marker.className = "selection-motion";
  marker.setAttribute("aria-hidden","true");
  Object.assign(marker.style, {
    left:to.left-rect.left+"px", top:to.top-rect.top+"px", width:to.width+"px", height:to.height+"px"
  });
  host.append(marker);
  const animation = marker.animate(frames, {duration, fill:"both"});
  selections.set(host,{marker,animation,restore});
  animation.onfinish = () => {
    if (selections.get(host)?.animation === animation) finishSelection(host);
  };
}

// The previous snapshot still has an empty background at the destination.
// Save it before repainting so the selected pill is never drawn twice.
function frameTransition(host,canvas,active) {
  const running = finishSelection(host);
  const before = Number(canvas?.dataset.active);
  if (!canvas || reduced || !Number.isInteger(before) || before === +active ||
      canvas.width !== host.clientWidth || canvas.height !== host.clientHeight) return;
  const selector = {workbench:"[data-template]",categories:"[data-axis=category]",
    segments:"button","code-style":"button"}[host.dataset.frame];
  if (!selector) return;
  const buttons = host.querySelectorAll(selector);
  const from = running || buttons[before]?.getBoundingClientRect();
  const to = buttons[active]?.getBoundingClientRect();
  if (!from?.width || !to?.width) return;
  const bounds = canvas.getBoundingClientRect();
  const x = Math.round(to.left-bounds.left), y = Math.round(to.top-bounds.top);
  const w = Math.round(to.width), h = Math.round(to.height);
  const ctx = canvas.getContext("2d");
  const empty = ctx.getImageData(x,y,w,h);
  return () => {
    const marker = document.createElement("canvas");
    marker.width=w;
    marker.height=h;
    const selected = ctx.getImageData(x,y,w,h);
    // Leave the rounded track behind, including the transparent glass corners.
    const layer = new ImageData(new Uint8ClampedArray(selected.data),w,h);
    const pixels = new Uint32Array(layer.data.buffer);
    const background = new Uint32Array(empty.data.buffer);
    for (let i=0; i<pixels.length; i++) {
      if (pixels[i] === background[i]) pixels[i] = 0;
    }
    marker.getContext("2d").putImageData(layer,0,0);
    ctx.putImageData(empty,x,y);
    moveSelection(host,marker,from,to,() => ctx.putImageData(selected,x,y));
  };
}

function selectPage(page) {
  const nav = document.querySelector("header nav");
  const before = nav.querySelector("[aria-current]");
  const after = nav.querySelector(`a[href="#${page}"]`);
  if (before === after) return;
  const from = finishSelection(nav) || before?.getBoundingClientRect();
  before?.removeAttribute("aria-current");
  after?.setAttribute("aria-current","page");
  const to = after?.getBoundingClientRect();
  if (from?.width && to?.width && !reduced && wasmModule) {
    nav.classList.add("moving");
    moveSelection(nav,document.createElement("span"),from,to,() => nav.classList.remove("moving"));
  }
}

window.addEventListener("resize",stopSelections);

function clearFrames() {
  for (const host of selections.keys()) {
    if (main.contains(host)) finishSelection(host);
  }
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
  const transition = frameTransition(host,canvas,active);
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
  canvas.dataset.active = active;
  const parts = host.querySelectorAll(":scope > [data-slot]:not([hidden])");
  parts.forEach((part,i) => {
    const [x,y,width,height] = entry.slots.subarray(i*4,i*4+4);
    Object.assign(part.style,{left:x+"px", top:y+"px", width:width+"px", height:height+"px"});
  });
  host.classList.add("painted");
  transition?.();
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
