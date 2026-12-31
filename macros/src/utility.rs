//! Compile-time Tailwind-style utility parser for `segal-cpui`.
//!
//! Decoupled from `proc_macro` so it can be unit-tested directly with `cargo test`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// CPUI container (`ui.column()`, `ui.row()`, `ui.stack()`, `ui.scroll()`, `ui.grid*()`).
    Container,
    /// Standalone `cpui::Style` value (via `style!`).
    Style,
    /// State look closure on a container (`hover`, `active`, `focus_within`).
    StateLook,
    /// CPUI text element (`ui.text`, `ui.heading`, `ui.title`).
    Text,
    /// CPUI button element (`ui.button`).
    Button,
    /// CPUI icon element (`ui.icon`).
    Icon,
}

/// Parses a Rust string literal (`"..."` or `r#"..."#`) into its unescaped string content.
pub fn parse_string_literal(raw: &str) -> Result<String, String> {
    if let Some(rest) = raw.strip_prefix('r') {
        let hashes = rest.bytes().take_while(|&b| b == b'#').count();
        let body = &rest[hashes..];
        let body = body.strip_prefix('"').ok_or_else(|| format!("expected string literal, found `{raw}`"))?;
        let end_delim = format!("\"{}", "#".repeat(hashes));
        let inner = body.strip_suffix(&end_delim).ok_or_else(|| format!("unterminated raw string `{raw}`"))?;
        return Ok(inner.to_owned());
    }
    let inner = raw
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .ok_or_else(|| format!("expected string literal, found `{raw}`"))?;
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('t') => out.push('\t'),
            Some('\\') => out.push('\\'),
            Some('"') => out.push('"'),
            Some('\'') => out.push('\''),
            Some('0') => out.push('\0'),
            Some('\n') => {
                while let Some(next) = chars.clone().next() {
                    if next.is_ascii_whitespace() {
                        chars.next();
                    } else {
                        break;
                    }
                }
            }
            Some(other) => return Err(format!("unsupported escape `\\{other}` in string literal")),
            None => return Err("unterminated escape sequence in string literal".into()),
        }
    }
    Ok(out)
}

/// Compiled utility method chain along with any compile-time deprecation warnings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledClasses {
    pub code: String,
    pub warnings: Vec<String>,
}

#[derive(Default)]
struct StyleAcc {
    methods: Vec<String>,
    warnings: Vec<String>,
    border_present: bool,
    border_width: Option<String>,
    border_color: Option<String>,
    border_style: Option<&'static str>,
    ring_present: bool,
    ring_width: Option<String>,
    ring_color: Option<String>,
}

impl StyleAcc {
    fn finish(mut self, theme: &str) -> (String, Vec<String>) {
        if self.border_present {
            let width = self.border_width.unwrap_or_else(|| "1.0_f32".into());
            let color = self.border_color.unwrap_or_else(|| format!("{theme}.palette.border"));
            self.methods.push(format!(".border({width}, {color})"));
        }
        if let Some(style_method) = self.border_style {
            self.methods.push(format!(".{style_method}()"));
        }
        if self.ring_present {
            let width = self.ring_width.unwrap_or_else(|| "3.0_f32".into());
            let color = self.ring_color.unwrap_or_else(|| format!("{theme}.palette.focus.alpha(0.55_f32)"));
            self.methods.push(format!(".ring({width}, {color})"));
        }
        (self.methods.concat(), self.warnings)
    }

    fn warn_raw_scale(&mut self, prefix: &str, token: &str, suggestion: &str) {
        self.warnings.push(format!(
            "raw scale utility `{prefix}{token}` does not adapt across dark and light modes; prefer a semantic SegalPalette role (for example {suggestion})"
        ));
    }
}

/// Compiles a whitespace-separated utility class string into a chain of Rust method calls and
/// any compile-time warnings (such as raw scale color utilities).
pub fn compile_classes(classes: &str, target: Target, theme: &str) -> Result<CompiledClasses, String> {
    let mut base = StyleAcc::default();
    let mut hover = Vec::new();
    let mut active = Vec::new();
    let mut focus_within = Vec::new();

    for raw_token in classes.split_ascii_whitespace() {
        if let Some(rest) = raw_token.strip_prefix("hover:") {
            ensure_state_allowed(target, raw_token)?;
            hover.push(rest);
        } else if let Some(rest) = raw_token.strip_prefix("active:") {
            ensure_state_allowed(target, raw_token)?;
            active.push(rest);
        } else if let Some(rest) = raw_token.strip_prefix("focus-within:") {
            ensure_state_allowed(target, raw_token)?;
            focus_within.push(rest);
        } else if raw_token.contains(':') {
            return Err(format!(
                "unsupported variant prefix in `{raw_token}` (supported: `hover:`, `active:`, `focus-within:`)"
            ));
        } else {
            apply_token("", raw_token, target, theme, &mut base)?;
        }
    }

    let (mut code, mut warnings) = base.finish(theme);

    for (method, prefix, list) in
        [("hover", "hover:", hover), ("active", "active:", active), ("focus_within", "focus-within:", focus_within)]
    {
        if !list.is_empty() {
            let mut acc = StyleAcc::default();
            for token in list {
                apply_token(prefix, token, Target::StateLook, theme, &mut acc)?;
            }
            let (chain, state_warnings) = acc.finish(theme);
            code.push_str(&format!(".{method}(|__s| __s{chain})"));
            warnings.extend(state_warnings);
        }
    }

    Ok(CompiledClasses { code, warnings })
}

fn ensure_state_allowed(target: Target, token: &str) -> Result<(), String> {
    if target == Target::Container {
        Ok(())
    } else {
        Err(format!("state prefix `{token}` is only supported on container tags"))
    }
}

fn apply_token(prefix: &str, token: &str, target: Target, theme: &str, acc: &mut StyleAcc) -> Result<(), String> {
    match target {
        Target::Button => apply_button_token(token, acc),
        Target::Icon => apply_icon_token(prefix, token, theme, acc),
        Target::Text => apply_text_token(prefix, token, theme, acc),
        Target::StateLook => apply_state_look_token(prefix, token, theme, acc),
        Target::Style => apply_container_or_style_token(prefix, token, false, theme, acc),
        Target::Container => apply_container_or_style_token(prefix, token, true, theme, acc),
    }
}

fn apply_button_token(token: &str, acc: &mut StyleAcc) -> Result<(), String> {
    if let Some(rest) = token.strip_prefix("w-") {
        let expr = parse_sizing(rest)?;
        if rest == "full" {
            acc.methods.push(".w_fill()".into());
        } else {
            acc.methods.push(format!(".w({expr})"));
        }
        return Ok(());
    }
    Err(format!("unsupported button utility `{token}` (supported on <button>: `w-*`)"))
}

fn apply_icon_token(prefix: &str, token: &str, theme: &str, acc: &mut StyleAcc) -> Result<(), String> {
    if let Some(rest) = token.strip_prefix("text-")
        && let Some(color) = resolve_color(rest, theme)
    {
        if color.raw_scale {
            acc.warn_raw_scale(prefix, token, "`text-default`, `text-secondary`, `text-muted`, or `text-primary`");
        }
        acc.methods.push(format!(".text_color({})", color.expr));
        return Ok(());
    }
    if let Some(rest) = token.strip_prefix("size-") {
        let px = parse_spacing_or_length(rest, theme, false)?;
        acc.methods.push(format!(".size({px})"));
        return Ok(());
    }
    Err(format!("unsupported icon utility `{token}` (supported on <icon>: `text-<color>`, `size-*`)"))
}

fn apply_text_token(prefix: &str, token: &str, theme: &str, acc: &mut StyleAcc) -> Result<(), String> {
    match token {
        "italic" => {
            acc.methods.push(".italic()".into());
            return Ok(());
        }
        "not-italic" => {
            acc.methods.push(".not_italic()".into());
            return Ok(());
        }
        "font-mono" => {
            acc.methods.push(".mono()".into());
            return Ok(());
        }
        "tabular-nums" => {
            acc.methods.push(".tabular_nums(true)".into());
            return Ok(());
        }
        "truncate" => {
            acc.methods.push(".truncate()".into());
            return Ok(());
        }
        "select-text" => {
            acc.methods.push(".selectable()".into());
            return Ok(());
        }
        "text-left" | "text-start" => {
            acc.methods.push(".text_align(::segal_cpui::cpui::Align::Start)".into());
            return Ok(());
        }
        "text-center" => {
            acc.methods.push(".text_align(::segal_cpui::cpui::Align::Center)".into());
            return Ok(());
        }
        "text-right" | "text-end" => {
            acc.methods.push(".text_align(::segal_cpui::cpui::Align::End)".into());
            return Ok(());
        }
        _ => {}
    }

    if let Some(weight) = resolve_font_weight(token) {
        acc.methods.push(format!(".{weight}()"));
        return Ok(());
    }
    if let Some(rest) = token.strip_prefix("text-") {
        if let Some(size) = resolve_text_size(rest, theme)? {
            acc.methods.push(format!(".text_size({size})"));
            return Ok(());
        }
        if let Some(color) = resolve_color(rest, theme) {
            if color.raw_scale {
                acc.warn_raw_scale(prefix, token, "`text-default`, `text-secondary`, `text-muted`, or `text-primary`");
            }
            acc.methods.push(format!(".text_color({})", color.expr));
            return Ok(());
        }
    }
    if let Some(rest) = token.strip_prefix("leading-") {
        let px = parse_spacing_or_length(rest, theme, false)?;
        acc.methods.push(format!(".line_height({px})"));
        return Ok(());
    }
    if let Some(rest) = token.strip_prefix("tracking-") {
        let px = parse_arbitrary_px(rest, true)?;
        acc.methods.push(format!(".letter_spacing({px})"));
        return Ok(());
    }
    if let Some(rest) = token.strip_prefix("line-clamp-") {
        let lines = parse_positive_count(rest)?;
        acc.methods.push(format!(".line_clamp({lines})"));
        return Ok(());
    }
    if let Some(rest) = token.strip_prefix("w-") {
        if rest == "full" {
            acc.methods.push(".w_fill()".into());
        } else {
            let expr = parse_sizing(rest)?;
            acc.methods.push(format!(".w({expr})"));
        }
        return Ok(());
    }
    Err(format!("unknown text utility `{token}`"))
}

fn apply_state_look_token(prefix: &str, token: &str, theme: &str, acc: &mut StyleAcc) -> Result<(), String> {
    if apply_visual_token(prefix, token, theme, acc)? {
        return Ok(());
    }
    Err(format!(
        "utility `{token}` cannot be used with a state prefix (allowed: `bg-*`, `border*`, `rounded*`, `shadow-*`, `ring*`, `opacity-*`)"
    ))
}

fn apply_container_or_style_token(
    prefix: &str,
    token: &str,
    allow_inherited_text: bool,
    theme: &str,
    acc: &mut StyleAcc,
) -> Result<(), String> {
    // 1. Visual tokens (bg, border, rounded, shadow, ring, opacity)
    if apply_visual_token(prefix, token, theme, acc)? {
        return Ok(());
    }

    // 2. Layout, alignment, overflow, positioning
    match token {
        "flex-row" => {
            acc.methods.push(".flex_row()".into());
            return Ok(());
        }
        "flex-col" => {
            acc.methods.push(".flex_col()".into());
            return Ok(());
        }
        "flex-wrap" => {
            acc.methods.push(".flex_wrap()".into());
            return Ok(());
        }
        "justify-start" => {
            acc.methods.push(".justify_start()".into());
            return Ok(());
        }
        "justify-center" => {
            acc.methods.push(".justify_center()".into());
            return Ok(());
        }
        "justify-end" => {
            acc.methods.push(".justify_end()".into());
            return Ok(());
        }
        "justify-between" => {
            acc.methods.push(".justify_between()".into());
            return Ok(());
        }
        "justify-around" => {
            acc.methods.push(".justify_around()".into());
            return Ok(());
        }
        "justify-evenly" => {
            acc.methods.push(".justify_evenly()".into());
            return Ok(());
        }
        "items-start" => {
            acc.methods.push(".items_start()".into());
            return Ok(());
        }
        "items-center" => {
            acc.methods.push(".items_center()".into());
            return Ok(());
        }
        "items-end" => {
            acc.methods.push(".items_end()".into());
            return Ok(());
        }
        "items-stretch" => {
            acc.methods.push(".items_stretch()".into());
            return Ok(());
        }
        "items-baseline" => {
            acc.methods.push(".items_baseline()".into());
            return Ok(());
        }
        "center" | "place-items-center" => {
            acc.methods.push(".center()".into());
            return Ok(());
        }
        "self-start" => {
            acc.methods.push(".self_start()".into());
            return Ok(());
        }
        "self-center" => {
            acc.methods.push(".self_center()".into());
            return Ok(());
        }
        "self-end" => {
            acc.methods.push(".self_end()".into());
            return Ok(());
        }
        "self-stretch" => {
            acc.methods.push(".self_stretch()".into());
            return Ok(());
        }
        "justify-self-start" => {
            acc.methods.push(".justify_self_start()".into());
            return Ok(());
        }
        "justify-self-center" => {
            acc.methods.push(".justify_self_center()".into());
            return Ok(());
        }
        "justify-self-end" => {
            acc.methods.push(".justify_self_end()".into());
            return Ok(());
        }
        "fill" | "size-full" => {
            acc.methods.push(".fill()".into());
            return Ok(());
        }
        "w-full" => {
            acc.methods.push(".w_fill()".into());
            return Ok(());
        }
        "h-full" => {
            acc.methods.push(".h_fill()".into());
            return Ok(());
        }
        "overflow-hidden" => {
            acc.methods.push(".overflow_hidden()".into());
            return Ok(());
        }
        "absolute" => {
            acc.methods.push(".absolute()".into());
            return Ok(());
        }
        _ => {}
    }

    // 3. Sizing
    if let Some(rest) = token.strip_prefix("w-") {
        let expr = parse_sizing(rest)?;
        acc.methods.push(format!(".w({expr})"));
        return Ok(());
    }
    if let Some(rest) = token.strip_prefix("h-") {
        let expr = parse_sizing(rest)?;
        acc.methods.push(format!(".h({expr})"));
        return Ok(());
    }
    if let Some(rest) = token.strip_prefix("size-") {
        let expr = parse_sizing(rest)?;
        acc.methods.push(format!(".size({expr}, {expr})"));
        return Ok(());
    }
    for (prefix, method) in [("min-w-", "min_w"), ("max-w-", "max_w"), ("min-h-", "min_h"), ("max-h-", "max_h")] {
        if let Some(rest) = token.strip_prefix(prefix) {
            let px = parse_spacing_or_length(rest, theme, false)?;
            acc.methods.push(format!(".{method}({px})"));
            return Ok(());
        }
    }
    if let Some(rest) = token.strip_prefix("col-span-") {
        let cols = parse_positive_count(rest)?;
        acc.methods.push(format!(".col_span({cols})"));
        return Ok(());
    }

    // 4. Spacing: padding, margin, gap
    for (prefix, method, allow_neg) in [
        ("px-", "px", false),
        ("py-", "py", false),
        ("pt-", "pt", false),
        ("pr-", "pr", false),
        ("pb-", "pb", false),
        ("pl-", "pl", false),
        ("p-", "p", false),
        ("mx-", "mx", true),
        ("my-", "my", true),
        ("mt-", "mt", true),
        ("mr-", "mr", true),
        ("mb-", "mb", true),
        ("ml-", "ml", true),
        ("m-", "m", true),
        ("gap-x-", "gap_x", false),
        ("gap-y-", "gap_y", false),
        ("gap-", "gap", false),
    ] {
        if let Some(rest) = token.strip_prefix(prefix) {
            let px = parse_spacing_or_length(rest, theme, allow_neg)?;
            acc.methods.push(format!(".{method}({px})"));
            return Ok(());
        }
    }

    // 5. Insets (absolute positioning)
    for (prefix, method) in [
        ("inset-x-", "inset_x"),
        ("inset-y-", "inset_y"),
        ("inset-", "inset"),
        ("top-", "top"),
        ("right-", "right"),
        ("bottom-", "bottom"),
        ("left-", "left"),
    ] {
        if let Some(rest) = token.strip_prefix(prefix) {
            let px = parse_spacing_or_length(rest, theme, true)?;
            acc.methods.push(format!(".{method}({px})"));
            return Ok(());
        }
    }

    // 6. Inherited typography on containers
    if allow_inherited_text {
        match token {
            "italic" => {
                acc.methods.push(".italic()".into());
                return Ok(());
            }
            "not-italic" => {
                acc.methods.push(".not_italic()".into());
                return Ok(());
            }
            "font-mono" => {
                acc.methods.push(".mono()".into());
                return Ok(());
            }
            "tabular-nums" => {
                acc.methods.push(".tabular_nums(true)".into());
                return Ok(());
            }
            _ => {}
        }
        if let Some(weight) = resolve_font_weight(token) {
            acc.methods.push(format!(".{weight}()"));
            return Ok(());
        }
        if let Some(rest) = token.strip_prefix("text-") {
            if let Some(size) = resolve_text_size(rest, theme)? {
                acc.methods.push(format!(".text_size({size})"));
                return Ok(());
            }
            if let Some(color) = resolve_color(rest, theme) {
                if color.raw_scale {
                    acc.warn_raw_scale(
                        prefix,
                        token,
                        "`text-default`, `text-secondary`, `text-muted`, or `text-primary`",
                    );
                }
                acc.methods.push(format!(".text_color({})", color.expr));
                return Ok(());
            }
        }
        if let Some(rest) = token.strip_prefix("leading-") {
            let px = parse_spacing_or_length(rest, theme, false)?;
            acc.methods.push(format!(".line_height({px})"));
            return Ok(());
        }
    } else if token.starts_with("text-")
        || token.starts_with("font-")
        || matches!(token, "italic" | "not-italic" | "tabular-nums")
    {
        return Err(format!(
            "typography utility `{token}` is inherited on containers or text tags, not on standalone `cpui::Style`"
        ));
    }

    Err(format!("unknown utility class `{token}`"))
}

fn apply_visual_token(prefix: &str, token: &str, theme: &str, acc: &mut StyleAcc) -> Result<bool, String> {
    // Background color
    if let Some(rest) = token.strip_prefix("bg-") {
        let color = resolve_color(rest, theme).ok_or_else(|| {
            format!("unknown background color token `{token}` (use a SegalPalette role or brand/neutral step)")
        })?;
        if color.raw_scale {
            acc.warn_raw_scale(prefix, token, "`bg-surface`, `bg-canvas`, or `bg-primary`");
        }
        acc.methods.push(format!(".bg({})", color.expr));
        return Ok(true);
    }

    // Borders
    match token {
        "border" => {
            acc.border_present = true;
            return Ok(true);
        }
        "border-solid" => {
            acc.border_style = Some("border_solid");
            return Ok(true);
        }
        "border-dashed" => {
            acc.border_style = Some("border_dashed");
            return Ok(true);
        }
        "border-dotted" => {
            acc.border_style = Some("border_dotted");
            return Ok(true);
        }
        _ => {}
    }
    if let Some(rest) = token.strip_prefix("border-") {
        if let Some(color) = resolve_color(rest, theme) {
            if color.raw_scale {
                acc.warn_raw_scale(prefix, token, "`border-border`, `border-field-border`, or `border-primary`");
            }
            acc.border_present = true;
            acc.border_color = Some(color.expr);
            return Ok(true);
        }
        if let Some(width) = parse_border_or_ring_width(rest)? {
            acc.border_present = true;
            acc.border_width = Some(width);
            return Ok(true);
        }
        return Err(format!("unknown border utility `{token}`"));
    }

    // Focus ring
    if token == "ring" {
        acc.ring_present = true;
        return Ok(true);
    }
    if let Some(rest) = token.strip_prefix("ring-") {
        if let Some(color) = resolve_color(rest, theme) {
            if color.raw_scale {
                acc.warn_raw_scale(prefix, token, "`ring-focus` or `ring-primary`");
            }
            acc.ring_present = true;
            acc.ring_color = Some(color.expr);
            return Ok(true);
        }
        if let Some(width) = parse_border_or_ring_width(rest)? {
            acc.ring_present = true;
            acc.ring_width = Some(width);
            return Ok(true);
        }
        return Err(format!("unknown ring utility `{token}`"));
    }

    // Corner radii
    if token == "rounded" {
        acc.methods.push(format!(".rounded({theme}.radii.control)"));
        return Ok(true);
    }
    if let Some(rest) = token.strip_prefix("rounded-") {
        let (method, radius_part) = split_rounded_side(rest);
        let radius = resolve_radius(radius_part, theme)?;
        acc.methods.push(format!(".{method}({radius})"));
        return Ok(true);
    }

    // Shadows (matching CPUI's shadow_sm / shadow_md / shadow_lg)
    match token {
        "shadow-sm" => {
            acc.methods.push(format!(".shadow(4.0_f32, 1.0_f32, {theme}.palette.shadow)"));
            return Ok(true);
        }
        "shadow-md" | "shadow" => {
            acc.methods.push(format!(".shadow(12.0_f32, 2.0_f32, {theme}.palette.shadow)"));
            return Ok(true);
        }
        "shadow-lg" => {
            acc.methods.push(format!(".shadow(16.0_f32, 4.0_f32, {theme}.palette.shadow)"));
            return Ok(true);
        }
        _ => {}
    }

    // Opacity
    if let Some(rest) = token.strip_prefix("opacity-") {
        let alpha = parse_opacity(rest)?;
        acc.methods.push(format!(".opacity({alpha})"));
        return Ok(true);
    }

    Ok(false)
}

fn split_rounded_side(rest: &str) -> (&'static str, &str) {
    for (prefix, method) in [
        ("tl-", "rounded_tl"),
        ("tr-", "rounded_tr"),
        ("br-", "rounded_br"),
        ("bl-", "rounded_bl"),
        ("t-", "rounded_t"),
        ("r-", "rounded_r"),
        ("b-", "rounded_b"),
        ("l-", "rounded_l"),
    ] {
        if let Some(r) = rest.strip_prefix(prefix) {
            return (method, r);
        }
    }
    match rest {
        "tl" => ("rounded_tl", "control"),
        "tr" => ("rounded_tr", "control"),
        "br" => ("rounded_br", "control"),
        "bl" => ("rounded_bl", "control"),
        "t" => ("rounded_t", "control"),
        "r" => ("rounded_r", "control"),
        "b" => ("rounded_b", "control"),
        "l" => ("rounded_l", "control"),
        _ => ("rounded", rest),
    }
}

fn resolve_radius(part: &str, theme: &str) -> Result<String, String> {
    match part {
        "none" => Ok("0.0_f32".into()),
        "hairline" => Ok(format!("{theme}.radii.hairline")),
        "sm" => Ok(format!("{theme}.radii.small")),
        "md" | "control" => Ok(format!("{theme}.radii.control")),
        "lg" | "group" => Ok(format!("{theme}.radii.group")),
        "dialog" => Ok(format!("{theme}.radii.dialog")),
        "full" => Ok("9999.0_f32".into()),
        _ if part.starts_with('[') => parse_arbitrary_px(part, false),
        _ => Err(format!(
            "unknown radius token `rounded-{part}` (expected `none`, `hairline`, `sm`, `md`/`control`, `lg`/`group`, `dialog`, `full`, or `[N]`)"
        )),
    }
}

fn resolve_font_weight(token: &str) -> Option<&'static str> {
    match token {
        "font-thin" => Some("font_thin"),
        "font-extralight" => Some("font_extralight"),
        "font-light" => Some("font_light"),
        "font-normal" => Some("font_normal"),
        "font-medium" => Some("font_medium"),
        "font-semibold" => Some("font_semibold"),
        "font-bold" => Some("font_bold"),
        "font-extrabold" => Some("font_extrabold"),
        "font-black" => Some("font_black"),
        _ => None,
    }
}

fn resolve_text_size(rest: &str, theme: &str) -> Result<Option<String>, String> {
    let resolved = match rest {
        "description" | "xs" => Some(format!("{theme}.typography.description")),
        "readout" | "sm" => Some(format!("{theme}.typography.readout")),
        "body" | "base" => Some(format!("{theme}.typography.body")),
        "subheading" => Some(format!("{theme}.typography.subheading")),
        "body-lg" | "lg" => Some(format!("{theme}.typography.body_large")),
        "title" => Some(format!("{theme}.typography.title")),
        "heading" | "xl" => Some(format!("{theme}.typography.heading")),
        "display" | "2xl" => Some(format!("{theme}.typography.display")),
        _ if rest.starts_with('[') => Some(parse_arbitrary_px(rest, false)?),
        _ => None,
    };
    Ok(resolved)
}

struct ResolvedColor {
    expr: String,
    raw_scale: bool,
}

fn resolve_color(name: &str, theme: &str) -> Option<ResolvedColor> {
    if let Some(step) = name.strip_prefix("brand-") {
        let step_variant = parse_step(step)?;
        return Some(ResolvedColor {
            expr: format!("{theme}.palette.brand.get(::segal_cpui::Step::{step_variant})"),
            raw_scale: true,
        });
    }
    if let Some(step) = name.strip_prefix("neutral-") {
        let step_variant = parse_step(step)?;
        return Some(ResolvedColor {
            expr: format!("{theme}.palette.neutral.get(::segal_cpui::Step::{step_variant})"),
            raw_scale: true,
        });
    }
    let field = match name {
        "canvas" => "canvas",
        "rail" => "rail",
        "surface" => "surface",
        "surface-elevated" => "surface_elevated",
        "dialog" => "dialog",
        "track" => "track",
        "border" => "border",
        "dialog-border" => "dialog_border",
        "field-border" => "field_border",
        "primary" => "primary",
        "primary-hover" => "primary_hover",
        "primary-active" => "primary_active",
        "selected" => "selected",
        "on-primary" => "on_primary",
        "focus" => "focus",
        "default" | "foreground" => "text",
        "secondary" => "secondary_text",
        "muted" | "description" => "description_text",
        "active" | "state-active" => "state_active",
        "warning" | "state-warning" => "state_warning",
        "failed" | "state-failed" => "state_failed",
        "danger" => "danger",
        "danger-active" => "danger_active",
        "on-danger" => "on_danger",
        "success" => "success",
        "on-success" => "on_success",
        "speaker-a" => "speaker_a",
        "speaker-b" => "speaker_b",
        "speaker-c" => "speaker_c",
        "speaker-d" => "speaker_d",
        "readout-rule" => "readout_rule",
        "secondary-hover" => "secondary_hover",
        "highlight-tint" => "highlight_tint",
        "warning-tint" => "warning_tint",
        "failed-tint" => "failed_tint",
        "shadow" => "shadow",
        "scrim" => "scrim",
        "selection" => "selection",
        _ => return None,
    };
    Some(ResolvedColor { expr: format!("{theme}.palette.{field}"), raw_scale: false })
}

fn parse_step(step: &str) -> Option<&'static str> {
    match step {
        "50" => Some("S50"),
        "100" => Some("S100"),
        "200" => Some("S200"),
        "300" => Some("S300"),
        "400" => Some("S400"),
        "500" => Some("S500"),
        "600" => Some("S600"),
        "700" => Some("S700"),
        "800" => Some("S800"),
        "900" => Some("S900"),
        _ => None,
    }
}

fn parse_sizing(part: &str) -> Result<String, String> {
    match part {
        "fit" => Ok("::segal_cpui::cpui::Sizing::Fit".into()),
        "full" => Ok("::segal_cpui::cpui::Sizing::FILL".into()),
        "1/2" => Ok("::segal_cpui::cpui::Sizing::Percent(0.5_f32)".into()),
        "1/3" => Ok("::segal_cpui::cpui::Sizing::Percent(1.0_f32 / 3.0_f32)".into()),
        "2/3" => Ok("::segal_cpui::cpui::Sizing::Percent(2.0_f32 / 3.0_f32)".into()),
        "1/4" => Ok("::segal_cpui::cpui::Sizing::Percent(0.25_f32)".into()),
        "3/4" => Ok("::segal_cpui::cpui::Sizing::Percent(0.75_f32)".into()),
        "px" => Ok("1.0_f32".into()),
        _ if part.starts_with('[') => parse_arbitrary_px(part, false),
        _ => parse_tailwind_scale_px(part, false)
            .ok_or_else(|| format!("invalid sizing token `{part}` (use `full`, `fit`, fraction, number, or `[N]`)")),
    }
}

fn parse_spacing_or_length(part: &str, theme: &str, allow_neg: bool) -> Result<String, String> {
    match part {
        "xs" | "xsmall" => return Ok(format!("{theme}.spacing.xsmall")),
        "sm" | "small" => return Ok(format!("{theme}.spacing.small")),
        "md" | "medium" => return Ok(format!("{theme}.spacing.medium")),
        "lg" | "large" => return Ok(format!("{theme}.spacing.large")),
        "section" => return Ok(format!("{theme}.spacing.section")),
        "px" => return Ok("1.0_f32".into()),
        _ => {}
    }
    if part.starts_with('[') {
        return parse_arbitrary_px(part, allow_neg);
    }
    parse_tailwind_scale_px(part, allow_neg).ok_or_else(|| {
        format!("invalid spacing token `{part}` (expected `xs`/`sm`/`md`/`lg`/`section`, scale number, or `[N]`)")
    })
}

fn parse_tailwind_scale_px(part: &str, allow_neg: bool) -> Option<String> {
    let val: f32 = part.parse().ok()?;
    if !val.is_finite() || (!allow_neg && val < 0.0) {
        return None;
    }
    let px = val * 4.0;
    Some(format!("{px:?}_f32"))
}

fn parse_arbitrary_px(part: &str, allow_neg: bool) -> Result<String, String> {
    let inner = part
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .ok_or_else(|| format!("expected bracketed pixel value like `[16]`, found `{part}`"))?;
    let trimmed = inner.strip_suffix("px").unwrap_or(inner).trim();
    let val: f32 = trimmed.parse().map_err(|_| format!("invalid numeric length `{inner}` in `{part}`"))?;
    if !val.is_finite() || (!allow_neg && val < 0.0) {
        return Err(format!("invalid length value `{val}` in `{part}`"));
    }
    Ok(format!("{val:?}_f32"))
}

fn parse_border_or_ring_width(part: &str) -> Result<Option<String>, String> {
    if part.starts_with('[') {
        return parse_arbitrary_px(part, false).map(Some);
    }
    if let Ok(val) = part.parse::<f32>()
        && val.is_finite()
        && val >= 0.0
    {
        return Ok(Some(format!("{val:?}_f32")));
    }
    Ok(None)
}

fn parse_opacity(part: &str) -> Result<String, String> {
    if part.starts_with('[') {
        let inner = part
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .ok_or_else(|| format!("invalid opacity `{part}`"))?;
        let val: f32 = inner.trim().parse().map_err(|_| format!("invalid opacity `{part}`"))?;
        if !val.is_finite() || !(0.0..=1.0).contains(&val) {
            return Err(format!("arbitrary opacity `{part}` must be in 0.0..=1.0"));
        }
        return Ok(format!("{val:?}_f32"));
    }
    let pct: u32 = part.parse().map_err(|_| format!("invalid opacity `{part}` (use `0`..`100` or `[0.5]`)"))?;
    if pct > 100 {
        return Err(format!("opacity `{pct}` must be between 0 and 100"));
    }
    let val = pct as f32 / 100.0;
    Ok(format!("{val:?}_f32"))
}

fn parse_positive_count(part: &str) -> Result<u32, String> {
    let inner = part.strip_prefix('[').and_then(|s| s.strip_suffix(']')).unwrap_or(part);
    inner
        .trim()
        .parse::<std::num::NonZeroU32>()
        .map(std::num::NonZeroU32::get)
        .map_err(|_| format!("expected positive integer, found `{part}`"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_string_literals_and_escapes() {
        assert_eq!(parse_string_literal(r#""p-sm gap-md""#).unwrap(), "p-sm gap-md");
        assert_eq!(parse_string_literal(r##"r#"w-[84] h-[40]"#"##).unwrap(), "w-[84] h-[40]");
        assert_eq!(parse_string_literal(r#""a\nb""#).unwrap(), "a\nb");
    }

    #[test]
    fn compiles_container_tokens_and_combined_border() {
        let compiled = compile_classes(
            "w-full p-sm gap-2 bg-surface border rounded-control hover:bg-surface-elevated",
            Target::Container,
            "t",
        )
        .unwrap();
        assert_eq!(
            compiled.code,
            ".w_fill().p(t.spacing.small).gap(8.0_f32).bg(t.palette.surface).rounded(t.radii.control).border(1.0_f32, t.palette.border).hover(|__s| __s.bg(t.palette.surface_elevated))"
        );
        assert!(compiled.warnings.is_empty());
    }

    #[test]
    fn compiles_custom_border_width_color_and_style() {
        let compiled = compile_classes("border-2 border-field-border border-dashed", Target::Style, "t").unwrap();
        assert_eq!(compiled.code, ".border(2.0_f32, t.palette.field_border).border_dashed()");
        assert!(compiled.warnings.is_empty());
    }

    #[test]
    fn compiles_scale_colors_and_emits_raw_scale_warnings() {
        let compiled = compile_classes(
            "w-[84] h-[40] mt-[-4] bg-neutral-700 border-brand-500 ring-brand-200 hover:bg-neutral-600",
            Target::Container,
            "t",
        )
        .unwrap();
        assert_eq!(
            compiled.code,
            ".w(84.0_f32).h(40.0_f32).mt(-4.0_f32).bg(t.palette.neutral.get(::segal_cpui::Step::S700)).border(1.0_f32, t.palette.brand.get(::segal_cpui::Step::S500)).ring(3.0_f32, t.palette.brand.get(::segal_cpui::Step::S200)).hover(|__s| __s.bg(t.palette.neutral.get(::segal_cpui::Step::S600)))"
        );
        assert_eq!(compiled.warnings.len(), 4);
        assert!(compiled.warnings[0].contains("`bg-neutral-700`"));
        assert!(compiled.warnings[1].contains("`border-brand-500`"));
        assert!(compiled.warnings[2].contains("`ring-brand-200`"));
        assert!(compiled.warnings[3].contains("`hover:bg-neutral-600`"));
    }

    #[test]
    fn warns_on_raw_scale_text_and_icon_utilities() {
        let text = compile_classes("text-heading text-brand-400", Target::Text, "t").unwrap();
        assert_eq!(text.warnings.len(), 1);
        assert!(text.warnings[0].contains("`text-brand-400`"));

        let icon = compile_classes("text-neutral-300 size-4", Target::Icon, "t").unwrap();
        assert_eq!(icon.warnings.len(), 1);
        assert!(icon.warnings[0].contains("`text-neutral-300`"));

        let inherited = compile_classes("text-neutral-100", Target::Container, "t").unwrap();
        assert_eq!(inherited.warnings.len(), 1);
        assert!(inherited.warnings[0].contains("`text-neutral-100`"));
    }

    #[test]
    fn compiles_text_utilities() {
        let compiled =
            compile_classes("text-heading font-semibold text-primary truncate text-center", Target::Text, "t").unwrap();
        assert_eq!(
            compiled.code,
            ".text_size(t.typography.heading).font_semibold().text_color(t.palette.primary).truncate().text_align(::segal_cpui::cpui::Align::Center)"
        );
        assert!(compiled.warnings.is_empty());
    }

    #[test]
    fn column_spans_and_line_limits_require_positive_counts() {
        for (prefix, target) in
            [("col-span", Target::Container), ("col-span", Target::Style), ("line-clamp", Target::Text)]
        {
            for value in ["0", "[0]", "00", "[00]", "4294967296", "-1"] {
                let class = format!("{prefix}-{value}");
                assert_eq!(
                    compile_classes(&class, target, "t").err(),
                    Some(format!("expected positive integer, found `{value}`"))
                );
            }
            for value in ["1", "[2]", "4294967295"] {
                assert!(compile_classes(&format!("{prefix}-{value}"), target, "t").is_ok());
            }
        }
    }

    #[test]
    fn rejects_unknown_utilities_and_invalid_targets() {
        assert!(compile_classes("bg-surfce", Target::Container, "t").is_err());
        assert!(compile_classes("hover:bg-surface", Target::Style, "t").is_err());
        assert!(compile_classes("text-heading", Target::Style, "t").is_err());
        assert!(compile_classes("hover:p-sm", Target::Container, "t").is_err());
    }
}
