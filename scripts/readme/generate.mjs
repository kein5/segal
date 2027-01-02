#!/usr/bin/env node
// Generates responsive light/dark SVG diagrams for README.md and writes draw-readme.config.json.
// Facts, colors, miniature preview geometry and motion curves come directly from:
//   - src/themes.rs, src/tokens.rs, src/theme_preview.rs, src/motion.rs
//   - showcase/samples.js

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const OUT_DIR = resolve(ROOT, "assets/readme");
const DEFAULT_BASE_URL = "https://raw.githubusercontent.com/kein5/segal/main/";

const FONT_BODY =
  '-apple-system,BlinkMacSystemFont,"Segoe UI","Noto Sans",Helvetica,Arial,sans-serif,"Apple Color Emoji","Segoe UI Emoji"';
const FONT_MONO =
  'ui-monospace,SFMono-Regular,"SF Mono",Menlo,Consolas,"Liberation Mono",monospace';

const TIERS = [
  {
    id: "narrow",
    width: 324,
    suffix: "-narrow",
    minText: 14.0,
    hideMedia: "(min-width: 481px)",
    fullWidth: true,
  },
  {
    id: "compact",
    width: 460,
    suffix: "-compact",
    minText: 15.0,
    hideMedia: "(max-width: 480px), (min-width: 668px) and (max-width: 767px), (min-width: 932px)",
    fullWidth: true,
  },
  {
    id: "mid",
    width: 620,
    suffix: "-mid",
    minText: 14.0,
    hideMedia: "(max-width: 667px), (min-width: 768px) and (max-width: 931px), (min-width: 1266px)",
    fullWidth: true,
  },
  {
    id: "wide",
    width: 838,
    suffix: "",
    minText: 13.0,
    hideMedia: "(max-width: 1265px)",
    fullWidth: false,
  },
];

// Theme palettes for the SVG chrome, derived from Segal's Diurnal (light) and Graphite (dark).
const CHROME = {
  light: {
    pageBgs: ["#ffffff"],
    panelBg: "#f6f7fb",
    cardBg: "#ffffff",
    subBg: "#eef0f6",
    border: "#d1d2d5",
    borderStrong: "#737477",
    fg: "#19191b",
    muted: "#4c505b",
    accent: "#4853bd",
    accentSoft: "#c7d2ff",
    accentBg: "#ecf0ff",
    gridLine: "#d1d2d5",
    refLine: "#666b76",
    swatchBorderLight: "#c9ccd4",
    swatchBorderDark: "#19191b",
    // 60-30-10 in Diurnal (light)
    prop60: "#e7e8eb",
    prop60Text: "#19191b",
    prop30: "#cfd2db",
    prop30Text: "#19191b",
    prop10: "#4853bd",
    prop10Text: "#ffffff",
  },
  dark: {
    pageBgs: ["#0d1117", "#212830"],
    panelBg: "#1e1e1e",
    cardBg: "#2b2b2b",
    subBg: "#25262b",
    border: "#454545",
    borderStrong: "#808080",
    fg: "#fafafa",
    muted: "#c9c9c9",
    accent: "#9ca8e1",
    accentSoft: "#5b66a3",
    accentBg: "#363e73",
    gridLine: "#454545",
    refLine: "#a5a5a5",
    swatchBorderLight: "#555555",
    swatchBorderDark: "#5a5a5a",
    // 60-30-10 in Graphite (dark)
    prop60: "#161616",
    prop60Text: "#fafafa",
    prop30: "#373737",
    prop30Text: "#fafafa",
    prop10: "#8491d6",
    prop10Text: "#141414",
  },
};

// All 12 presets from showcase/samples.js (generated from src/themes.rs).
const PRESETS = [
  // Six dark presets
  {
    id: "graphite",
    name: "Graphite",
    light: false,
    isDefault: true,
    canvas: "#1e1e1e",
    rail: "#161616",
    surface: "#2b2b2b",
    selected: "#363e73",
    primary: "#8491d6",
    on_primary: "#1e1e1e",
    text: "#fafafa",
    secondary_text: "#c9c9c9",
    border: "#454545",
  },
  {
    id: "amber",
    name: "Amber",
    light: false,
    canvas: "#1c1a19",
    rail: "#121110",
    surface: "#272625",
    selected: "#643601",
    primary: "#ff9414",
    on_primary: "#1c1a19",
    text: "#f4f3f3",
    secondary_text: "#c3c2c1",
    border: "#41403e",
  },
  {
    id: "nocturnal",
    name: "Nocturnal",
    light: false,
    canvas: "#19191b",
    rail: "#111213",
    surface: "#262728",
    selected: "#144181",
    primary: "#5f97ea",
    on_primary: "#19191b",
    text: "#f3f3f3",
    secondary_text: "#c2c2c3",
    border: "#3f4042",
  },
  {
    id: "forest",
    name: "Forest",
    light: false,
    canvas: "#191a1a",
    rail: "#111212",
    surface: "#252626",
    selected: "#00512c",
    primary: "#46ae73",
    on_primary: "#191a1a",
    text: "#f4f4f4",
    secondary_text: "#c2c3c3",
    border: "#3e3f3f",
  },
  {
    id: "indigo",
    name: "Indigo",
    light: false,
    canvas: "#1a191e",
    rail: "#131216",
    surface: "#26252b",
    selected: "#4e2293",
    primary: "#a178ff",
    on_primary: "#1a191e",
    text: "#f4f4f4",
    secondary_text: "#c2c2c5",
    border: "#403f45",
  },
  {
    id: "burgundy",
    name: "Burgundy",
    light: false,
    canvas: "#1d1919",
    rail: "#141112",
    surface: "#292525",
    selected: "#722237",
    primary: "#d86e83",
    on_primary: "#1d1919",
    text: "#f4f3f3",
    secondary_text: "#c4c2c2",
    border: "#433f3f",
  },
  // Six light presets
  {
    id: "tabloid",
    name: "Tabloid",
    light: true,
    canvas: "#eef2f1",
    rail: "#e5e9e8",
    surface: "#f6f9f7",
    selected: "#c8dad0",
    primary: "#436c58",
    on_primary: "#fdfefd",
    text: "#171a19",
    secondary_text: "#202422",
    border: "#cfd3d2",
  },
  {
    id: "papyrus",
    name: "Papyrus",
    light: true,
    canvas: "#f8f1db",
    rail: "#efe8d2",
    surface: "#fdf9ec",
    selected: "#e1d3b7",
    primary: "#7c5d0c",
    on_primary: "#fffefb",
    text: "#1e1909",
    secondary_text: "#282211",
    border: "#d9d2bc",
  },
  {
    id: "paper",
    name: "Diurnal",
    light: true,
    canvas: "#f0f1f4",
    rail: "#e7e8eb",
    surface: "#f8f8fb",
    selected: "#c7d2ff",
    primary: "#4853bd",
    on_primary: "#fdfeff",
    text: "#19191b",
    secondary_text: "#222325",
    border: "#d1d2d5",
  },
  {
    id: "celeste",
    name: "Celeste",
    light: true,
    canvas: "#f0f9fe",
    rail: "#e6eff4",
    surface: "#f9fdfe",
    selected: "#bcdff9",
    primary: "#01699c",
    on_primary: "#feffff",
    text: "#161c1f",
    secondary_text: "#1f2529",
    border: "#d0d9de",
  },
  {
    id: "sakura",
    name: "Sakura",
    light: true,
    canvas: "#fdf5f8",
    rail: "#f3ebee",
    surface: "#fffbfc",
    selected: "#f6cdd9",
    primary: "#bd4073",
    on_primary: "#fffefe",
    text: "#1e191b",
    secondary_text: "#292225",
    border: "#ddd5d8",
  },
  {
    id: "wisteria",
    name: "Wisteria",
    light: true,
    canvas: "#f8f6fd",
    rail: "#efedf4",
    surface: "#fcfbfe",
    selected: "#ded1ff",
    primary: "#7143b6",
    on_primary: "#fefeff",
    text: "#1c1a20",
    secondary_text: "#252329",
    border: "#d8d6dd",
  },
];

// Graphite 10-step Brand & Neutral scales (exact values from assets/graphite.svg & README.md).
const GRAPHITE_SCALE = [
  { step: 50, brand: "#e9ecf8", brandFg: "#0d0d0d", neutral: "#fafafa", neutralFg: "#0d0d0d" },
  { step: 100, brand: "#dadff4", brandFg: "#0d0d0d", neutral: "#c9c9c9", neutralFg: "#0d0d0d" },
  { step: 200, brand: "#cad1ef", brandFg: "#0d0d0d", neutral: "#a5a5a5", neutralFg: "#0d0d0d" },
  { step: 300, brand: "#b3bde9", brandFg: "#0d0d0d", neutral: "#808080", neutralFg: "#0d0d0d" },
  { step: 400, brand: "#9ca8e1", brandFg: "#0d0d0d", neutral: "#454545", neutralFg: "#fafafa" },
  {
    step: 500,
    brand: "#8491d6",
    brandFg: "#0d0d0d",
    brandHighlight: true,
    neutral: "#373737",
    neutralFg: "#fafafa",
  },
  { step: 600, brand: "#7a87cd", brandFg: "#0d0d0d", neutral: "#2b2b2b", neutralFg: "#fafafa" },
  {
    step: 700,
    brand: "#5b66a3",
    brandFg: "#fafafa",
    neutral: "#1e1e1e",
    neutralFg: "#fafafa",
    neutralHighlight: true,
  },
  { step: 800, brand: "#4f5994", brandFg: "#fafafa", neutral: "#161616", neutralFg: "#fafafa" },
  { step: 900, brand: "#363e73", brandFg: "#fafafa", neutral: "#0d0d0d", neutralFg: "#fafafa" },
];

// Exact curve functions from src/motion.rs.
const MOTION_CURVES = [
  {
    name: "EaseIn",
    note: "Exit · 120 ms",
    fn: (t) => t * t * t,
  },
  {
    name: "EaseOut",
    note: "Enter · Dialog",
    fn: (t) => 1 - Math.pow(1 - t, 3),
  },
  {
    name: "EaseOutQuint",
    note: "Selection · 200 ms",
    fn: (t) => 1 - Math.pow(1 - t, 5),
  },
  {
    name: "EaseInOut",
    note: "Press · 120 ms",
    fn: (t) => t * t * (3 - 2 * t),
  },
  {
    name: "ArrivalSpring",
    note: "Arrival · 400 ms",
    fn: (t) => {
      const decay = 6.0;
      const freq = Math.sqrt(225.0 - decay * decay);
      const resp = (x) =>
        1 - Math.exp(-decay * x) * (Math.cos(freq * x) + (decay / freq) * Math.sin(freq * x));
      return resp(t) / resp(1.0);
    },
  },
];

const TIMING_TOKENS = [
  { label: "fast", value: "120 ms" },
  { label: "normal", value: "200 ms" },
  { label: "spring", value: "400 ms" },
  { label: "ring", value: "1,000 ms" },
];

const DARK_LAYERS = [
  { role: "rail", label: "Rails", step: "N800", hex: "#161616", fg: "#fafafa" },
  { role: "canvas", label: "Background", step: "N700", hex: "#1e1e1e", fg: "#fafafa" },
  { role: "surface", label: "Input fields", step: "N600", hex: "#2b2b2b", fg: "#fafafa" },
  { role: "selected", label: "Selected tab", step: "B900", hex: "#363e73", fg: "#fafafa" },
];

// ---------------------------------------------------------------------------
// WCAG contrast verification
// ---------------------------------------------------------------------------
function hexToRgb(hex) {
  const n = parseInt(hex.slice(1), 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}
function relLuminance(hex) {
  const [r, g, b] = hexToRgb(hex).map((v) => {
    const s = v / 255;
    return s <= 0.03928 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}
function contrast(a, b) {
  const la = relLuminance(a);
  const lb = relLuminance(b);
  return (Math.max(la, lb) + 0.05) / (Math.min(la, lb) + 0.05);
}
function verifyContrast() {
  const failures = [];
  const check = (label, fg, bg, min) => {
    const r = contrast(fg, bg);
    if (r < min) failures.push(`${label}: ${fg} on ${bg} = ${r.toFixed(2)}:1 (need >= ${min}:1)`);
  };
  for (const mode of ["light", "dark"]) {
    const c = CHROME[mode];
    check(`${mode}.fg on panelBg`, c.fg, c.panelBg, 4.5);
    check(`${mode}.fg on cardBg`, c.fg, c.cardBg, 4.5);
    check(`${mode}.muted on panelBg`, c.muted, c.panelBg, 4.5);
    check(`${mode}.muted on cardBg`, c.muted, c.cardBg, 4.5);
    check(`${mode}.accent on panelBg`, c.accent, c.panelBg, 4.5);
    check(`${mode}.accent on cardBg`, c.accent, c.cardBg, 4.5);
    check(`${mode}.refLine on cardBg`, c.refLine, c.cardBg, 3.0);
    check(`${mode}.prop60`, c.prop60Text, c.prop60, 4.5);
    check(`${mode}.prop30`, c.prop30Text, c.prop30, 4.5);
    check(`${mode}.prop10`, c.prop10Text, c.prop10, 4.5);
    for (const bg of c.pageBgs) {
      check(`${mode}.fg on page ${bg}`, c.fg, bg, 4.5);
      check(`${mode}.muted on page ${bg}`, c.muted, bg, 4.5);
    }
  }
  for (const s of GRAPHITE_SCALE) {
    check(`Graphite brand ${s.step}`, s.brandFg, s.brand, 4.5);
    check(`Graphite neutral ${s.step}`, s.neutralFg, s.neutral, 4.5);
  }
  for (const l of DARK_LAYERS) {
    check(`Layer ${l.role}`, l.fg, l.hex, 4.5);
  }
  if (failures.length) {
    throw new Error(`Contrast check failed:\n  ${failures.join("\n  ")}`);
  }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------
const r = (n) => Math.round(n * 2) / 2;
const esc = (s) =>
  String(s)
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");

function svgWrap(w, h, styleExtra, body) {
  return [
    `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}">`,
    `<style>`,
    `svg{font-family:${FONT_BODY}}`,
    `.mono{font-family:${FONT_MONO}}`,
    styleExtra,
    `</style>`,
    ...body,
    `</svg>`,
    "",
  ].join("\n");
}

// ---------------------------------------------------------------------------
// Figure 1: themes (12 real presets drawn with src/theme_preview.rs geometry)
// ---------------------------------------------------------------------------
function drawMiniUi(x, y, w, h, p, frameStroke) {
  const rad = Math.max(4, Math.min(8, h * 0.08));
  const rx = (fx) => r(x + fx * w);
  const ry = (fy) => r(y + fy * h);
  const rw = (fw) => r(fw * w);
  const rh = (fh) => r(fh * h);
  const knob = h * 0.11;
  const out = [];
  // Matches paint_theme_preview in src/theme_preview.rs
  out.push(`<rect x="${r(x)}" y="${r(y)}" width="${r(w)}" height="${r(h)}" rx="${r(rad)}" fill="${p.canvas}"/>`);
  out.push(`<rect x="${r(x)}" y="${r(y)}" width="${rw(0.29)}" height="${r(h)}" rx="${r(rad)}" fill="${p.rail}"/>`);
  // Cover right corners of rail cleanly so only left corners are rounded
  out.push(`<rect x="${r(x + w * 0.29 - rad)}" y="${r(y)}" width="${r(rad)}" height="${r(h)}" fill="${p.rail}"/>`);
  out.push(`<rect x="${rx(0.03)}" y="${ry(0.16)}" width="${rw(0.23)}" height="${rh(0.18)}" rx="3" fill="${p.selected}"/>`);
  for (const [fy, fw] of [
    [0.23, 0.14],
    [0.45, 0.11],
    [0.67, 0.16],
  ]) {
    out.push(`<rect x="${rx(0.065)}" y="${ry(fy)}" width="${rw(fw)}" height="${rh(0.045)}" rx="1.5" fill="${p.secondary_text}"/>`);
  }
  out.push(`<rect x="${rx(0.36)}" y="${ry(0.21)}" width="${rw(0.29)}" height="${rh(0.065)}" rx="2" fill="${p.text}"/>`);
  out.push(`<rect x="${rx(0.34)}" y="${ry(0.39)}" width="${rw(0.61)}" height="${rh(0.39)}" rx="4" fill="${p.surface}"/>`);
  out.push(`<rect x="${rx(0.39)}" y="${ry(0.56)}" width="${rw(0.24)}" height="${rh(0.05)}" rx="2" fill="${p.secondary_text}"/>`);
  out.push(`<rect x="${rx(0.74)}" y="${ry(0.51)}" width="${rw(0.16)}" height="${rh(0.15)}" rx="${r(h * 0.075)}" fill="${p.primary}"/>`);
  out.push(
    `<rect x="${r(x + w * 0.9 - knob - h * 0.02)}" y="${ry(0.53)}" width="${r(knob)}" height="${r(knob)}" rx="${r(knob / 2)}" fill="${p.on_primary}"/>`,
  );
  // Crisp outer border so light previews never melt into light cards (and dark into dark)
  out.push(
    `<rect x="${r(x + 0.5)}" y="${r(y + 0.5)}" width="${r(w - 1)}" height="${r(h - 1)}" rx="${r(rad)}" fill="none" stroke="${frameStroke}"/>`,
  );
  return out.join("\n");
}

function drawThemes(tier, mode) {
  const c = CHROME[mode];
  const w = tier.width;
  const cols = tier.id === "wide" ? 6 : tier.id === "narrow" ? 2 : 3;
  const pad = tier.id === "narrow" ? 12 : 16;
  const gap = tier.id === "narrow" ? 10 : 12;
  const cardW = (w - pad * 2 - gap * (cols - 1)) / cols;
  const thumbPad = 6;
  const thumbW = cardW - thumbPad * 2;
  const thumbH = Math.round(thumbW * 0.55);
  const labelSize = tier.id === "wide" ? 13.5 : tier.id === "compact" ? 15 : 14.5;
  const groupSize = tier.id === "wide" ? 14 : tier.id === "compact" ? 15 : 14.5;
  const labelRowH = Math.round(labelSize + 14);
  const cardH = thumbPad + thumbH + labelRowH;

  const groups = [
    { title: "Dark presets", items: PRESETS.filter((p) => !p.light) },
    { title: "Light presets", items: PRESETS.filter((p) => p.light) },
  ];

  const groupHeaderH = Math.round(groupSize + 12);
  const groupGap = 18;
  const rowsPerGroup = Math.ceil(6 / cols);
  const groupBlockH = groupHeaderH + rowsPerGroup * cardH + (rowsPerGroup - 1) * gap;
  const h = pad * 2 + groupBlockH * 2 + groupGap;

  const body = [];
  body.push(
    `<rect x="0.5" y="0.5" width="${w - 1}" height="${h - 1}" rx="12" fill="${c.panelBg}" stroke="${c.border}"/>`,
  );

  let y = pad;
  groups.forEach((group, gi) => {
    body.push(
      `<text x="${pad}" y="${r(y + groupSize)}" font-size="${groupSize}" font-weight="600" fill="${c.fg}">${esc(group.title)}</text>`,
    );
    const gridY = y + groupHeaderH;
    group.items.forEach((preset, idx) => {
      const col = idx % cols;
      const row = Math.floor(idx / cols);
      const cx = pad + col * (cardW + gap);
      const cy = gridY + row * (cardH + gap);
      const cardStroke = preset.isDefault ? c.accent : c.border;
      const cardStrokeW = preset.isDefault ? 1.5 : 1;
      body.push(
        `<rect x="${r(cx + 0.5)}" y="${r(cy + 0.5)}" width="${r(cardW - 1)}" height="${r(cardH - 1)}" rx="8" fill="${c.cardBg}" stroke="${cardStroke}" stroke-width="${cardStrokeW}"/>`,
      );
      body.push(
        drawMiniUi(cx + thumbPad, cy + thumbPad, thumbW, thumbH, preset, preset.border),
      );
      const textY = cy + thumbPad + thumbH + Math.round(labelSize + 7);
      const labelText = preset.isDefault && cardW >= 120 ? `${preset.name} *` : preset.name;
      body.push(
        `<text x="${r(cx + cardW / 2)}" y="${r(textY)}" font-size="${labelSize}" font-weight="${preset.isDefault ? 600 : 500}" text-anchor="middle" fill="${c.fg}">${esc(labelText)}</text>`,
      );
    });
    y = gridY + rowsPerGroup * cardH + (rowsPerGroup - 1) * gap + groupGap;
    if (gi === 0) {
      const divY = y - groupGap / 2;
      body.push(
        `<line x1="${pad}" y1="${r(divY)}" x2="${w - pad}" y2="${r(divY)}" stroke="${c.gridLine}"/>`,
      );
    }
  });

  // Note at bottom right on wide/mid/compact, or bottom left on narrow? Keep clean footer note for * default
  const footerSize = tier.minText;
  const totalH = h + Math.round(footerSize + 12);
  // Extend outer rect height to fit the subtle "* Default preset" legend cleanly
  body[0] = `<rect x="0.5" y="0.5" width="${w - 1}" height="${totalH - 1}" rx="12" fill="${c.panelBg}" stroke="${c.border}"/>`;
  body.push(
    `<text x="${pad}" y="${r(totalH - 12)}" font-size="${footerSize}" fill="${c.muted}">* Graphite is the default preset.</text>`,
  );

  return svgWrap(w, totalH, "", body);
}

// ---------------------------------------------------------------------------
// Figure 3: color-system (Graphite 10-step Brand & Neutral scales, responsive)
// ---------------------------------------------------------------------------
function drawColorSystem(tier, mode) {
  const c = CHROME[mode];
  const w = tier.width;
  const pad = tier.id === "narrow" ? 12 : 18;
  const titleSize = tier.id === "wide" ? 16 : tier.id === "compact" ? 16 : 15;
  const stepSize = tier.id === "wide" ? 14.5 : tier.id === "compact" ? 15 : 14.5;
  const hexSize = tier.id === "wide" ? 13 : tier.id === "compact" ? 15 : 14;
  const cols = tier.id === "wide" ? 10 : tier.id === "narrow" ? 2 : 5;
  const rows = 10 / cols;
  const colGap = tier.id === "wide" ? 6 : tier.id === "narrow" ? 10 : 8;
  const rowGap = tier.id === "narrow" ? 8 : 10;

  const cellW = (w - pad * 2 - colGap * (cols - 1)) / cols;
  const isNarrowRow = tier.id === "narrow";
  const swatchH = isNarrowRow ? 34 : 44;
  const cellH = isNarrowRow ? swatchH : swatchH + Math.round(hexSize + 10);
  const scaleHeaderH = Math.round(titleSize + 12);
  const scaleBlockH = scaleHeaderH + rows * cellH + (rows - 1) * rowGap;
  const scaleGap = 20;
  const legendSize = tier.minText;
  const legendH = Math.round(legendSize + 14);
  const h = pad * 2 + scaleBlockH * 2 + scaleGap + legendH;

  const body = [];
  body.push(
    `<rect x="0.5" y="0.5" width="${w - 1}" height="${h - 1}" rx="12" fill="${c.panelBg}" stroke="${c.border}"/>`,
  );

  const scales = [
    { name: "Brand", key: "brand", fgKey: "brandFg", hiKey: "brandHighlight", tag: "#9aa8f0 base" },
    { name: "Neutral", key: "neutral", fgKey: "neutralFg", hiKey: "neutralHighlight", tag: "#202020 base" },
  ];

  let y = pad;
  scales.forEach((sc, si) => {
    body.push(
      `<text x="${pad}" y="${r(y + titleSize)}" font-size="${titleSize}" font-weight="600" fill="${c.fg}">${esc(sc.name)}</text>`,
    );
    const gridY = y + scaleHeaderH;
    GRAPHITE_SCALE.forEach((item, idx) => {
      const col = idx % cols;
      const row = Math.floor(idx / cols);
      const cx = pad + col * (cellW + colGap);
      const cy = gridY + row * (cellH + rowGap);
      const fillHex = item[sc.key];
      const fgHex = item[sc.fgKey];
      const isHighlight = Boolean(item[sc.hiKey]);

      if (isNarrowRow) {
        // 2 columns x 5 rows: swatch pill on left, hex code on right inside a clean row card
        const swW = 54;
        body.push(
          `<rect x="${r(cx + 0.5)}" y="${r(cy + 0.5)}" width="${r(cellW - 1)}" height="${swatchH - 1}" rx="6" fill="${c.cardBg}" stroke="${c.border}"/>`,
        );
        if (isHighlight) {
          // Ensure white outline is visible in both light and dark modes, aligned with sibling rows
          body.push(
            `<rect x="${r(cx + 3)}" y="${r(cy + 3)}" width="${swW - 2}" height="${swatchH - 6}" rx="4" fill="#1e1e1e"/>`,
          );
          body.push(
            `<rect x="${r(cx + 5)}" y="${r(cy + 5)}" width="${swW - 6}" height="${swatchH - 10}" rx="3" fill="${fillHex}" stroke="#ffffff" stroke-width="2"/>`,
          );
        } else {
          const needsBorder =
            (mode === "light" && relLuminance(fillHex) > 0.72) ||
            (mode === "dark" && relLuminance(fillHex) < 0.04);
          const swStroke = needsBorder
            ? ` stroke="${mode === "light" ? c.swatchBorderLight : c.swatchBorderDark}"`
            : "";
          body.push(
            `<rect x="${r(cx + 3)}" y="${r(cy + 3)}" width="${swW - 2}" height="${swatchH - 6}" rx="4" fill="${fillHex}"${swStroke}/>`,
          );
        }
        body.push(
          `<text x="${r(cx + 2 + swW / 2)}" y="${r(cy + swatchH / 2 + stepSize * 0.36)}" font-size="${stepSize}" font-weight="700" text-anchor="middle" fill="${fgHex}">${item.step}</text>`,
        );
        body.push(
          `<text x="${r(cx + swW + 10)}" y="${r(cy + swatchH / 2 + hexSize * 0.35)}" class="mono" font-size="${hexSize}" fill="${c.muted}">${fillHex}</text>`,
        );
      } else {
        // Multi-column swatch above hex code
        if (isHighlight) {
          // Dark collar in light mode keeps the white outline crisp and clearly visible
          if (mode === "light") {
            body.push(
              `<rect x="${r(cx - 2)}" y="${r(cy - 2)}" width="${r(cellW + 4)}" height="${swatchH + 4}" rx="8" fill="#1e1e1e"/>`,
            );
            body.push(
              `<rect x="${r(cx + 1)}" y="${r(cy + 1)}" width="${r(cellW - 2)}" height="${swatchH - 2}" rx="5" fill="${fillHex}" stroke="#ffffff" stroke-width="2"/>`,
            );
          } else {
            body.push(
              `<rect x="${r(cx - 1.5)}" y="${r(cy - 1.5)}" width="${r(cellW + 3)}" height="${swatchH + 3}" rx="7.5" fill="none" stroke="#fafafa" stroke-width="2"/>`,
            );
            body.push(
              `<rect x="${r(cx + 1)}" y="${r(cy + 1)}" width="${r(cellW - 2)}" height="${swatchH - 2}" rx="5" fill="${fillHex}"/>`,
            );
          }
        } else {
          const needsBorder =
            (mode === "light" && relLuminance(fillHex) > 0.72) ||
            (mode === "dark" && relLuminance(fillHex) < 0.04);
          const swStroke = needsBorder
            ? ` stroke="${mode === "light" ? c.swatchBorderLight : c.swatchBorderDark}"`
            : "";
          body.push(
            `<rect x="${r(cx)}" y="${r(cy)}" width="${r(cellW)}" height="${swatchH}" rx="5" fill="${fillHex}"${swStroke}/>`,
          );
        }
        body.push(
          `<text x="${r(cx + cellW / 2)}" y="${r(cy + swatchH / 2 + stepSize * 0.36)}" font-size="${stepSize}" font-weight="700" text-anchor="middle" fill="${fgHex}">${item.step}</text>`,
        );
        body.push(
          `<text x="${r(cx + cellW / 2)}" y="${r(cy + swatchH + hexSize + 5)}" class="mono" font-size="${hexSize}" text-anchor="middle" fill="${c.muted}">${fillHex}</text>`,
        );
      }
    });
    y = gridY + rows * cellH + (rows - 1) * rowGap + scaleGap;
    if (si === 0) {
      const divY = y - scaleGap / 2;
      body.push(
        `<line x1="${pad}" y1="${r(divY)}" x2="${w - pad}" y2="${r(divY)}" stroke="${c.gridLine}"/>`,
      );
    }
  });

  // Compact white-outline legend at bottom
  const legY = h - pad - 2;
  const legendText =
    tier.id === "narrow"
      ? "White outline: Brand 500 & Neutral 700"
      : "White outlines: Brand 500 (primary) and Neutral 700 (canvas)";
  body.push(
    `<text x="${pad}" y="${r(legY)}" font-size="${legendSize}" fill="${c.muted}">${esc(legendText)}</text>`,
  );

  return svgWrap(w, h, "", body);
}

// ---------------------------------------------------------------------------
// Figure 4: color-layers (60-30-10 split + Dark-mode depth elevation)
// ---------------------------------------------------------------------------
function drawColorLayers(tier, mode) {
  const c = CHROME[mode];
  const w = tier.width;
  const pad = tier.id === "narrow" ? 12 : 18;
  const innerW = w - pad * 2;
  const titleSize = tier.id === "wide" ? 15 : tier.id === "compact" ? 15.5 : 14.5;
  const bodySize = tier.id === "wide" ? 13.5 : tier.id === "compact" ? 15 : 14;
  const monoSize = tier.id === "wide" ? 13 : tier.id === "compact" ? 15 : 14;

  const body = [];
  let y = pad;

  // Part 1: 60-30-10 proportions
  const modeLabel = mode === "light" ? "Diurnal light" : "Graphite dark";
  const propTitle =
    tier.id === "narrow" ? "60-30-10 proportions" : `60-30-10 proportions (${modeLabel})`;
  body.push(
    `<text x="${pad}" y="${r(y + titleSize)}" font-size="${titleSize}" font-weight="600" fill="${c.fg}">${esc(propTitle)}</text>`,
  );
  y += titleSize + 12;

  const barH = 34;
  const barGap = 4;
  const availBar = innerW - barGap * 2;
  const w60 = Math.round(availBar * 0.6);
  const w30 = Math.round(availBar * 0.3);
  const w10 = availBar - w60 - w30;
  const x60 = pad;
  const x30 = x60 + w60 + barGap;
  const x10 = x30 + w30 + barGap;

  body.push(
    `<rect x="${x60}" y="${r(y)}" width="${w60}" height="${barH}" rx="6" fill="${c.prop60}" stroke="${c.border}"/>`,
  );
  body.push(
    `<rect x="${x30}" y="${r(y)}" width="${w30}" height="${barH}" rx="6" fill="${c.prop30}" stroke="${c.border}"/>`,
  );
  body.push(
    `<rect x="${x10}" y="${r(y)}" width="${w10}" height="${barH}" rx="6" fill="${c.prop10}"/>`,
  );

  const pctY = y + barH / 2 + bodySize * 0.36;
  body.push(
    `<text x="${r(x60 + w60 / 2)}" y="${r(pctY)}" font-size="${bodySize}" font-weight="600" text-anchor="middle" fill="${c.prop60Text}">${tier.id === "narrow" ? "60%" : "60% Grounds"}</text>`,
  );
  body.push(
    `<text x="${r(x30 + w30 / 2)}" y="${r(pctY)}" font-size="${bodySize}" font-weight="600" text-anchor="middle" fill="${c.prop30Text}">${tier.id === "wide" ? "30% Surfaces" : "30%"}</text>`,
  );
  // 10% segment: at narrow (324px), w10 is ~29px, too narrow for "10%" at 14px, so show "10%" in legend below instead
  if (w10 >= 44) {
    body.push(
      `<text x="${r(x10 + w10 / 2)}" y="${r(pctY)}" font-size="${bodySize}" font-weight="600" text-anchor="middle" fill="${c.prop10Text}">10%</text>`,
    );
  }

  y += barH + 10;

  // Legend for 60-30-10
  const legendItems = [
    { swatch: c.prop60, text: "60% Backgrounds and rails" },
    { swatch: c.prop30, text: "30% Surfaces and borders" },
    { swatch: c.prop10, text: "10% Accents (max)" },
  ];
  if (tier.id === "wide" || tier.id === "mid") {
    const offsets = tier.id === "wide" ? [0, 276, 558] : [0, 214, 424];
    legendItems.forEach((it, idx) => {
      const lx = pad + offsets[idx];
      body.push(
        `<rect x="${r(lx)}" y="${r(y + 2)}" width="12" height="12" rx="3" fill="${it.swatch}" stroke="${c.border}"/>`,
      );
      body.push(
        `<text x="${r(lx + 18)}" y="${r(y + 13)}" font-size="${bodySize}" fill="${c.muted}">${esc(it.text)}</text>`,
      );
    });
    y += bodySize + 18;
  } else {
    legendItems.forEach((it) => {
      body.push(
        `<rect x="${pad}" y="${r(y + 2)}" width="12" height="12" rx="3" fill="${it.swatch}" stroke="${c.border}"/>`,
      );
      body.push(
        `<text x="${pad + 18}" y="${r(y + 13)}" font-size="${bodySize}" fill="${c.muted}">${esc(it.text)}</text>`,
      );
      y += bodySize + 8;
    });
    y += 6;
  }

  // Divider
  body.push(`<line x1="${pad}" y1="${r(y)}" x2="${w - pad}" y2="${r(y)}" stroke="${c.gridLine}"/>`);
  y += 16;

  // Part 2: Dark-mode layer elevation (Rule 7)
  const depthTitle =
    tier.id === "narrow"
      ? "Dark-mode depth (Graphite)"
      : "Dark-mode depth: lighter as layers rise (Graphite)";
  body.push(
    `<text x="${pad}" y="${r(y + titleSize)}" font-size="${titleSize}" font-weight="600" fill="${c.fg}">${esc(depthTitle)}</text>`,
  );
  y += titleSize + 16;

  const isFourCols = tier.id === "wide" || tier.id === "mid";
  if (isFourCols) {
    const gap = 10;
    const cardW = (innerW - gap * 3) / 4;
    const stepLift = 6;
    const cardH = 74;
    const totalElevH = cardH + stepLift * 3;
    DARK_LAYERS.forEach((layer, idx) => {
      const lx = pad + idx * (cardW + gap);
      const ly = y + (3 - idx) * stepLift;
      body.push(
        `<rect x="${r(lx)}" y="${r(ly)}" width="${r(cardW)}" height="${cardH}" rx="8" fill="${layer.hex}" stroke="#555555"/>`,
      );
      body.push(
        `<text x="${r(lx + 12)}" y="${r(ly + 24)}" font-size="${bodySize}" font-weight="600" fill="${layer.fg}">${esc(layer.label)}</text>`,
      );
      body.push(
        `<text x="${r(lx + 12)}" y="${r(ly + 45)}" class="mono" font-size="${monoSize}" fill="#c9c9c9">${esc(layer.role)}</text>`,
      );
      body.push(
        `<text x="${r(lx + 12)}" y="${r(ly + 64)}" class="mono" font-size="${monoSize}" fill="#c9c9c9">${layer.hex}</text>`,
      );
    });
    y += totalElevH + pad;
  } else {
    // 2x2 grid on compact, 1x4 stacked rows on narrow so text stays >= 14-15px cleanly
    const cols = tier.id === "compact" ? 2 : 1;
    const gap = 8;
    const cardW = (innerW - gap * (cols - 1)) / cols;
    const cardH = tier.id === "compact" ? 68 : 44;
    DARK_LAYERS.forEach((layer, idx) => {
      const col = idx % cols;
      const row = Math.floor(idx / cols);
      const lx = pad + col * (cardW + gap);
      const ly = y + row * (cardH + gap);
      body.push(
        `<rect x="${r(lx)}" y="${r(ly)}" width="${r(cardW)}" height="${cardH}" rx="8" fill="${layer.hex}" stroke="#555555"/>`,
      );
      if (cols === 2) {
        body.push(
          `<text x="${r(lx + 12)}" y="${r(ly + 25)}" font-size="${bodySize}" font-weight="600" fill="${layer.fg}">${idx + 1}. ${esc(layer.label)}</text>`,
        );
        body.push(
          `<text x="${r(lx + 12)}" y="${r(ly + 50)}" class="mono" font-size="${monoSize}" fill="#c9c9c9">${esc(layer.role)} ${layer.hex}</text>`,
        );
      } else {
        body.push(
          `<text x="${r(lx + 12)}" y="${r(ly + 27)}" font-size="${bodySize}" font-weight="600" fill="${layer.fg}">${idx + 1}. ${esc(layer.label)}</text>`,
        );
        body.push(
          `<text x="${r(lx + cardW - 12)}" y="${r(ly + 27)}" class="mono" font-size="${monoSize}" text-anchor="end" fill="#c9c9c9">${layer.hex}</text>`,
        );
      }
    });
    const rows = Math.ceil(DARK_LAYERS.length / cols);
    y += rows * cardH + (rows - 1) * gap + pad;
  }

  const h = Math.round(y);
  body.unshift(
    `<rect x="0.5" y="0.5" width="${w - 1}" height="${h - 1}" rx="12" fill="${c.panelBg}" stroke="${c.border}"/>`,
  );
  return svgWrap(w, h, "", body);
}

// ---------------------------------------------------------------------------
// Figure 5: motion-curves (5 exact curves from src/motion.rs + timing tokens)
// ---------------------------------------------------------------------------
function curvePath(fn, x0, y0, pw, ph, maxVal) {
  const samples = 48;
  const pts = [];
  for (let i = 0; i <= samples; i++) {
    const t = i / samples;
    const v = fn(t);
    const px = r(x0 + t * pw);
    const py = r(y0 + ph - (v / maxVal) * ph);
    pts.push(`${i === 0 ? "M" : "L"}${px} ${py}`);
  }
  return pts.join(" ");
}

function drawMotionCurves(tier, mode) {
  const c = CHROME[mode];
  const w = tier.width;
  const pad = tier.id === "narrow" ? 12 : 16;
  const gap = tier.id === "narrow" ? 10 : 12;
  const innerW = w - pad * 2;
  const titleSize = tier.id === "wide" ? 15 : tier.id === "compact" ? 15.5 : 14.5;
  const nameSize = tier.id === "wide" ? 13.5 : tier.id === "compact" ? 15 : 14;
  const noteSize = tier.id === "wide" ? 13 : tier.id === "compact" ? 15 : 14;
  const maxVal = 1.24; // Room for ArrivalSpring's ~1.163 overshoot

  // Layout rows of cards
  let rowsSpec;
  if (tier.id === "wide") {
    rowsSpec = [[0, 1, 2, 3, 4]];
  } else if (tier.id === "mid") {
    rowsSpec = [
      [0, 1, 2],
      [3, 4],
    ];
  } else {
    rowsSpec = [[0, 1], [2, 3], [4]];
  }

  const plotH = tier.id === "wide" ? 72 : tier.id === "mid" ? 78 : 72;
  const cardPadX = 12;
  const cardPadTop = 12;
  const cardH = cardPadTop + nameSize + 10 + plotH + 10 + noteSize + 12;

  const body = [];
  let y = pad;

  const headingText =
    tier.id === "narrow" ? "Five motion curves" : "Five motion curves (src/motion.rs)";
  body.push(
    `<text x="${pad}" y="${r(y + titleSize)}" font-size="${titleSize}" font-weight="600" fill="${c.fg}">${esc(headingText)}</text>`,
  );
  y += titleSize + 14;

  rowsSpec.forEach((indices) => {
    const count = indices.length;
    const cardW = (innerW - gap * (count - 1)) / count;
    indices.forEach((ci, pos) => {
      const curve = MOTION_CURVES[ci];
      const cx = pad + pos * (cardW + gap);
      const cy = y;
      body.push(
        `<rect x="${r(cx + 0.5)}" y="${r(cy + 0.5)}" width="${r(cardW - 1)}" height="${cardH - 1}" rx="8" fill="${c.cardBg}" stroke="${c.border}"/>`,
      );
      body.push(
        `<text x="${r(cx + cardPadX)}" y="${r(cy + cardPadTop + nameSize)}" font-size="${nameSize}" font-weight="600" fill="${c.fg}">${esc(curve.name)}</text>`,
      );

      const px = cx + cardPadX;
      const py = cy + cardPadTop + nameSize + 10;
      const pw = cardW - cardPadX * 2;
      const yBase = py + plotH;
      const yOne = py + plotH - (1.0 / maxVal) * plotH;

      // Baseline (y=0) and target (y=1) dashed reference
      body.push(
        `<line x1="${r(px)}" y1="${r(yBase)}" x2="${r(px + pw)}" y2="${r(yBase)}" stroke="${c.gridLine}"/>`,
      );
      body.push(
        `<line x1="${r(px)}" y1="${r(yOne)}" x2="${r(px + pw)}" y2="${r(yOne)}" stroke="${c.refLine}" stroke-dasharray="4 3"/>`,
      );

      // Exact curve path
      const d = curvePath(curve.fn, px, py, pw, plotH, maxVal);
      body.push(
        `<path d="${d}" fill="none" stroke="${c.accent}" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"/>`,
      );

      // Start & end points
      body.push(`<circle cx="${r(px)}" cy="${r(yBase)}" r="3" fill="${c.accent}"/>`);
      body.push(`<circle cx="${r(px + pw)}" cy="${r(yOne)}" r="3" fill="${c.accent}"/>`);

      body.push(
        `<text x="${r(cx + cardPadX)}" y="${r(cy + cardH - 12)}" font-size="${noteSize}" fill="${c.muted}">${esc(curve.note)}</text>`,
      );
    });
    y += cardH + gap;
  });

  // Timing token strip
  y += 2;
  body.push(`<line x1="${pad}" y1="${r(y)}" x2="${w - pad}" y2="${r(y)}" stroke="${c.gridLine}"/>`);
  y += 14;

  const timingCols = tier.id === "wide" || tier.id === "mid" ? 4 : 2;
  const tGap = 8;
  const tW = (innerW - tGap * (timingCols - 1)) / timingCols;
  const tH = 34;
  TIMING_TOKENS.forEach((tok, idx) => {
    const col = idx % timingCols;
    const row = Math.floor(idx / timingCols);
    const tx = pad + col * (tW + tGap);
    const ty = y + row * (tH + tGap);
    body.push(
      `<rect x="${r(tx + 0.5)}" y="${r(ty + 0.5)}" width="${r(tW - 1)}" height="${tH - 1}" rx="6" fill="${c.cardBg}" stroke="${c.border}"/>`,
    );
    body.push(
      `<text x="${r(tx + 10)}" y="${r(ty + tH / 2 + noteSize * 0.35)}" font-size="${noteSize}" font-weight="600" fill="${c.fg}">${esc(tok.label)}</text>`,
    );
    body.push(
      `<text x="${r(tx + tW - 10)}" y="${r(ty + tH / 2 + noteSize * 0.35)}" class="mono" font-size="${noteSize}" text-anchor="end" fill="${c.muted}">${esc(tok.value)}</text>`,
    );
  });
  const tRows = Math.ceil(TIMING_TOKENS.length / timingCols);
  y += tRows * tH + (tRows - 1) * tGap + pad;

  const h = Math.round(y);
  body.unshift(
    `<rect x="0.5" y="0.5" width="${w - 1}" height="${h - 1}" rx="12" fill="${c.panelBg}" stroke="${c.border}"/>`,
  );
  return svgWrap(w, h, "", body);
}

// ---------------------------------------------------------------------------
// Generate all figures and config
// ---------------------------------------------------------------------------
const FIGURES = {
  themes: {
    draw: drawThemes,
    alt: "Twelve Segal theme presets shown as miniature interfaces: six dark presets (Graphite as default, Amber, Nocturnal, Forest, Indigo, Burgundy) and six light presets (Tabloid, Papyrus, Diurnal, Celeste, Sakura, Wisteria).",
  },
  "color-system": {
    draw: drawColorSystem,
    alt: "Graphite palette. Brand runs from 50 (#e9ecf8) to 900 (#363e73) and Neutral runs from 50 (#fafafa) to 900 (#0d0d0d). White outlines mark the primary color at Brand 500 (#8491d6) and the window background at Neutral 700 (#1e1e1e).",
  },
  "color-layers": {
    draw: drawColorLayers,
    alt: "Segal color proportions and dark-mode depth. A 60-30-10 split across backgrounds and rails (60%), surfaces and borders (30%) and accents (at most 10%). Four Graphite dark-mode layers that lighten as depth rises: rail (#161616), canvas (#1e1e1e), surface (#2b2b2b) and selected (#363e73).",
  },
  "motion-curves": {
    draw: drawMotionCurves,
    alt: "Five Segal motion curves plotted from 0 to 1: EaseIn (Exit, 120 ms), EaseOut (Enter and OpenDialog), EaseOutQuint (Selection, 200 ms without overshoot), EaseInOut (ConfirmPress, 120 ms) and ArrivalSpring (AnnounceArrival, 400 ms with damped overshoot settling at 1). Default timing tokens: fast 120 ms, normal 200 ms, spring 400 ms and ring 1,000 ms.",
  },
};

verifyContrast();
mkdirSync(OUT_DIR, { recursive: true });

let count = 0;
for (const [name, spec] of Object.entries(FIGURES)) {
  for (const tier of TIERS) {
    for (const mode of ["light", "dark"]) {
      const file = resolve(OUT_DIR, `${name}${tier.suffix}-${mode}.svg`);
      writeFileSync(file, spec.draw(tier, mode), "utf8");
      count++;
    }
  }
}

const config = {
  page: "repo",
  assets: "assets/readme",
  hide: "assets/readme/hide.svg",
  figures: Object.fromEntries(
    Object.entries(FIGURES).map(([name, spec]) => [name, { alt: spec.alt }]),
  ),
};
writeFileSync(resolve(ROOT, "draw-readme.config.json"), `${JSON.stringify(config, null, 2)}\n`, "utf8");

function buildPictures(name, alt, baseUrl) {
  const prefix = baseUrl ? (baseUrl.endsWith("/") ? baseUrl : `${baseUrl}/`) : "";
  const hideUrl = `${prefix}assets/readme/hide.svg`;
  const altEsc = esc(alt);
  return TIERS.map((t, i) => {
    const isDesktop = i === TIERS.length - 1;
    const darkUrl = `${prefix}assets/readme/${name}${t.suffix}-dark.svg`;
    const lightUrl = `${prefix}assets/readme/${name}${t.suffix}-light.svg`;
    const widthAttr = t.fullWidth ? ' width="100%"' : "";
    return (
      `<picture>` +
      `<source media="${t.hideMedia}" srcset="${hideUrl}" width="0" height="0">` +
      `<source media="(prefers-color-scheme: dark)" srcset="${darkUrl}">` +
      `<img src="${lightUrl}"${widthAttr} align="absbottom" alt="${isDesktop ? altEsc : ""}">` +
      `</picture>`
    );
  }).join("");
}

if (process.argv.includes("--apply")) {
  const baseIdx = process.argv.indexOf("--base-url");
  const baseUrl =
    process.argv.includes("--local")
      ? ""
      : baseIdx >= 0 && process.argv[baseIdx + 1] !== undefined
        ? process.argv[baseIdx + 1]
        : DEFAULT_BASE_URL;
  const readmePath = resolve(ROOT, "README.md");
  const raw = readFileSync(readmePath, "utf8");
  const eol = raw.includes("\r\n") ? "\r\n" : "\n";
  const updated = raw.replace(
    /<!--\s*readme-figure:([\w-]+)\s*-->[\s\S]*?<!--\s*\/readme-figure\s*-->/g,
    (match, name) => {
      const spec = FIGURES[name];
      if (!spec) throw new Error(`Unknown readme-figure "${name}" in README.md`);
      return `<!-- readme-figure:${name} -->${eol}${buildPictures(name, spec.alt, baseUrl)}${eol}<!-- /readme-figure -->`;
    },
  );
  writeFileSync(readmePath, updated, "utf8");
  console.log(`Updated README.md figure markup (baseUrl=${baseUrl || "<relative>"}).`);
}

console.log(`Generated ${count} SVG files in assets/readme/ and updated draw-readme.config.json.`);
