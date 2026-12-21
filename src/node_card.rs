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

use crate::{SegalTheme, centered_line_top};
use cpui::{Color, CursorIcon, Font, FontSystem, FontWeight, LineCap, Path, Rect, StrokeStyle};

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
    let width = spec.width;
    let toggle_x = width - 12. - TOGGLE_W;
    let palette = theme.palette;
    let h = card_height(spec.in_ports.len(), spec.out_ports.len());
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
    let fitted_title = fit_identifier(p, title_font, spec.title, toggle_x - TITLE_X - 8.);
    let title_y = centered_line_top(fonts, title_font, HEADER_CENTER_Y);
    p.text(title_font, (ox + TITLE_X, title_y), &fitted_title, palette.text.alpha(content_alpha));

    // The switch describes the saved setting even when the workflow is stopped.
    paint_card_toggle(p, ox + toggle_x, theme, spec.toggle_on, spec.show_detail);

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
}
