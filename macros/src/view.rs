//! Recursive-descent parser and code generator for `view!(ui, theme, { ... })`.

use proc_macro::{Delimiter, Group, Ident, Literal, Punct, Spacing, Span, TokenStream, TokenTree};

use crate::utility::{Target, compile_classes, parse_string_literal};

pub fn expand_view(input: TokenStream) -> TokenStream {
    match expand_view_inner(input) {
        Ok(ts) => ts,
        Err((span, msg)) => compile_error(span, &msg),
    }
}

pub fn expand_style(input: TokenStream) -> TokenStream {
    match expand_style_inner(input) {
        Ok(ts) => ts,
        Err((span, msg)) => compile_error(span, &msg),
    }
}

fn expand_style_inner(input: TokenStream) -> Result<TokenStream, (Span, String)> {
    let tokens: Vec<TokenTree> = input.into_iter().collect();
    let comma = tokens
        .iter()
        .position(|t| matches!(t, TokenTree::Punct(p) if p.as_char() == ','))
        .ok_or_else(|| (Span::call_site(), "expected `style!(theme, \"classes...\")`".into()))?;
    let theme_tokens: TokenStream = tokens[..comma].iter().cloned().collect();
    let rest = &tokens[comma + 1..];
    if rest.is_empty() {
        return Err((Span::call_site(), "expected class string literal after `,`".into()));
    }
    let (lit_span, class_str) = match &rest[0] {
        TokenTree::Literal(lit) => {
            let s = parse_string_literal(&lit.to_string()).map_err(|e| (lit.span(), e))?;
            (lit.span(), s)
        }
        other => return Err((other.span(), "expected string literal for utility classes".into())),
    };
    if rest.len() > 2 || (rest.len() == 2 && !matches!(&rest[1], TokenTree::Punct(p) if p.as_char() == ',')) {
        return Err((rest[1].span(), "unexpected tokens after class string".into()));
    }
    let compiled = compile_classes(&class_str, Target::Style, "__segal_theme").map_err(|e| (lit_span, e))?;
    let mut body = Vec::new();
    body.extend(emit_theme_binding(theme_tokens, Span::call_site()));
    body.extend(emit_warnings(&compiled.warnings, lit_span));
    body.extend(emit_code("::segal_cpui::cpui::Style::column()", Span::call_site()));
    body.extend(emit_code(&compiled.code, lit_span));
    Ok(TokenStream::from(brace(TokenStream::from_iter(body), Span::call_site())))
}

fn expand_view_inner(input: TokenStream) -> Result<TokenStream, (Span, String)> {
    let tokens: Vec<TokenTree> = input.into_iter().collect();
    let first_comma = tokens
        .iter()
        .position(|t| matches!(t, TokenTree::Punct(p) if p.as_char() == ','))
        .ok_or_else(|| (Span::call_site(), "expected `view!(ui, theme, { ... })`".into()))?;
    let ui_slice = &tokens[..first_comma];
    if ui_slice.is_empty() {
        return Err((Span::call_site(), "missing `ui` argument in `view!(ui, theme, { ... })`".into()));
    }
    let after_first = &tokens[first_comma + 1..];
    let second_comma = after_first
        .iter()
        .position(|t| matches!(t, TokenTree::Punct(p) if p.as_char() == ','))
        .ok_or_else(|| (Span::call_site(), "expected `view!(ui, theme, { ... })`".into()))?;
    let theme_slice = &after_first[..second_comma];
    if theme_slice.is_empty() {
        return Err((Span::call_site(), "missing `theme` argument in `view!(ui, theme, { ... })`".into()));
    }
    let body_slice = &after_first[second_comma + 1..];
    if body_slice.is_empty() {
        return Err((Span::call_site(), "missing `{ ... }` view body".into()));
    }
    let body_group = match &body_slice[0] {
        TokenTree::Group(g) if g.delimiter() == Delimiter::Brace => g,
        other => return Err((other.span(), "expected `{ ... }` view body".into())),
    };
    if body_slice.len() > 2
        || (body_slice.len() == 2 && !matches!(&body_slice[1], TokenTree::Punct(p) if p.as_char() == ','))
    {
        return Err((body_slice[1].span(), "unexpected tokens after view body".into()));
    }

    let (ui_ident, needs_ui_binding) = if ui_slice.len() == 1
        && let TokenTree::Ident(id) = &ui_slice[0]
    {
        (id.clone(), false)
    } else {
        (Ident::new("__segal_ui", Span::call_site()), true)
    };

    let mut parser = Parser::new(body_group.stream());
    let nodes = parser.parse_nodes(None)?;

    let mut out = Vec::new();
    if needs_ui_binding {
        out.extend(emit_code("let ", Span::call_site()));
        out.push(TokenTree::Ident(ui_ident.clone()));
        out.extend(emit_code(": &mut ::segal_cpui::cpui::Ui<'_> = ", Span::call_site()));
        out.extend(ui_slice.iter().cloned());
        out.extend(emit_code(";", Span::call_site()));
    }
    out.extend(emit_theme_binding(theme_slice.iter().cloned().collect(), Span::call_site()));

    let ctx = EmitCtx { ui_ident };
    for node in nodes {
        out.extend(ctx.emit_node(&node)?);
    }

    Ok(TokenStream::from(brace(TokenStream::from_iter(out), Span::call_site())))
}

fn emit_theme_binding(theme_tokens: TokenStream, span: Span) -> TokenStream {
    let ref_arg = vec![TokenTree::Punct(Punct::new('&', Spacing::Alone)), paren(theme_tokens, span)];

    let mut out = Vec::new();
    out.extend(emit_code(
        "let __segal_theme: &::segal_cpui::SegalTheme = ::segal_cpui::declarative::AsSegalTheme::as_segal_theme",
        span,
    ));
    out.push(paren(TokenStream::from_iter(ref_arg), span));
    out.extend(emit_code(";", span));
    TokenStream::from_iter(out)
}

struct EmitCtx {
    ui_ident: Ident,
}

enum Node {
    Element(ElementNode),
    RustBlock(Group),
    If { span: Span, cond: Vec<TokenTree>, then_nodes: Vec<Node>, else_branch: Option<ElseBranch> },
    For { span: Span, header: Vec<TokenTree>, body: Vec<Node> },
    LiteralText(Literal),
}

enum ElseBranch {
    If(Box<Node>),
    Block(Vec<Node>),
}

struct ElementNode {
    name: Ident,
    attrs: Vec<Attr>,
    children: Vec<Node>,
}

struct Attr {
    name: Ident,
    value: AttrValue,
}

enum AttrValue {
    Lit(Literal),
    Expr(Group),
    Flag,
}

struct Parser {
    tokens: Vec<TokenTree>,
    pos: usize,
}

impl Parser {
    fn new(stream: TokenStream) -> Self {
        Self { tokens: stream.into_iter().collect(), pos: 0 }
    }

    fn peek(&self) -> Option<&TokenTree> {
        self.tokens.get(self.pos)
    }

    fn peek_at(&self, offset: usize) -> Option<&TokenTree> {
        self.tokens.get(self.pos + offset)
    }

    fn next(&mut self) -> Option<TokenTree> {
        if self.pos < self.tokens.len() {
            let tt = self.tokens[self.pos].clone();
            self.pos += 1;
            Some(tt)
        } else {
            None
        }
    }

    fn is_punct(&self, offset: usize, ch: char) -> bool {
        matches!(self.peek_at(offset), Some(TokenTree::Punct(p)) if p.as_char() == ch)
    }

    fn is_ident(&self, offset: usize, name: &str) -> bool {
        matches!(self.peek_at(offset), Some(TokenTree::Ident(id)) if id.to_string() == name)
    }

    fn parse_nodes(&mut self, closing_tag: Option<&str>) -> Result<Vec<Node>, (Span, String)> {
        let mut nodes = Vec::new();
        while let Some(tt) = self.peek() {
            if self.is_punct(0, '<') && self.is_punct(1, '/') {
                if closing_tag.is_some() {
                    return Ok(nodes);
                }
                return Err((tt.span(), "unexpected closing tag".into()));
            }
            if self.is_punct(0, '<') {
                nodes.push(Node::Element(self.parse_element()?));
            } else if self.is_ident(0, "if") {
                nodes.push(self.parse_if()?);
            } else if self.is_ident(0, "for") {
                nodes.push(self.parse_for()?);
            } else if let TokenTree::Group(g) = tt
                && g.delimiter() == Delimiter::Brace
            {
                let g = g.clone();
                self.pos += 1;
                nodes.push(Node::RustBlock(g));
            } else if let TokenTree::Literal(lit) = tt {
                let lit = lit.clone();
                self.pos += 1;
                nodes.push(Node::LiteralText(lit));
            } else {
                return Err((tt.span(), format!("unexpected token `{tt}` in view body")));
            }
        }
        if let Some(expected) = closing_tag {
            return Err((Span::call_site(), format!("unclosed tag `<{expected}>`")));
        }
        Ok(nodes)
    }

    fn parse_if(&mut self) -> Result<Node, (Span, String)> {
        let if_tok = self.next().unwrap();
        let span = if_tok.span();
        let mut cond = Vec::new();
        while let Some(tt) = self.peek() {
            if let TokenTree::Group(g) = tt
                && g.delimiter() == Delimiter::Brace
            {
                break;
            }
            cond.push(self.next().unwrap());
        }
        if cond.is_empty() {
            return Err((span, "expected condition after `if`".into()));
        }
        let then_group = match self.next() {
            Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Brace => g,
            other => {
                let s = other.map_or(span, |t| t.span());
                return Err((s, "expected `{ ... }` after `if` condition".into()));
            }
        };
        let then_nodes = Parser::new(then_group.stream()).parse_nodes(None)?;
        let else_branch = if self.is_ident(0, "else") {
            let else_tok = self.next().unwrap();
            if self.is_ident(0, "if") {
                Some(ElseBranch::If(Box::new(self.parse_if()?)))
            } else {
                match self.next() {
                    Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Brace => {
                        Some(ElseBranch::Block(Parser::new(g.stream()).parse_nodes(None)?))
                    }
                    other => {
                        let s = other.map_or(else_tok.span(), |t| t.span());
                        return Err((s, "expected `{ ... }` or `if` after `else`".into()));
                    }
                }
            }
        } else {
            None
        };
        Ok(Node::If { span, cond, then_nodes, else_branch })
    }

    fn parse_for(&mut self) -> Result<Node, (Span, String)> {
        let for_tok = self.next().unwrap();
        let span = for_tok.span();
        let mut header = Vec::new();
        while let Some(tt) = self.peek() {
            if let TokenTree::Group(g) = tt
                && g.delimiter() == Delimiter::Brace
            {
                break;
            }
            header.push(self.next().unwrap());
        }
        if header.is_empty() {
            return Err((span, "expected `<pattern> in <expr>` after `for`".into()));
        }
        let body_group = match self.next() {
            Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Brace => g,
            other => {
                let s = other.map_or(span, |t| t.span());
                return Err((s, "expected `{ ... }` after `for` header".into()));
            }
        };
        let body = Parser::new(body_group.stream()).parse_nodes(None)?;
        Ok(Node::For { span, header, body })
    }

    fn parse_element(&mut self) -> Result<ElementNode, (Span, String)> {
        let open = self.next().unwrap();
        let name = match self.next() {
            Some(TokenTree::Ident(id)) => id,
            other => {
                let s = other.map_or(open.span(), |t| t.span());
                return Err((s, "expected tag name after `<`".into()));
            }
        };
        let tag_str = name.to_string();
        let mut seen = std::collections::HashSet::new();
        let mut attrs = Vec::new();
        let self_closing = loop {
            if self.is_punct(0, '/') && self.is_punct(1, '>') {
                self.pos += 2;
                break true;
            }
            if self.is_punct(0, '>') {
                self.pos += 1;
                break false;
            }
            let attr_name = match self.next() {
                Some(TokenTree::Ident(id)) => id,
                other => {
                    let s = other.map_or(name.span(), |t| t.span());
                    return Err((s, format!("expected attribute name, `>`, or `/>` in `<{name}>`")));
                }
            };
            let value = if self.is_punct(0, '=') {
                self.pos += 1;
                match self.next() {
                    Some(TokenTree::Literal(lit)) => AttrValue::Lit(lit),
                    Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Brace => AttrValue::Expr(g),
                    other => {
                        let s = other.map_or(attr_name.span(), |t| t.span());
                        return Err((s, format!("expected string literal or `{{expr}}` for attribute `{attr_name}`")));
                    }
                }
            } else {
                AttrValue::Flag
            };
            let key = attr_name.to_string();
            let variant_flag =
                tag_str == "button" && matches!(key.as_str(), "primary" | "outline" | "ghost" | "danger" | "link");
            let flag_only = variant_flag
                || matches!(
                    (tag_str.as_str(), key.as_str()),
                    ("button", "icon_only") | ("scroll", "both_axes" | "stick_to_end" | "scrollbar_gutter")
                );
            if flag_only && !matches!(value, AttrValue::Flag) {
                return Err((attr_name.span(), format!("flag `{key}` on `<{name}>` does not accept a value")));
            }
            // Button shorthands and the explicit variant attribute set the same property.
            let key = if variant_flag { "variant".to_owned() } else { key };
            if !seen.insert(key.clone()) {
                return Err((attr_name.span(), format!("duplicate attribute `{key}` on `<{name}>`")));
            }
            attrs.push(Attr { name: attr_name, value });
        };

        let children = if self_closing {
            Vec::new()
        } else {
            let children = self.parse_nodes(Some(&tag_str))?;
            self.pos += 2; // `</`
            let close_name = match self.next() {
                Some(TokenTree::Ident(id)) => id,
                other => {
                    let s = other.map_or(name.span(), |t| t.span());
                    return Err((s, format!("expected closing tag name `</{tag_str}>`")));
                }
            };
            if close_name.to_string() != tag_str {
                return Err((
                    close_name.span(),
                    format!("mismatched closing tag: expected `</{tag_str}>`, found `</{close_name}>`"),
                ));
            }
            if !self.is_punct(0, '>') {
                return Err((close_name.span(), format!("expected `>` after `</{tag_str}`")));
            }
            self.pos += 1;
            children
        };

        Ok(ElementNode { name, attrs, children })
    }
}

impl EmitCtx {
    fn emit_node(&self, node: &Node) -> Result<TokenStream, (Span, String)> {
        match node {
            Node::RustBlock(group) => Ok(TokenStream::from(TokenTree::Group(group.clone()))),
            Node::LiteralText(lit) => Err((
                lit.span(),
                "bare string literal is only valid inside `<text>`, `<heading>`, `<title>`, or `<button>`".into(),
            )),
            Node::If { span, cond, then_nodes, else_branch } => {
                let mut out = Vec::new();
                out.extend(emit_code("if", *span));
                out.extend(cond.iter().cloned());
                out.push(brace(self.emit_nodes(then_nodes)?, *span));
                if let Some(branch) = else_branch {
                    out.extend(emit_code("else", *span));
                    match branch {
                        ElseBranch::If(nested) => out.extend(self.emit_node(nested)?),
                        ElseBranch::Block(nodes) => out.push(brace(self.emit_nodes(nodes)?, *span)),
                    }
                }
                Ok(TokenStream::from_iter(out))
            }
            Node::For { span, header, body } => {
                let mut out = Vec::new();
                out.extend(emit_code("for", *span));
                out.extend(header.iter().cloned());
                out.push(brace(self.emit_nodes(body)?, *span));
                Ok(TokenStream::from_iter(out))
            }
            Node::Element(el) => self.emit_element(el),
        }
    }

    fn emit_nodes(&self, nodes: &[Node]) -> Result<TokenStream, (Span, String)> {
        let mut out = Vec::new();
        for n in nodes {
            out.extend(self.emit_node(n)?);
        }
        Ok(TokenStream::from_iter(out))
    }

    fn emit_element(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        let tag = el.name.to_string();
        match tag.as_str() {
            "col" | "box" | "row" | "stack" | "scroll" | "grid" | "flow" => self.emit_container(el, &tag),
            "text" | "heading" | "title" => self.emit_text(el, &tag),
            "button" => self.emit_button(el),
            "icon" => self.emit_icon(el),
            "spacer" => self.emit_spacer(el),
            "separator" | "vertical_separator" => self.emit_separator(el),
            "group" => self.emit_group(el),
            "section_header" => self.emit_section_header(el),
            "setting_group" => self.emit_setting_group(el),
            "setting_row" => self.emit_setting_row(el),
            "setting_toggle_row" => self.emit_setting_toggle_row(el),
            "property_row" => self.emit_property_row(el),
            "sidebar" => self.emit_sidebar(el),
            "sidebar_group" => self.emit_sidebar_group(el),
            "sidebar_group_rule" => self.emit_sidebar_group_rule(el),
            "sidebar_item" => self.emit_sidebar_item(el),
            "sidebar_entry" => self.emit_sidebar_entry(el),
            "tab_panel" => self.emit_tab_panel(el),
            "dialog" => self.emit_dialog(el),
            "badge" => self.emit_badge(el),
            "status_badge" => self.emit_status_badge(el),
            "status_readout" => self.emit_status_readout(el),
            "status_alert" => self.emit_status_alert(el),
            "loading_readout" => self.emit_loading_readout(el),
            "text_link" => self.emit_text_link(el),
            "setting_surface" => self.emit_control(el, &[]),
            "setting_row_with_focus" => self.emit_control(el, &["label", "description", "control"]),
            "setting_row_trailing" => self.emit_control(el, &["label", "description", "kind", "control", "under"]),
            "setting_row_trailing_with_lead" => {
                self.emit_control(el, &["label", "lead", "details", "kind", "control", "under"])
            }
            "compact_field_row" => self.emit_control(el, &["label", "description", "control"]),
            "restart_offer" => self.emit_control(el, &["badge", "button", "description"]),
            "status_banner" => self.emit_control(el, &["tone"]),
            "state_chip" => self.emit_control(el, &["words", "tone"]),
            "identifier_label_with_focus" => self.emit_control(el, &["key", "text", "font", "color"]),
            "primary_action" => self.emit_control(el, &["label", "disabled"]),
            "named_primary" => self.emit_control(el, &["label", "name", "disabled", "small"]),
            "compact_notification_button" => self.emit_control(el, &["label", "unread", "open", "disabled"]),
            "sidebar_action" => self.emit_control(el, &["entry", "tooltip"]),
            "confirm_dialog" => self.emit_control(el, &["key", "dialog"]),
            "toast" => self.emit_control(el, &["tone", "text"]),
            "compact_toast" => self.emit_control(el, &["tone", "text"]),
            "point_menu" => self.emit_control(el, &["state", "key", "items"]),
            "command_list" => self.emit_control(el, &["state", "items", "labels"]),
            "table" => self.emit_control(el, &["columns", "rows", "selected", "row"]),
            "list_header" => self.emit_control(el, &["title", "count", "close"]),
            "list_input" => self.emit_control(el, &["value", "label", "hint"]),
            "item_list" => self.emit_control(el, &["state", "rows", "selected", "compact", "labels"]),
            "status_card" => self.emit_control(el, &["state", "compact", "draw_icon"]),
            "shortcut_hint" => self.emit_control(el, &["binding"]),
            "action_row" => self.emit_control(el, &["navigation", "navigate", "actions", "act"]),
            "history_message" => self.emit_control(el, &["speaker", "time", "text", "local"]),
            "history_skeleton" => self.emit_control(el, &["label"]),
            "preview_card" => self.emit_control(el, &["label", "preview_height", "preview", "caption"]),
            "fading_tab_panel" => self.emit_control(el, &["bar", "label", "body"]),
            "window_frame" => self.emit_control(el, &["config", "state"]),
            "bottom_bar" => self.emit_control(el, &["label", "status", "actions"]),
            "tool_panel" => self.emit_control(el, &["label", "axis", "tools"]),
            "tool_panel_divider" => self.emit_control(el, &["axis"]),
            "tool_strip" => self.emit_control(el, &["state", "tools"]),
            "tool_island" => self.emit_control(el, &["tools"]),
            "island_command" => self.emit_control(el, &["icon", "label", "labelled", "unavailable"]),
            "node_card" => self.emit_control(el, &["state", "draw_icon", "settings"]),
            "card_drawer_handle" => self.emit_control(el, &["card_width", "grown", "name", "detail", "keyboard"]),
            "card_status_way" => {
                self.emit_control(el, &["card_width", "settings", "mark", "words", "name", "detail", "keyboard"])
            }
            "card_settings_foot" => self.emit_control(el, &["layout", "card_width", "words", "name", "keyboard"]),
            "card_setting_row" => self.emit_control(el, &["layout", "card_width", "label", "kind"]),
            "card_stepper" => self.emit_control(el, &["show"]),
            "card_value_row" => self.emit_control(el, &["layout", "card_width", "label", "value"]),
            "calendar" | "calendar_range" => self.emit_control(el, &["label", "value", "options"]),
            "date_picker" | "date_range_picker" => self.emit_control(el, &["label", "value", "placeholder", "options"]),
            "prompt_input" => self.emit_control(el, &["draft", "options"]),
            "speech_input" => self.emit_control(el, &["state", "labels"]),
            "mic_selector" => self.emit_control(el, &["label", "placeholder", "missing", "selected", "devices"]),
            "copy_button" => self.emit_control(el, &["label", "text"]),
            "rating" => self.emit_control(el, &["label", "value", "max"]),
            "progress_ring" => self.emit_control(el, &["tone", "label", "fraction"]),
            "statistic" => self.emit_control(el, &["label", "value", "unit", "change"]),
            "timeline" => self.emit_control(el, &["events"]),
            "labeled_separator" => self.emit_control(el, &["text"]),
            "popconfirm" => self.emit_control(el, &["trigger", "dialog"]),
            "tooltip" => self.emit_tooltip(el),
            "identifier_label" => self.emit_identifier_label(el),
            "kbd" => self.emit_kbd(el),
            "skeleton" => self.emit_skeleton(el),
            "spinner" => self.emit_spinner(el),
            "avatar" => self.emit_avatar(el),
            "progress" => self.emit_progress(el),
            "slider" => self.emit_slider(el),
            "percent_slider" => self.emit_percent_slider(el),
            "number_field" => self.emit_number_field(el),
            "input" => self.emit_input(el),
            "textarea" => self.emit_textarea(el),
            "checkbox" => self.emit_checkbox(el),
            "switch" => self.emit_switch(el),
            "radio_group" => self.emit_radio_group(el),
            "toggle" => self.emit_toggle(el),
            "select" => self.emit_select(el),
            "segmented" => self.emit_segmented(el),
            "field" => self.emit_field(el),
            "empty" => self.emit_empty(el),
            "popover" => self.emit_popover(el),
            "menu_separator" => {
                ensure_no_children(el, "menu_separator")?;
                ensure_no_attrs(el, "menu_separator")?;
                Ok(self.call_segal_fn("menu_separator", &[], el.name.span()))
            }
            "menu_heading" => {
                ensure_no_children(el, "menu_heading")?;
                let span = el.name.span();
                let attrs = AttrMap::collect(el, &["label", "keys"])?;
                let label = attrs.require("label", span)?;
                let keys = attrs.opt_or("keys", "&[]", span);
                Ok(self.call_segal_fn("menu_heading", &[label, keys], span))
            }
            "menu_item" => {
                ensure_no_children(el, "menu_item")?;
                let span = el.name.span();
                let attrs = AttrMap::collect(el, &["label", "options", "on_click", "on_response"])?;
                let label = attrs.require("label", span)?;
                let options = attrs.opt_or("options", "::segal_cpui::MenuItemOptions::default()", span);
                let call = self.call_segal_fn_expr("menu_item", &[label, options], span);
                Ok(wrap_response_hooks(call, attrs.opt_raw("on_click"), attrs.opt_raw("on_response"), "clicked", span))
            }
            "dropdown_menu" => self.emit_menu(el, "dropdown_menu", "trigger"),
            "context_menu" => self.emit_menu(el, "context_menu", "target"),
            "dialog_footer" => {
                ensure_no_attrs(el, "dialog_footer")?;
                let span = el.name.span();
                let body = self.emit_ui_closure(&el.children, span)?;
                Ok(self.call_segal_fn("dialog_footer", &[body], span))
            }
            "sheet_footer" => {
                ensure_no_attrs(el, "sheet_footer")?;
                let span = el.name.span();
                let body = self.emit_ui_closure(&el.children, span)?;
                Ok(self.call_segal_fn("sheet_footer", &[body], span))
            }
            "sheet" => self.emit_sheet(el),
            "combobox" => self.emit_combobox(el),
            "settings_command" => self.emit_settings_command(el),
            "named_choice" => self.emit_named_choice(el),
            "working_field" => self.emit_working_field(el),
            "tabs" => self.emit_tabs(el),
            "fold" => self.emit_fold(el),
            "danger_button" => self.emit_danger_button(el),
            "round_action" => self.emit_round_action(el),
            "notification_button" => self.emit_notification_button(el),
            "step_meter" => self.emit_step_meter(el),
            "theme_preview_card" => self.emit_theme_preview_card(el),
            "waterfall" => self.emit_waterfall(el),
            "search_field" => self.emit_search_field(el),
            "empty_search" => self.emit_empty_search(el),
            "message_bubble" => self.emit_message_bubble(el),
            "message_scroller" => self.emit_message_scroller(el),
            "graph_canvas" => self.emit_graph_canvas(el),
            "detail_panel" => self.emit_detail_panel(el),
            _ => Err((el.name.span(), format!("unknown tag `<{tag}>`"))),
        }
    }

    fn emit_container(&self, el: &ElementNode, tag: &str) -> Result<TokenStream, (Span, String)> {
        let span = el.name.span();
        let mut class_attr: Option<(Span, String)> = None;
        let mut when_attr = None;
        let mut extra_methods: Vec<(Span, &'static str, Option<TokenStream>)> = Vec::new();
        let mut key_attr: Option<TokenStream> = None;
        let mut on_response: Option<TokenStream> = None;
        let mut grid_cols: Option<TokenStream> = None;
        let mut grid_min: Option<TokenStream> = None;

        for attr in &el.attrs {
            let aname = attr.name.to_string();
            match aname.as_str() {
                "class" => class_attr = Some(expect_string_attr(attr)?),
                "when" => {
                    let (cond, lit_span, classes) = parse_when_attr(attr)?;
                    when_attr = Some((attr.name.span(), cond, lit_span, classes));
                }
                "w" => extra_methods.push((attr.name.span(), "w", Some(expect_expr_attr(attr)?))),
                "h" => extra_methods.push((attr.name.span(), "h", Some(expect_expr_attr(attr)?))),
                "min_w" => extra_methods.push((attr.name.span(), "min_w", Some(expect_expr_attr(attr)?))),
                "max_w" => extra_methods.push((attr.name.span(), "max_w", Some(expect_expr_attr(attr)?))),
                "min_h" => extra_methods.push((attr.name.span(), "min_h", Some(expect_expr_attr(attr)?))),
                "max_h" => extra_methods.push((attr.name.span(), "max_h", Some(expect_expr_attr(attr)?))),
                "left" => extra_methods.push((attr.name.span(), "left", Some(expect_expr_attr(attr)?))),
                "top" => extra_methods.push((attr.name.span(), "top", Some(expect_expr_attr(attr)?))),
                "right" => extra_methods.push((attr.name.span(), "right", Some(expect_expr_attr(attr)?))),
                "bottom" => extra_methods.push((attr.name.span(), "bottom", Some(expect_expr_attr(attr)?))),
                "disabled" => {
                    let val = match &attr.value {
                        AttrValue::Flag => emit_code("true", attr.name.span()),
                        _ => expect_expr_attr(attr)?,
                    };
                    extra_methods.push((attr.name.span(), "disabled", Some(val)));
                }
                "opacity" => extra_methods.push((attr.name.span(), "opacity", Some(expect_expr_attr(attr)?))),
                "both_axes" if tag == "scroll" => extra_methods.push((attr.name.span(), "both_axes", None)),
                "stick_to_end" if tag == "scroll" => extra_methods.push((attr.name.span(), "stick_to_end", None)),
                "scrollbar_gutter" if tag == "scroll" => {
                    extra_methods.push((attr.name.span(), "scrollbar_gutter", None))
                }
                "cols" if tag == "grid" => grid_cols = Some(expect_expr_attr(attr)?),
                "min" if tag == "grid" => grid_min = Some(expect_expr_attr(attr)?),
                "key" => key_attr = Some(expect_expr_attr(attr)?),
                "on_response" => on_response = Some(expect_expr_attr(attr)?),
                _ => return Err((attr.name.span(), format!("unknown attribute `{aname}` on `<{tag}>`"))),
            }
        }

        let mut chain = Vec::new();
        chain.push(TokenTree::Ident(self.ui_ident.clone()));
        match tag {
            "col" | "box" => chain.extend(emit_code(".column()", span)),
            "row" => chain.extend(emit_code(".row()", span)),
            "stack" => chain.extend(emit_code(".stack()", span)),
            "scroll" => chain.extend(emit_code(".scroll()", span)),
            "flow" => chain.extend(emit_code(".flow()", span)),
            "grid" => match (grid_cols, grid_min) {
                (Some(cols), None) => chain.extend(method_call("grid_cols", cols, span)),
                (None, Some(min)) => chain.extend(method_call("grid", min, span)),
                (Some(_), Some(_)) => return Err((span, "`<grid>` cannot specify both `cols` and `min`".into())),
                (None, None) => return Err((span, "`<grid>` requires either `cols={n}` or `min={px}`".into())),
            },
            _ => unreachable!(),
        }

        let mut warnings = Vec::new();
        if let Some((lit_span, classes)) = class_attr {
            let compiled = compile_classes(&classes, Target::Container, "__segal_theme").map_err(|e| (lit_span, e))?;
            warnings.extend(emit_warnings(&compiled.warnings, lit_span));
            chain.extend(emit_code(&compiled.code, lit_span));
        }

        for (aspan, method, arg) in extra_methods {
            chain.extend(method_call(method, arg.unwrap_or_default(), aspan));
        }

        if let Some((wspan, cond, lit_span, classes)) = when_attr {
            let compiled = compile_classes(&classes, Target::Container, "__segal_theme").map_err(|e| (lit_span, e))?;
            warnings.extend(emit_warnings(&compiled.warnings, lit_span));
            let mut closure = emit_code("|__c| __c", wspan);
            closure.extend(emit_code(&compiled.code, lit_span));
            let args = comma_join(&[cond, closure], wspan);
            chain.extend(method_call("when", args, wspan));
        }

        let child_closure = self.emit_ui_closure(&el.children, span)?;
        let stmt = if let Some(handler) = on_response {
            let mut inner = Vec::new();
            inner.extend(emit_code("let (_, __segal_resp) =", span));
            inner.extend(chain);
            inner.extend(method_call("children_with_response", child_closure, span));
            inner.extend(emit_code(";", span));
            inner.extend(emit_code("let mut __segal_handler =", span));
            inner.extend(handler);
            inner.extend(emit_code("; __segal_handler(__segal_resp);", span));
            let block = TokenStream::from(brace(TokenStream::from_iter(inner), span));
            self.wrap_with_key(key_attr, block, span)
        } else {
            chain.extend(method_call("children", child_closure, span));
            chain.extend(emit_code(";", span));
            self.wrap_with_key(key_attr, TokenStream::from_iter(chain), span)
        };
        warnings.extend(stmt);
        Ok(TokenStream::from_iter(warnings))
    }

    fn emit_text(&self, el: &ElementNode, tag: &str) -> Result<TokenStream, (Span, String)> {
        let span = el.name.span();
        let mut class_attr: Option<(Span, String)> = None;
        let mut aria_role: Option<TokenStream> = None;
        let mut aria_label: Option<TokenStream> = None;
        for attr in &el.attrs {
            match attr.name.to_string().as_str() {
                "class" => class_attr = Some(expect_string_attr(attr)?),
                "aria_role" => aria_role = Some(expect_expr_attr(attr)?),
                "aria_label" => aria_label = Some(expect_expr_attr(attr)?),
                other => return Err((attr.name.span(), format!("unknown attribute `{other}` on `<{tag}>`"))),
            }
        }
        let content = extract_single_text_child(&el.children, span, tag)?;
        let mut out = Vec::new();
        let mut expr = Vec::new();
        expr.push(TokenTree::Ident(self.ui_ident.clone()));
        expr.extend(method_call(tag, content, span));
        if let Some((lit_span, classes)) = class_attr {
            let compiled = compile_classes(&classes, Target::Text, "__segal_theme").map_err(|e| (lit_span, e))?;
            out.extend(emit_warnings(&compiled.warnings, lit_span));
            expr.extend(emit_code(&compiled.code, lit_span));
        }
        if let Some(role) = aria_role {
            expr.extend(method_call("aria_role", role, span));
        }
        if let Some(label) = aria_label {
            expr.extend(method_call("aria_label", label, span));
        }
        expr.extend(emit_code(";", span));
        out.extend(expr);
        Ok(TokenStream::from_iter(out))
    }

    fn emit_button(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        let span = el.name.span();
        let mut class_attr: Option<(Span, String)> = None;
        let mut variant: Option<TokenStream> = None;
        let mut size_method: Option<&'static str> = None;
        let mut icon: Option<TokenStream> = None;
        let mut icon_only = false;
        let mut disabled: Option<TokenStream> = None;
        let mut aria_label: Option<TokenStream> = None;
        let mut on_click: Option<TokenStream> = None;
        let mut on_response: Option<TokenStream> = None;

        for attr in &el.attrs {
            let aname = attr.name.to_string();
            match aname.as_str() {
                "class" => class_attr = Some(expect_string_attr(attr)?),
                "variant" => match &attr.value {
                    AttrValue::Lit(lit) => {
                        let s = parse_string_literal(&lit.to_string()).map_err(|e| (lit.span(), e))?;
                        let method = match s.as_str() {
                            "primary" => ".primary()",
                            "secondary" => "",
                            "outline" => ".outline()",
                            "ghost" => ".ghost()",
                            "danger" => ".danger()",
                            "link" => ".link()",
                            _ => {
                                return Err((
                                    lit.span(),
                                    format!(
                                        "unknown button variant `{s}` (expected primary/secondary/outline/ghost/danger/link)"
                                    ),
                                ));
                            }
                        };
                        variant = Some(emit_code(method, lit.span()));
                    }
                    AttrValue::Expr(g) => variant = Some(method_call("variant", g.stream(), g.span())),
                    AttrValue::Flag => return Err((attr.name.span(), "`variant` requires a value".into())),
                },
                "primary" => variant = Some(emit_code(".primary()", attr.name.span())),
                "outline" => variant = Some(emit_code(".outline()", attr.name.span())),
                "ghost" => variant = Some(emit_code(".ghost()", attr.name.span())),
                "danger" => variant = Some(emit_code(".danger()", attr.name.span())),
                "link" => variant = Some(emit_code(".link()", attr.name.span())),
                "size" => {
                    let (s, val) = expect_string_attr(attr)?;
                    size_method = match val.as_str() {
                        "sm" | "small" => Some("small"),
                        "md" | "medium" => None,
                        "lg" | "large" => Some("large"),
                        _ => return Err((s, format!("unknown button size `{val}` (expected sm/md/lg)"))),
                    };
                }
                "icon" => icon = Some(expect_expr_attr(attr)?),
                "icon_only" => icon_only = true,
                "disabled" => {
                    disabled = Some(match &attr.value {
                        AttrValue::Flag => emit_code("true", attr.name.span()),
                        _ => expect_expr_attr(attr)?,
                    });
                }
                "aria_label" => aria_label = Some(expect_expr_attr(attr)?),
                "on_click" => on_click = Some(expect_expr_attr(attr)?),
                "on_response" => on_response = Some(expect_expr_attr(attr)?),
                _ => return Err((attr.name.span(), format!("unknown attribute `{aname}` on `<button>`"))),
            }
        }

        let content = extract_single_text_child(&el.children, span, "button")?;
        let mut expr = Vec::new();
        expr.push(TokenTree::Ident(self.ui_ident.clone()));
        expr.extend(method_call("button", content, span));
        if let Some(v) = variant {
            expr.extend(v);
        }
        if let Some(sm) = size_method {
            expr.extend(emit_code(&format!(".{sm}()"), span));
        }
        if let Some(ic) = icon {
            expr.extend(method_call("icon", ic, span));
        }
        if icon_only {
            expr.extend(emit_code(".icon_only()", span));
        }
        if let Some(dis) = disabled {
            expr.extend(method_call("disabled", dis, span));
        }
        if let Some(lbl) = aria_label {
            expr.extend(method_call("aria_label", lbl, span));
        }
        let mut warnings = Vec::new();
        if let Some((lit_span, classes)) = class_attr {
            let compiled = compile_classes(&classes, Target::Button, "__segal_theme").map_err(|e| (lit_span, e))?;
            warnings.extend(emit_warnings(&compiled.warnings, lit_span));
            expr.extend(emit_code(&compiled.code, lit_span));
        }

        if on_click.is_some() || on_response.is_some() {
            let mut inner = Vec::new();
            inner.extend(emit_code("let __segal_resp =", span));
            inner.extend(expr);
            inner.extend(emit_code(".response();", span));
            if let Some(click_body) = on_click {
                inner.extend(emit_code("if __segal_resp.clicked()", span));
                inner.push(brace(click_body, span));
            }
            if let Some(handler) = on_response {
                inner.extend(emit_code("let mut __segal_handler =", span));
                inner.extend(handler);
                inner.extend(emit_code("; __segal_handler(__segal_resp);", span));
            }
            warnings.push(brace(TokenStream::from_iter(inner), span));
            Ok(TokenStream::from_iter(warnings))
        } else {
            expr.extend(emit_code(";", span));
            warnings.extend(expr);
            Ok(TokenStream::from_iter(warnings))
        }
    }

    fn emit_icon(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "icon")?;
        let span = el.name.span();
        let mut name = None;
        let mut class_attr = None;
        for attr in &el.attrs {
            match attr.name.to_string().as_str() {
                "name" => name = Some(expect_expr_attr(attr)?),
                "class" => class_attr = Some(expect_string_attr(attr)?),
                other => return Err((attr.name.span(), format!("unknown attribute `{other}` on `<icon>`"))),
            }
        }
        let name = name.ok_or_else(|| (span, "`<icon>` requires `name={IconName::...}`".into()))?;
        let mut out = Vec::new();
        let mut expr = Vec::new();
        expr.push(TokenTree::Ident(self.ui_ident.clone()));
        expr.extend(method_call("icon", name, span));
        if let Some((lit_span, classes)) = class_attr {
            let compiled = compile_classes(&classes, Target::Icon, "__segal_theme").map_err(|e| (lit_span, e))?;
            out.extend(emit_warnings(&compiled.warnings, lit_span));
            expr.extend(emit_code(&compiled.code, lit_span));
        }
        expr.extend(emit_code(";", span));
        out.extend(expr);
        Ok(TokenStream::from_iter(out))
    }

    fn emit_spacer(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "spacer")?;
        ensure_no_attrs(el, "spacer")?;
        let mut out = Vec::new();
        out.push(TokenTree::Ident(self.ui_ident.clone()));
        out.extend(emit_code(".spacer();", el.name.span()));
        Ok(TokenStream::from_iter(out))
    }

    fn emit_separator(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        let tag = el.name.to_string();
        ensure_no_children(el, &tag)?;
        ensure_no_attrs(el, &tag)?;
        Ok(self.call_segal_fn(&tag, &[], el.name.span()))
    }

    fn emit_group(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["label", "class", "style"])?;
        let label = attrs.require("label", span)?;
        let mut warnings = Vec::new();
        let style_ts = match (attrs.find("class"), attrs.find("style")) {
            (Some(_), Some(_)) => {
                return Err((span, "`<group>` cannot specify both `class` and `style`".into()));
            }
            (Some(class_attr), None) => {
                let (lit_span, classes) = expect_string_attr(class_attr)?;
                let compiled = compile_classes(&classes, Target::Style, "__segal_theme").map_err(|e| (lit_span, e))?;
                warnings.extend(emit_warnings(&compiled.warnings, lit_span));
                let mut ts = emit_code("::segal_cpui::cpui::Style::column()", lit_span);
                ts.extend(emit_code(&compiled.code, lit_span));
                ts
            }
            (None, Some(style_attr)) => expect_expr_attr(style_attr)?,
            (None, None) => emit_code("::segal_cpui::cpui::Style::column()", span),
        };
        let body = self.emit_ui_closure(&el.children, span)?;
        let args =
            comma_join(&[TokenStream::from(TokenTree::Ident(self.ui_ident.clone())), style_ts, label, body], span);
        let mut out = warnings;
        out.extend(emit_code("::segal_cpui::group", span));
        out.push(paren(args, span));
        out.extend(emit_code(";", span));
        Ok(TokenStream::from_iter(out))
    }

    fn emit_section_header(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "section_header")?;
        let attrs = AttrMap::collect(el, &["title", "subtitle"])?;
        let title = attrs.require("title", el.name.span())?;
        let subtitle = attrs.opt_some("subtitle", el.name.span());
        Ok(self.call_segal_fn("section_header", &[title, subtitle], el.name.span()))
    }

    fn emit_setting_group(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        let attrs = AttrMap::collect(el, &["title", "hint"])?;
        let title = attrs.require("title", el.name.span())?;
        let body = self.emit_ui_closure(&el.children, el.name.span())?;
        if let Some(hint) = attrs.opt_raw("hint") {
            let hint_opt = wrap_option_if_literal(hint, el.name.span());
            Ok(self.call_segal_fn("setting_group_with_hint", &[title, hint_opt, body], el.name.span()))
        } else {
            Ok(self.call_segal_fn("setting_group", &[title, body], el.name.span()))
        }
    }

    fn emit_setting_row(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["label", "description", "lead", "details"])?;
        let label = attrs.require("label", span)?;
        match (attrs.find("lead"), attrs.find("details")) {
            (Some(lead_attr), Some(details_attr)) => {
                if attrs.find("description").is_some() {
                    return Err((
                        span,
                        "`<setting_row>` cannot combine `description` with `lead` and `details`".into(),
                    ));
                }
                let lead = expect_expr_attr(lead_attr)?;
                let details = expect_expr_attr(details_attr)?;
                let body = self.emit_bool_ui_closure(&el.children, span, "setting_row")?;
                Ok(self.call_segal_fn("setting_row_with_lead", &[label, lead, details, body], span))
            }
            (Some(_), None) | (None, Some(_)) => {
                Err((span, "`<setting_row>` requires both `lead` and `details` together".into()))
            }
            (None, None) => {
                let description = attrs.opt_some("description", span);
                let body = self.emit_ui_closure(&el.children, span)?;
                Ok(self.call_segal_fn("setting_row", &[label, description, body], span))
            }
        }
    }

    fn emit_setting_toggle_row(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        let span = el.name.span();
        let attrs =
            AttrMap::collect(el, &["label", "description", "lead", "details", "value", "disabled", "on_change"])?;
        let label = attrs.require("label", span)?;
        let lead_pair = match (attrs.find("lead"), attrs.find("details")) {
            (Some(l), Some(d)) => {
                if attrs.find("description").is_some() {
                    return Err((
                        span,
                        "`<setting_toggle_row>` cannot combine `description` with `lead` and `details`".into(),
                    ));
                }
                Some((expect_expr_attr(l)?, expect_expr_attr(d)?))
            }
            (Some(_), None) | (None, Some(_)) => {
                return Err((span, "`<setting_toggle_row>` requires both `lead` and `details` together".into()));
            }
            (None, None) => None,
        };

        if let Some(value_attr) = attrs.find("value") {
            ensure_no_children(el, "setting_toggle_row")?;
            let value = expect_expr_attr(value_attr)?;
            let disabled = attrs.opt_bool("disabled", span);
            let on_change = attrs.opt_raw("on_change");
            let mut inner = Vec::new();
            inner.extend(emit_code("let __segal_label: &str =", span));
            inner.extend(label.clone());
            inner.extend(emit_code(";", span));
            let switch_desc = if let Some((lead, details)) = &lead_pair {
                inner.extend(emit_code("let __segal_lead_desc = ::segal_cpui::lead_description", span));
                inner.push(paren(comma_join(&[lead.clone(), details.clone()], span), span));
                inner.extend(emit_code(";", span));
                emit_code("Some(__segal_lead_desc.as_str())", span)
            } else {
                attrs.opt_some("description", span)
            };
            let mut switch_opts = Vec::new();
            switch_opts.extend(emit_code("::segal_cpui::SwitchOptions", span));
            let mut fields = Vec::new();
            fields.extend(emit_code("disabled:", span));
            fields.extend(disabled);
            fields.extend(emit_code(", name: Some(__segal_label), description:", span));
            fields.extend(switch_desc);
            fields.extend(emit_code(", at_row_end: true, ..::segal_cpui::SwitchOptions::default()", span));
            switch_opts.push(brace(TokenStream::from_iter(fields), span));
            let call = self.call_segal_fn_expr(
                "scaled_switch",
                &[value, emit_code("\"\"", span), TokenStream::from_iter(switch_opts)],
                span,
            );
            let mut closure_body = Vec::new();
            closure_body.extend(emit_code("let __segal_resp =", span));
            closure_body.extend(call);
            closure_body.extend(emit_code(";", span));
            if let Some(body) = on_change {
                closure_body.extend(emit_code("if __segal_resp.changed()", span));
                closure_body.push(brace(body, span));
            }
            closure_body.extend(emit_code("__segal_resp.focused()", span));
            let closure = TokenStream::from_iter([
                TokenTree::Punct(Punct::new('|', Spacing::Alone)),
                TokenTree::Ident(self.ui_ident.clone()),
                TokenTree::Punct(Punct::new('|', Spacing::Alone)),
                brace(TokenStream::from_iter(closure_body), span),
            ]);
            let row_call = if let Some((lead, details)) = lead_pair {
                self.call_segal_fn(
                    "setting_toggle_row_with_lead",
                    &[emit_code("__segal_label", span), lead, details, closure],
                    span,
                )
            } else {
                let description = attrs.opt_some("description", span);
                self.call_segal_fn(
                    "setting_toggle_row",
                    &[emit_code("__segal_label", span), description, closure],
                    span,
                )
            };
            inner.extend(row_call);
            Ok(TokenStream::from(brace(TokenStream::from_iter(inner), span)))
        } else {
            if attrs.find("disabled").is_some() || attrs.find("on_change").is_some() {
                return Err((
                    span,
                    "`disabled` and `on_change` on `<setting_toggle_row>` require `value={&mut bool}`".into(),
                ));
            }
            let body = self.emit_bool_ui_closure(&el.children, span, "setting_toggle_row")?;
            if let Some((lead, details)) = lead_pair {
                Ok(self.call_segal_fn("setting_toggle_row_with_lead", &[label, lead, details, body], span))
            } else {
                let description = attrs.opt_some("description", span);
                Ok(self.call_segal_fn("setting_toggle_row", &[label, description, body], span))
            }
        }
    }

    fn emit_sidebar(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["label", "width"])?;
        let label = attrs.require("label", span)?;
        let width = attrs.opt_or("width", "::segal_cpui::sidebar_width(__segal_theme)", span);
        let body = self.emit_ui_closure(&el.children, span)?;
        Ok(self.call_segal_fn("sidebar", &[label, width, body], span))
    }

    fn emit_sidebar_group_rule(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["title"])?;
        let title = attrs.require("title", span)?;
        let body = self.emit_ui_closure(&el.children, span)?;
        Ok(self.call_segal_fn("sidebar_group_rule", &[title, body], span))
    }

    fn emit_sidebar_entry(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "sidebar_entry")?;
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["value", "id", "label", "name", "icon", "compact"])?;
        let value = attrs.require("value", span)?;
        let id = attrs.require("id", span)?;
        let label = attrs.require("label", span)?;
        let name = attrs.opt_raw("name").unwrap_or_else(|| label.clone());
        let icon = attrs.opt_or("icon", "None", span);
        let compact = attrs.opt_bool("compact", span);
        let mut entry = Vec::new();
        entry.extend(emit_code("::segal_cpui::SidebarEntry", span));
        let mut fields = Vec::new();
        fields.extend(emit_code("label:", span));
        fields.extend(label);
        fields.extend(emit_code(", name:", span));
        fields.extend(name);
        fields.extend(emit_code(", icon:", span));
        fields.extend(icon);
        fields.extend(emit_code(", compact:", span));
        fields.extend(compact);
        entry.push(brace(TokenStream::from_iter(fields), span));
        Ok(self.call_segal_fn("sidebar_entry", &[value, id, TokenStream::from_iter(entry)], span))
    }

    fn emit_tab_panel(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["label"])?;
        let label = attrs.require("label", span)?;
        let body = self.emit_ui_closure(&el.children, span)?;
        Ok(self.call_segal_fn("tab_panel", &[label, body], span))
    }

    fn emit_dialog(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["key", "title", "size", "close_button", "close_label", "options"])?;
        let key = attrs.require("key", span)?;
        let title = attrs.require("title", span)?;
        let body = self.emit_ui_closure(&el.children, span)?;
        let has_fields =
            attrs.find("size").is_some() || attrs.find("close_button").is_some() || attrs.find("close_label").is_some();
        if let Some(options) = attrs.opt_raw("options") {
            if has_fields {
                return Err((
                    span,
                    "`<dialog>` cannot combine `options` with `size`, `close_button`, or `close_label`".into(),
                ));
            }
            return Ok(self.call_segal_fn("dialog_with", &[key, title, options, body], span));
        }
        if has_fields {
            let size = attrs.opt_or("size", "::segal_cpui::DialogSize::Medium", span);
            let close_button = attrs.opt_bool("close_button", span);
            let close_label = attrs.opt_some("close_label", span);
            let mut opts = Vec::new();
            opts.extend(emit_code("::segal_cpui::DialogOptions", span));
            let mut fields = Vec::new();
            fields.extend(emit_code("size:", span));
            fields.extend(size);
            fields.extend(emit_code(", close_button:", span));
            fields.extend(close_button);
            fields.extend(emit_code(", close_label:", span));
            fields.extend(close_label);
            opts.push(brace(TokenStream::from_iter(fields), span));
            return Ok(self.call_segal_fn("dialog_with", &[key, title, TokenStream::from_iter(opts), body], span));
        }
        Ok(self.call_segal_fn("dialog", &[key, title, body], span))
    }

    fn emit_loading_readout(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "loading_readout")?;
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["message", "reserve_rows"])?;
        let message = attrs.require("message", span)?;
        let reserve_rows = attrs.opt_or("reserve_rows", "0_usize", span);
        Ok(self.call_segal_fn("loading_readout", &[message, reserve_rows], span))
    }

    fn emit_text_link(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "text_link")?;
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["label", "hint", "disabled", "on_click"])?;
        let label = attrs.require("label", span)?;
        let hint = attrs.opt_some("hint", span);
        let call = if attrs.find("disabled").is_some() {
            let disabled = attrs.opt_bool("disabled", span);
            let mut enabled = Vec::new();
            enabled.extend(emit_code("!", span));
            enabled.push(paren(disabled, span));
            self.call_segal_fn_expr("text_link_if", &[label, hint, TokenStream::from_iter(enabled)], span)
        } else {
            self.call_segal_fn_expr("text_link", &[label, hint], span)
        };
        Ok(wrap_response_hooks(call, attrs.opt_raw("on_click"), None, "clicked", span))
    }

    fn emit_named_choice(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "named_choice")?;
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["label", "hint", "value", "options", "disabled", "on_change"])?;
        let label = attrs.require("label", span)?;
        let hint = attrs.opt_some("hint", span);
        let value = attrs.require("value", span)?;
        let options = attrs.require("options", span)?;
        let disabled = attrs.opt_bool("disabled", span);
        let args = comma_join(
            &[TokenStream::from(TokenTree::Ident(self.ui_ident.clone())), label, hint, value, options, disabled],
            span,
        );
        let mut call = Vec::new();
        call.extend(emit_code("::segal_cpui::named_choice", span));
        call.push(paren(args, span));
        Ok(wrap_response_hooks(TokenStream::from_iter(call), attrs.opt_raw("on_change"), None, "changed", span))
    }

    fn emit_working_field(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["work"])?;
        let work = attrs.require("work", span)?;
        let body = self.emit_ui_closure(&el.children, span)?;
        Ok(self.call_segal_fn("working_field", &[work, body], span))
    }

    fn emit_search_field(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "search_field")?;
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["value", "label", "shortcut", "on_change"])?;
        let value = attrs.require("value", span)?;
        let label = attrs.require("label", span)?;
        let shortcut = attrs.opt_some("shortcut", span);
        let call = self.call_segal_fn_expr("search_field", &[value, label, shortcut], span);
        Ok(wrap_response_hooks(call, attrs.opt_raw("on_change"), None, "changed", span))
    }

    fn emit_message_bubble(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "message_bubble")?;
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["speaker", "time", "text", "translations", "local"])?;
        let speaker = attrs.require("speaker", span)?;
        let time = attrs.require("time", span)?;
        let text = attrs.require("text", span)?;
        let translations = attrs.opt_or("translations", "&[]", span);
        let local = attrs.opt_bool("local", span);
        Ok(self.call_segal_fn("message_bubble", &[speaker, time, text, translations, local], span))
    }

    fn emit_property_row(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        let attrs = AttrMap::collect(el, &["label"])?;
        let label = attrs.require("label", el.name.span())?;
        let body = self.emit_ui_closure(&el.children, el.name.span())?;
        Ok(self.call_segal_fn("property_row", &[label, body], el.name.span()))
    }

    fn emit_sidebar_group(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        let attrs = AttrMap::collect(el, &["title", "action"])?;
        let title = attrs.require("title", el.name.span())?;
        let body = self.emit_ui_closure(&el.children, el.name.span())?;
        if let Some(action) = attrs.opt_raw("action") {
            Ok(self.call_segal_fn("sidebar_group_with_action", &[title, action, body], el.name.span()))
        } else {
            Ok(self.call_segal_fn("sidebar_group", &[title, body], el.name.span()))
        }
    }

    fn emit_sidebar_item(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "sidebar_item")?;
        let attrs = AttrMap::collect(el, &["value", "id", "label", "icon"])?;
        let value = attrs.require("value", el.name.span())?;
        let id = attrs.require("id", el.name.span())?;
        let label = attrs.require("label", el.name.span())?;
        let icon = attrs.opt_or("icon", "None", el.name.span());
        Ok(self.call_segal_fn("sidebar_item", &[value, id, label, icon], el.name.span()))
    }

    fn emit_badge(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "badge")?;
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["label", "style", "remove", "on_remove"])?;
        let label = attrs.require("label", span)?;
        let style = attrs.opt_or("style", "::segal_cpui::BadgeStyle::Neutral", span);
        let remove = attrs.opt_some("remove", span);
        let args = [label, style, remove];
        if let Some(action) = attrs.opt_raw("on_remove") {
            attrs.require("remove", span)?;
            let mut out = Vec::new();
            out.extend(emit_code("if", span));
            out.extend(self.call_segal_fn_expr("badge", &args, span));
            out.push(brace(action, span));
            Ok(TokenStream::from_iter(out))
        } else {
            Ok(self.call_segal_fn("badge", &args, span))
        }
    }

    fn emit_status_badge(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "status_badge")?;
        let attrs = AttrMap::collect(el, &["tone", "label"])?;
        let tone = attrs.require("tone", el.name.span())?;
        let label = attrs.require("label", el.name.span())?;
        Ok(self.call_segal_fn("status_badge", &[tone, label], el.name.span()))
    }

    fn emit_status_readout(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "status_readout")?;
        let attrs = AttrMap::collect(el, &["tone", "message"])?;
        let tone = attrs.require("tone", el.name.span())?;
        let message = attrs.require("message", el.name.span())?;
        Ok(self.call_segal_fn("status_readout", &[tone, message], el.name.span()))
    }

    fn emit_status_alert(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "status_alert")?;
        let attrs = AttrMap::collect(el, &["tone", "title", "message"])?;
        let tone = attrs.require("tone", el.name.span())?;
        let title = attrs.require("title", el.name.span())?;
        let message = attrs.require("message", el.name.span())?;
        Ok(self.call_segal_fn("status_alert", &[tone, title, message], el.name.span()))
    }

    fn emit_kbd(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "kbd")?;
        let attrs = AttrMap::collect(el, &["keys"])?;
        let keys = attrs.require("keys", el.name.span())?;
        Ok(self.call_segal_fn("kbd", &[keys], el.name.span()))
    }

    fn emit_skeleton(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "skeleton")?;
        let attrs = AttrMap::collect(el, &["label", "shape"])?;
        let label = attrs.require("label", el.name.span())?;
        let shape = attrs.require("shape", el.name.span())?;
        Ok(self.call_segal_fn("skeleton", &[label, shape], el.name.span()))
    }

    fn emit_spinner(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "spinner")?;
        let attrs = AttrMap::collect(el, &["label", "size", "pattern", "color"])?;
        let label = attrs.require("label", el.name.span())?;
        let size = attrs.require("size", el.name.span())?;
        if let Some(color) = attrs.opt_raw("color") {
            let pattern = attrs
                .opt_raw("pattern")
                .unwrap_or_else(|| emit_code("::segal_cpui::SpinnerPattern::Spokes", el.name.span()));
            return Ok(self.call_segal_fn("spinner_with_color", &[label, size, pattern, color], el.name.span()));
        }
        if let Some(pattern) = attrs.opt_raw("pattern") {
            return Ok(self.call_segal_fn("spinner_with_pattern", &[label, size, pattern], el.name.span()));
        }
        Ok(self.call_segal_fn("spinner", &[label, size], el.name.span()))
    }

    fn emit_avatar(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "avatar")?;
        let attrs = AttrMap::collect(el, &["name", "image", "size"])?;
        let name = attrs.require("name", el.name.span())?;
        let image = attrs.opt_or("image", "None", el.name.span());
        let size = attrs.require("size", el.name.span())?;
        Ok(self.call_segal_fn("avatar", &[name, image, size], el.name.span()))
    }

    fn emit_progress(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "progress")?;
        let attrs = AttrMap::collect(el, &["tone", "label", "value"])?;
        let tone = attrs.require("tone", el.name.span())?;
        let label = attrs.require("label", el.name.span())?;
        let value = attrs.opt_or("value", "None", el.name.span());
        Ok(self.call_segal_fn("progress", &[tone, label, value], el.name.span()))
    }

    fn emit_slider(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "slider")?;
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["label", "value", "range", "step", "disabled", "on_change"])?;
        let label = attrs.require("label", span)?;
        let value = attrs.require("value", span)?;
        let range = attrs.require("range", span)?;
        let step = attrs.opt_or("step", "None", span);
        let disabled = attrs.opt_bool("disabled", span);
        let call = self.call_segal_fn_expr("slider", &[label, value, range, step, disabled], span);
        Ok(wrap_response_hooks(call, attrs.opt_raw("on_change"), None, "changed", span))
    }

    fn emit_input(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "input")?;
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["label", "value", "mode", "on_change"])?;
        let label = attrs.require("label", span)?;
        let value = attrs.require("value", span)?;
        let mode = attrs.opt_or("mode", "::segal_cpui::EditMode::Editable", span);
        let call = self.call_segal_fn_expr("input", &[label, value, mode], span);
        Ok(wrap_response_hooks(call, attrs.opt_raw("on_change"), None, "changed", span))
    }

    fn emit_textarea(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "textarea")?;
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["label", "value", "rows", "mode", "on_change"])?;
        let label = attrs.require("label", span)?;
        let value = attrs.require("value", span)?;
        let rows = attrs.require("rows", span)?;
        let mode = attrs.opt_or("mode", "::segal_cpui::EditMode::Editable", span);
        let call = self.call_segal_fn_expr("textarea", &[label, value, rows, mode], span);
        Ok(wrap_response_hooks(call, attrs.opt_raw("on_change"), None, "changed", span))
    }

    fn emit_checkbox(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "checkbox")?;
        let attrs = AttrMap::collect(el, &["label", "value", "mixed", "disabled", "on_change"])?;
        let label = attrs.require("label", el.name.span())?;
        let value = attrs.require("value", el.name.span())?;
        let mixed = attrs.opt_bool("mixed", el.name.span());
        let disabled = attrs.opt_bool("disabled", el.name.span());
        let call = self.call_segal_fn_expr("checkbox", &[label, value, mixed, disabled], el.name.span());
        if let Some(on_change) = attrs.opt_raw("on_change") {
            let mut out = Vec::new();
            out.extend(emit_code("if", el.name.span()));
            out.extend(call);
            out.extend(emit_code(".changed()", el.name.span()));
            out.push(brace(on_change, el.name.span()));
            Ok(TokenStream::from_iter(out))
        } else {
            let mut out = Vec::new();
            out.extend(call);
            out.extend(emit_code(";", el.name.span()));
            Ok(TokenStream::from_iter(out))
        }
    }

    fn emit_switch(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        let span = el.name.span();
        let (call, on_change) = self.build_switch_expr(el)?;
        Ok(wrap_response_hooks(call, on_change, None, "changed", span))
    }

    fn build_switch_expr(&self, el: &ElementNode) -> Result<(TokenStream, Option<TokenStream>), (Span, String)> {
        ensure_no_children(el, "switch")?;
        let span = el.name.span();
        let attrs = AttrMap::collect(
            el,
            &["value", "label", "options", "disabled", "name", "description", "at_row_end", "on_change"],
        )?;
        let value = attrs.require("value", span)?;
        let label = attrs.opt_or("label", "\"\"", span);
        let has_field_attr = attrs.find("disabled").is_some()
            || attrs.find("name").is_some()
            || attrs.find("description").is_some()
            || attrs.find("at_row_end").is_some();
        let options = match (attrs.find("options"), has_field_attr) {
            (Some(_), true) => {
                return Err((
                    span,
                    "`<switch>` cannot combine `options` with `disabled`, `name`, `description`, or `at_row_end`"
                        .into(),
                ));
            }
            (Some(opt), false) => expect_expr_attr(opt)?,
            (None, true) => {
                let mut opts = Vec::new();
                opts.extend(emit_code("::segal_cpui::SwitchOptions", span));
                let mut fields = Vec::new();
                fields.extend(emit_code("disabled:", span));
                fields.extend(attrs.opt_bool("disabled", span));
                fields.extend(emit_code(", name:", span));
                fields.extend(attrs.opt_some("name", span));
                fields.extend(emit_code(", description:", span));
                fields.extend(attrs.opt_some("description", span));
                fields.extend(emit_code(", at_row_end:", span));
                fields.extend(attrs.opt_bool("at_row_end", span));
                fields.extend(emit_code(", ..::segal_cpui::SwitchOptions::default()", span));
                opts.push(brace(TokenStream::from_iter(fields), span));
                TokenStream::from_iter(opts)
            }
            (None, false) => emit_code("::segal_cpui::SwitchOptions::default()", span),
        };
        let call = self.call_segal_fn_expr("scaled_switch", &[value, label, options], span);
        Ok((call, attrs.opt_raw("on_change")))
    }

    fn emit_radio_group(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "radio_group")?;
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["label", "value", "choices", "layout", "on_change"])?;
        let label = attrs.require("label", span)?;
        let value = attrs.require("value", span)?;
        let choices = attrs.require("choices", span)?;
        let layout = attrs.opt_or("layout", "::segal_cpui::RadioLayout::Horizontal", span);
        let call = self.call_segal_fn_expr("radio_group", &[label, value, choices, layout], span);
        if let Some(on_change) = attrs.opt_raw("on_change") {
            let mut out = Vec::new();
            out.extend(emit_code("if", span));
            out.extend(call);
            out.push(brace(on_change, span));
            Ok(TokenStream::from_iter(out))
        } else {
            let mut out = Vec::new();
            out.extend(call);
            out.extend(emit_code(";", span));
            Ok(TokenStream::from_iter(out))
        }
    }

    fn emit_toggle(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["label", "value", "options", "on_change", "on_response"])?;
        ensure_no_children(el, "toggle")?;
        let label = attrs.require("label", span)?;
        let value = attrs.require("value", span)?;
        let options = attrs.opt_or("options", "::segal_cpui::ToggleOptions::default()", span);
        let call = self.call_segal_fn_expr("toggle", &[label, value, options], span);
        Ok(wrap_response_hooks(call, attrs.opt_raw("on_change"), attrs.opt_raw("on_response"), "changed", span))
    }

    fn emit_select(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["label", "value", "options", "unavailable", "on_change", "on_response"])?;
        ensure_no_children(el, "select")?;
        let label = attrs.require("label", span)?;
        let value = attrs.require("value", span)?;
        let options = attrs.require("options", span)?;
        let unavailable = attrs.opt_or("unavailable", "&[]", span);
        let call = self.call_segal_fn_expr("select", &[label, value, options, unavailable], span);
        Ok(wrap_response_hooks(call, attrs.opt_raw("on_change"), attrs.opt_raw("on_response"), "changed", span))
    }

    fn emit_segmented(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["label", "value", "items", "compact", "on_change"])?;
        ensure_no_children(el, "segmented")?;
        let label = attrs.require("label", span)?;
        let value = attrs.require("value", span)?;
        let items = attrs.require("items", span)?;
        let compact = attrs.opt_or("compact", "false", span);
        let call = self.call_segal_fn_expr("segmented", &[label, value, items, compact], span);
        let mut out = Vec::new();
        if let Some(change) = attrs.opt_raw("on_change") {
            out.extend(emit_code("if", span));
            out.extend(call);
            out.push(brace(change, span));
        } else {
            out.extend(call);
            out.extend(emit_code(";", span));
        }
        Ok(TokenStream::from_iter(out))
    }

    fn emit_field(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["label", "required", "hint", "error", "show_hint_on_error"])?;
        let label = attrs.require("label", span)?;
        let mut fields = TokenStream::new();
        for name in ["required", "show_hint_on_error", "hint", "error"] {
            let value = match name {
                "hint" | "error" => attrs.opt_some(name, span),
                _ => attrs.opt_bool(name, span),
            };
            // Preserve shorthand for attributes such as error={error}.
            if value.to_string() != name {
                fields.extend(emit_code(&format!("{name}:"), span));
            }
            fields.extend(value);
            fields.extend(emit_code(",", span));
        }
        let mut options = emit_code("::segal_cpui::FieldOptions", span);
        options.extend([brace(fields, span)]);
        let body = self.emit_ui_closure(&el.children, span)?;
        Ok(self.call_segal_fn("field", &[label, options, body], span))
    }

    fn emit_empty(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["kind", "title", "hint"])?;
        let kind = attrs.opt_or("kind", "::segal_cpui::EmptyKind::default()", span);
        let title = attrs.require("title", span)?;
        let hint = attrs.require("hint", span)?;
        let body = self.emit_ui_closure(&el.children, span)?;
        Ok(self.call_segal_fn("empty", &[kind, title, hint, body], span))
    }

    fn emit_popover(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["trigger", "width"])?;
        let trigger = attrs.require("trigger", span)?;
        let width = attrs.opt_or("width", "None", span);
        let body = self.emit_ui_closure(&el.children, span)?;
        Ok(self.call_segal_fn("popover", &[trigger, width, body], span))
    }

    fn emit_menu(&self, el: &ElementNode, tag: &str, anchor: &str) -> Result<TokenStream, (Span, String)> {
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &[anchor])?;
        let target = attrs.require(anchor, span)?;
        let body = self.emit_ui_closure(&el.children, span)?;
        Ok(self.call_segal_fn(tag, &[target, body], span))
    }

    fn emit_sheet(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["key", "title", "edge", "width"])?;
        let key = attrs.require("key", span)?;
        let title = attrs.require("title", span)?;
        let edge = attrs.require("edge", span)?;
        let width = attrs.require("width", span)?;
        let body = self.emit_ui_closure(&el.children, span)?;
        Ok(self.call_segal_fn("sheet", &[key, title, edge, width, body], span))
    }

    fn emit_combobox(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "combobox")?;
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["label", "placeholder", "value", "options", "on_change"])?;
        let label = attrs.require("label", span)?;
        let placeholder = attrs.require("placeholder", span)?;
        let value = attrs.require("value", span)?;
        let options = attrs.require("options", span)?;
        let call = self.call_segal_fn_expr("combobox", &[label, placeholder, value, options], span);
        Ok(wrap_response_hooks(call, attrs.opt_raw("on_change"), None, "changed", span))
    }

    fn emit_tabs(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "tabs")?;
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["label", "value", "items", "on_change", "on_response"])?;
        let label = attrs.require("label", span)?;
        let value = attrs.require("value", span)?;
        let items = attrs.require("items", span)?;
        let call = self.call_segal_fn_expr("tabs", &[label, value, items], span);
        Ok(wrap_response_hooks(call, attrs.opt_raw("on_change"), attrs.opt_raw("on_response"), "changed", span))
    }

    fn emit_fold(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        let attrs = AttrMap::collect(el, &["title", "hint", "open"])?;
        let title = attrs.require("title", el.name.span())?;
        let open = attrs.require("open", el.name.span())?;
        let body = self.emit_ui_closure(&el.children, el.name.span())?;
        if let Some(hint) = attrs.opt_raw("hint") {
            let hint_opt = wrap_option_if_literal(hint, el.name.span());
            Ok(self.call_segal_fn("fold_with_hint", &[title, hint_opt, open, body], el.name.span()))
        } else {
            Ok(self.call_segal_fn("fold", &[title, open, body], el.name.span()))
        }
    }

    fn emit_danger_button(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "danger_button")?;
        let attrs = AttrMap::collect(el, &["label", "options", "on_click"])?;
        let label = attrs.require("label", el.name.span())?;
        let options = attrs.opt_or("options", "::segal_cpui::DangerButton::default()", el.name.span());
        let call = self.call_segal_fn_expr("danger_button", &[label, options], el.name.span());
        if let Some(on_click) = attrs.opt_raw("on_click") {
            let mut out = Vec::new();
            out.extend(emit_code("if", el.name.span()));
            out.extend(call);
            out.extend(emit_code(".clicked()", el.name.span()));
            out.push(brace(on_click, el.name.span()));
            Ok(TokenStream::from_iter(out))
        } else {
            let mut out = Vec::new();
            out.extend(call);
            out.extend(emit_code(";", el.name.span()));
            Ok(TokenStream::from_iter(out))
        }
    }

    fn emit_round_action(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "round_action")?;
        let attrs = AttrMap::collect(el, &["icon", "label", "disabled", "on_click"])?;
        let icon = attrs.require("icon", el.name.span())?;
        let label = attrs.require("label", el.name.span())?;
        let disabled = attrs.opt_bool("disabled", el.name.span());
        let span = el.name.span();
        let args =
            comma_join(&[TokenStream::from(TokenTree::Ident(self.ui_ident.clone())), icon, label, disabled], span);
        let mut call = Vec::new();
        call.extend(emit_code("::segal_cpui::round_action", span));
        call.push(paren(args, span));
        if let Some(on_click) = attrs.opt_raw("on_click") {
            let mut out = Vec::new();
            out.extend(emit_code("if", span));
            out.extend(call);
            out.extend(emit_code(".clicked()", span));
            out.push(brace(on_click, span));
            Ok(TokenStream::from_iter(out))
        } else {
            call.extend(emit_code(";", span));
            Ok(TokenStream::from_iter(call))
        }
    }

    fn emit_step_meter(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "step_meter")?;
        let attrs = AttrMap::collect(el, &["label", "done", "total"])?;
        let label = attrs.require("label", el.name.span())?;
        let done = attrs.require("done", el.name.span())?;
        let total = attrs.require("total", el.name.span())?;
        Ok(self.call_segal_fn("step_meter", &[label, done, total], el.name.span()))
    }

    fn emit_empty_search(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "empty_search")?;
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["title", "hint", "action", "on_click"])?;
        let title = attrs.require("title", span)?;
        let hint = attrs.require("hint", span)?;
        let action = attrs.require("action", span)?;
        let call = self.call_segal_fn_expr("empty_search", &[title, hint, action], span);
        Ok(wrap_response_hooks(call, attrs.opt_raw("on_click"), None, "clicked", span))
    }

    fn emit_message_scroller(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        let attrs = AttrMap::collect(el, &["id", "labels"])?;
        let id = attrs.require("id", el.name.span())?;
        let labels = attrs.require("labels", el.name.span())?;
        let body = self.emit_ui_closure(&el.children, el.name.span())?;
        Ok(self.call_segal_fn("message_scroller", &[id, labels, body], el.name.span()))
    }

    fn emit_graph_canvas(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["label", "wires", "content", "view"])?;
        let label = attrs.require("label", span)?;
        let view = attrs.require("view", span)?;
        let body = self.emit_ui_closure(&el.children, span)?;
        let mut out = Vec::new();
        out.extend(emit_code("::segal_cpui::GraphCanvas::new", span));
        out.push(paren(label, span));
        if let Some(wires) = attrs.opt_raw("wires") {
            out.extend(method_call("wires", wires, span));
        }
        if let Some(content) = attrs.opt_raw("content") {
            out.extend(method_call("content", content, span));
        }
        let show_args = comma_join(
            &[TokenStream::from(TokenTree::Ident(self.ui_ident.clone())), emit_code("__segal_theme", span), view, body],
            span,
        );
        out.extend(method_call("show", show_args, span));
        out.extend(emit_code(";", span));
        Ok(TokenStream::from_iter(out))
    }

    fn emit_detail_panel(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["panel", "width"])?;
        let panel = attrs.require("panel", span)?;
        let width = attrs.require("width", span)?;
        let body = self.emit_ui_closure(&el.children, span)?;
        let show_args = comma_join(
            &[
                TokenStream::from(TokenTree::Ident(self.ui_ident.clone())),
                emit_code("__segal_theme", span),
                width,
                body,
            ],
            span,
        );
        let mut out = Vec::new();
        out.push(paren(panel, span));
        out.extend(method_call("show", show_args, span));
        out.extend(emit_code(";", span));
        Ok(TokenStream::from_iter(out))
    }

    // Forward named arguments in the same order as the public Rust function.
    fn emit_control(&self, el: &ElementNode, params: &[&str]) -> Result<TokenStream, (Span, String)> {
        let tag = el.name.to_string();
        let span = el.name.span();
        let container =
            matches!(tag.as_str(), "setting_surface" | "status_banner" | "window_frame" | "card_setting_row");
        if !container {
            ensure_no_children(el, &tag)?;
        }
        let mut allowed = params.to_vec();
        allowed.push("on_response");
        let attrs = AttrMap::collect(el, &allowed)?;
        let mut args = params.iter().map(|name| attrs.require(name, span)).collect::<Result<Vec<_>, _>>()?;
        if container {
            args.push(self.emit_ui_closure(&el.children, span)?);
        }
        let path = match tag.as_str() {
            "setting_surface" => "setting_surface::setting_surface".to_owned(),
            "compact_notification_button" | "list_header" | "list_input" => format!("compact_controls::{tag}"),
            "compact_toast" => "widgets::compact_toast".to_owned(),
            "identifier_label_with_focus" => "compact_text::identifier_label_with_focus".to_owned(),
            name if name.starts_with("card_") => format!("node_card::{tag}"),
            _ => tag.clone(),
        };
        let ui = TokenStream::from(TokenTree::Ident(self.ui_ident.clone()));
        let call = match tag.as_str() {
            "point_menu" | "command_list" | "item_list" | "status_card" | "tool_strip" | "node_card" => {
                let state = args.remove(0);
                args.insert(0, emit_code("__segal_theme", span));
                args.insert(0, ui);
                let mut call = TokenStream::from(paren(state, span));
                call.extend(method_call("show", comma_join(&args, span), span));
                call
            }
            "identifier_label_with_focus"
            | "primary_action"
            | "named_primary"
            | "toast"
            | "compact_toast"
            | "list_input"
            | "card_settings_foot"
            | "card_stepper" => {
                args.insert(0, ui);
                let mut call = emit_code(&format!("::segal_cpui::{path}"), span);
                call.extend([paren(comma_join(&args, span), span)]);
                call
            }
            _ => self.call_segal_fn_expr(&path, &args, span),
        };
        Ok(wrap_response_hooks(call, None, attrs.opt_raw("on_response"), "clicked", span))
    }

    fn emit_tooltip(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["target", "text", "side", "align", "delay", "focus_trigger"])?;
        let target = attrs.require("target", span)?;
        let text = attrs.require("text", span)?;
        let mut call = self.call_segal_fn_expr("tooltip", &[target, text], span);
        for name in ["side", "align", "delay", "focus_trigger"] {
            if let Some(value) = attrs.opt_raw(name) {
                call.extend(method_call(name, value, span));
            }
        }
        if !el.children.is_empty() {
            call.extend(method_call("children", self.emit_ui_closure(&el.children, span)?, span));
        }
        call.extend(emit_code(";", span));
        Ok(call)
    }

    fn emit_identifier_label(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "identifier_label")?;
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["key", "text", "font", "color"])?;
        let key = attrs.require("key", span)?;
        let text = attrs.require("text", span)?;
        let font = attrs.require("font", span)?;
        let color = attrs.opt_or("color", "__segal_theme.palette.text", span);
        let args =
            comma_join(&[TokenStream::from(TokenTree::Ident(self.ui_ident.clone())), key, text, font, color], span);
        let mut out = Vec::new();
        out.extend(emit_code("::segal_cpui::identifier_label", span));
        out.push(paren(args, span));
        out.extend(emit_code(";", span));
        Ok(TokenStream::from_iter(out))
    }

    fn emit_percent_slider(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "percent_slider")?;
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["label", "value", "range", "on_change"])?;
        let label = attrs.require("label", span)?;
        let value = attrs.require("value", span)?;
        let range = attrs.require("range", span)?;
        let call = self.call_segal_fn_expr("percent_slider", &[label, value, range], span);
        Ok(wrap_response_hooks(call, attrs.opt_raw("on_change"), None, "changed", span))
    }

    fn emit_number_field(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "number_field")?;
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["label", "value", "range", "step", "decimals", "on_change"])?;
        let label = attrs.require("label", span)?;
        let value = attrs.require("value", span)?;
        let range = attrs.require("range", span)?;
        let step = attrs.require("step", span)?;
        let decimals = attrs.opt_or("decimals", "0_usize", span);
        let mut fields = Vec::new();
        fields.extend(emit_code("label:", span));
        fields.extend(label);
        fields.extend(emit_code(", range:", span));
        fields.extend(range);
        fields.extend(emit_code(", step:", span));
        fields.extend(step);
        fields.extend(emit_code(", decimals:", span));
        fields.extend(decimals);
        let mut call = Vec::new();
        call.extend(emit_code("::segal_cpui::NumberField", span));
        call.push(brace(TokenStream::from_iter(fields), span));
        let show_args = comma_join(
            &[TokenStream::from(TokenTree::Ident(self.ui_ident.clone())), emit_code("__segal_theme", span), value],
            span,
        );
        call.extend(method_call("show", show_args, span));
        Ok(wrap_response_hooks(TokenStream::from_iter(call), attrs.opt_raw("on_change"), None, "changed", span))
    }

    fn emit_settings_command(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "settings_command")?;
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["prompt", "pages", "on_select"])?;
        let prompt = attrs.require("prompt", span)?;
        let pages = attrs.require("pages", span)?;
        let call = self.call_segal_fn_expr("settings_command", &[prompt, pages], span);
        if let Some(handler) = attrs.opt_raw("on_select") {
            let mut body = Vec::new();
            body.extend(emit_code("let mut __segal_handler =", span));
            body.extend(handler);
            body.extend(emit_code("; __segal_handler(__segal_selected);", span));
            let mut out = Vec::new();
            out.extend(emit_code("if let Some(__segal_selected) =", span));
            out.extend(call);
            out.push(brace(TokenStream::from_iter(body), span));
            Ok(TokenStream::from_iter(out))
        } else {
            let mut out = Vec::new();
            out.extend(call);
            out.extend(emit_code(";", span));
            Ok(TokenStream::from_iter(out))
        }
    }

    fn emit_notification_button(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "notification_button")?;
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["label", "unread", "open", "disabled", "on_click"])?;
        let label = attrs.require("label", span)?;
        let unread = attrs.opt_bool("unread", span);
        let open = attrs.opt_bool("open", span);
        let disabled = attrs.opt_bool("disabled", span);
        let call = self.call_segal_fn_expr("notification_button", &[label, unread, open, disabled], span);
        Ok(wrap_response_hooks(call, attrs.opt_raw("on_click"), None, "clicked", span))
    }

    fn emit_theme_preview_card(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "theme_preview_card")?;
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["name", "palette", "selected", "disabled", "description", "on_activate"])?;
        let name = attrs.require("name", span)?;
        let palette = attrs.require("palette", span)?;
        let selected = attrs.opt_bool("selected", span);
        let disabled = attrs.opt_bool("disabled", span);
        let description = attrs.opt_some("description", span);
        let mut fields = Vec::new();
        fields.extend(emit_code("name:", span));
        fields.extend(name);
        fields.extend(emit_code(", palette:", span));
        fields.extend(palette);
        fields.extend(emit_code(", selected:", span));
        fields.extend(selected);
        fields.extend(emit_code(", disabled:", span));
        fields.extend(disabled);
        fields.extend(emit_code(", description:", span));
        fields.extend(description);
        let mut spec = Vec::new();
        spec.extend(emit_code("::segal_cpui::ThemePreviewCard", span));
        spec.push(brace(TokenStream::from_iter(fields), span));
        let call = self.call_segal_fn_expr("theme_preview_card", &[TokenStream::from_iter(spec)], span);
        if let Some(on_activate) = attrs.opt_raw("on_activate") {
            let mut out = Vec::new();
            out.extend(emit_code("if", span));
            out.extend(call);
            out.extend(emit_code(".activated", span));
            out.push(brace(on_activate, span));
            Ok(TokenStream::from_iter(out))
        } else {
            let mut out = Vec::new();
            out.extend(call);
            out.extend(emit_code(";", span));
            Ok(TokenStream::from_iter(out))
        }
    }

    fn emit_waterfall(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "waterfall")?;
        let span = el.name.span();
        let attrs = AttrMap::collect(el, &["label", "lanes", "least", "format"])?;
        let label = attrs.require("label", span)?;
        let lanes = attrs.require("lanes", span)?;
        let least = attrs.require("least", span)?;
        let format = attrs.require("format", span)?;
        let mut fields = Vec::new();
        fields.extend(emit_code("label:", span));
        fields.extend(label);
        fields.extend(emit_code(", lanes:", span));
        fields.extend(lanes);
        fields.extend(emit_code(", least:", span));
        fields.extend(least);
        fields.extend(emit_code(", format:", span));
        fields.extend(format);
        let mut out = Vec::new();
        out.extend(emit_code("::segal_cpui::Waterfall", span));
        out.push(brace(TokenStream::from_iter(fields), span));
        let show_args = comma_join(
            &[TokenStream::from(TokenTree::Ident(self.ui_ident.clone())), emit_code("__segal_theme", span)],
            span,
        );
        out.extend(method_call("show", show_args, span));
        out.extend(emit_code(";", span));
        Ok(TokenStream::from_iter(out))
    }

    fn call_segal_fn(&self, func: &str, args: &[TokenStream], span: Span) -> TokenStream {
        let mut out = Vec::new();
        out.extend(self.call_segal_fn_expr(func, args, span));
        out.extend(emit_code(";", span));
        TokenStream::from_iter(out)
    }

    fn call_segal_fn_expr(&self, func: &str, args: &[TokenStream], span: Span) -> TokenStream {
        let mut all_args = Vec::with_capacity(args.len() + 2);
        all_args.push(TokenStream::from(TokenTree::Ident(self.ui_ident.clone())));
        all_args.push(emit_code("__segal_theme", span));
        all_args.extend(args.iter().cloned());
        let mut out = Vec::new();
        out.extend(emit_code(&format!("::segal_cpui::{func}"), span));
        out.push(paren(comma_join(&all_args, span), span));
        TokenStream::from_iter(out)
    }

    fn emit_ui_closure(&self, children: &[Node], span: Span) -> Result<TokenStream, (Span, String)> {
        let out = vec![
            TokenTree::Punct(Punct::new('|', Spacing::Alone)),
            TokenTree::Ident(self.ui_ident.clone()),
            TokenTree::Punct(Punct::new('|', Spacing::Alone)),
            brace(self.emit_nodes(children)?, span),
        ];
        Ok(TokenStream::from_iter(out))
    }

    fn emit_bool_ui_closure(&self, children: &[Node], span: Span, tag: &str) -> Result<TokenStream, (Span, String)> {
        let body = match children {
            [Node::RustBlock(group)] => group.stream(),
            [Node::Element(child)] if child.name.to_string() == "switch" => {
                let (call, on_change) = self.build_switch_expr(child)?;
                let mut inner = Vec::new();
                inner.extend(emit_code("let __segal_resp =", span));
                inner.extend(call);
                inner.extend(emit_code(";", span));
                if let Some(body) = on_change {
                    inner.extend(emit_code("if __segal_resp.changed()", span));
                    inner.push(brace(body, span));
                }
                inner.extend(emit_code("__segal_resp.focused()", span));
                TokenStream::from_iter(inner)
            }
            _ => {
                let choices = if tag == "setting_toggle_row" {
                    "a `value={&mut bool}` attribute, a single `<switch />` child, or"
                } else {
                    "a single `<switch />` child or"
                };
                return Err((
                    span,
                    format!(
                        "`<{tag}>` expects {choices} a single `{{ expr }}` block returning whether the control is focused"
                    ),
                ));
            }
        };
        let out = vec![
            TokenTree::Punct(Punct::new('|', Spacing::Alone)),
            TokenTree::Ident(self.ui_ident.clone()),
            TokenTree::Punct(Punct::new('|', Spacing::Alone)),
            brace(body, span),
        ];
        Ok(TokenStream::from_iter(out))
    }

    fn wrap_with_key(&self, key: Option<TokenStream>, inner: TokenStream, span: Span) -> TokenStream {
        let Some(key_ts) = key else { return inner };
        let closure = vec![
            TokenTree::Punct(Punct::new('|', Spacing::Alone)),
            TokenTree::Ident(self.ui_ident.clone()),
            TokenTree::Punct(Punct::new('|', Spacing::Alone)),
            brace(inner, span),
        ];
        let args = comma_join(&[key_ts, TokenStream::from_iter(closure)], span);
        let mut out = Vec::new();
        out.push(TokenTree::Ident(self.ui_ident.clone()));
        out.extend(method_call("key", args, span));
        out.extend(emit_code(";", span));
        TokenStream::from_iter(out)
    }
}

struct AttrMap<'a> {
    entries: Vec<(String, &'a Attr)>,
}

impl<'a> AttrMap<'a> {
    fn collect(el: &'a ElementNode, allowed: &[&str]) -> Result<Self, (Span, String)> {
        let mut entries = Vec::new();
        let tag = el.name.to_string();
        for attr in &el.attrs {
            let name = attr.name.to_string();
            if !allowed.contains(&name.as_str()) {
                return Err((attr.name.span(), format!("unknown attribute `{name}` on `<{tag}>`")));
            }
            entries.push((name, attr));
        }
        Ok(Self { entries })
    }

    fn find(&self, key: &str) -> Option<&'a Attr> {
        self.entries.iter().find(|(k, _)| k == key).map(|(_, a)| *a)
    }

    fn require(&self, key: &str, span: Span) -> Result<TokenStream, (Span, String)> {
        let attr = self.find(key).ok_or_else(|| (span, format!("missing required attribute `{key}`")))?;
        expect_expr_attr(attr)
    }

    fn opt_raw(&self, key: &str) -> Option<TokenStream> {
        self.find(key).and_then(|a| expect_expr_attr(a).ok())
    }

    fn opt_or(&self, key: &str, default_code: &str, span: Span) -> TokenStream {
        match self.find(key) {
            Some(attr) => expect_expr_attr(attr).unwrap_or_else(|_| emit_code(default_code, span)),
            None => emit_code(default_code, span),
        }
    }

    fn opt_some(&self, key: &str, span: Span) -> TokenStream {
        match self.find(key) {
            Some(attr) => match &attr.value {
                AttrValue::Lit(lit) => {
                    let mut out = Vec::new();
                    out.extend(emit_code("Some", lit.span()));
                    out.push(paren(TokenStream::from(TokenTree::Literal(lit.clone())), lit.span()));
                    TokenStream::from_iter(out)
                }
                AttrValue::Expr(g) => g.stream(),
                AttrValue::Flag => emit_code("None", attr.name.span()),
            },
            None => emit_code("None", span),
        }
    }

    fn opt_bool(&self, key: &str, span: Span) -> TokenStream {
        match self.find(key) {
            Some(attr) => match &attr.value {
                AttrValue::Flag => emit_code("true", attr.name.span()),
                AttrValue::Expr(g) => g.stream(),
                AttrValue::Lit(lit) => TokenStream::from(TokenTree::Literal(lit.clone())),
            },
            None => emit_code("false", span),
        }
    }
}

fn wrap_response_hooks(
    call: TokenStream,
    on_event: Option<TokenStream>,
    on_response: Option<TokenStream>,
    event_method: &str,
    span: Span,
) -> TokenStream {
    if on_event.is_none() && on_response.is_none() {
        let mut out = Vec::new();
        out.extend(call);
        out.extend(emit_code(";", span));
        return TokenStream::from_iter(out);
    }
    let mut inner = Vec::new();
    inner.extend(emit_code("let __segal_resp =", span));
    inner.extend(call);
    inner.extend(emit_code(";", span));
    if let Some(body) = on_event {
        inner.extend(emit_code(&format!("if __segal_resp.{event_method}()"), span));
        inner.push(brace(body, span));
    }
    if let Some(handler) = on_response {
        inner.extend(emit_code("let mut __segal_handler =", span));
        inner.extend(handler);
        inner.extend(emit_code("; __segal_handler(__segal_resp);", span));
    }
    TokenStream::from(brace(TokenStream::from_iter(inner), span))
}

fn wrap_option_if_literal(ts: TokenStream, span: Span) -> TokenStream {
    let items: Vec<TokenTree> = ts.clone().into_iter().collect();
    if items.len() == 1 && matches!(&items[0], TokenTree::Literal(_)) {
        let mut out = Vec::new();
        out.extend(emit_code("Some", span));
        out.push(paren(ts, span));
        TokenStream::from_iter(out)
    } else {
        ts
    }
}

fn expect_string_attr(attr: &Attr) -> Result<(Span, String), (Span, String)> {
    match &attr.value {
        AttrValue::Lit(lit) => {
            let s = parse_string_literal(&lit.to_string()).map_err(|e| (lit.span(), e))?;
            Ok((lit.span(), s))
        }
        AttrValue::Expr(g) => Err((g.span(), format!("attribute `{}` expects a string literal", attr.name))),
        AttrValue::Flag => Err((attr.name.span(), format!("attribute `{}` requires a string literal", attr.name))),
    }
}

fn expect_expr_attr(attr: &Attr) -> Result<TokenStream, (Span, String)> {
    match &attr.value {
        AttrValue::Lit(lit) => Ok(TokenStream::from(TokenTree::Literal(lit.clone()))),
        AttrValue::Expr(g) => Ok(g.stream()),
        AttrValue::Flag => Err((attr.name.span(), format!("attribute `{}` requires a value", attr.name))),
    }
}

fn parse_when_attr(attr: &Attr) -> Result<(TokenStream, Span, String), (Span, String)> {
    let group = match &attr.value {
        AttrValue::Expr(g) => g,
        _ => return Err((attr.name.span(), "`when` expects `when={(condition, \"classes...\")}`".into())),
    };
    let inner_tokens: Vec<TokenTree> = group.stream().into_iter().collect();
    let tuple_tokens = if inner_tokens.len() == 1
        && let TokenTree::Group(g) = &inner_tokens[0]
        && g.delimiter() == Delimiter::Parenthesis
    {
        g.stream().into_iter().collect::<Vec<_>>()
    } else {
        inner_tokens
    };
    let comma = tuple_tokens
        .iter()
        .position(|t| matches!(t, TokenTree::Punct(p) if p.as_char() == ','))
        .ok_or_else(|| (group.span(), "`when` expects `(condition, \"classes...\")`".into()))?;
    if comma == 0 {
        return Err((group.span(), "missing condition in `when`".into()));
    }
    let cond: TokenStream = tuple_tokens[..comma].iter().cloned().collect();
    let rest = &tuple_tokens[comma + 1..];
    if rest.is_empty() {
        return Err((group.span(), "missing class string literal in `when={(condition, \"...\")}`".into()));
    }
    if rest.len() > 1 && !(rest.len() == 2 && matches!(&rest[1], TokenTree::Punct(p) if p.as_char() == ',')) {
        return Err((rest[1].span(), "unexpected tokens after class string in `when`".into()));
    }
    match &rest[0] {
        TokenTree::Literal(lit) => {
            let classes = parse_string_literal(&lit.to_string()).map_err(|e| (lit.span(), e))?;
            Ok((cond, lit.span(), classes))
        }
        other => Err((other.span(), "expected string literal as second item in `when={(condition, \"...\")}`".into())),
    }
}

fn extract_single_text_child(children: &[Node], span: Span, tag: &str) -> Result<TokenStream, (Span, String)> {
    if children.len() != 1 {
        return Err((span, format!("`<{tag}>` expects exactly one string literal or `{{expr}}` child")));
    }
    match &children[0] {
        Node::LiteralText(lit) => Ok(TokenStream::from(TokenTree::Literal(lit.clone()))),
        Node::RustBlock(g) => Ok(g.stream()),
        _ => Err((span, format!("`<{tag}>` body must be a string literal or `{{expr}}`"))),
    }
}

fn ensure_no_children(el: &ElementNode, tag: &str) -> Result<(), (Span, String)> {
    if el.children.is_empty() {
        Ok(())
    } else {
        Err((el.name.span(), format!("`<{tag}>` does not accept children (use `<{tag} ... />`)")))
    }
}

fn ensure_no_attrs(el: &ElementNode, tag: &str) -> Result<(), (Span, String)> {
    if let Some(attr) = el.attrs.first() {
        Err((attr.name.span(), format!("`<{tag}>` does not accept attributes")))
    } else {
        Ok(())
    }
}

fn method_call(name: &str, args: TokenStream, span: Span) -> TokenStream {
    let mut out = Vec::new();
    out.extend(emit_code(&format!(".{name}"), span));
    out.push(paren(args, span));
    TokenStream::from_iter(out)
}

fn comma_join(items: &[TokenStream], span: Span) -> TokenStream {
    let mut out = Vec::new();
    for (idx, item) in items.iter().enumerate() {
        if idx > 0 {
            let mut comma = Punct::new(',', Spacing::Alone);
            comma.set_span(span);
            out.push(TokenTree::Punct(comma));
        }
        out.extend(item.clone());
    }
    TokenStream::from_iter(out)
}

fn paren(inner: TokenStream, span: Span) -> TokenTree {
    let mut g = Group::new(Delimiter::Parenthesis, inner);
    g.set_span(span);
    TokenTree::Group(g)
}

fn brace(inner: TokenStream, span: Span) -> TokenTree {
    let mut g = Group::new(Delimiter::Brace, inner);
    g.set_span(span);
    TokenTree::Group(g)
}

fn emit_code(code: &str, span: Span) -> TokenStream {
    let ts: TokenStream = code.parse().unwrap_or_else(|err| panic!("internal macro codegen error on `{code}`: {err}"));
    set_span_recursive(ts, span)
}

fn set_span_recursive(stream: TokenStream, span: Span) -> TokenStream {
    stream
        .into_iter()
        .map(|tt| match tt {
            TokenTree::Group(g) => {
                let mut new_g = Group::new(g.delimiter(), set_span_recursive(g.stream(), span));
                new_g.set_span(span);
                TokenTree::Group(new_g)
            }
            mut other => {
                other.set_span(span);
                other
            }
        })
        .collect()
}

fn emit_warnings(warnings: &[String], span: Span) -> TokenStream {
    let mut out = Vec::new();
    for msg in warnings {
        let mut note_lit = Literal::string(msg);
        note_lit.set_span(span);

        let mut note_args = Vec::new();
        note_args.extend(emit_code("note =", span));
        note_args.push(TokenTree::Literal(note_lit));

        let mut deprecated_attr = Vec::new();
        deprecated_attr.extend(emit_code("deprecated", span));
        deprecated_attr.push(paren(TokenStream::from_iter(note_args), span));

        let mut attr_group = Group::new(Delimiter::Bracket, TokenStream::from_iter(deprecated_attr));
        attr_group.set_span(span);

        let mut block_body = Vec::new();
        block_body.extend(emit_code("#", span));
        block_body.push(TokenTree::Group(attr_group));
        block_body.extend(emit_code("const fn raw_scale_utility() {} raw_scale_utility();", span));

        out.extend(emit_code("const", span));
        out.push(brace(TokenStream::from_iter(block_body), span));
        out.extend(emit_code(";", span));
    }
    TokenStream::from_iter(out)
}

fn compile_error(span: Span, msg: &str) -> TokenStream {
    let mut out = Vec::new();
    out.extend(emit_code("::core::compile_error!", span));
    let mut lit = Literal::string(msg);
    lit.set_span(span);
    out.push(paren(TokenStream::from(TokenTree::Literal(lit)), span));
    out.extend(emit_code(";", span));
    TokenStream::from_iter(out)
}
