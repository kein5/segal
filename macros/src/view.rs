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
    let chain = compile_classes(&class_str, Target::Style, "__segal_theme").map_err(|e| (lit_span, e))?;
    let mut body = Vec::new();
    body.extend(emit_theme_binding(theme_tokens, Span::call_site()));
    body.extend(emit_code("::cpui::Style::column()", Span::call_site()));
    body.extend(emit_code(&chain, lit_span));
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
        out.extend(emit_code(": &mut ::cpui::Ui<'_> = ", Span::call_site()));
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
            attrs.push(Attr { name: attr_name, value });
        };

        let children = if self_closing {
            Vec::new()
        } else {
            let tag_str = name.to_string();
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
            "col" | "box" | "row" | "stack" | "scroll" | "grid" => self.emit_container(el, &tag),
            "text" | "heading" | "title" => self.emit_text(el, &tag),
            "button" => self.emit_button(el),
            "icon" => self.emit_icon(el),
            "spacer" => self.emit_spacer(el),
            "separator" => self.emit_separator(el),
            "section_header" => self.emit_section_header(el),
            "setting_group" => self.emit_setting_group(el),
            "setting_row" => self.emit_setting_row(el),
            "setting_toggle_row" => self.emit_setting_toggle_row(el),
            "property_row" => self.emit_property_row(el),
            "sidebar_group" => self.emit_sidebar_group(el),
            "sidebar_item" => self.emit_sidebar_item(el),
            "status_badge" => self.emit_status_badge(el),
            "status_readout" => self.emit_status_readout(el),
            "status_alert" => self.emit_status_alert(el),
            "kbd" => self.emit_kbd(el),
            "skeleton" => self.emit_skeleton(el),
            "spinner" => self.emit_spinner(el),
            "avatar" => self.emit_avatar(el),
            "progress" => self.emit_progress(el),
            "slider" => self.emit_slider(el),
            "input" => self.emit_input(el),
            "textarea" => self.emit_textarea(el),
            "checkbox" => self.emit_checkbox(el),
            "switch" => self.emit_switch(el),
            "radio_group" => self.emit_radio_group(el),
            "combobox" => self.emit_combobox(el),
            "tabs" => self.emit_tabs(el),
            "fold" => self.emit_fold(el),
            "danger_button" => self.emit_danger_button(el),
            "round_action" => self.emit_round_action(el),
            "step_meter" => self.emit_step_meter(el),
            "empty_search" => self.emit_empty_search(el),
            "message_scroller" => self.emit_message_scroller(el),
            "graph_canvas" => self.emit_graph_canvas(el),
            "detail_panel" => self.emit_detail_panel(el),
            _ => Err((el.name.span(), format!("unknown tag `<{tag}>`"))),
        }
    }

    fn emit_container(&self, el: &ElementNode, tag: &str) -> Result<TokenStream, (Span, String)> {
        let span = el.name.span();
        let mut class_attr: Option<(Span, String)> = None;
        let mut when_attrs: Vec<(Span, TokenStream, Span, String)> = Vec::new();
        let mut extra_methods: Vec<(Span, &'static str, Option<TokenStream>)> = Vec::new();
        let mut key_attr: Option<TokenStream> = None;
        let mut on_response: Option<TokenStream> = None;
        let mut grid_cols: Option<TokenStream> = None;
        let mut grid_min: Option<TokenStream> = None;

        for attr in &el.attrs {
            let aname = attr.name.to_string();
            match aname.as_str() {
                "class" => {
                    let (s, text) = expect_string_attr(attr)?;
                    if let Some((_, existing)) = &mut class_attr {
                        existing.push(' ');
                        existing.push_str(&text);
                    } else {
                        class_attr = Some((s, text));
                    }
                }
                "when" => {
                    let (cond, lit_span, classes) = parse_when_attr(attr)?;
                    when_attrs.push((attr.name.span(), cond, lit_span, classes));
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
            "grid" => match (grid_cols, grid_min) {
                (Some(cols), None) => chain.extend(method_call("grid_cols", cols, span)),
                (None, Some(min)) => chain.extend(method_call("grid", min, span)),
                (Some(_), Some(_)) => return Err((span, "`<grid>` cannot specify both `cols` and `min`".into())),
                (None, None) => return Err((span, "`<grid>` requires either `cols={n}` or `min={px}`".into())),
            },
            _ => unreachable!(),
        }

        if let Some((lit_span, classes)) = class_attr {
            let compiled = compile_classes(&classes, Target::Container, "__segal_theme").map_err(|e| (lit_span, e))?;
            chain.extend(emit_code(&compiled, lit_span));
        }

        for (aspan, method, arg) in extra_methods {
            chain.extend(method_call(method, arg.unwrap_or_default(), aspan));
        }

        for (wspan, cond, lit_span, classes) in when_attrs {
            let compiled = compile_classes(&classes, Target::Container, "__segal_theme").map_err(|e| (lit_span, e))?;
            let mut closure = emit_code("|__c| __c", wspan);
            closure.extend(emit_code(&compiled, lit_span));
            let args = comma_join(&[cond, closure], wspan);
            chain.extend(method_call("when", args, wspan));
        }

        let child_closure = self.emit_ui_closure(&el.children, span)?;
        if let Some(handler) = on_response {
            let mut inner = Vec::new();
            inner.extend(emit_code("let (_, __segal_resp) =", span));
            inner.extend(chain);
            inner.extend(method_call("children_with_response", child_closure, span));
            inner.extend(emit_code(";", span));
            inner.push(paren(handler, span));
            inner.push(paren(emit_code("__segal_resp", span), span));
            inner.extend(emit_code(";", span));
            let block = TokenStream::from(brace(TokenStream::from_iter(inner), span));
            Ok(self.wrap_with_key(key_attr, block, span))
        } else {
            chain.extend(method_call("children", child_closure, span));
            chain.extend(emit_code(";", span));
            Ok(self.wrap_with_key(key_attr, TokenStream::from_iter(chain), span))
        }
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
        out.push(TokenTree::Ident(self.ui_ident.clone()));
        out.extend(method_call(tag, content, span));
        if let Some((lit_span, classes)) = class_attr {
            let compiled = compile_classes(&classes, Target::Text, "__segal_theme").map_err(|e| (lit_span, e))?;
            out.extend(emit_code(&compiled, lit_span));
        }
        if let Some(role) = aria_role {
            out.extend(method_call("aria_role", role, span));
        }
        if let Some(label) = aria_label {
            out.extend(method_call("aria_label", label, span));
        }
        out.extend(emit_code(";", span));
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
        if let Some((lit_span, classes)) = class_attr {
            let compiled = compile_classes(&classes, Target::Button, "__segal_theme").map_err(|e| (lit_span, e))?;
            expr.extend(emit_code(&compiled, lit_span));
        }

        if let Some(click_body) = on_click {
            let mut out = Vec::new();
            out.extend(emit_code("if", span));
            out.extend(expr);
            out.extend(emit_code(".clicked()", span));
            out.push(brace(click_body, span));
            Ok(TokenStream::from_iter(out))
        } else {
            expr.extend(emit_code(";", span));
            Ok(TokenStream::from_iter(expr))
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
        out.push(TokenTree::Ident(self.ui_ident.clone()));
        out.extend(method_call("icon", name, span));
        if let Some((lit_span, classes)) = class_attr {
            let compiled = compile_classes(&classes, Target::Icon, "__segal_theme").map_err(|e| (lit_span, e))?;
            out.extend(emit_code(&compiled, lit_span));
        }
        out.extend(emit_code(";", span));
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
        ensure_no_children(el, "separator")?;
        ensure_no_attrs(el, "separator")?;
        Ok(self.call_segal_fn("separator", &[], el.name.span()))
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
        let attrs = AttrMap::collect(el, &["label", "description"])?;
        let label = attrs.require("label", el.name.span())?;
        let description = attrs.opt_some("description", el.name.span());
        let body = self.emit_ui_closure(&el.children, el.name.span())?;
        Ok(self.call_segal_fn("setting_row", &[label, description, body], el.name.span()))
    }

    fn emit_setting_toggle_row(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        let attrs = AttrMap::collect(el, &["label", "description"])?;
        let label = attrs.require("label", el.name.span())?;
        let description = attrs.opt_some("description", el.name.span());
        let body = self.emit_ui_closure(&el.children, el.name.span())?;
        Ok(self.call_segal_fn("setting_toggle_row", &[label, description, body], el.name.span()))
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
        let attrs = AttrMap::collect(el, &["label", "size"])?;
        let label = attrs.require("label", el.name.span())?;
        let size = attrs.require("size", el.name.span())?;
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
        let attrs = AttrMap::collect(el, &["label", "value", "range", "step", "disabled"])?;
        let label = attrs.require("label", el.name.span())?;
        let value = attrs.require("value", el.name.span())?;
        let range = attrs.require("range", el.name.span())?;
        let step = attrs.opt_or("step", "None", el.name.span());
        let disabled = attrs.opt_bool("disabled", el.name.span());
        Ok(self.call_segal_fn("slider", &[label, value, range, step, disabled], el.name.span()))
    }

    fn emit_input(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "input")?;
        let attrs = AttrMap::collect(el, &["label", "value", "mode"])?;
        let label = attrs.require("label", el.name.span())?;
        let value = attrs.require("value", el.name.span())?;
        let mode = attrs.opt_or("mode", "::segal_cpui::EditMode::Editable", el.name.span());
        Ok(self.call_segal_fn("input", &[label, value, mode], el.name.span()))
    }

    fn emit_textarea(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "textarea")?;
        let attrs = AttrMap::collect(el, &["label", "value", "rows", "mode"])?;
        let label = attrs.require("label", el.name.span())?;
        let value = attrs.require("value", el.name.span())?;
        let rows = attrs.require("rows", el.name.span())?;
        let mode = attrs.opt_or("mode", "::segal_cpui::EditMode::Editable", el.name.span());
        Ok(self.call_segal_fn("textarea", &[label, value, rows, mode], el.name.span()))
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
        ensure_no_children(el, "switch")?;
        let attrs = AttrMap::collect(el, &["value", "label", "options"])?;
        let value = attrs.require("value", el.name.span())?;
        let label = attrs.opt_or("label", "\"\"", el.name.span());
        let options = attrs.opt_or("options", "::segal_cpui::SwitchOptions::default()", el.name.span());
        Ok(self.call_segal_fn("scaled_switch", &[value, label, options], el.name.span()))
    }

    fn emit_radio_group(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "radio_group")?;
        let attrs = AttrMap::collect(el, &["label", "value", "choices", "layout"])?;
        let label = attrs.require("label", el.name.span())?;
        let value = attrs.require("value", el.name.span())?;
        let choices = attrs.require("choices", el.name.span())?;
        let layout = attrs.opt_or("layout", "::segal_cpui::RadioLayout::Horizontal", el.name.span());
        Ok(self.call_segal_fn("radio_group", &[label, value, choices, layout], el.name.span()))
    }

    fn emit_combobox(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "combobox")?;
        let attrs = AttrMap::collect(el, &["label", "placeholder", "value", "options"])?;
        let label = attrs.require("label", el.name.span())?;
        let placeholder = attrs.require("placeholder", el.name.span())?;
        let value = attrs.require("value", el.name.span())?;
        let options = attrs.require("options", el.name.span())?;
        Ok(self.call_segal_fn("combobox", &[label, placeholder, value, options], el.name.span()))
    }

    fn emit_tabs(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        ensure_no_children(el, "tabs")?;
        let attrs = AttrMap::collect(el, &["label", "value", "items"])?;
        let label = attrs.require("label", el.name.span())?;
        let value = attrs.require("value", el.name.span())?;
        let items = attrs.require("items", el.name.span())?;
        Ok(self.call_segal_fn("tabs", &[label, value, items], el.name.span()))
    }

    fn emit_fold(&self, el: &ElementNode) -> Result<TokenStream, (Span, String)> {
        let attrs = AttrMap::collect(el, &["title", "open"])?;
        let title = attrs.require("title", el.name.span())?;
        let open = attrs.require("open", el.name.span())?;
        let body = self.emit_ui_closure(&el.children, el.name.span())?;
        Ok(self.call_segal_fn("fold", &[title, open, body], el.name.span()))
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
        let attrs = AttrMap::collect(el, &["title", "hint", "action"])?;
        let title = attrs.require("title", el.name.span())?;
        let hint = attrs.require("hint", el.name.span())?;
        let action = attrs.require("action", el.name.span())?;
        Ok(self.call_segal_fn("empty_search", &[title, hint, action], el.name.span()))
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
    let cond: TokenStream = tuple_tokens[..comma].iter().cloned().collect();
    let rest = &tuple_tokens[comma + 1..];
    if rest.is_empty() {
        return Err((group.span(), "missing class string literal in `when={(condition, \"...\")}`".into()));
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

fn compile_error(span: Span, msg: &str) -> TokenStream {
    let mut out = Vec::new();
    out.extend(emit_code("::core::compile_error!", span));
    let mut lit = Literal::string(msg);
    lit.set_span(span);
    out.push(paren(TokenStream::from(TokenTree::Literal(lit)), span));
    out.extend(emit_code(";", span));
    TokenStream::from_iter(out)
}
