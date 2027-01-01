const english = JSON.parse(document.querySelector("#english").textContent);
const languages = {
  en: ["EN", "English"], ja: ["日本語", "日本語"], "zh-Hans": ["简中", "简体中文"],
  "zh-Hant": ["繁中", "繁體中文"], ko: ["한국어", "한국어"]
};
let dictionary = {};
const t = key => dictionary[key] || english[key];
const escapeHTML = value => value.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;");
const normalize = value => value.normalize("NFKC").toLowerCase().replace(/[\s_’-]+/g, "");
const matches = (query, ...fields) => fields.some(field => field && normalize(field).includes(normalize(query)));
const language = document.querySelector("#language");
const menu = document.querySelector("#menu");
const finder = document.querySelector("#finder");
const search = document.querySelector("#search");
const query = finder.querySelector("input");
const pages = document.querySelectorAll("#pages a");
for (const [id, [, name]] of Object.entries(languages)) language.add(new Option(name + " · " + id, id));

function locale(id) {
  if (/^zh(-|$)/i.test(id)) return /^zh-(hant|tw|hk|mo)/i.test(id) ? "zh-Hant" : "zh-Hans";
  return ["en", "ja", "ko"].find(code => id?.split("-")[0] === code);
}

async function start() {
  let stored;
  try { stored = localStorage.getItem("segal-language"); } catch {}
  const lang = locale(new URL(location).searchParams.get("lang")) || locale(stored)
    || navigator.languages.map(locale).find(Boolean) || "en";
  document.documentElement.lang = lang;
  if (lang !== "en") {
    try {
      const response = await fetch("i18n/" + lang + ".json");
      if (response.ok) dictionary = await response.json();
    } catch { /* The inline English catalog also works offline. */ }
  }
  language.value = document.documentElement.lang = Object.keys(dictionary).length ? lang : "en";
  language.previousElementSibling.textContent = languages[language.value][0];
  language.ariaLabel = t("language");
  pages.forEach(link => link.textContent = t(link.hash.slice(1)));
  document.querySelector("nav").ariaLabel = t("nav");
  document.querySelector(".skip").textContent = t("skip");
  document.querySelector(".theme span").textContent = picker.ariaLabel = t("theme");
  [...picker.children].forEach((group, i) => group.label = t(i ? "light" : "dark"));
  menu.ariaLabel = t("menu");
  search.ariaLabel = search.querySelector("span").textContent = query.ariaLabel = query.placeholder = finder.ariaLabel = t("search");
  finder.querySelector("button").ariaLabel = t("close");
  route();
}

language.onchange = () => {
  try { localStorage.setItem("segal-language", language.value); } catch {}
  const url = new URL(location);
  url.searchParams.set("lang", language.value);
  url.searchParams.set("theme", picker.value);
  location.assign(url);
};
menu.onclick = () => menu.ariaExpanded = String(menu.ariaExpanded !== "true");
document.querySelector("nav").onclick = () => menu.ariaExpanded = "false";

const wide = matchMedia("(min-width: 961px)");
wide.onchange = () => {
  const rail = main.querySelector(".rail");
  if (rail) rail.open = wide.matches;
};

function workbench(rail, body, title = "menu") {
  main.innerHTML = `<details class="rail" open><summary>${t(title)}</summary><div>${rail}</div></details><div class="body">${body}</div>`;
  main.querySelector("details").open = wide.matches;
}

function searchEntries() {
  return [
    ...Array.from(pages, a => [a.hash, a.textContent, english[a.hash.slice(1)]]),
    ...components.map(row => ["#components/" + row[0], componentName(row), purposeOf(row), t("alias." + row[0]), english["alias." + row[0]], ...row.slice(0,5)]),
    ...templates.map(([id]) => ["#templates/" + id, t("template." + id), t("about." + id), english["template." + id]]),
    ...apiEntries(),
    ...motion.map(([name, intent]) => ["#motion/" + name, name, intent, t("motion." + name)]),
    ...curveNames.map(name => ["#motion/" + name, name, t("motionTitle")]),
    ["#motion/Tabs", t("name.tabs"), "EaseOutQuint", t("motionTitle")],
    ["#motion/Spinner", t("name.spinner"), ...spinnerPatterns, t("motionTitle")],
    ...["Enter","Exit"].map(name => ["#motion/Alert" + name, t("name.alert"), t("motion." + name), t("motionTitle")]),
    ["#tokens/custom", t("customTheme"), t("customHelp"), english.customTheme],
    ...Object.entries(tokenGroups()).flatMap(([key, items]) =>
      items.map(([utility, rust, value]) => ["#tokens/" + key, utility, rust, value, t(key)]))
  ];
}

function findResults() {
  const results = finder.querySelector("div");
  results.replaceChildren();
  for (const [hash, name, ...terms] of searchEntries()) {
    if (!matches(query.value, name, ...terms)) continue;
    const link = document.createElement("a");
    link.href = hash;
    link.textContent = name;
    const page = document.createElement("small");
    page.textContent = t(hash.slice(1).split("/")[0]);
    link.append(page);
    link.onclick = () => {
      finder.close();
      if (hash.startsWith("#tokens/")) tokenSearch = "";
      if (hash === location.hash) route();
    };
    results.append(link);
  }
  if (!results.children.length) results.textContent = t("none");
  results.scrollTop = 0;
}
search.onclick = () => {
  query.value = "";
  findResults();
  finder.showModal();
};
query.oninput = findResults;
finder.onkeydown = event => {
  if (event.isComposing) return;
  const links = [query, ...finder.querySelectorAll("a")];
  const index = links.indexOf(event.target);
  if (index === 0 && event.key === "Enter") {
    event.preventDefault();
    links[1]?.click();
  }
  if (["ArrowUp", "ArrowDown"].includes(event.key)) {
    event.preventDefault();
    links[(index + (event.key === "ArrowDown" ? 1 : -1) + links.length) % links.length].focus();
  }
};
document.addEventListener("keydown", event => {
  const field = main.querySelector(".catalog-tools input");
  if (field && !finder.open && !event.ctrlKey && !event.metaKey && !event.altKey) {
    if (event.key === "/" && !event.target.matches("input,textarea,select")) {
      event.preventDefault();
      field.focus();
    } else if (event.key === "Escape" && event.target === field && !field.value) field.blur();
  }
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "k") {
    event.preventDefault();
    if (!finder.open) search.click();
  }
  if (event.key === "Escape") menu.ariaExpanded = "false";
});

function copyIcon() {
  return `<button type="button" class="copy">
    <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round">
      <path d="M15 5V2H2v13h3 M9 9h13v13H9Z"/>
      <path d="m4 12 5 5 11-11"/>
    </svg><span role="status"></span></button>`;
}

function bindCopy(button, code, label = t("code")) {
  const status = button.querySelector('[role="status"]');
  function reset() {
    button.title = button.ariaLabel = label;
    button.classList.remove("copied");
    status.textContent = "";
  }
  button.request = null;
  clearTimeout(button.reset);
  reset();
  button.onclick = async () => {
    const request = Symbol();
    button.request = request;
    let copied = false;
    try {
      await navigator.clipboard.writeText(code.textContent);
      copied = true;
    } catch { /* Select the source for a manual copy below. */ }
    if (button.request !== request || !button.isConnected) return;
    if (!copied) {
      const range = document.createRange();
      range.selectNodeContents(code);
      getSelection().removeAllRanges();
      getSelection().addRange(range);
    }
    button.classList.toggle("copied", copied);
    button.title = status.textContent = t(copied ? "copied" : "selected");
    clearTimeout(button.reset);
    button.reset = setTimeout(reset, 1800);
  };
}
