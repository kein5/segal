//! Generic 3-tier variable-height node card frame and port geometry.
//!
//! Layout specification (screen rules):
//! - Default card body width: `CARD_WIDTH = 284.0` px (plus `PORT_OVERHANG = 8.0` px on left/right
//!   inside the widget canvas so 15 px port circles sit centered on the card edges without clipping).
//! - Tier 1 (Header, `0..54` px): 38×38 rounded-11 icon tile (16% tint + kind-color line glyph,
//!   with optional confirmation-required badge), 14.5 px semibold single-line truncated title,
//!   42×24 on/off toggle pill.
//! - Tier 2 (Status, `56..80` px): status symbol and optional single-line text (+ optional
//!   5-bar live level meter on the right edge when real audio level data is provided).
//! - Tier 3 (Ports, `84..` px): `max(in_ports.len(), out_ports.len()).max(1)` rows × 26 px + 8 px
//!   bottom padding. Input ports sit on the left edge, output ports on the right edge (15 px circles:
//!   filled when connected, colored ring when unconnected; 11.5 px labels inside the card).
//! - Resize strip: `RESIZE_REACH` px either side of the right edge, above `RESIZE_BOTTOM`.
//!   The grip is drawn in the middle of that strip. [`hit_test_at`] reports the same strip as
//!   [`CardHitZone::Resize`], so what the user sees and what takes the drag cannot drift apart.
//!
//! Every line of text is centered on the shape beside it with [`crate::centered_line_top`]:
//! the title on the icon tile and the switch, the status on its symbol and the level meter,
//! each port label on its circle. The caller passes the fonts the window draws with.
//!
//! [`NodeCard`] declares the same card with a working switch and, below the ports, settings the
//! user can fold away.

use crate::{SegalTheme, centered_line_top};
use cpui::accesskit::Role;
use cpui::{
    Color, CursorIcon, Font, FontSystem, FontWeight, IconName, Key, LineCap, Path, Rect, Response, StrokeStyle, Theme,
    Ui,
};

/// Default logical width of the visual node card body (graph px).
pub const CARD_WIDTH: f32 = 284.0;
/// Extra horizontal padding on each side of the node widget canvas so 15 px port circles
/// centered on `x = 0` and `x = CARD_WIDTH` never clip against the widget bounds.
pub const PORT_OVERHANG: f32 = 8.0;
/// Total logical width of the node widget canvas (`CARD_WIDTH + 2 * PORT_OVERHANG`).
pub const CARD_WIDGET_WIDTH: f32 = CARD_WIDTH + PORT_OVERHANG * 2.0;

/// Tier 1 header height.
pub const CARD_HEADER_HEIGHT: f32 = 54.0;
/// Y start of the 1 px divider above Tier 3 ports.
pub const CARD_PORTS_DIVIDER_Y: f32 = 82.0;
/// Y start of Tier 3 port rows.
pub const CARD_PORTS_TOP: f32 = 84.0;
/// Height of each port row in Tier 3.
pub const PORT_ROW_HEIGHT: f32 = 26.0;
/// Bottom padding below the last port row.
pub const CARD_BOTTOM_PAD: f32 = 8.0;

/// Port circle diameter and radius (15 px diameter).
pub const PORT_DIAMETER: f32 = 15.0;
pub const PORT_RADIUS: f32 = PORT_DIAMETER * 0.5;
/// Enlarged radius for compatible target ports while dragging a wire.
pub const PORT_RADIUS_COMPATIBLE: f32 = 9.0;

/// Header icon tile geometry (38×38 px, corner radius 11 px).
pub const ICON_TILE_X: f32 = 12.0;
pub const ICON_TILE_Y: f32 = 10.0;
pub const ICON_TILE_SIZE: f32 = 38.0;
pub const ICON_TILE_RADIUS: f32 = 11.0;

/// Header toggle switch geometry (42×24 px).
pub const TOGGLE_W: f32 = 42.0;
pub const TOGGLE_H: f32 = 24.0;
pub const TOGGLE_X: f32 = CARD_WIDTH - 12.0 - TOGGLE_W;
pub const TOGGLE_Y: f32 = 17.0;

/// Header title hit region in card-body coordinates.
pub const TITLE_X: f32 = 58.0;
pub const TITLE_Y: f32 = 12.0;
pub const TITLE_W: f32 = TOGGLE_X - TITLE_X - 8.0;
pub const TITLE_H: f32 = 32.0;

/// Card outer corner radius.
pub const CARD_RADIUS: f32 = 12.0;

/// The line the header's icon tile, title and switch share.
pub const HEADER_CENTER_Y: f32 = ICON_TILE_Y + ICON_TILE_SIZE * 0.5;
/// The line the status symbol, status text and level meter share. Center a line the caller
/// draws in this tier with [`crate::centered_line_top`].
pub const STATUS_CENTER_Y: f32 = 67.5;

/// How far the resize strip reaches either side of the right edge. It equals the overhang,
/// so the strip stays inside the widget canvas and the edge is its middle.
pub const RESIZE_REACH: f32 = PORT_OVERHANG;
/// The resize strip ends here, one pixel above the hit circle of the first output port.
pub const RESIZE_BOTTOM: f32 = 78.0;
/// Size of the grip at rest, drawn across the right edge in the middle of the strip.
pub const RESIZE_GRIP_W: f32 = 4.0;
pub const RESIZE_GRIP_H: f32 = 28.0;

/// Side of the square button that shows and hides the settings of a [`NodeCard`].
pub const DISCLOSURE_SIZE: f32 = 24.0;
/// Height of one row of settings in a card at 100% UI scaling, as tall as a compact control.
pub const CARD_ROW_HEIGHT: f32 = 32.0;
/// Space between two rows of settings at 100% UI scaling.
pub const CARD_ROW_GAP: f32 = 4.0;
/// Space above the first row of settings and below the last one.
pub const CARD_BODY_PAD: f32 = 8.0;

/// Content opacity when a node is stopped or turned off (52%).
pub const INACTIVE_OPACITY: f32 = 0.52;
/// Port opacity for incompatible ports while dragging a wire (25%).
pub const INCOMPATIBLE_PORT_OPACITY: f32 = 0.25;

/// Direction of a node port.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PortDirection {
    In,
    Out,
}

/// Visual highlight state of a port during pointer or keyboard wiring.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PortVisualState {
    #[default]
    Normal,
    Compatible,
    Incompatible,
    KeyboardTarget,
}

/// Semantic status tone for Tier 2's status symbol and text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardStatusTone {
    Active,
    Warning,
    Inactive,
}

/// Presentation descriptor for a single port row item.
#[derive(Clone, Debug)]
pub struct CardPortSpec<'a> {
    pub id: &'a str,
    pub label: &'a str,
    pub color: Color,
    pub connected: bool,
    pub state: PortVisualState,
}

/// Complete domain-agnostic specification for painting one 3-tier node card.
#[derive(Clone, Debug)]
pub struct CardFrameSpec<'a> {
    pub width: f32,
    pub title: &'a str,
    pub icon_color: Color,
    /// Small confirmation-required shield badge on the icon tile (without altering card height).
    pub needs_confirm_badge: bool,
    pub toggle_on: bool,
    /// Renders card contents at 52% opacity when the node is stopped or off.
    pub inactive_dimmed: bool,
    pub selected: bool,
    pub multi_selected: bool,
    pub hovered: bool,
    pub focused: bool,
    /// The pointer is on the resize strip, or a resize drag is under way. Set it from
    /// [`CardHitZone::Resize`] so the grip lights up exactly where a press starts the drag.
    pub resize_active: bool,
    pub show_detail: bool,
    pub status_tone: CardStatusTone,
    /// Empty for a quiet state. The caller keeps the full status in its accessible name and tooltip.
    pub status_text: &'a str,
    /// Real live audio level `0.0..=1.0`, if available; `None` hides the 5-bar meter.
    pub level_meter: Option<f32>,
    pub in_ports: &'a [CardPortSpec<'a>],
    pub out_ports: &'a [CardPortSpec<'a>],
}

/// Interactive hit zone within a card in card-body coordinates (`0..CARD_WIDTH`, `0..card_height`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardHitZone {
    Port {
        dir: PortDirection,
        index: usize,
    },
    /// The strip around the right edge that changes the card's width. A caller that cannot
    /// resize treats it as [`CardHitZone::Body`].
    Resize,
    Toggle,
    Title,
    Body,
}

impl CardHitZone {
    /// The pointer shape that tells the user what a press here does. Pass it to
    /// [`cpui::Ui::set_cursor`] while the pointer is over the card. `None` keeps the caller's.
    pub fn cursor(self) -> Option<CursorIcon> {
        (self == Self::Resize).then_some(CursorIcon::ResizeHorizontal)
    }
}

/// Computes the exact logical height of a card from its input and output port counts.
///
/// Card height depends solely on port row count (`max(in, out).max(1)`), never on runtime state.
pub fn card_height(in_count: usize, out_count: usize) -> f32 {
    let rows = in_count.max(out_count).max(1) as f32;
    CARD_PORTS_TOP + rows * PORT_ROW_HEIGHT + CARD_BOTTOM_PAD
}

/// Height the settings add to a card while they are shown, for `rows` rows of settings.
///
/// It depends on nothing else, so a graph knows how tall a card is before it is drawn. A field
/// that needs more room, such as a text area, counts as several rows.
pub fn card_body_height(rows: usize) -> f32 {
    if rows == 0 {
        return 0.0;
    }
    rows as f32 * (CARD_ROW_HEIGHT + CARD_ROW_GAP) - CARD_ROW_GAP + 2.0 * CARD_BODY_PAD
}

/// Returns the port center in **graph coordinates relative to `node.xy`**.
/// Input ports sit on `x = 0.0`, output ports on `x = CARD_WIDTH`.
pub fn port_center_local(dir: PortDirection, index: usize) -> (f32, f32) {
    port_center_at(CARD_WIDTH, dir, index)
}

pub fn port_center_at(width: f32, dir: PortDirection, index: usize) -> (f32, f32) {
    let x = match dir {
        PortDirection::In => 0.0,
        PortDirection::Out => width,
    };
    let y = CARD_PORTS_TOP + (index as f32) * PORT_ROW_HEIGHT + PORT_ROW_HEIGHT * 0.5;
    (x, y)
}

/// Returns the port center in **widget canvas coordinates** (shifted by `PORT_OVERHANG`).
pub fn port_center_widget(dir: PortDirection, index: usize) -> (f32, f32) {
    let (x, y) = port_center_local(dir, index);
    (x + PORT_OVERHANG, y)
}

/// Hit-tests a pointer position given in **card-body coordinates** (`gx - node.xy[0]`, `gy - node.xy[1]`).
pub fn hit_test_card(card_x: f32, card_y: f32, in_count: usize, out_count: usize) -> CardHitZone {
    hit_test_at(CARD_WIDTH, card_x, card_y, in_count, out_count)
}

pub fn hit_test_at(width: f32, card_x: f32, card_y: f32, in_count: usize, out_count: usize) -> CardHitZone {
    let toggle_x = width - 12. - TOGGLE_W;
    // 1. Port circles get priority with a generous 18 px hit radius; pick the closest port when hit circles overlap.
    const PORT_HIT_RADIUS: f32 = 18.0;
    let mut best_port: Option<(f32, PortDirection, usize)> = None;
    for i in 0..in_count {
        let (px, py) = port_center_at(width, PortDirection::In, i);
        let d = (card_x - px).hypot(card_y - py);
        if d <= PORT_HIT_RADIUS && best_port.is_none_or(|(bd, ..)| d < bd) {
            best_port = Some((d, PortDirection::In, i));
        }
    }
    for i in 0..out_count {
        let (px, py) = port_center_at(width, PortDirection::Out, i);
        let d = (card_x - px).hypot(card_y - py);
        if d <= PORT_HIT_RADIUS && best_port.is_none_or(|(bd, ..)| d < bd) {
            best_port = Some((d, PortDirection::Out, i));
        }
    }
    if let Some((_, dir, index)) = best_port {
        return CardHitZone::Port { dir, index };
    }

    // 2. Resize strip. It shares one column with the switch's comfort padding and wins there.
    if (card_x - width).abs() <= RESIZE_REACH && (0.0..RESIZE_BOTTOM).contains(&card_y) {
        return CardHitZone::Resize;
    }

    // 3. Header toggle pill (with 4 px vertical comfort padding).
    if card_x >= toggle_x - 4.0
        && card_x <= toggle_x + TOGGLE_W + 4.0
        && (TOGGLE_Y - 4.0..=TOGGLE_Y + TOGGLE_H + 4.0).contains(&card_y)
    {
        return CardHitZone::Toggle;
    }

    // 4. Header title region (single click starts inline rename).
    if card_x >= TITLE_X && card_x <= toggle_x - 8. && (TITLE_Y..=TITLE_Y + TITLE_H).contains(&card_y) {
        return CardHitZone::Title;
    }

    CardHitZone::Body
}

/// Standard teal color for Audio ports (fixed by type per screen rules).
pub const PORT_AUDIO_COLOR: Color = Color::hex(0x2dd4bf);
/// Standard violet/purple color for Text ports (fixed by type per screen rules).
pub const PORT_TEXT_COLOR: Color = Color::hex(0xa78bfa);
/// Active green status dot color.
pub const STATUS_ACTIVE_GREEN: Color = Color::hex(0x34d399);

/// Paints a full 3-tier node card inside its `CARD_WIDGET_WIDTH × card_height` canvas.
///
/// `fonts` are the fonts the window draws with. Clone [`cpui::Ui::font_system`] before the
/// canvas borrows the `Ui`; the handle is shared, so the clone is cheap.
pub fn paint_card_frame(
    p: &mut cpui::Painter<'_>,
    fonts: &FontSystem,
    theme: &SegalTheme,
    spec: &CardFrameSpec<'_>,
    draw_icon: impl FnOnce(&mut cpui::Painter<'_>, (f32, f32), Color),
) {
    paint_frame(p, fonts, theme, spec, Extras::default(), draw_icon);
}

/// What a [`NodeCard`] changes about the painted card.
#[derive(Clone, Copy, Default)]
struct Extras {
    /// Room for the settings below the ports.
    body: f32,
    /// Width the title leaves for the button beside the switch.
    title_reserve: f32,
    /// A switch the user can press stands where the painted one would.
    own_switch: bool,
}

fn paint_frame(
    p: &mut cpui::Painter<'_>,
    fonts: &FontSystem,
    theme: &SegalTheme,
    spec: &CardFrameSpec<'_>,
    extras: Extras,
    draw_icon: impl FnOnce(&mut cpui::Painter<'_>, (f32, f32), Color),
) {
    let width = spec.width;
    let toggle_x = width - 12. - TOGGLE_W;
    let palette = theme.palette;
    let h = card_height(spec.in_ports.len(), spec.out_ports.len()) + extras.body;
    let ox = PORT_OVERHANG;
    let card_rect = Rect::new(ox, 0.0, width, h);
    let content_alpha = if spec.inactive_dimmed { INACTIVE_OPACITY } else { 1.0 };

    // Outer 2 px selection halo ring when selected or multi-selected.
    if spec.selected || spec.multi_selected {
        let ring_color = palette.primary.alpha(if spec.selected { 0.34 } else { 0.24 });
        let ring = Rect::new(ox - 2.0, 0.0, width + 4.0, h);
        p.rounded(ring, CARD_RADIUS + 1.5, ring_color);
    }

    // Card border + inner fill.
    let border_color = if spec.focused {
        palette.focus
    } else if spec.selected || spec.multi_selected {
        palette.primary
    } else if spec.hovered {
        palette.field_border
    } else {
        palette.border
    };
    let border_w = if spec.selected || spec.focused || spec.multi_selected {
        2.0
    } else if spec.hovered {
        1.0
    } else {
        0.0
    };
    let fill = if spec.selected || spec.hovered { palette.surface_elevated } else { palette.surface };
    if border_w > 0.0 {
        p.rounded(card_rect, CARD_RADIUS, border_color);
    }
    let inner = Rect::new(ox + border_w, border_w, (width - border_w * 2.0).max(0.0), (h - border_w * 2.0).max(0.0));
    p.rounded(inner, (CARD_RADIUS - border_w).max(0.0), fill);

    // A quiet card still has a type glyph. Reserve saturated type marks for activity or warnings.
    let icon = if spec.status_tone == CardStatusTone::Inactive && spec.status_text.is_empty() {
        palette.secondary_text
    } else {
        spec.icon_color
    };
    if !spec.show_detail {
        p.rounded(Rect::new(ox + ICON_TILE_X + 11., ICON_TILE_Y + 11., 16., 16.), 5., icon.alpha(content_alpha));
    }
    if spec.show_detail {
        draw_icon(
            p,
            (ox + ICON_TILE_X + ICON_TILE_SIZE * 0.5, ICON_TILE_Y + ICON_TILE_SIZE * 0.5),
            icon.alpha(content_alpha),
        );
    }

    // Confirmation-required indicator badge on bottom-right corner of the icon tile (0 px height impact).
    if spec.needs_confirm_badge {
        let bx = ox + ICON_TILE_X + ICON_TILE_SIZE - 5.0;
        let by = ICON_TILE_Y + ICON_TILE_SIZE - 5.0;
        let badge_r = 6.5;
        p.rounded(
            Rect::new(bx - badge_r - 1.0, by - badge_r - 1.0, (badge_r + 1.0) * 2.0, (badge_r + 1.0) * 2.0),
            badge_r + 1.0,
            fill,
        );
        p.rounded(
            Rect::new(bx - badge_r, by - badge_r, badge_r * 2.0, badge_r * 2.0),
            badge_r,
            palette.state_warning.alpha(if spec.inactive_dimmed { 0.85 } else { 1.0 }),
        );
        if spec.show_detail {
            // Crisp exclamation mark inside the confirmation badge.
            let mark_color = palette.canvas;
            p.rect(Rect::new(bx - 0.9, by - 3.8, 1.8, 4.4), mark_color);
            p.rect(Rect::new(bx - 0.9, by + 1.8, 1.8, 1.8), mark_color);
        }
    }

    // Title (theme subheading, 1-line truncated, follows UI scaling).
    let title_font = Font::ui(theme.typography.subheading);
    let fitted_title = fit_identifier(p, title_font, spec.title, toggle_x - TITLE_X - 8. - extras.title_reserve);
    let title_y = centered_line_top(fonts, title_font, HEADER_CENTER_Y);
    p.text(title_font, (ox + TITLE_X, title_y), &fitted_title, palette.text.alpha(content_alpha));

    // The switch describes the saved setting even when the workflow is stopped.
    if !extras.own_switch {
        paint_card_toggle(p, ox + toggle_x, theme, spec.toggle_on, spec.show_detail);
    }

    // Tier 2: 7 px status dot + 11.5 px status 1-line (+ optional 5-bar level meter).
    let dot_color = match spec.status_tone {
        CardStatusTone::Active => STATUS_ACTIVE_GREEN,
        CardStatusTone::Warning => palette.state_warning,
        CardStatusTone::Inactive => palette.secondary_text.alpha(content_alpha),
    };
    let dot_cx = ox + 15.5;
    let dot_cy = STATUS_CENTER_Y;
    // A 7 px ring collapses to three pixels at Fit. Use more of the same 24 px tier.
    let r = if spec.show_detail { 3.5 } else { 6. };
    // Shape distinguishes running, idle and warning even without hue.
    match spec.status_tone {
        CardStatusTone::Active => p.rect(Rect::new(dot_cx - r, dot_cy - r, 2. * r, 2. * r), dot_color),
        CardStatusTone::Inactive => {
            p.rounded(Rect::new(dot_cx - r, dot_cy - r, 2. * r, 2. * r), r, dot_color);
            p.rounded(Rect::new(dot_cx - r * 0.55, dot_cy - r * 0.55, r * 1.1, r * 1.1), r * 0.55, fill);
        }
        CardStatusTone::Warning => {
            p.rect(Rect::new(dot_cx - 1.5, dot_cy - 5., 3., 6.), dot_color);
            p.rect(Rect::new(dot_cx - 1.5, dot_cy + 2., 3., 3.), dot_color);
        }
    }

    if spec.show_detail {
        let meter_reserve = if spec.level_meter.is_some() { 34.0 } else { 0.0 };
        let status_font = Font::ui(theme.typography.description);
        let status_max_w = (width - 26.0 - 12.0 - meter_reserve).max(40.0);
        let fitted_status = fit_text_width(p, status_font, spec.status_text, status_max_w);
        let status_color = match spec.status_tone {
            CardStatusTone::Warning => palette.state_warning,
            CardStatusTone::Active => palette.secondary_text,
            CardStatusTone::Inactive => palette.secondary_text.alpha(content_alpha),
        };
        let status_y = centered_line_top(fonts, status_font, dot_cy);
        p.text(status_font, (ox + 26.0, status_y), &fitted_status, status_color);

        if let Some(level) = spec.level_meter {
            paint_level_meter(
                p,
                ox + width - 12.0 - 26.0,
                dot_cy,
                level.clamp(0.0, 1.0),
                STATUS_ACTIVE_GREEN,
                palette.border,
            );
        }
    }

    // The grip straddles the edge a drag moves. It widens and brightens where a press grabs it.
    if spec.resize_active || spec.hovered || spec.focused || spec.selected {
        let (w, h, color) = if spec.resize_active {
            (RESIZE_GRIP_W + 2., RESIZE_GRIP_H + 8., palette.focus)
        } else {
            (RESIZE_GRIP_W, RESIZE_GRIP_H, palette.secondary_text)
        };
        let grip = Rect::new(ox + width - w / 2., (RESIZE_BOTTOM - h) / 2., w, h);
        p.rounded(grip, w / 2., color);
    }

    // Tier 3: Port rows (26 px each; input on left edge, output on right edge; 15 px circles).
    let port_font = Font::ui(theme.typography.description);
    for (idx, port) in spec.in_ports.iter().enumerate() {
        let (cx, cy) = port_center_widget(PortDirection::In, idx);
        paint_port_circle(p, (cx, cy), port, fill, content_alpha, palette.focus);
        if spec.show_detail {
            let label_alpha = match port.state {
                PortVisualState::Incompatible => INCOMPATIBLE_PORT_OPACITY,
                PortVisualState::Compatible | PortVisualState::KeyboardTarget => 1.0,
                PortVisualState::Normal => content_alpha,
            };
            let max_w = width * 0.44;
            let fitted = fit_identifier(p, port_font, port.label, max_w);
            let top = centered_line_top(fonts, port_font, cy);
            p.text(port_font, (ox + 14.0, top), &fitted, palette.secondary_text.alpha(label_alpha));
        }
    }
    for (idx, port) in spec.out_ports.iter().enumerate() {
        let (_, cy) = port_center_at(width, PortDirection::Out, idx);
        let cx = ox + width;
        paint_port_circle(p, (cx, cy), port, fill, content_alpha, palette.focus);
        if spec.show_detail {
            let label_alpha = match port.state {
                PortVisualState::Incompatible => INCOMPATIBLE_PORT_OPACITY,
                PortVisualState::Compatible | PortVisualState::KeyboardTarget => 1.0,
                PortVisualState::Normal => content_alpha,
            };
            let max_w = width * 0.44;
            let fitted = fit_identifier(p, port_font, port.label, max_w);
            let tw = p.measure(port_font, &fitted);
            let top = centered_line_top(fonts, port_font, cy);
            p.text(port_font, (ox + width - 14.0 - tw, top), &fitted, palette.secondary_text.alpha(label_alpha));
        }
    }
}

/// Paints a translucent dashed-border ghost preview card for Placement Mode (snapped to 10 px grid).
#[allow(clippy::too_many_arguments)]
pub fn paint_ghost_card(
    p: &mut cpui::Painter<'_>,
    fonts: &FontSystem,
    theme: &SegalTheme,
    at: (f32, f32),
    zoom: f32,
    title: &str,
    draw_icon: impl FnOnce(&mut cpui::Painter<'_>, (f32, f32), Color),
    icon_color: Color,
    in_count: usize,
    out_count: usize,
) {
    let palette = theme.palette;
    let w = CARD_WIDTH * zoom;
    let h = card_height(in_count, out_count) * zoom;
    let rect = Rect::new(at.0, at.1, w, h);
    let r = (CARD_RADIUS * zoom).max(4.0);
    p.rounded(rect, r, palette.surface.alpha(0.68));

    // Dashed accent frame.
    let mut border = Path::new();
    border
        .move_to(rect.x + r, rect.y)
        .line_to(rect.x + rect.w - r, rect.y)
        .line_to(rect.x + rect.w, rect.y + r)
        .line_to(rect.x + rect.w, rect.y + rect.h - r)
        .line_to(rect.x + rect.w - r, rect.y + rect.h)
        .line_to(rect.x + r, rect.y + rect.h)
        .line_to(rect.x, rect.y + rect.h - r)
        .line_to(rect.x, rect.y + r)
        .close();
    let dash = [(6.0 * zoom).max(3.0), (4.0 * zoom).max(2.0)];
    p.stroke_path(
        &border,
        StrokeStyle::new((1.8 * zoom).clamp(1.2, 2.5)).cap(LineCap::Round).dash(&dash, 0.0),
        palette.primary.alpha(0.85),
    );

    if zoom >= 0.45 {
        let tile = Rect::new(
            at.0 + ICON_TILE_X * zoom,
            at.1 + ICON_TILE_Y * zoom,
            ICON_TILE_SIZE * zoom,
            ICON_TILE_SIZE * zoom,
        );
        p.rounded(tile, ICON_TILE_RADIUS * zoom, icon_color.alpha(0.22));
        if zoom >= 0.70 {
            draw_icon(p, (tile.x + tile.w * 0.5, tile.y + tile.h * 0.5), icon_color.alpha(0.85));
        }
        let font = Font::ui((theme.typography.body * zoom).clamp(9.0, 28.0)).weight(FontWeight::SEMIBOLD);
        let fitted = fit_identifier(p, font, title, (TITLE_W * zoom).max(40.0));
        let top = centered_line_top(fonts, font, at.1 + HEADER_CENTER_Y * zoom);
        p.text(font, (at.0 + TITLE_X * zoom, top), &fitted, palette.text.alpha(0.85));
    }
}

/// What the user did on a [`NodeCard`] this frame.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct NodeCardResponse<R> {
    /// The card outside its controls. A press here selects or drags it, and it takes the
    /// keyboard as one stop before its controls.
    pub card: Response,
    /// The part of the card under the pointer. `None` over the switch, the settings button and
    /// the settings' controls, which answer for themselves.
    pub zone: Option<CardHitZone>,
    /// The state the user asked the switch for. The application decides whether it takes effect.
    pub switched: Option<bool>,
    /// What the closure that declares the settings returned, while they are shown.
    pub settings: Option<R>,
}

/// Settings a [`NodeCard`] shows below its ports.
struct CardSettings<'a> {
    label: &'a str,
    rows: usize,
    open: &'a mut bool,
}

/// A node card with controls the user can press: the switch, a button that shows or hides the
/// settings, and the settings themselves.
///
/// The card looks as [`paint_card_frame`] draws it, on the same geometry, so
/// [`port_center_at`] and [`hit_test_at`] hold for both. The settings go below the ports.
/// Showing them never moves a port, and a wire stays where it is.
///
/// A card is measured in graph px, so it does not follow the theme's UI scaling. Multiply the
/// canvas's zoom by the user's scaling instead, and pass the theme the rest of the screen uses:
/// a menu or a tooltip opened from the card then has the size it has everywhere else.
///
/// ```
/// use segal_cpui::{SegalTheme, node_card::*};
/// let theme = SegalTheme::default();
/// let (mut on, mut open, mut width) = (true, true, 800);
/// cpui::doctest::show(move |ui| {
///     let spec = CardFrameSpec {
///         width: CARD_WIDTH,
///         title: "Resize",
///         icon_color: theme.palette.primary,
///         needs_confirm_badge: false,
///         toggle_on: on,
///         inactive_dimmed: false,
///         selected: false,
///         multi_selected: false,
///         hovered: false,
///         focused: false,
///         resize_active: false,
///         show_detail: true,
///         status_tone: CardStatusTone::Inactive,
///         status_text: "Ready",
///         level_meter: None,
///         in_ports: &[],
///         out_ports: &[],
///     };
///     let card = NodeCard::new(&spec, "Use Resize").settings("Resize settings", 1, &mut open);
///     let shown = card.show(ui, &theme, |_, _, _| {}, |ui| {
///         segal_cpui::property_row(ui, &theme, "Width", |ui| {
///             let field = segal_cpui::NumberField { label: "Width", range: 1..=8192, step: 1, decimals: 0 };
///             field.show(ui, &theme, &mut width);
///         });
///     });
///     if let Some(next) = shown.switched {
///         on = next;
///     }
/// });
/// ```
#[must_use = "a card is declared by `show`"]
pub struct NodeCard<'a> {
    spec: &'a CardFrameSpec<'a>,
    switch: &'a str,
    keys: &'a [Key],
    settings: Option<CardSettings<'a>>,
}

impl<'a> NodeCard<'a> {
    /// `switch` names the switch in the header for assistive technology.
    pub fn new(spec: &'a CardFrameSpec<'a>, switch: &'a str) -> Self {
        Self { spec, switch, keys: &[], settings: None }
    }

    /// Keys the card handles while it has the keyboard. Read them with
    /// [`Ui::key_pressed_on`] on [`NodeCardResponse::card`].
    pub fn keys(mut self, keys: &'a [Key]) -> Self {
        self.keys = keys;
        self
    }

    /// Adds a button beside the switch that shows and hides `rows` rows of settings. `label`
    /// names the button and is its tooltip. [`card_body_height`] tells how much taller the card
    /// is while they are shown.
    pub fn settings(mut self, label: &'a str, rows: usize, open: &'a mut bool) -> Self {
        self.settings = Some(CardSettings { label, rows, open });
        self
    }

    /// Declares the card. Its canvas reaches [`PORT_OVERHANG`] past the card on both sides, so
    /// place it that much to the left of the card's position.
    ///
    /// While [`CardFrameSpec::show_detail`] is off, the card declares no controls: they would be
    /// too small to hit. It keeps its height, and bars stand for the settings.
    pub fn show<R>(
        self,
        ui: &mut Ui<'_>,
        theme: &SegalTheme,
        draw_icon: impl FnOnce(&mut cpui::Painter<'_>, (f32, f32), Color),
        settings: impl FnOnce(&mut Ui<'_>) -> R,
    ) -> NodeCardResponse<R> {
        let Self { spec, switch, keys, settings: fold } = self;
        let (inputs, outputs) = (spec.in_ports.len(), spec.out_ports.len());
        let (width, ports) = (spec.width, card_height(inputs, outputs));
        let rows = fold.as_ref().map_or(0, |fold| fold.rows);
        let full = card_body_height(rows);
        let flat = theme.with_ui_scaling(100);
        let shown = ui.animate("node-card-settings", f32::from(fold.as_ref().is_some_and(|fold| *fold.open)));
        let body = full * shown;
        let hovered = ui.local("node-card-hover", || false);
        let fonts = ui.font_system().clone();
        let detail = spec.show_detail;
        let (mut switched, mut result) = (None, None);
        let stack = ui.stack().w(width + 2.0 * PORT_OVERHANG).h(ports + body);
        let (card, whole) = stack.children_with_response(|ui| {
            // The card shows the focus with its own edge. CPUI's ring would go around the
            // canvas, which is wider than the card.
            let outer = ui.theme();
            let quiet = Theme { ring: outer.ring.alpha(0.0), ..outer };
            let card = ui.with_theme(quiet, |ui| {
                ui.canvas(width + 2.0 * PORT_OVERHANG, ports + body)
                    .focusable()
                    .keys(keys)
                    .track_pointer()
                    .aria_role(Role::Group)
                    .aria_label(spec.title)
                    .aria_description(spec.status_text)
                    .paint(|p| {
                        let spec = CardFrameSpec {
                            hovered: spec.hovered || hovered,
                            focused: spec.focused || p.response().focus_ring() > 0.0,
                            ..spec.clone()
                        };
                        let title_reserve = if fold.is_some() { DISCLOSURE_SIZE } else { 0.0 };
                        let extras = Extras { body, title_reserve, own_switch: detail };
                        paint_frame(p, &fonts, &flat, &spec, extras, draw_icon);
                        if body > 0.0 {
                            let line = Rect::new(PORT_OVERHANG + 12.0, ports, width - 24.0, 1.0);
                            p.rect(line, theme.palette.border);
                        }
                        if !detail {
                            paint_settings_bars(p, &flat, (width, ports), rows, body);
                        }
                    })
            });
            if detail {
                switched = card_switch(ui, spec, switch);
            }
            if let Some(fold) = fold
                && detail
            {
                disclosure(ui, theme, width, fold.label, fold.open);
                if body > 0.0 {
                    let area = ui.stack().absolute().left(PORT_OVERHANG).top(ports).w(width).h(body);
                    let up = crate::widgets::scale(theme);
                    area.overflow_hidden().scale(1.0 / up).children(|ui| {
                        // The theme keeps controls from getting too low at a small scaling.
                        // The card's own size decides that here.
                        let rows = Theme { control_height_sm: CARD_ROW_HEIGHT * up, ..ui.theme() };
                        let column = ui.column().absolute().left(0).top(0).w(width * up).h(full * up);
                        let column = column.px(12.0 * up).py(CARD_BODY_PAD * up).gap(CARD_ROW_GAP * up);
                        result = Some(column.children(|ui| ui.with_theme(rows, settings)));
                    });
                }
            }
            card
        });
        if whole.hovered() != hovered {
            ui.local_mut("node-card-hover", || false, |kept| *kept = whole.hovered());
            ui.request_repaint();
        }
        let (at, scale) = (card.rect(), ui.subtree_scale());
        let zone = ui.pointer().filter(|_| card.hovered()).map(|(x, y)| {
            let at = ((x - at.x) / scale - PORT_OVERHANG, (y - at.y) / scale);
            match hit_test_at(width, at.0, at.1, inputs, outputs) {
                // Without its own switch the card shows a mark that is too small to press.
                CardHitZone::Toggle => CardHitZone::Body,
                zone => zone,
            }
        });
        NodeCardResponse { card, zone, switched, settings: result }
    }
}

// The controls of a card are laid out at the theme's UI scaling and then drawn at the size they
// have at 100%. What they open is not scaled back, so it matches the rest of the screen.

/// CPUI's switch, enlarged to the size [`paint_card_frame`] paints it.
fn card_switch(ui: &mut Ui<'_>, spec: &CardFrameSpec<'_>, name: &str) -> Option<bool> {
    const TRACK: (f32, f32) = (36.0, 20.0);
    // CPUI centers the track in a target wider than the track and the gap of its empty label.
    // The target then ends before the resize strip on the card's edge.
    const TARGET: f32 = 45.0;
    let (base, enlarged) = (ui.theme(), TOGGLE_H / TRACK.1);
    // CPUI's track has one size, but the row around it is as tall as a line of its empty label.
    let scoped = Theme { font_size: TRACK.1 / 2.0, ..base };
    let x = PORT_OVERHANG + spec.width - 12.0 - TOGGLE_W - (TARGET - TRACK.0) / 2.0 * enlarged;
    let place = ui.row().absolute().left(x).top(TOGGLE_Y).w(TARGET * enlarged).h(TOGGLE_H);
    place.scale(enlarged).children(|ui| {
        ui.with_theme(scoped, |ui| {
            let mut on = spec.toggle_on;
            ui.switch(&mut on, "").min_w(TARGET).aria_label(name).response().changed().then_some(on)
        })
    })
}

/// The button that shows and hides the settings. It carries the arrow of [`crate::fold`].
fn disclosure(ui: &mut Ui<'_>, theme: &SegalTheme, width: f32, label: &str, open: &mut bool) {
    let hovered = ui.local("node-card-disclosure", || false);
    let (base, up) = (ui.theme(), crate::widgets::scale(theme));
    let clear = theme.palette.secondary_hover.alpha(0.0);
    let scoped = Theme {
        control_height_sm: DISCLOSURE_SIZE * up,
        muted: theme.palette.secondary_hover,
        muted_foreground: theme.palette.secondary_text,
        // The arrow tells that the settings are open. A pressed fill would tell it twice.
        secondary: if hovered { theme.palette.secondary_hover } else { clear },
        ..base
    };
    let x = PORT_OVERHANG + width - 12.0 - TOGGLE_W - 8.0 - DISCLOSURE_SIZE;
    let y = HEADER_CENTER_Y - DISCLOSURE_SIZE / 2.0;
    let place = ui.stack().absolute().left(x).top(y).w(DISCLOSURE_SIZE).h(DISCLOSURE_SIZE);
    let button = place.scale(1.0 / up).children(|ui| {
        ui.row().absolute().left(0).top(0).children(|ui| {
            ui.with_theme(scoped, |ui| {
                let icon = if *open { IconName::ChevronUp } else { IconName::ChevronDown };
                ui.toggle(open, "").icon(icon).icon_only().small().aria_label(label).tooltip(label).response()
            })
        })
    });
    if button.hovered() != hovered {
        ui.local_mut("node-card-disclosure", || false, |kept| *kept = button.hovered());
        ui.request_repaint();
    }
}

/// Bars where the settings are, for a card too small to read.
fn paint_settings_bars(
    p: &mut cpui::Painter<'_>,
    theme: &SegalTheme,
    (width, top): (f32, f32),
    rows: usize,
    body: f32,
) {
    let (row, pitch) = (CARD_ROW_HEIGHT, CARD_ROW_HEIGHT + CARD_ROW_GAP);
    for i in 0..rows {
        let y = CARD_BODY_PAD + i as f32 * pitch + row / 4.0;
        if y + row / 2.0 <= body {
            let bar = Rect::new(PORT_OVERHANG + 12.0, top + y, width - 24.0, row / 2.0);
            p.rounded(bar, theme.radii.small, theme.palette.border);
        }
    }
}

fn toggle_colors(theme: &SegalTheme, on: bool) -> (Color, Color) {
    let palette = theme.palette;
    if on { (palette.primary, palette.on_primary) } else { (palette.field_border, crate::tokens::SWITCH_THUMB_OFF) }
}

fn paint_card_toggle(p: &mut cpui::Painter<'_>, x: f32, theme: &SegalTheme, on: bool, detail: bool) {
    let (track, thumb) = toggle_colors(theme, on);
    // A single fill keeps fractional zoom from rasterizing an uneven outline.
    p.rounded(Rect::new(x, TOGGLE_Y, TOGGLE_W, TOGGLE_H), TOGGLE_H * 0.5, track);
    if detail {
        let inset = 3.;
        let diameter = TOGGLE_H - 2. * inset;
        let left = if on { TOGGLE_W - diameter - inset } else { inset };
        p.rounded(Rect::new(x + left, TOGGLE_Y + inset, diameter, diameter), diameter * 0.5, thumb);
    }
}

fn paint_port_circle(
    p: &mut cpui::Painter<'_>,
    center: (f32, f32),
    port: &CardPortSpec<'_>,
    card_bg: Color,
    card_alpha: f32,
    focus_color: Color,
) {
    let (r, alpha, filled) = match port.state {
        PortVisualState::Compatible => (PORT_RADIUS_COMPATIBLE, 1.0, true),
        PortVisualState::KeyboardTarget => (PORT_RADIUS_COMPATIBLE + 1.0, 1.0, true),
        PortVisualState::Incompatible => (PORT_RADIUS, INCOMPATIBLE_PORT_OPACITY, port.connected),
        PortVisualState::Normal => {
            (PORT_RADIUS, if port.connected { card_alpha.max(0.75) } else { card_alpha }, port.connected)
        }
    };
    let color = port.color.alpha(alpha);
    if port.state == PortVisualState::KeyboardTarget {
        let halo_r = r + 3.0;
        p.rounded(
            Rect::new(center.0 - halo_r, center.1 - halo_r, halo_r * 2.0, halo_r * 2.0),
            halo_r,
            focus_color.alpha(0.45),
        );
    }
    p.rounded(Rect::new(center.0 - r, center.1 - r, r * 2.0, r * 2.0), r, color);
    if !filled {
        let inner_r = (r - 2.4).max(2.0);
        p.rounded(Rect::new(center.0 - inner_r, center.1 - inner_r, inner_r * 2.0, inner_r * 2.0), inner_r, card_bg);
    }
}

/// Five bars rising to the right. The tallest is as tall as the meter, so the meter's middle
/// is `center_y`. An odd height keeps every edge on a pixel around the half-pixel status line.
fn paint_level_meter(p: &mut cpui::Painter<'_>, x: f32, center_y: f32, level: f32, active: Color, idle: Color) {
    const BARS: usize = 5;
    let bar_w = 3.0;
    let gap = 2.5;
    let (min_h, max_h) = (5.0, 13.0);
    let y = center_y - max_h / 2.0;
    let lit = ((level * BARS as f32).ceil() as usize).min(BARS);
    for i in 0..BARS {
        let bh = min_h + (i as f32) * ((max_h - min_h) / (BARS - 1) as f32);
        let bx = x + (i as f32) * (bar_w + gap);
        let by = y + (max_h - bh);
        p.rounded(Rect::new(bx, by, bar_w, bh), 1.0, if i < lit { active } else { idle.alpha(0.45) });
    }
}

/// Pixel-measured single-line truncation with ellipsis.
pub fn fit_text_width(p: &cpui::Painter<'_>, font: Font, s: &str, max_width: f32) -> String {
    crate::sentence_prefix(s, max_width, |v| p.measure(font, v))
}

pub fn fit_identifier(p: &cpui::Painter<'_>, font: Font, s: &str, max_width: f32) -> String {
    crate::middle_ellipsis(s, max_width, |v| p.measure(font, v))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn card_switch_uses_the_same_track_and_thumb_as_the_list() {
        let mut theme = SegalTheme::dark_studio();
        // A custom palette catches hard-coded copies of the default colors.
        theme.palette.primary = Color::hex(0x623198);
        theme.palette.on_primary = Color::hex(0xfafafe);
        theme.palette.field_border = Color::hex(0x847888);
        let list = theme.to_cpui_theme();
        assert_eq!(toggle_colors(&theme, false), (list.border_strong, list.switch_thumb_off));
        assert_eq!(toggle_colors(&theme, true), (list.accent, list.accent_foreground));
        assert_eq!((TOGGLE_W, TOGGLE_H), (42., 24.));
    }

    #[test]
    fn the_resize_strip_is_centered_on_the_right_edge_and_stops_above_the_ports() {
        for w in [220., 284., 720.] {
            for y in [0., RESIZE_BOTTOM / 2., RESIZE_BOTTOM - 0.5] {
                for dx in [-RESIZE_REACH, 0., RESIZE_REACH] {
                    assert_eq!(hit_test_at(w, w + dx, y, 1, 1), CardHitZone::Resize, "{w} {dx} {y}");
                }
                assert_ne!(hit_test_at(w, w - RESIZE_REACH - 0.5, y, 1, 1), CardHitZone::Resize);
            }
            // The strip gives way to the first output port, whose hit circle starts at 79.
            assert_eq!(hit_test_at(w, w, RESIZE_BOTTOM, 1, 1), CardHitZone::Body);
            assert_eq!(hit_test_at(w, w, 79., 1, 1), CardHitZone::Port { dir: PortDirection::Out, index: 0 });
            // The switch keeps every column the strip does not claim.
            assert_eq!(hit_test_at(w, w - RESIZE_REACH - 0.5, HEADER_CENTER_Y, 1, 1), CardHitZone::Toggle);
        }
        // The grip is drawn across the same edge, in the middle of the strip.
        assert_eq!((RESIZE_BOTTOM - RESIZE_GRIP_H) / 2. + RESIZE_GRIP_H / 2., RESIZE_BOTTOM / 2.);
        const { assert!(RESIZE_GRIP_W / 2. <= RESIZE_REACH && RESIZE_REACH <= PORT_OVERHANG) };
    }

    #[test]
    fn only_the_resize_strip_changes_the_cursor() {
        assert_eq!(CardHitZone::Resize.cursor(), Some(CursorIcon::ResizeHorizontal));
        for zone in [
            CardHitZone::Port { dir: PortDirection::In, index: 0 },
            CardHitZone::Toggle,
            CardHitZone::Title,
            CardHitZone::Body,
        ] {
            assert_eq!(zone.cursor(), None);
        }
    }

    #[test]
    fn the_header_shares_one_center_line() {
        assert_eq!(HEADER_CENTER_Y, TOGGLE_Y + TOGGLE_H / 2.);
        assert_eq!(HEADER_CENTER_Y, ICON_TILE_Y + ICON_TILE_SIZE / 2.);
    }

    #[test]
    fn resizing_moves_ports_and_controls_but_preserves_rows() {
        for w in [220., 284., 720.] {
            assert_eq!(port_center_at(w, PortDirection::Out, 1), (w, 123.));
            assert_eq!(hit_test_at(w, w - 2., 123., 1, 2), CardHitZone::Port { dir: PortDirection::Out, index: 1 });
            assert_eq!(hit_test_at(w, w - 24., 24., 1, 2), CardHitZone::Toggle);
        }
    }

    #[test]
    fn card_height_scales_strictly_with_port_rows_only() {
        assert_eq!(card_height(0, 1), 118.0);
        assert_eq!(card_height(1, 1), 118.0);
        assert_eq!(card_height(2, 0), 144.0);
        assert_eq!(card_height(1, 2), 144.0);
        assert_eq!(card_height(0, 0), 118.0);
    }

    #[test]
    fn port_centers_align_to_card_edges_and_hit_zones_prioritize_ports_then_toggle_then_title() {
        assert_eq!(port_center_local(PortDirection::In, 0), (0.0, 97.0));
        assert_eq!(port_center_local(PortDirection::In, 1), (0.0, 123.0));
        assert_eq!(port_center_local(PortDirection::Out, 0), (CARD_WIDTH, 97.0));
        assert_eq!(port_center_local(PortDirection::Out, 1), (CARD_WIDTH, 123.0));

        assert_eq!(hit_test_card(2.0, 97.0, 1, 1), CardHitZone::Port { dir: PortDirection::In, index: 0 });
        assert_eq!(
            hit_test_card(CARD_WIDTH - 2.0, 123.0, 1, 2),
            CardHitZone::Port { dir: PortDirection::Out, index: 1 }
        );
        assert_eq!(hit_test_card(TOGGLE_X + 10.0, TOGGLE_Y + 10.0, 1, 1), CardHitZone::Toggle);
        assert_eq!(hit_test_card(TITLE_X + 20.0, TITLE_Y + 12.0, 1, 1), CardHitZone::Title);
        assert_eq!(hit_test_card(120.0, 66.0, 1, 1), CardHitZone::Body);

        // When hit radii of two adjacent input ports (y=97 and y=123) overlap at (1, 115),
        // the closer port (index 1, dist 8.1) must win over index 0 (dist 18.0).
        assert_eq!(hit_test_card(1.0, 115.0, 2, 0), CardHitZone::Port { dir: PortDirection::In, index: 1 });
    }

    /// A card on a canvas that zooms, with two settings.
    struct Demo {
        theme: SegalTheme,
        zoom: f32,
        detail: bool,
        on: bool,
        open: bool,
        fields: [u32; 2],
        zone: Option<CardHitZone>,
        presses: usize,
    }
    impl cpui::App for Demo {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let theme = self.theme;
            let port = CardPortSpec {
                id: "image",
                label: "Image",
                color: theme.palette.primary,
                connected: true,
                state: PortVisualState::Normal,
            };
            let spec = CardFrameSpec {
                width: CARD_WIDTH,
                title: "Resize",
                icon_color: theme.palette.primary,
                needs_confirm_badge: false,
                toggle_on: self.on,
                inactive_dimmed: false,
                selected: false,
                multi_selected: false,
                hovered: false,
                focused: false,
                resize_active: false,
                show_detail: self.detail,
                status_tone: CardStatusTone::Inactive,
                status_text: "Ready",
                level_meter: None,
                in_ports: std::slice::from_ref(&port),
                out_ports: std::slice::from_ref(&port),
            };
            let open = self.open;
            ui.stack().fill().scale(self.zoom).children(|ui| {
                ui.row().absolute().left(20).top(10).children(|ui| {
                    let card = NodeCard::new(&spec, "Use Resize").settings("Resize settings", 2, &mut self.open);
                    let shown = card.show(
                        ui,
                        &theme,
                        |_, _, _| {},
                        |ui| {
                            for (value, label) in self.fields.iter_mut().zip(["Width", "Height"]) {
                                crate::property_row(ui, &theme, label, |ui| {
                                    let field = crate::NumberField { label, range: 1..=8192, step: 8, decimals: 0 };
                                    field.show(ui, &theme, value)
                                });
                            }
                        },
                    );
                    self.on = shown.switched.unwrap_or(self.on);
                    self.zone = shown.zone;
                    self.presses += usize::from(shown.card.clicked());
                    assert_eq!(shown.settings.is_some(), self.detail && open);
                });
            });
        }
    }

    struct Stage(cpui::Context, cpui::Offscreen, Demo);
    impl Stage {
        fn new(zoom: f32, detail: bool) -> Self {
            let theme = SegalTheme::default().with_reduced_motion(true);
            let mut ctx = cpui::Context::new(theme.to_cpui_theme());
            ctx.set_window_focused(true);
            let fields = [1600, 900];
            let demo = Demo { theme, zoom, detail, on: true, open: true, fields, zone: None, presses: 0 };
            let mut stage = Self(ctx, cpui::Offscreen::new(900., 700., 1.).unwrap(), demo);
            stage.frame();
            stage
        }
        fn frame(&mut self) {
            for _ in 0..4 {
                self.0.frame(&mut self.1, &mut self.2);
            }
        }
        fn node(&self, label: &str) -> Option<cpui::accesskit::Node> {
            self.0.accessibility().nodes.into_iter().map(|(_, n)| n).find(|n| n.label() == Some(label))
        }
        fn point(&mut self, at: (f32, f32)) {
            self.0.input.pointer = Some(at);
            self.frame();
        }
        /// Clicks a point of the card, counted from its body's top left in graph px.
        fn click(&mut self, (x, y): (f32, f32)) {
            let zoom = self.2.zoom;
            self.point(((20. + PORT_OVERHANG + x) * zoom, (10. + y) * zoom));
            (self.0.input.down, self.0.input.pressed) = (true, true);
            self.frame();
            (self.0.input.down, self.0.input.released) = (false, true);
            self.frame();
        }
    }

    #[test]
    fn settings_change_the_height_and_move_no_port() {
        assert_eq!([0, 1, 3].map(card_body_height), [0., 48., 120.]);
        for zoom in [0.5, 1., 2.] {
            let mut s = Stage::new(zoom, true);
            let height = |s: &Stage| s.node("Resize").unwrap().bounds().unwrap().height() as f32 / zoom;
            assert_eq!(height(&s), card_height(1, 1) + card_body_height(2));
            s.2.open = false;
            s.frame();
            assert_eq!(height(&s), card_height(1, 1));
            // The port is where the painted card has it, at every zoom and in both states.
            for open in [false, true] {
                s.2.open = open;
                let (x, y) = port_center_local(PortDirection::Out, 0);
                s.point(((20. + PORT_OVERHANG + x) * zoom, (10. + y) * zoom));
                assert_eq!(s.2.zone, Some(CardHitZone::Port { dir: PortDirection::Out, index: 0 }), "{zoom} {open}");
            }
        }
    }

    #[test]
    fn ui_scaling_moves_and_resizes_no_control_of_a_card() {
        let bounds = |percent| {
            let mut s = Stage::new(1.5, true);
            s.2.theme = s.2.theme.with_ui_scaling(percent);
            s.0.set_theme(s.2.theme.to_cpui_theme());
            s.frame();
            ["Resize", "Use Resize", "Resize settings", "Width", "Height"].map(|label| {
                let nodes = s.0.accessibility().nodes.into_iter().map(|(_, n)| n);
                let field = nodes.filter(|n| n.label() == Some(label)).filter_map(|n| n.bounds()).next_back();
                let b = field.unwrap_or_else(|| panic!("{label}"));
                // Text has a smallest size, so a field may be taller than its frame at 50%.
                let height = if label.contains("Resize") { b.height() } else { 0. };
                [b.x0, b.y0, b.width(), height]
            })
        };
        let expected = bounds(100);
        for (name, found) in [(50, bounds(50)), (200, bounds(200))] {
            for (a, b) in expected.iter().flatten().zip(found.iter().flatten()) {
                assert!((a - b).abs() <= 3., "{name}%: {expected:?} {found:?}");
            }
        }
    }

    #[test]
    fn each_control_of_a_card_answers_for_itself() {
        for zoom in [1., 1.5] {
            let mut s = Stage::new(zoom, true);
            s.click((TOGGLE_X + 10., HEADER_CENTER_Y));
            assert_eq!((s.2.on, s.2.presses, s.2.zone), (false, 0, None), "the switch");
            let arrow = TOGGLE_X - 8. - DISCLOSURE_SIZE / 2.;
            s.click((arrow, HEADER_CENTER_Y));
            assert_eq!((s.2.open, s.2.presses, s.2.zone), (false, 0, None), "the settings button");
            assert!(s.node("Width").is_none());
            s.click((arrow, HEADER_CENTER_Y));
            assert!(s.2.open);
            s.click((TITLE_X + 10., HEADER_CENTER_Y));
            assert_eq!((s.2.presses, s.2.zone), (1, Some(CardHitZone::Title)));
            // The space between two controls still belongs to the card, which can be dragged there.
            s.click((6., card_height(1, 1) + 20.));
            assert_eq!((s.2.presses, s.2.zone), (2, Some(CardHitZone::Body)));
            // Beside the switch, the edge is still there to resize the card with.
            s.point(((20. + PORT_OVERHANG + CARD_WIDTH - 4.) * zoom, (10. + HEADER_CENTER_Y) * zoom));
            assert_eq!(s.2.zone, Some(CardHitZone::Resize));
            for label in ["Use Resize", "Resize settings"] {
                let b = s.node(label).unwrap().bounds().unwrap();
                assert!(b.width() >= 24. && b.height() >= 23.9, "{label} {b:?}");
            }
        }
    }

    #[test]
    fn tab_goes_from_the_card_through_its_controls() {
        let mut s = Stage::new(1., true);
        let mut order = vec![];
        for _ in 0..3 {
            s.0.input.keys.push(Key::Tab);
            s.frame();
            let tree = s.0.accessibility();
            let focused = tree.nodes.iter().find(|(id, _)| *id == tree.focus).unwrap();
            order.push(focused.1.label().unwrap().to_owned());
        }
        assert_eq!(order, ["Resize", "Use Resize", "Resize settings"]);
        s.0.input.keys.push(Key::Space);
        s.frame();
        assert!(!s.2.open);
    }

    #[test]
    fn a_card_too_small_to_read_declares_no_controls_and_keeps_its_height() {
        let mut s = Stage::new(0.5, false);
        assert!(s.node("Use Resize").is_none() && s.node("Resize settings").is_none() && s.node("Width").is_none());
        let height = s.node("Resize").unwrap().bounds().unwrap().height() as f32;
        assert_eq!(height * 2., card_height(1, 1) + card_body_height(2));
        s.click((TOGGLE_X + 10., HEADER_CENTER_Y));
        assert_eq!((s.2.on, s.2.zone), (true, Some(CardHitZone::Body)));
    }
}
