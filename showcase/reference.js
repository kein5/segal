// The examples are Rust source. Keep tag names and borrows out of the HTML parser.
function reference() {
  resetPreviewQueue();
  function code(source) {
    const element = document.createElement("code");
    element.textContent = source;
    return element.outerHTML;
  }

  function examples(rows) {
    return '<dl>' + rows.map(([source, notes]) =>
      `<dt>${code(source)}</dt><dd>${notes}</dd>`).join("") + '</dl>';
  }

  main.innerHTML = heading("API reference", "Compose a view with view! or build a reusable cpui::Style with style!.") +
    `<article class="reference">
      <div class="tools" id="topics"></div>
      <section><h2>view! syntax</h2>
        <p>Use these macros in App::ui or a drawing function in a crate that depends on both cpui and segal-cpui. In the examples, ui is a mutable CPUI context (<code>&amp;mut cpui::Ui&lt;'_&gt;</code>) and theme is <code>&amp;SegalTheme</code>. Both macros also borrow an owned theme or a mutable reference.</p>
        <pre>${code('use cpui::IconName;\nuse segal_cpui::*;\n\n' + components.find(([id]) => id === "buttons")[4])}</pre>
        <a href="#components/buttons">Explore Buttons →</a>
        <p>The body accepts zero or more siblings, with no commas or semicolons between tags. Both macros allow a trailing comma after the last argument. Parenthesize expressions containing top-level commas. Passing a simple name for ui makes that name available in child closures. A more complex UI expression is evaluated once under an internal name.</p>
        <p>Tag and attribute names are single, case-sensitive Rust identifiers. There are no universal attributes. A paired tag must close with the same name. Empty pairs and self-closing tags are equivalent. Only the tags below have built-in translations. Call other components directly in a Rust block. The macro calls the corresponding builder or function, supplying ui and the theme where required. It discards component results unless it provides a hook.</p>
        <pre>${code(`view!(ui, theme, {
    <row>
        <text>"Ready"</text>
        { separator(ui, theme); }
        <button on_click={save();}>"Save"</button>
    </row>
},);`)}</pre>
        <h3>Values and events</h3>
        <p>Separate attributes with whitespace. Supply one literal (<code>rows=3</code>) or put Rust inside braces (<code>value={&amp;mut name}</code>). Use braces for identifiers, booleans and negative numbers. The outer braces are removed in value positions. Use double braces for a block expression such as <code>label={{ let s = "OK"; s }}</code>.</p>
        <p>Boolean flags such as <code>disabled</code> mean true when present and default to false. Use <code>disabled={busy}</code> for a condition. Presence-only switches such as <code>icon_only</code> take no value. Each attribute can appear only once per tag. Choose one button variant, either a shorthand flag or the variant attribute.</p>
        <p>The <code>?</code> in the notes marks optional text and is never part of an attribute name. For these fields, a literal becomes Some and omission gives None. Expressions supply the Option directly, as in <code>hint={Some(help)}</code>. The setting_group hint also wraps a single literal inside braces. For other Option arguments, write Some yourself.</p>
        <pre>${code(`let mut anchor = None;
view!(ui, theme, {
    <button on_click={save();} on_response={|r| anchor = Some(r)}>"Save"</button>
    if let Some(ref r) = anchor {
        <tooltip target={r} text="Save changes" />
    }
    <input label="Name" value={&mut name} on_change={dirty = true;} />
});`)}</pre>
        <p>on_click, on_change and on_activate contain statements that run on a click, value change or card activation. Pass mutable state to the control itself. on_response takes a callable receiving the response every time the element runs, after any click or change code. on_select receives the selected ID by reference only when a command is chosen.</p>
      </section>

      <section><h2>Control flow and text</h2>
        <p>At the root or in an ordinary child list, nest if, if let, else if, else and for. Rust checks the condition and loop pattern. The first outer brace group starts the body, so group a block or struct expression in parentheses when it belongs to the header.</p>
        <pre>${code(`view!(ui, theme, {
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
});`)}</pre>
        <p>Put let, match, while, loop, function calls and other Rust statements inside a Rust block. Local bindings end at its closing brace. Use another view! inside Rust to resume tags. A block in a child list executes as Rust and does not render its return value as text. Ordinary // and /* … */ comments disappear. HTML comments and Rust doc attributes have no tag syntax.</p>
        <p>Only text, heading, title and button take a single display value. Use one literal (including a number) or one braced expression. Put a conditional inside the expression. To mix text and controls, place them in sibling tags. There is no implicit concatenation, interpolation or HTML entity decoding.</p>
        <pre>${code(String.raw`<row>
    <text>" A & B < C\n\"quoted\" \\"</text>
    <spacer />
    <button>{if busy { "Wait" } else { "Run" }}</button>
    <text>r#"<ready> & "set""#</text>
</row>`)}</pre>
        <p>Indentation and line breaks outside strings add no text. Inside strings Rust preserves spaces and newlines. Escape a double quote or backslash in a normal string, or use a raw string. Angle brackets, ampersands and braces need no escaping in plain strings. In format! use {{ and }} for literal braces.</p>
      </section>

      <section><h2>Layout</h2>
        <p>These seven containers accept child lists. All accept class, when, w, h, min_w, max_w, min_h, max_h, left, top, right, bottom, disabled, opacity, key and on_response. Use a hashable key for a UI scope, direct CPUI dimensions for dynamic sizes and a fraction for opacity.</p>
        ${examples([
          ['<col w={width} min_h=40 opacity={0.8}><spacer /></col>', 'Vertical column.'],
          ['<box class="p-sm" />', 'Alias for col.'],
          ['<row key={id} on_response={|r| inspect(r)} />', 'Horizontal row.'],
          ['<stack><text>"Layer"</text></stack>', 'Overlapping layers.'],
          ['<flow><text>"Tag"</text></flow>', 'Horizontal flow that wraps.'],
          ['<scroll both_axes stick_to_end scrollbar_gutter />', 'Scrolling column. All three extra attributes are optional and presence-only.'],
          ['<grid cols=3 />', 'Fixed column count (u32). Alternatively use <code>min={160.0}</code> for a minimum column width. Exactly one is required.'],
        ])}
        <h3>Text and controls</h3>
        <p>Text, heading and title accept class, aria_role (an AccessKit role) and aria_label. The button accepts class, variant, size, icon, icon_only, disabled, aria_label, on_click and on_response.</p>
        ${examples([
          ['<text aria_label="Total" aria_role={cpui::accesskit::Role::Label}>42</text>', 'Body text.'],
          ['<heading class="text-primary">"Profile"</heading>', 'Section heading.'],
          ['<title>"Settings"</title>', 'Title text.'],
          ['<button primary size="sm" icon={IconName::Plus} icon_only aria_label="Add">"Add"</button>', 'Action. Even an icon-only button needs a child.'],
          ['<icon name={IconName::Plus} class="size-4 text-primary" />', 'Icon. Requires name, accepts class and has no children.'],
          ['<spacer />', 'Flexible space. No attributes or children.'],
          ['<separator />', 'Segal divider. No attributes or children.'],
        ])}
        <p>Use <code>variant="secondary"</code> for the default or choose primary, outline, ghost, danger or link. Each of those five also works as a presence-only flag. A dynamic variant takes <code>variant={cpui::ButtonVariant::Ghost}</code>. Size takes a literal sm/small, md/medium (default) or lg/large.</p>
      </section>

      <section><h2>Component children</h2>
        <p>In the component lists, examples show required attributes. Notes list the optional ones. Paired examples accept ordinary child lists unless a special rule follows. Names such as panel and work stand for values supplied by the caller.</p>
        ${examples([
          ['<group label="Tools"><spacer /></group>', 'Named region. Choose class or style, never both. Defaults to a column.'],
          ['<setting_group title="Audio"><separator /></setting_group>', 'Settings section. Optional hint?.'],
          ['<setting_row label="Output"><text>"USB"</text></setting_row>', 'Control row. Optional description? or lead and details together.'],
          ['<setting_toggle_row label="Mute" value={&mut muted} />', 'Built-in switch. Optional description? or lead and details together. With value, no children. Optional disabled and on_change.'],
          ['<property_row label="Rate"><text>"1×"</text></property_row>', 'Labeled property editor.'],
          ['<working_field work={Some(&work)}><spacer /></working_field>', 'Field with work status. Pass Option&lt;&amp;FieldWork&gt;.'],
          ['<sidebar label="Pages"><spacer /></sidebar>', 'Navigation rail. Optional width defaults to sidebar_width(theme).'],
          ['<sidebar_group title="Files"><separator /></sidebar_group>', 'Navigation group. Optional action={(IconName::Plus, "New")}.'],
          ['<sidebar_group_rule title="Files"><separator /></sidebar_group_rule>', 'Navigation group with a dividing rule.'],
          ['<tab_panel label="Home"><text>"Home"</text></tab_panel>', 'Named tab content. Use if to select which panel to draw.'],
          ['<dialog key="confirm" title="Delete?"><button>"OK"</button></dialog>', 'Dialog identified by a hashable key.'],
          ['<fold title="More" open={&mut expanded}><separator /></fold>', 'Collapsible content with a mutable bool.'],
          ['<message_scroller id="chat" labels={["Older", "Newer", "Latest"]}><separator /></message_scroller>', 'Message history with a hashable ID and three navigation labels.'],
          ['<graph_canvas label="Map" view={&mut graph}><spacer /></graph_canvas>', 'Graph with mutable GraphView. Optional wires (slice of Wire) and content (cpui::Rect).'],
          ['<detail_panel panel={panel} width=280.0><separator /></detail_panel>', 'Calls show on a DetailPanel. Use Rust directly to read the close result.'],
        ])}
        <p>With lead and details, setting_row requires exactly one switch or one Rust block returning whether the control has focus. The same rule applies to setting_toggle_row without value. In that form put disabled and on_change on the switch. Neither row accepts description together with lead and details.</p>
        <pre>${code(`<setting_row label="Mute" lead="Silence audio." details="Applies to calls.">
    <switch value={&mut muted} name="Mute" at_row_end />
</setting_row>
<setting_toggle_row label="Preview">
    { ui.button("Play").response().focused() }
</setting_toggle_row>`)}</pre>
      </section>

      <section><h2>Inputs and actions</h2>
        <p>These tags have no children. All controls in the first list accept on_change. The examples use mutable strings for editors, booleans for switches and checkboxes, and matching value types for choices and ranges.</p>
        ${examples([
          ['<input label="Name" value={&mut name} />', 'Single line. Optional mode takes EditMode::Editable (default), ReadOnly or Disabled.'],
          ['<textarea label="Notes" value={&mut name} rows=4 />', 'Multiline editor. rows is u32. Same mode as input.'],
          ['<search_field value={&mut name} label="Find" />', 'Search box. Optional shortcut?.'],
          ['<checkbox label="All" value={&mut muted} />', 'Checkbox. Optional mixed and disabled flags.'],
          ['<switch value={&mut muted} />', 'Toggle. Optional label (defaults to empty). Supply options={SwitchOptions::default()} or individual fields disabled, name?, description? and at_row_end.'],
          ['<slider label="Level" value={&mut level} range={0..=100} />', 'Numeric slider. Optional step={Some(5)} and disabled.'],
          ['<percent_slider label="Scale" value={&mut level} range={25..=200} />', 'Percentage slider for i32.'],
          ['<number_field label="Count" value={&mut level} range={1..=99} step=1 />', 'Numeric editor. Optional decimals (usize, default 0).'],
          ['<radio_group label="Mode" value={&mut page} choices={&[(0, "Auto", false)]} />', 'Choices contain ID, label and disabled flag. Optional layout takes RadioLayout::Horizontal (default) or Vertical.'],
          ['<combobox label="Page" placeholder="Choose" value={&mut page} options={&pages} />', 'Dropdown. pages is a slice of (ID, label) pairs, e.g. &amp;[(0, "Home")].'],
          ['<named_choice label="Page" value={&mut page} options={&options} />', 'Searchable NamedOption slice. Optional hint? and disabled.'],
          ['<tabs label="Pages" value={&mut page} items={&pages} />', 'Tab bar with (ID, label) pairs. Also accepts on_response.'],
        ])}
        <h3>Navigation and commands</h3>
        ${examples([
          ['<sidebar_item value={&mut page} id=0 label="Home" />', 'Choose an ID. Optional icon={Some(IconName::Settings)}.'],
          ['<sidebar_entry value={&mut page} id=0 label="Home" />', 'Also accepts icon, name (defaults to label) and compact.'],
          ['<settings_command prompt="Find" pages={&pages} />', 'Search (ID, label) pairs. Optional on_select={|&amp;id| page = id}.'],
          ['<theme_preview_card name="Sample" palette={theme.palette} />', 'Theme selector. Optional selected, disabled, description? and on_activate={chosen = true;}.'],
        ])}
        <h3>Click targets</h3>
        <p>All five accept on_click.</p>
        ${examples([
          ['<text_link label="Help" />', 'Text action. Optional hint? and disabled.'],
          ['<danger_button label="Delete" />', 'Destructive action. Optional options defaults to DangerButton::default().'],
          ['<round_action icon={IconName::Plus} label="Add" />', 'Round icon button. Optional disabled.'],
          ['<notification_button label="Inbox" />', 'Notification control. Optional unread, open and disabled flags.'],
          ['<empty_search title="No results" hint="Try again" action="Clear" />', 'Empty result with an action label.'],
        ])}
      </section>

      <section><h2>Display and feedback</h2>
        <p>These tags have no children. Use ReadoutTone::Info, Active, Warning or Failed for tone.</p>
        ${examples([
          ['<section_header title="Sound" />', 'Section title. Optional subtitle?.'],
          ['<status_badge tone={tone} label="Online" />', 'Compact status label.'],
          ['<status_readout tone={tone} message="Ready" />', 'Status line.'],
          ['<status_alert tone={tone} title="Sync" message="Ready" />', 'Alert with detail.'],
          ['<loading_readout message="Loading" />', 'Loading message. Optional reserve_rows (usize, default 0).'],
          ['<progress tone={tone} label="Sync" />', 'Indeterminate progress. Supply value={Some(0.5)} for an f64 fraction.'],
          ['<step_meter label="Steps" done=2 total=5 />', 'Completed and total steps (usize).'],
          ['<skeleton label="Name" shape={SkeletonShape::Line} />', 'Loading placeholder. Other shapes are Card(height) and Circle(diameter), both in f32.'],
          ['<spinner label="Loading" size={SpinnerSize::Small} />', 'Busy indicator. SpinnerSize and AvatarSize each offer Small, Medium and Large.'],
          ['<avatar name="Sam" size={AvatarSize::Medium} />', 'Initials or optional image={Some(&amp;bitmap)}.'],
          ['<kbd keys={&["Ctrl", "K"]} />', 'Keyboard shortcut.'],
          ['<dropdown_menu trigger={&button}><menu_item label="Delete" options={options} /></dropdown_menu>', 'Set MenuItemOptions.disabled_reason to Some("Read only") to disable the command and show the reason on hover.'],
          ['<tooltip target={&response} text="Save" />', 'Hint for a CPUI response.'],
          ['<identifier_label key="file" text="out.wav" font={cpui::Font::mono(13.)} />', 'Identifier with a hashable key. Optional color defaults to theme.palette.text.'],
          ['<message_bubble speaker="Sam" time="10:24" text="Hi" />', 'Chat message. Optional translations={&amp;["Salut"]} and local flag.'],
          ['<waterfall label="Export" lanes={&lanes} least=100 format={&|ms| format!("{ms} ms")} />', 'Timeline with WaterfallLane entries, minimum axis length (u64) and a formatter from u64 to String.'],
        ])}
      </section>

      <section><h2>Classes and style!</h2>
        <p>Use a single string literal with ASCII whitespace between utilities. No CSS selectors, property declarations, custom class definitions or runtime class strings are supported. The target determines the available utilities. Tokens such as p-sm and bg-surface read theme.spacing.small and theme.palette.surface when the code runs.</p>
        <pre>${code(`let card = style!(theme, "p-md rounded-group bg-surface",);
view!(ui, theme, {
    <group label="Card" style={card}>
        <row class="p-sm gap-2" w={width}
             when={(busy, "opacity-50")}>
            <text>"Status"</text>
        </row>
    </group>
});`)}</pre>
        <p>style! starts at cpui::Style::column(). An empty string leaves it unchanged. Use the result with group or ui.container. The group class attribute uses the same rules. Neither accepts inherited typography or state prefixes.</p>
        <pre>${code(components.find(([id]) => id === "badge")[3])}</pre>
        <a href="#components/badge">Explore Status badge →</a>
        <h3>Order and conditions</h3>
        <p>Combine utilities in one class attribute. Layout containers apply class first, direct builder attributes such as w next, then one optional when. It takes exactly two arguments and allows a trailing comma. The condition runs at runtime. Write when={(busy, "opacity-50")} or omit the parentheses as in when={busy, "opacity-50"}. The macro checks both forms of when at compile time, even if the condition is false.</p>
        <p>Within each list the macro emits base methods in order, collecting borders and rings at the end. It then groups state changes by hover, active and focus-within, in that order. Prefix each visual utility separately. Prefixes cannot stack. Use the disabled attribute for disabled controls.</p>
        <pre>${code('<row class="border hover:bg-selected hover:border-primary active:opacity-75 focus-within:ring" />')}</pre>
        <p>Class strings, button sizes and literal variants accept normal and raw Rust strings. Their parser handles <code>\\n \\r \\t \\\\ \\" \\' \\0</code> and a backslash followed by a newline (skipping subsequent ASCII whitespace). Hex and Unicode escapes are unsupported here.</p>
      </section>

      <section><h2>Layout utilities</h2>
        <p>Use these on layout containers, group or style!. Each row starts with a working class list. In the notes, append one suffix to the indicated prefix with a hyphen.</p>
        ${examples([
          ['flex-row flex-wrap', 'Direction flex-row or flex-col. flex-wrap enables wrapping.'],
          ['justify-between items-center', 'Main axis justify- with start, center, end, between, around or evenly. Cross axis items- with start, center, end, stretch or baseline.'],
          ['center', 'Center on both axes. Alias place-items-center.'],
          ['self-stretch justify-self-end', 'self- with start, center, end or stretch. justify-self- with start, center or end.'],
          ['w-1/2 h-fit', 'w, h and size (both axes, e.g. size-[24px]) accept full, fit, 1/2, 1/3, 2/3, 1/4, 3/4 or a numeric length. fill equals size-full.'],
          ['min-w-sm max-h-[320]', 'min-w, max-w, min-h and max-h take spacing values.'],
          ['col-span-2 overflow-hidden', 'Span grid columns using a u32 or brackets, e.g. col-span-[2]. Clip overflow with overflow-hidden.'],
          ['p-sm px-md pt-0', 'Padding on all sides, horizontal, vertical or individual edges using p, px, py, pt, pr, pb, pl.'],
          ['m-1 mx-lg mt-[-4]', 'Margins use m, mx, my, mt, mr, mb, ml.'],
          ['gap-2 gap-x-xs gap-y-[6]', 'Gaps on both axes or separately along x and y.'],
          ['absolute inset-x-0 top--1', 'Absolute positioning. Offsets use inset, inset-x, inset-y, top, right, bottom, left.'],
        ])}
        <p>Numeric lengths use px for one logical pixel, a finite number multiplied by four (h-2.5 gives 10), or exact pixels in brackets (h-[10] or h-[10px]). No spaces inside brackets. Spacing values also accept xs/xsmall, sm/small, md/medium, lg/large and section from theme.spacing.</p>
        <p>Padding, margins, gaps and offsets take spacing values. Only margins and offsets allow negative lengths here. Both mt--1 and mt-[-4] move the top margin to −4 pixels. Direct attributes such as h=10 bypass the multiplier.</p>
      </section>

      <section><h2>Visual utilities</h2>
        <p>Use these on layout containers, group or style!. Only layout containers also allow these utilities after hover:, active: or focus-within:.</p>
        ${examples([
          ['bg-surface-elevated', 'Background from the palette below.'],
          ['border-2 border-field-border border-dashed', 'border defaults to width 1 and the border color. Set width or color to create a border. border-solid, border-dashed and border-dotted set only the line style.'],
          ['ring-2 ring-focus', 'ring defaults to width 3 and focus with alpha 0.55. An explicit ring-focus uses the palette color directly.'],
          ['rounded-lg rounded-tl-none', 'rounded defaults to control. Choose none (0), hairline, sm, md/control, lg/group, dialog, full (9999) or exact pixels such as rounded-[6].'],
          ['rounded-t rounded-br-[2px]', 'Insert t, r, b, l, tl, tr, br or bl for one side or corner. Omitting its radius selects control.'],
          ['shadow-md', 'shadow-sm, shadow-md (alias shadow) or shadow-lg use the palette shadow color.'],
          ['opacity-50', 'Integer percentage 0 through 100 or a bracketed fraction from 0 to 1, e.g. opacity-[0.5].'],
        ])}
        <p>Border and ring widths take nonnegative pixels directly, including decimals, [2] or [2px]. There is no ×4 multiplier. Within each base or state group, the last width and last color combine into one call per border or ring.</p>
        <h3>Palette suffixes</h3>
        <p>Append a name to bg-, border-, ring- or text- on a target that supports it. For example, border-border draws the theme border and text-on-primary sets the foreground for a primary surface.</p>
        ${examples([
          ['bg-canvas', 'canvas, rail, surface, surface-elevated, dialog, track, border, dialog-border, field-border'],
          ['ring-primary', 'primary, primary-hover, primary-active, selected, on-primary, focus, secondary-hover'],
          ['text-muted', 'default/foreground, secondary, muted/description. On text and containers text-description selects a size. Use text-muted for the color. On icons text-description selects the color.'],
          ['border-warning', 'active/state-active, warning/state-warning, failed/state-failed, danger, danger-active, on-danger, success, on-success'],
          ['bg-warning-tint', 'highlight-tint, warning-tint, failed-tint, readout-rule, shadow, scrim, selection, speaker-a, speaker-b, speaker-c, speaker-d'],
          ['bg-neutral-700 border-brand-500', 'brand- and neutral- accept 50, 100, 200, 300, 400, 500, 600, 700, 800 or 900. Raw steps do not adapt between light and dark modes. They trigger a deprecated warning or an error under #![deny(deprecated)].'],
        ])}
      </section>

      <section><h2>Typography and widths</h2>
        <p>Text, heading and title accept the following classes. Layout containers can also set them for descendants.</p>
        ${examples([
          ['text-body text-default', 'text- takes a palette name, exact size such as text-[15px], or a typography token.'],
          ['text-heading', 'Sizes and aliases are description/xs, readout/sm, body/base, subheading, body-lg/lg, title, heading/xl and display/2xl.'],
          ['font-semibold', 'font- weights are thin, extralight, light, normal, medium, semibold, bold, extrabold and black.'],
          ['italic font-mono tabular-nums', 'italic or not-italic, monospace and fixed-width digits.'],
          ['leading-[20]', 'Line height takes a spacing value.'],
        ])}
        <h3>Text tags only</h3>
        ${examples([
          ['text-center', 'Alignment text-left/text-start, text-center or text-right/text-end.'],
          ['tracking-[-0.5px]', 'Letter spacing in brackets, including negative pixels.'],
          ['line-clamp-2', 'Limit lines with a u32, also written line-clamp-[2].'],
          ['truncate select-text', 'Truncate overflow or enable selection.'],
        ])}
        <p>Text tags and button also accept w- with the same sizing values as containers, e.g. w-full. Width is the only button utility. Icons accept only text- with a palette name and size- with a spacing value, e.g. <code>size-sm text-secondary</code>.</p>
      </section>

      <section><h2>Compile errors</h2>
        <p>These fragments show the relevant part of each diagnostic. Check the highlighted tag, attribute or class literal first. Rust checks types and borrowing after expansion.</p>
        ${examples([
          ['<col></row>', 'mismatched closing tag: expected &lt;/col&gt;, found &lt;/row&gt;'],
          ['<Card />', 'unknown tag &lt;Card&gt;'],
          ['<input label="Name" />', 'missing required attribute `value`'],
          ['<text when={(ok, "italic")}>"Hi"</text>', 'unknown attribute `when` on &lt;text&gt;'],
          ['<text>"A" "B"</text>', '&lt;text&gt; expects exactly one string literal or {expr} child'],
          ['match n {}', 'unexpected token `match` in view body'],
          ['<grid cols=2 min=80 />', '&lt;grid&gt; cannot specify both `cols` and `min`'],
          ['<row class="p-sm" class="gap-md" />', 'duplicate attribute `class` on &lt;row&gt;'],
          ['<row when={(true, "p-sm", "gap-md")} />', 'unexpected tokens after class string in `when`'],
          ['<setting_row label="Mute" lead="Audio" details="Calls" />', '&lt;setting_row&gt; expects a single &lt;switch /&gt; child or a single { expr } block returning whether the control is focused'],
          ['<setting_toggle_row label="Mute" />', '&lt;setting_toggle_row&gt; expects a `value={&amp;mut bool}` attribute, a single &lt;switch /&gt; child, or a single { expr } block returning whether the control is focused'],
          ['<row class={classes} />', 'attribute `class` expects a string literal'],
          ['<row class="hover:p-sm" />', 'utility `p-sm` cannot be used with a state prefix'],
          ['style!(theme, "bg-surfce")', 'unknown background color token `bg-surfce`'],
          ['style!(theme, "hover:bg-surface")', 'state prefix `hover:bg-surface` is only supported on container tags'],
        ])}
        <a href="https://github.com/kein5/segal/tree/main/macros/src">Macro implementation ↗</a>
      </section>
    </article>`;

  const topics = main.querySelector("#topics");
  for (const title of main.querySelectorAll(".reference h2")) {
    title.tabIndex = -1;
    const button = document.createElement("button");
    button.textContent = title.textContent;
    button.onclick = () => {
      title.focus();
      title.scrollIntoView();
    };
    topics.append(button);
  }
}
