const apiGroups = {
  guide: ["syntax", "flow", "classes"],
  tags: ["layout", "children", "inputs", "display"],
  utilities: ["sizes", "visual", "type"],
  diagnostics: ["errors"]
};

const sections = {
  syntax: [
    { text: "guide.syntax.1" },
    { code: 'use cpui::IconName;\nuse segal_cpui::*;\n\n' + components.find(([id]) => id === "buttons")[4] },
    { href: "#components/buttons", label: "components" },
    { text: "guide.syntax.2" },
    { text: "guide.syntax.3" },
    { code: `view!(ui, theme, {
    <row>
        <text>"Ready"</text>
        { separator(ui, theme); }
        <button on_click={save();}>"Save"</button>
    </row>
},);` },
    { subtitle: "events" },
    { text: "guide.syntax.4" },
    { text: "guide.syntax.5" },
    { text: "guide.syntax.6" },
    { code: `let mut anchor = None;
view!(ui, theme, {
    <button on_click={save();} on_response={|r| anchor = Some(r)}>"Save"</button>
    if let Some(ref r) = anchor {
        <tooltip target={r} text="Save changes" />
    }
    <input label="Name" value={&mut name} on_change={dirty = true;} />
});` },
    { text: "guide.syntax.7" },
  ],
  flow: [
    { text: "guide.flow.1" },
    { code: `view!(ui, theme, {
    // Stable keys keep each row's state with its item.
    for (id, label) in rows {
        <row key={id}>
            if let Some(name) = label {
                <text>{name}</text>
            } else if busy {
                <text>"Loading"</text>
            } else {
                <text>"Unknown"</text>
            }
        </row>
    }
    { /* Ordinary Rust scope */
        let word = match count { 1 => "item", _ => "items" };
        view!(ui, theme, { <text>{format!("{count} {word}")}</text> });
    }
});` },
    { text: "guide.flow.2" },
    { text: "guide.flow.3" },
    { code: String.raw`<row>
    <text>" A & B < C\n\"quoted\" \\"</text>
    <spacer />
    <button>{if busy { "Wait" } else { "Run" }}</button>
    <text>r#"<ready> & "set""#</text>
</row>` },
    { text: "guide.flow.4" },
  ],
  layout: [
    { text: "guide.layout.1" },
    { rows: [
      ["<col w={width} min_h=40 opacity={0.8}><spacer /></col>", "class when w h …", "row.col"],
      ["<box class=\"p-sm\" />", "class when w h …", "row.box"],
      ["<row key={id} on_response={|r| inspect(r)} />", "class when w h …", "row.row"],
      ["<stack><text>\"Layer\"</text></stack>", "class when w h …", "row.stack"],
      ["<flow><text>\"Tag\"</text></flow>", "class when w h …", "row.flow"],
      ["<scroll both_axes stick_to_end scrollbar_gutter />", "both_axes stick_to_end scrollbar_gutter", "row.scroll"],
      ["<grid cols=3 />", "cols min", "row.grid"],
    ] },
    { subtitle: "controls" },
    { text: "guide.layout.2" },
    { rows: [
      ["<text aria_label=\"Total\" aria_role={cpui::accesskit::Role::Label}>42</text>", "class aria_role aria_label", "row.text"],
      ["<heading class=\"text-primary\">\"Profile\"</heading>", "class aria_role aria_label", "row.heading"],
      ["<title>\"Settings\"</title>", "class aria_role aria_label", "row.title"],
      ["<button primary size=\"sm\" icon={IconName::Plus} icon_only aria_label=\"Add\">\"Add\"</button>", "class variant size icon icon_only disabled aria_label on_click on_response", "row.button"],
      ["<icon name={IconName::Plus} class=\"size-4 text-primary\" />", "name class", "row.icon"],
      ["<spacer />", "", "row.spacer"],
      ["<separator />", "", "row.separator"],
    ] },
    { text: "guide.layout.3" },
  ],
  children: [
    { text: "guide.children.1" },
    { rows: [
      ["<group label=\"Tools\"><spacer /></group>", "label class style", "row.group"],
      ["<setting_group title=\"Audio\"><separator /></setting_group>", "title hint", "row.setting_group"],
      ["<setting_row label=\"Output\"><text>\"USB\"</text></setting_row>", "label description lead details", "row.setting_row"],
      ["<setting_toggle_row label=\"Mute\" value={&mut muted} />", "label value description lead details disabled on_change", "row.setting_toggle_row"],
      ["<property_row label=\"Rate\"><text>\"1×\"</text></property_row>", "label", "row.property_row"],
      ["<working_field work={Some(&work)}><spacer /></working_field>", "work", "row.working_field"],
      ["<sidebar label=\"Pages\"><spacer /></sidebar>", "label width", "row.sidebar"],
      ["<sidebar_group title=\"Files\"><separator /></sidebar_group>", "title action", "row.sidebar_group"],
      ["<sidebar_group_rule title=\"Files\"><separator /></sidebar_group_rule>", "title", "row.sidebar_group_rule"],
      ["<tab_panel label=\"Home\"><text>\"Home\"</text></tab_panel>", "label", "row.tab_panel"],
      ["<dialog key=\"confirm\" title=\"Delete?\"><button>\"OK\"</button></dialog>", "key title", "row.dialog"],
      ["<fold title=\"More\" open={&mut expanded}><separator /></fold>", "title open", "row.fold"],
      ["<message_scroller id=\"chat\" labels={[\"Older\", \"Newer\", \"Latest\"]}><separator /></message_scroller>", "id labels", "row.message_scroller"],
      ["<graph_canvas label=\"Map\" view={&mut graph}><spacer /></graph_canvas>", "label view wires content", "row.graph_canvas"],
      ["<detail_panel panel={panel} width=280.0><separator /></detail_panel>", "panel width", "row.detail_panel"],
    ] },
    { text: "guide.children.2" },
    { code: `<setting_row label="Mute" lead="Silence audio." details="Applies to calls.">
    <switch value={&mut muted} name="Mute" at_row_end />
</setting_row>
<setting_toggle_row label="Preview">
    { ui.button("Play").response().focused() }
</setting_toggle_row>` },
  ],
  inputs: [
    { text: "guide.inputs.1" },
    { rows: [
      ["<input label=\"Name\" value={&mut name} />", "label value mode on_change", "row.input"],
      ["<prompt_input draft={&mut draft} options={options} />", "draft options on_response", "row.prompt_input"],
      ["<speech_input state={state} labels={labels} />", "state labels on_response", "row.speech_input"],
      ["<mic_selector label=\"Mic\" placeholder=\"Choose\" missing=\"Offline\" selected={&mut mic} devices={&devices} />", "label placeholder missing selected devices on_response", "row.mic_selector"],
      ["<textarea label=\"Notes\" value={&mut name} rows=4 />", "label value rows mode on_change", "row.textarea"],
      ["<search_field value={&mut name} label=\"Find\" />", "value label shortcut on_change", "row.search_field"],
      ["<checkbox label=\"All\" value={&mut muted} />", "label value mixed disabled on_change", "row.checkbox"],
      ["<switch value={&mut muted} />", "value label options disabled name description at_row_end on_change", "row.switch"],
      ["<slider label=\"Level\" value={&mut level} range={0..=100} />", "label value range step disabled on_change", "row.slider"],
      ["<percent_slider label=\"Scale\" value={&mut level} range={25..=200} />", "label value range on_change", "row.percent_slider"],
      ["<number_field label=\"Count\" value={&mut level} range={1..=99} step=1 />", "label value range step decimals on_change", "row.number_field"],
      ["<radio_group label=\"Mode\" value={&mut page} choices={&[(0, \"Auto\", false)]} />", "label value choices layout on_change", "row.radio_group"],
      ["<combobox label=\"Page\" placeholder=\"Choose\" value={&mut page} options={&pages} />", "label placeholder value options on_change", "row.combobox"],
      ["<named_choice label=\"Page\" value={&mut page} options={&options} />", "label value options hint disabled on_change", "row.named_choice"],
      ["<tabs label=\"Pages\" value={&mut page} items={&pages} />", "label value items on_change on_response", "row.tabs"],
      ["<rating label=\"Delivery\" value={&mut stars} max={5} />", "label value max on_response", "purpose.rating"],
      ["<calendar label=\"Appointment\" value={&mut day} options={options} />", "label value options on_response", "purpose.calendar"],
      ["<calendar_range label=\"Trip\" value={&mut trip} options={options} />", "label value options on_response", "purpose.calendar-range"],
      ["<date_picker label=\"Due date\" value={&mut day} placeholder=\"Choose a day\" options={options} />", "label value placeholder options on_response", "purpose.date-picker"],
      ["<date_range_picker label=\"Report period\" value={&mut range} placeholder=\"Choose dates\" options={options} />", "label value placeholder options on_response", "purpose.date-range-picker"],
    ] },
    { subtitle: "commands" },
    { rows: [
      ["<sidebar_item value={&mut page} id=0 label=\"Home\" />", "value id label icon", "row.sidebar_item"],
      ["<sidebar_entry value={&mut page} id=0 label=\"Home\" />", "value id label icon name compact", "row.sidebar_entry"],
      ["<settings_command prompt=\"Find\" pages={&pages} />", "prompt pages on_select", "row.settings_command"],
      ["<theme_preview_card name=\"Sample\" palette={theme.palette} />", "name palette selected disabled description on_activate", "row.theme_preview_card"],
    ] },
    { subtitle: "click" },
    { text: "guide.inputs.2" },
    { rows: [
      ["<text_link label=\"Help\" />", "label hint disabled on_click", "row.text_link"],
      ["<danger_button label=\"Delete\" />", "label options on_click", "row.danger_button"],
      ["<round_action icon={IconName::Plus} label=\"Add\" />", "icon label disabled on_click", "row.round_action"],
      ["<notification_button label=\"Inbox\" />", "label unread open disabled on_click", "row.notification_button"],
      ["<empty_search title=\"No results\" hint=\"Try again\" action=\"Clear\" />", "title hint action on_click", "row.empty_search"],
      ["<copy_button label=\"Copy tracking number\" text=\"PKG-2048\" />", "label text on_response", "purpose.copy-button"],
      ["<popconfirm trigger={&button} dialog={dialog} />", "trigger dialog on_response", "purpose.popconfirm"],
    ] },
  ],
  display: [
    { text: "guide.display.1" },
    { rows: [
      ["<section_header title=\"Sound\" />", "title subtitle", "row.section_header"],
      ["<status_badge tone={tone} label=\"Online\" />", "tone label", "row.status_badge"],
      ["<status_readout tone={tone} message=\"Ready\" />", "tone message", "row.status_readout"],
      ["<status_alert tone={tone} title=\"Sync\" message=\"Ready\" />", "tone title message", "row.status_alert"],
      ["<loading_readout message=\"Loading\" />", "message reserve_rows", "row.loading_readout"],
      ["<progress tone={tone} label=\"Sync\" />", "tone label value", "row.progress"],
      ["<step_meter label=\"Steps\" done=2 total=5 />", "label done total", "row.step_meter"],
      ["<skeleton label=\"Name\" shape={SkeletonShape::Line} />", "label shape", "row.skeleton"],
      ["<spinner label=\"Loading\" size={SpinnerSize::Small} pattern={SpinnerPattern::Orbit} />", "label size pattern color", "row.spinner"],
      ["<avatar name=\"Sam\" size={AvatarSize::Medium} />", "name size image", "row.avatar"],
      ["<kbd keys={&[\"Ctrl\", \"K\"]} />", "keys", "row.kbd"],
      ["<context_menu target={&report}><menu_item label=\"Pin\" options={pin} /></context_menu>", "target", "row.context_menu"],
      ["<badge label=\"Rust\" remove=\"Remove Rust\" on_remove={visible = false} />", "label style remove on_remove", "row.badge"],
      ["<row h={height}><vertical_separator /></row>", "", "row.vertical_separator"],
      ["<dropdown_menu trigger={&button}><menu_item label=\"Delete\" options={options} /></dropdown_menu>", "trigger", "row.dropdown_menu"],
      ["<tooltip target={&response} text=\"Save\" />", "target text", "row.tooltip"],
      ["<identifier_label key=\"file\" text=\"out.wav\" font={cpui::Font::mono(13.)} />", "key text font color", "row.identifier_label"],
      ["<message_bubble speaker=\"Sam\" time=\"10:24\" text=\"Hi\" />", "speaker time text translations local", "row.message_bubble"],
      ["<waterfall label=\"Export\" lanes={&lanes} least=100 format={&|ms| format!(\"{ms} ms\")} />", "label lanes least format", "row.waterfall"],
      ["<statistic label=\"Response time\" value=\"23\" unit={Some(\"ms\")} change={None} />", "label value unit change on_response", "purpose.statistic"],
      ["<timeline events={|events| { events.item(\"Shipped\"); }} />", "events on_response", "purpose.timeline"],
      ["<labeled_separator text=\"Shipping address\" />", "text on_response", "purpose.labeled-separator"],
      ["<progress_ring tone={ReadoutTone::Active} label=\"Export\" fraction={Some(0.65)} />", "tone label fraction on_response", "purpose.progress-ring"],
    ] },
  ],
  classes: [
    { text: "guide.classes.1" },
    { code: `let card = style!(theme, "p-md rounded-group bg-surface",);
view!(ui, theme, {
    <group label="Card" style={card}>
        <row class="p-sm gap-2" w={width}
             when={(busy, "opacity-50")}>
            <text>"Status"</text>
        </row>
    </group>
});` },
    { text: "guide.classes.2" },
    { code: components.find(([id]) => id === "badge")[3] },
    { href: "#components/badge", label: "components" },
    { subtitle: "order" },
    { text: "guide.classes.3" },
    { text: "guide.classes.4" },
    { code: '<row class="border hover:bg-selected hover:border-primary active:opacity-75 focus-within:ring" />' },
    { text: "guide.classes.5" },
  ],
  sizes: [
    { text: "guide.sizes.1" },
    { rows: [
      ["flex-row flex-wrap", "", "row.flex-row"],
      ["justify-between items-center", "", "row.justify-between"],
      ["center", "", "row.center"],
      ["self-stretch justify-self-end", "", "row.self-stretch"],
      ["w-1/2 h-fit", "", "row.w-1/2"],
      ["min-w-sm max-h-[320]", "", "row.min-w-sm"],
      ["col-span-2 overflow-hidden", "", "row.col-span-2"],
      ["p-sm px-md pt-0", "", "row.p-sm"],
      ["m-1 mx-lg mt-[-4]", "", "row.m-1"],
      ["gap-2 gap-x-xs gap-y-[6]", "", "row.gap-2"],
      ["absolute inset-x-0 top--1", "", "row.absolute"],
    ] },
    { text: "guide.sizes.2" },
    { text: "guide.sizes.3" },
  ],
  visual: [
    { text: "guide.visual.1" },
    { rows: [
      ["bg-surface-elevated", "", "row.bg-surface-elevated"],
      ["border-2 border-field-border border-dashed", "", "row.border-2"],
      ["ring-2 ring-focus", "", "row.ring-2"],
      ["rounded-lg rounded-tl-none", "", "row.rounded-lg"],
      ["rounded-t rounded-br-[2px]", "", "row.rounded-t"],
      ["shadow-md", "", "row.shadow-md"],
      ["opacity-50", "", "row.opacity-50"],
    ] },
    { text: "guide.visual.2" },
    { subtitle: "suffix" },
    { text: "guide.visual.3" },
    { rows: [
      ["bg-canvas", "", "row.bg-canvas"],
      ["ring-primary", "", "row.ring-primary"],
      ["text-muted", "", "row.text-muted"],
      ["border-warning", "", "row.border-warning"],
      ["bg-warning-tint", "", "row.bg-warning-tint"],
      ["bg-neutral-700 border-brand-500", "", "row.bg-neutral-700"],
    ] },
  ],
  type: [
    { text: "guide.type.1" },
    { rows: [
      ["text-body text-default", "", "row.text-body"],
      ["text-heading", "", "row.text-heading"],
      ["font-semibold", "", "row.font-semibold"],
      ["italic font-mono tabular-nums", "", "row.italic"],
      ["leading-[20]", "", "row.leading-[20]"],
    ] },
    { subtitle: "textOnly" },
    { rows: [
      ["text-center", "", "row.text-center"],
      ["tracking-[-0.5px]", "", "row.tracking-[-0.5px]"],
      ["line-clamp-2", "", "row.line-clamp-2"],
      ["truncate select-text", "", "row.truncate"],
    ] },
    { text: "guide.type.2" },
  ],
  errors: [
    { text: "guide.errors.1" },
    { rows: [
      ["<col></row>", "", "mismatched closing tag: expected </col>, found </row>"],
      ["<Card />", "", "unknown tag <Card>"],
      ["<input label=\"Name\" />", "", "missing required attribute `value`"],
      ["<text when={(ok, \"italic\")}>\"Hi\"</text>", "", "unknown attribute `when` on <text>"],
      ["<text>\"A\" \"B\"</text>", "", "<text> expects exactly one string literal or {expr} child"],
      ["match n {}", "", "unexpected token `match` in view body"],
      ["<grid cols=2 min=80 />", "", "<grid> cannot specify both `cols` and `min`"],
      ["<row class=\"p-sm\" class=\"gap-md\" />", "", "duplicate attribute `class` on <row>"],
      ["<row when={(true, \"p-sm\", \"gap-md\")} />", "", "unexpected tokens after class string in `when`"],
      ["<setting_row label=\"Mute\" lead=\"Audio\" details=\"Calls\" />", "", "<setting_row> expects a single <switch /> child or a single { expr } block returning whether the control is focused"],
      ["<setting_toggle_row label=\"Mute\" />", "", "<setting_toggle_row> expects a `value={&mut bool}` attribute, a single <switch /> child, or a single { expr } block returning whether the control is focused"],
      ["<row class={classes} />", "", "attribute `class` expects a string literal"],
      ["<row class=\"hover:p-sm\" />", "", "utility `p-sm` cannot be used with a state prefix"],
      ["style!(theme, \"bg-surfce\")", "", "unknown background color token `bg-surfce`"],
      ["style!(theme, \"hover:bg-surface\")", "", "state prefix `hover:bg-surface` is only supported on container tags"],
    ] },
    { href: "https://github.com/kein5/segal/tree/main/macros/src", label: "source" },
  ],
};

function apiEntries() {
  return Object.entries(sections).flatMap(([id, blocks]) => [
    ["#api/" + id, t(id), english[id], ...blocks.flatMap(b => [t(b.text), english[b.text], t(b.subtitle), b.code])],
    ...blocks.flatMap(({rows = []}, index) => rows.map(([code, attrs, key], i) => {
      const component = key.slice(key.indexOf(".") + 1);
      return ["#api/" + id + "/" + index + "-" + i,
        code, attrs, t(key) || key, english[key], t("name." + component), t("alias." + component)];
    }))
  ]);
}

function apiBlock(id, block, index) {
  const {text, subtitle, href, label, code, rows} = block;
  if (text) return `<p>${escapeHTML(t(text))}</p>`;
  if (subtitle) return `<h3>${t(subtitle)}</h3>`;
  if (href) {
    const name = t("name." + href.split("/").pop()) || t(label);
    return `<a href="${href}">${name} →</a>`;
  }
  const copy = copyIcon();
  if (code) return `<div class="snippet"><div class="bar">Rust ${copy}</div><pre><code>${highlight(code)}</code></pre></div>`;
  return `<table><thead><tr><th>${t("sample")}</th><th>${t("attributes")}</th>
    <th>${t(id === "errors" ? "diagnostic" : "description")}</th></tr></thead><tbody>` +
    rows.map(([source, attrs, key], i) =>
      `<tr id="${id}-row-${index}-${i}"><td><div class="example-cell">${copy}
         <code>${highlight(source, apiGroups.utilities.includes(id))}</code></div></td>
       <td>${attrs.split(" ").map(a => a ? `<code class="tag">${a}</code>` : "—").join(" ")}</td>
       <td>${id === "errors" ? `<code lang="en">${escapeHTML(key)}</code>` : escapeHTML(t(key))}</td></tr>`).join("") +
    "</tbody></table>";
}

function reference() {
  resetPreviewQueue();
  const ids = Object.values(apiGroups).flat();
  const count = id => sections[id].reduce((sum, block) => sum + (block.rows?.length || 0), 0);
  const groups = Object.entries(apiGroups).map(([key, list]) =>
    `<h3>${t(key)}</h3>` + list.map(id =>
      `<a href="#api/${id}">${t(id)} <small>${count(id) || ""}</small></a>`).join("")).join("");
  workbench(`<input type="search" placeholder="${t("filterApi")}   /" aria-label="${t("filterApi")}">${groups}`,
    heading(t("api"), t("apiIntro")) + '<article class="reference">' +
    ids.map(id => `<section id="api-${id}"><h2 tabindex="-1"><a href="#api/${id}">#</a> ${t(id)}</h2>` +
      sections[id].map((block, i) => apiBlock(id, block, i)).join("") + "</section>").join("") +
    '</article><p role="status"></p>');
  const input = main.querySelector("input");
  const links = [...main.querySelectorAll(".rail a")];
  const articles = [...main.querySelectorAll("section")];
  const rail = input.closest("details");
  links.forEach((link, i) => link.onclick = event => {
    event.preventDefault();
    if (link.hash !== location.hash) history.pushState(null, "", link.hash);
    if (matchMedia("(max-width:960px)").matches) rail.open = false;
    articles[i].scrollIntoView();
    articles[i].querySelector("h2").focus({preventScroll:true});
    mark();
  });
  function mark() {
    const visible = articles.filter(section => !section.hidden);
    const current = visible.filter(section => section.getBoundingClientRect().top <= 90).pop() || visible[0];
    links.forEach((link, i) => {
      if (articles[i] === current) link.setAttribute("aria-current", "location");
      else link.removeAttribute("aria-current");
    });
  }
  window.onscroll = mark;
  input.oninput = () => {
    articles.forEach((section, i) => {
      const id = ids[i];
      const all = !input.value || matches(input.value, t(id), english[id]);
      for (const [j, el] of [...section.children].slice(1).entries()) {
        const block = sections[id][j];
        if (block.rows) {
          const rows = [...el.tBodies[0].rows];
          rows.forEach((row, n) => {
            const [source, attrs, key] = block.rows[n];
            row.hidden = !all && !matches(input.value, source, attrs, t(key) || key, english[key]);
          });
          el.hidden = rows.every(row => row.hidden);
        } else el.hidden = !all && !matches(input.value, el.textContent, english[block.text]);
      }
      links[i].hidden = section.hidden = !section.querySelector(":scope > :not(h2):not([hidden])");
    });
    main.querySelector('.reference + [role="status"]').textContent = articles.every(a => a.hidden) ? t("none") : "";
    window.scrollTo(0, 0);
    mark();
  };
  main.querySelectorAll(".reference .copy").forEach(button => {
    const code = button.closest("tr,.snippet").querySelector("code");
    bindCopy(button, code);
  });
  mark();
}

document.addEventListener("keydown", event => {
  const input = main.querySelector(".rail input[type=search]");
  if (!input || finder.open || event.key !== "/" || event.ctrlKey || event.metaKey ||
      event.target.matches("input,select,textarea")) return;
  event.preventDefault();
  input.closest("details").open = true;
  input.focus();
  input.select();
});
