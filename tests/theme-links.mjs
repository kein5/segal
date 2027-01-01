// Run with node --test tests/theme-links.mjs from the repository root.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { runInNewContext } from "node:vm";

const read = name => readFileSync(new URL("../showcase/" + name, import.meta.url), "utf8");
const boot = read("index.html").split("<script>")[1].split("</script>")[0];
const site = read("site.js");
const pickerSetup = site.slice(site.indexOf("const picker ="), site.indexOf("let wasmModule"));
const themes = runInNewContext(read("samples.js") + "\nthemes");

test("bookmarks select the same theme at first paint and in the picker", () => {
  for (const [id, expected] of [
    ...themes.map(theme => [theme.id, theme.id]),
    ...["lilac", "lagoon", "midnight", "rose"].map(id => [id, "graphite"]),
    ["dark_plum", "indigo"], ["airmail", "celeste"], ["petal", "sakura"],
  ]) {
    let canvas;
    const root = {
      style: {setProperty(key, value) { if (key === "--canvas") canvas = value; }},
      dataset: {}, classList: {add() {}},
    };
    const picker = {append() {}};
    const document = {
      documentElement: root,
      querySelector: key => key === "#theme" ? picker : {getAttribute: () => ""},
      createElement: () => ({append() {}}),
    };
    runInNewContext(boot + "\n" + pickerSetup, {
      URL, location: new URL("https://example.org/?theme=" + id), themes, document, Option: class {},
    });
    assert.equal(picker.value, expected, id);
    assert.equal(canvas, themes.find(theme => theme.id === expected).roles.canvas, id);
  }
});
