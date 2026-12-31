//! Segal's tokens for CPUI.
//!
//! Lilac retains its original accent and uses a muted plum neutral scale.
//! [`crate::themes`] derives the preset palettes from their base and accent colors.
//!
//! The brand scale supplies primary actions, selections and focus. The neutral scale
//! supplies backgrounds, text and shadows. Status colors, destructive fills and speaker
//! labels sit outside both scales. [`SegalTheme::to_cpui_theme`] maps these roles to CPUI.

use cpui::{Color, Theme};

use crate::themes::ThemeColors;

/// The fixed off thumb shared by the native switch and the zoomable node card.
pub(crate) const SWITCH_THUMB_OFF: Color = Color::hex(0xffffff);

/// Minimum allowed UI scaling percentage.
pub const UI_SCALING_MIN: i64 = 40;
/// Maximum allowed UI scaling percentage.
pub const UI_SCALING_MAX: i64 = 200;

/// One of the ten steps of a [`SegalScale`]: 50 is the lightest and 900 the darkest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Step {
    S50,
    S100,
    S200,
    S300,
    S400,
    S500,
    S600,
    S700,
    S800,
    S900,
}

impl Step {
    /// The ten steps, from the lightest to the darkest.
    pub const ALL: [Step; 10] = [
        Step::S50,
        Step::S100,
        Step::S200,
        Step::S300,
        Step::S400,
        Step::S500,
        Step::S600,
        Step::S700,
        Step::S800,
        Step::S900,
    ];

    /// The step's number: 50, 100, 200 and so on to 900.
    pub const fn number(self) -> u16 {
        match self {
            Step::S50 => 50,
            Step::S100 => 100,
            Step::S200 => 200,
            Step::S300 => 300,
            Step::S400 => 400,
            Step::S500 => 500,
            Step::S600 => 600,
            Step::S700 => 700,
            Step::S800 => 800,
            Step::S900 => 900,
        }
    }
}

/// Ten colors of one hue, from the lightest ([`Step::S50`]) to the darkest ([`Step::S900`]).
/// Every step keeps the hue of the color the scale comes from and is no more vivid than it
/// (`DESIGN.md` "Colors").
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SegalScale([Color; 10]);

impl SegalScale {
    /// A scale of ten colors, the lightest first.
    pub const fn new(steps: [Color; 10]) -> Self {
        Self(steps)
    }

    /// The color of `step`.
    pub const fn get(self, step: Step) -> Color {
        self.0[step as usize]
    }

    /// The ten colors, the lightest first.
    pub const fn steps(self) -> [Color; 10] {
        self.0
    }
}

/// The colors of a theme: its two scales, and the role each color plays.
/// [`SegalPalette::from_colors`] derives it from two colors, and [`SegalPalette::lilac`] has the
/// brand's own.
///
/// Every role names what the color is for, not how it looks, and takes a step of
/// [`SegalPalette::brand`] or [`SegalPalette::neutral`]; the comment of each role says which.
/// A tint is a step over the ground at a fixed alpha. Only the colors that keep their meaning in
/// every theme are outside the scales: status colors, destructive fills and
/// the speakers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SegalPalette {
    /// The ten steps of the accent color: the primary action, the selection
    /// and the keyboard focus. Step 500 is the accent color of the Lilac theme.
    pub brand: SegalScale,
    /// The ten steps of the base color: the grounds, the edges, the text and the shadows.
    /// Step 700 supplies the canvas in dark themes.
    pub neutral: SegalScale,
    /// Main workspace background (neutral 700, `--vox_canvas`).
    pub canvas: Color,
    /// Navigation rail background (neutral 800, `--vox_rail`).
    pub rail: Color,
    /// Raised surfaces: fields, groups, menus (neutral 600, `--vox_surface`).
    pub surface: Color,
    /// A surface raised over the surface: the selected tab, a quiet button, the fill under the
    /// pointer (neutral 500, `--dark_850_color`).
    pub surface_elevated: Color,
    /// Ground of a modal dialog (neutral 500, `--dark_850_color`).
    pub dialog: Color,
    /// Groove of a progress bar and of a level meter (neutral 400, `--vox_border`).
    pub track: Color,
    /// Hairline dividers between working regions (neutral 400, `--vox_border`).
    pub border: Color,
    /// Edge of a modal dialog (neutral 300, `--vox_field_border`).
    pub dialog_border: Color,
    /// Edge of a field and of every outlined control: a checkbox, a radio, the outline buttons,
    /// and the track of a switch while it is off (neutral 300, `--vox_field_border`, >= 3.5:1 on
    /// the surface).
    pub field_border: Color,
    /// Primary accent fill (brand 500, `--primary_600_color`, Lilac).
    pub primary: Color,
    /// Hovered primary fill (brand 400, `--vox_state_active`).
    pub primary_hover: Color,
    /// Pressed primary fill (brand 600, `--primary_700_color`).
    pub primary_active: Color,
    /// Fill of the selected item of a navigation list (brand 900, `--primary_900_color`); the
    /// text on it reaches 4.5:1.
    pub selected: Color,
    /// Text and icons drawn on a primary Lilac fill (`--vox_on_primary`):
    /// neutral 700, made darker in a theme whose fills need it.
    pub on_primary: Color,
    /// Keyboard focus ring (brand 200, `--vox_focus`).
    pub focus: Color,
    /// Primary body text (neutral 50, `--dark_basic_text_color`, Off-White).
    pub text: Color,
    /// Secondary labels and values (neutral 100, `--vox_secondary_text`).
    pub secondary_text: Color,
    /// Descriptions, helper text and placeholders (neutral 200, `--vox_description_text`).
    pub description_text: Color,
    /// Active readout text, progress and successful operations.
    pub state_active: Color,
    /// Warning text and accent.
    pub state_warning: Color,
    /// Failed text and accent, and the words of a destructive action (`--vox_state_failed`).
    pub state_failed: Color,
    /// Destructive fill under [`SegalPalette::on_danger`]: the title bar's close button
    /// (`--error_bc_color`). The same in every theme.
    pub danger: Color,
    /// Pressed destructive fill (`--error_bc_active_color`). The same in every theme.
    pub danger_active: Color,
    /// Text on a destructive fill (neutral 50).
    pub on_danger: Color,
    /// Positive indicator, shared with active readouts.
    pub success: Color,
    /// Text on success fill (neutral 900).
    pub on_success: Color,
    /// Speaker A..D label colors (`--vox_speaker_a`..`d`): their hues in every theme.
    pub speaker_a: Color,
    pub speaker_b: Color,
    pub speaker_c: Color,
    pub speaker_d: Color,
    /// Informational text and the border of informational readouts.
    pub readout_rule: Color,
    /// Neutral fill under the pointer in lists and on the title bar's buttons (neutral 400,
    /// `--vox_secondary_hover`).
    pub secondary_hover: Color,
    /// Informational readout tint at 16%.
    pub highlight_tint: Color,
    /// Amber tint of a warning readout and the restart badge (the warning color at 15%,
    /// `--vox_warning_tint`).
    pub warning_tint: Color,
    /// Red tint of a failed readout (the failed color at 15%).
    pub failed_tint: Color,
    /// Shadow of popovers and of the widened rail (neutral 900 at 60%): a shadow of the base
    /// color's hue, not black.
    pub shadow: Color,
    /// Backdrop scrim beneath modal dialogs (neutral 900 at 67%, `--dark_1000_color_aa`).
    pub scrim: Color,
    /// Text selection fill (brand 500 at 27%, `--primary_600_color_44`).
    pub selection: Color,
}

/// Colors with a semantic role outside the two ramps.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct KeptColors {
    pub state_active: Color,
    pub info: Color,
    pub state_warning: Color,
    pub state_failed: Color,
    pub danger: Color,
    pub danger_active: Color,
    pub speaker_a: Color,
    pub speaker_b: Color,
    pub speaker_c: Color,
    pub speaker_d: Color,
}

impl KeptColors {
    /// Default status and speaker colors on dark surfaces.
    pub(crate) const LILAC: Self = Self {
        state_active: Color::hex(0x5fcf8c),
        info: Color::hex(0x76d4ff),
        state_warning: Color::hex(0xd4a162),
        state_failed: Color::hex(0xe4938e),
        danger: Color::hex(0xbb4448),
        danger_active: Color::hex(0x9c3938),
        speaker_a: Color::hex(0xcf86e6),
        speaker_b: Color::hex(0xe6a84a),
        speaker_c: Color::hex(0x5fcf8c),
        speaker_d: Color::hex(0xee7f95),
    };
}

/// The alpha of the tints over a ground, and of the scrim, the shadow and the text selection.
const HIGHLIGHT_TINT_ALPHA: f32 = 0x29 as f32 / 255.0;
const STATE_TINT_ALPHA: f32 = 0x26 as f32 / 255.0;
const SHADOW_ALPHA: f32 = 0.60;
const SCRIM_ALPHA: f32 = 0xaa as f32 / 255.0;
const SELECTION_ALPHA: f32 = 0x44 as f32 / 255.0;
/// The alpha of the keyboard focus ring CPUI draws around a control. Over the canvas, the
/// surface, the rail and the raised surface it still reaches 3:1 (`DESIGN.md` "Colors").
pub(crate) const FOCUS_RING_ALPHA: f32 = 0.55;

/// What `tint`, a role drawn with an alpha (such as [`SegalPalette::warning_tint`]), shows over
/// `ground`: the two blended as the renderer draws one over the other. It makes no color of its
/// own, and a part whose ground CPUI does not draw under it (a readout's, a badge's) takes it.
pub fn tint_over(tint: Color, ground: Color) -> Color {
    ground.mix(tint.alpha(1.0), tint.a)
}

impl SegalPalette {
    /// Light palettes assign the canvas to neutral 200, dark ones to neutral 700.
    pub fn is_light(&self) -> bool {
        self.canvas == self.neutral.get(Step::S200)
    }

    /// Canvas behind nodes and wires, at the opposite end of the scale from the text.
    pub fn graph_ground(&self) -> Color {
        if self.is_light() { self.surface_elevated } else { self.neutral.get(Step::S900) }
    }

    /// The Lilac theme's brand scale, built around the original lilac accent.
    pub const LILAC_BRAND: SegalScale = SegalScale::new([
        Color::hex(0xeee8fe), // --primary_100_color
        Color::hex(0xe2d9fe), // --primary_150_color
        Color::hex(0xd9c8fc), // --vox_focus
        Color::hex(0xc8b0fa), // --primary_250_color
        Color::hex(0xb797f8), // --vox_state_active
        Color::hex(0xa47af5), // --primary_600_color: Lilac
        Color::hex(0x9a70ea), // --primary_700_color
        Color::hex(0x7551be), // --primary_750_color
        Color::hex(0x6644ad), // --primary_800_color
        Color::hex(0x4e2888), // --primary_900_color
    ]);

    /// The Lilac theme's neutral scale, derived from Dark Plum.
    pub const LILAC_NEUTRAL: SegalScale = SegalScale::new([
        Color::hex(0xf3f3f4), // --dark_basic_text_color: Off-White
        Color::hex(0xc3c2c3), // --vox_secondary_text
        Color::hex(0x9f9ea0), // --vox_description_text
        Color::hex(0x7c7b7d), // --vox_field_border
        Color::hex(0x414042), // --vox_border
        Color::hex(0x333234), // --dark_850_color
        Color::hex(0x272628), // --vox_surface
        Color::hex(0x1a191b), // --vox_canvas
        Color::hex(0x131213), // --vox_rail
        Color::hex(0x09090a), // --dark_1000_color
    ]);

    /// The original Lilac palette. The saved ID `lilac` now selects Indigo.
    pub const fn lilac() -> Self {
        let neutral = Self::LILAC_NEUTRAL;
        Self::from_scales(Self::LILAC_BRAND, neutral, neutral.get(Step::S700), KeptColors::LILAC)
    }

    /// The former name of [`SegalPalette::LILAC_BRAND`].
    #[deprecated(since = "0.3.0", note = "Dark Studio is now called Lilac: use `LILAC_BRAND`")]
    pub const DARK_STUDIO_BRAND: SegalScale = Self::LILAC_BRAND;

    /// The former name of [`SegalPalette::LILAC_NEUTRAL`].
    #[deprecated(since = "0.3.0", note = "Dark Studio is now called Lilac: use `LILAC_NEUTRAL`")]
    pub const DARK_STUDIO_NEUTRAL: SegalScale = Self::LILAC_NEUTRAL;

    /// The former name of [`SegalPalette::lilac`].
    #[deprecated(
        since = "0.3.0",
        note = "Dark Studio is now called Lilac: use `lilac()`, or `SegalTheme::default().palette` for Graphite"
    )]
    pub const fn dark_studio() -> Self {
        Self::lilac()
    }

    /// Gives every role its step in a dark theme. `on_primary` is the text on the brand fills,
    /// neutral 700 unless a theme's fills need it darker.
    pub(crate) const fn from_scales(
        brand: SegalScale,
        neutral: SegalScale,
        on_primary: Color,
        kept: KeptColors,
    ) -> Self {
        use Step::*;
        Self {
            brand,
            neutral,
            canvas: neutral.get(S700),
            rail: neutral.get(S800),
            surface: neutral.get(S600),
            surface_elevated: neutral.get(S500),
            dialog: neutral.get(S500),
            track: neutral.get(S400),
            border: neutral.get(S400),
            dialog_border: neutral.get(S300),
            field_border: neutral.get(S300),
            primary: brand.get(S500),
            primary_hover: brand.get(S400),
            primary_active: brand.get(S600),
            selected: brand.get(S900),
            on_primary,
            focus: brand.get(S200),
            text: neutral.get(S50),
            secondary_text: neutral.get(S100),
            description_text: neutral.get(S200),
            state_active: kept.state_active,
            state_warning: kept.state_warning,
            state_failed: kept.state_failed,
            danger: kept.danger,
            danger_active: kept.danger_active,
            on_danger: neutral.get(S50),
            success: kept.state_active,
            on_success: neutral.get(S900),
            speaker_a: kept.speaker_a,
            speaker_b: kept.speaker_b,
            speaker_c: kept.speaker_c,
            speaker_d: kept.speaker_d,
            readout_rule: kept.info,
            secondary_hover: neutral.get(S400),
            highlight_tint: kept.info.alpha(HIGHLIGHT_TINT_ALPHA),
            warning_tint: kept.state_warning.alpha(STATE_TINT_ALPHA),
            failed_tint: kept.state_failed.alpha(STATE_TINT_ALPHA),
            shadow: neutral.get(S900).alpha(SHADOW_ALPHA),
            scrim: neutral.get(S900).alpha(SCRIM_ALPHA),
            selection: brand.get(S500).alpha(SELECTION_ALPHA),
        }
    }

    /// Gives every role its step in a light theme. Both scales keep step 50 lightest and step 900
    /// darkest; grounds and surfaces take the light end while text, borders and focus take the
    /// darker end so every role meets the same contrast targets.
    pub(crate) const fn from_light_scales(
        brand: SegalScale,
        neutral: SegalScale,
        on_primary: Color,
        kept: KeptColors,
    ) -> Self {
        use Step::*;
        Self {
            brand,
            neutral,
            canvas: neutral.get(S200),
            rail: neutral.get(S300),
            surface: neutral.get(S100),
            surface_elevated: neutral.get(S50),
            dialog: neutral.get(S50),
            track: neutral.get(S400),
            border: neutral.get(S400),
            dialog_border: neutral.get(S500),
            field_border: neutral.get(S500),
            primary: brand.get(S500),
            primary_hover: brand.get(S400),
            primary_active: brand.get(S600),
            selected: brand.get(S100),
            on_primary,
            focus: brand.get(S800),
            text: neutral.get(S800),
            secondary_text: neutral.get(S700),
            description_text: neutral.get(S600),
            state_active: kept.state_active,
            state_warning: kept.state_warning,
            state_failed: kept.state_failed,
            danger: kept.danger,
            danger_active: kept.danger_active,
            on_danger: neutral.get(S50),
            success: kept.state_active,
            on_success: neutral.get(S50),
            speaker_a: kept.speaker_a,
            speaker_b: kept.speaker_b,
            speaker_c: kept.speaker_c,
            speaker_d: kept.speaker_d,
            readout_rule: kept.info,
            secondary_hover: neutral.get(S400),
            highlight_tint: kept.info.alpha(HIGHLIGHT_TINT_ALPHA),
            warning_tint: kept.state_warning.alpha(STATE_TINT_ALPHA),
            failed_tint: kept.state_failed.alpha(STATE_TINT_ALPHA),
            shadow: neutral.get(S900).alpha(SHADOW_ALPHA),
            scrim: neutral.get(S900).alpha(SCRIM_ALPHA),
            selection: brand.get(S500).alpha(SELECTION_ALPHA),
        }
    }
}

/// Semantic tone for [`crate::status_readout`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadoutTone {
    Info,
    Active,
    Warning,
    Failed,
}

/// The colors drawn together on a status card or its matching badge.
pub(crate) struct ReadoutColors {
    pub rule: Color,
    pub text: Color,
    pub background: Color,
}

/// Identify Graphite in CPUI controls by its projected canvas and primary fill.
pub(crate) fn is_graphite(canvas: Color, primary: Color) -> bool {
    let blue = Color::hex(0x8491d6);
    canvas == Color::hex(0x1e1e1e) && (primary == blue || primary == glass_accent(blue, false))
}

fn glass_accent(accent: Color, light: bool) -> Color {
    accent.mix(if light { Color::hex(0x000000) } else { Color::hex(0xffffff) }, 0.08)
}

impl ReadoutTone {
    pub(crate) fn colors(self, p: &SegalPalette) -> ReadoutColors {
        let (text, tint) = match self {
            Self::Info => (p.readout_rule, p.highlight_tint),
            Self::Active => (p.state_active, p.state_active.alpha(STATE_TINT_ALPHA)),
            Self::Warning => (p.state_warning, p.warning_tint),
            Self::Failed => (p.state_failed, p.failed_tint),
        };
        ReadoutColors { rule: text, text, background: tint_over(tint, p.surface) }
    }
}

/// Spacing scale in logical pixels (`DESIGN.md` front matter).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SegalSpacing {
    pub xsmall: f32,
    pub small: f32,
    pub medium: f32,
    pub large: f32,
    pub section: f32,
}

impl SegalSpacing {
    pub const fn default_scale() -> Self {
        Self { xsmall: 4.0, small: 8.0, medium: 16.0, large: 24.0, section: 40.0 }
    }

    pub fn scaled(self, factor: f32) -> Self {
        Self {
            xsmall: (self.xsmall * factor).round().max(2.0),
            small: (self.small * factor).round().max(4.0),
            medium: (self.medium * factor).round().max(8.0),
            large: (self.large * factor).round().max(12.0),
            section: (self.section * factor).round().max(20.0),
        }
    }
}

/// Corner radii in logical pixels (`DESIGN.md` front matter).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SegalRadii {
    pub hairline: f32,
    pub small: f32,
    pub control: f32,
    pub dialog: f32,
    pub group: f32,
}

impl SegalRadii {
    pub const fn default_scale() -> Self {
        Self { hairline: 2.0, small: 4.0, control: 8.0, dialog: 12.0, group: 12.0 }
    }
}

/// Typography steps in logical pixels (`DESIGN.md` front matter: 1.2rem..2.4rem at 10px base).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SegalTypography {
    pub description: f32,
    pub readout: f32,
    pub body: f32,
    pub subheading: f32,
    pub body_large: f32,
    pub title: f32,
    pub heading: f32,
    pub display: f32,
}

impl SegalTypography {
    pub const fn default_scale() -> Self {
        Self {
            description: 12.0,
            readout: 13.0,
            body: 14.0,
            subheading: 15.0,
            body_large: 16.0,
            title: 18.0,
            heading: 20.0,
            display: 24.0,
        }
    }

    pub fn scaled(self, factor: f32) -> Self {
        Self {
            description: (self.description * factor).round().max(10.0),
            readout: (self.readout * factor).round().max(10.0),
            body: (self.body * factor).round().max(11.0),
            subheading: (self.subheading * factor).round().max(12.0),
            body_large: (self.body_large * factor).round().max(12.0),
            title: (self.title * factor).round().max(14.0),
            heading: (self.heading * factor).round().max(15.0),
            display: (self.display * factor).round().max(18.0),
        }
    }
}

/// Motion timings in seconds (`DESIGN.md`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SegalMotion {
    pub fast: f32,
    pub normal: f32,
    pub reduced: bool,
}

impl SegalMotion {
    pub const fn default_motion() -> Self {
        Self { fast: 0.12, normal: 0.20, reduced: false }
    }

    /// Effective transition duration in seconds (`0.0` when reduced motion is active).
    pub const fn effective_fast(self) -> f32 {
        if self.reduced { 0.0 } else { self.fast }
    }

    /// Effective reveal/panel transition duration in seconds (`0.0` when reduced motion is active).
    pub const fn effective_normal(self) -> f32 {
        if self.reduced { 0.0 } else { self.normal }
    }

    /// Standard ease-out [`cpui::Motion`] for fast control feedback transitions.
    pub fn fast_motion(self) -> cpui::Motion {
        cpui::Motion::new(self.effective_fast())
    }

    /// Standard ease-out [`cpui::Motion`] for reveal, drawer, and panel transitions.
    pub fn normal_motion(self) -> cpui::Motion {
        cpui::Motion::new(self.effective_normal())
    }

    /// Whether continuous foreground motion (indeterminate progress, spinners, active flow)
    /// should advance and request display-refresh frames.
    ///
    /// Pauses under reduced motion, when feedback motion is disabled in the active CPUI theme,
    /// or while the window is not focused.
    pub fn continuous_enabled(self, ui: &cpui::Ui<'_>) -> bool {
        !self.reduced && ui.theme().motion_enabled(cpui::MotionEffect::Feedback) && ui.window_focused()
    }
}

/// Complete Segal for CPUI design token bundle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SegalTheme {
    /// Use glass on controls, panels, bars and dialogs. Defaults to false.
    pub glass: bool,
    pub palette: SegalPalette,
    pub spacing: SegalSpacing,
    pub radii: SegalRadii,
    pub typography: SegalTypography,
    pub motion: SegalMotion,
    pub ui_scaling_percent: i64,
}

impl Default for SegalTheme {
    /// The theme of [`ThemeColors::DEFAULT`], Graphite, at 100% UI scaling.
    fn default() -> Self {
        Self::from_colors(ThemeColors::DEFAULT)
    }
}

impl SegalTheme {
    /// Enable or disable glass without changing the source palette.
    /// CPUI draws a translucent tint, gradients and a soft shadow. It cannot
    /// blur or refract the background.
    #[must_use]
    pub const fn with_glass(mut self, enabled: bool) -> Self {
        self.glass = enabled;
        self
    }

    // Project the same material onto CPUI controls and Segal's custom painters.
    // Keep the source palette, semantic ink and keyboard focus colors intact.
    pub(crate) fn control_palette(&self) -> SegalPalette {
        let mut p = self.palette;
        if self.glass {
            let accent = p.primary;
            let light = p.is_light();
            p.surface = p.surface.mix(accent, 0.07).alpha(0.86);
            p.surface_elevated = p.surface_elevated.mix(accent, 0.12).alpha(0.82);
            p.rail = p.rail.mix(accent, 0.08);
            p.track = p.track.mix(accent, 0.23);
            p.secondary_hover = p.secondary_hover.mix(accent, 0.16);
            p.selected = p.selected.mix(accent, 0.12);
            p.border = p.border.mix(accent, 0.30);
            p.field_border = p.field_border.mix(p.text, 0.22);
            p.primary = glass_accent(accent, light);
            p.shadow = p.shadow.mix(accent, 0.15).alpha(if light { 0.13 } else { 0.32 });
        }
        p
    }

    // Shift the ground away from the status ink, even at the brightest edge.
    fn readout_edge(&self) -> Color {
        if self.palette.is_light() { Color::hex(0xffffff) } else { Color::hex(0x000000) }
    }

    pub(crate) fn alert_background(&self, background: Color) -> Color {
        if self.glass { background.mix(self.readout_edge(), 0.32) } else { background }
    }

    pub(crate) fn readout_gradient(&self) -> cpui::Gradient {
        let edge = self.readout_edge();
        cpui::Gradient::linear(135., edge.alpha(0.40), edge.alpha(0.04))
    }

    // Only the narrow rim carries color. The middle stays clear, including
    // over the label and the native focus indicator.
    pub(crate) fn glass_rim(painter: &mut cpui::Painter<'_>, rect: cpui::Rect, width: f32) {
        use cpui::{ColorStop, FillRule, GradientShape, Path, Rect};
        if rect.w <= width * 2. || rect.h <= width * 2. {
            return;
        }
        let mut rim = Path::new();
        let r = rect.h.min(rect.w) * 0.5;
        rim.rounded_rect(rect, r);
        let inside = Rect::new(rect.x + width, rect.y + width, rect.w - 2. * width, rect.h - 2. * width);
        rim.rounded_rect(inside, r - width);
        let white = Color::hex(0xffffff);
        let stops = [
            ColorStop::new(white.alpha(0.98), 0.),
            ColorStop::new(Color::hex(0x9beaff).alpha(0.68), 0.22),
            ColorStop::new(white.alpha(0.18), 0.52),
            ColorStop::new(Color::hex(0xffb7db).alpha(0.63), 0.78),
            ColorStop::new(white.alpha(0.94), 1.),
        ];
        painter.fill_path_gradient(&rim, FillRule::EvenOdd, GradientShape::Linear(140.), &stops, rect);
    }

    // CPUI owns the sheet and alert styles. Use a denser tint over the scrim
    // so labels behind the modal cannot compete with its contents.
    pub(crate) fn modal_surface(&self) -> Color {
        let p = self.palette;
        if self.glass { p.dialog.mix(p.primary, if p.is_light() { 0.09 } else { 0.14 }).alpha(0.97) } else { p.dialog }
    }

    /// Apply the glass tint and highlight to a flat panel such as a sidebar.
    /// This keeps its layout, border and corners. With glass off, return the original style.
    #[must_use]
    pub fn panel_background(&self, base: cpui::Style) -> cpui::Style {
        if !self.glass {
            return base;
        }
        let p = self.palette;
        let light = p.is_light();
        let white = Color::hex(0xffffff);
        let tint = p.surface.mix(p.primary, if light { 0.06 } else { 0.10 });
        let fill = cpui::Gradient::linear(135., white.alpha(if light { 0.78 } else { 0.14 }), p.primary.alpha(0.09))
            .via(white.alpha(if light { 0.12 } else { 0.01 }))
            .via_at(0.42);
        base.bg(tint.alpha(0.43)).bg_gradient(fill)
    }

    /// Draw a panel around controls. Glass replaces the background, border,
    /// corners and shadow of `base` while keeping the contents opaque.
    /// With glass off, the panel uses `base` unchanged.
    pub fn control_group(&self, ui: &mut cpui::Ui<'_>, base: cpui::Style, body: impl FnOnce(&mut cpui::Ui<'_>)) {
        use cpui::{Gradient, Style};
        if !self.glass {
            ui.container(base).children(body);
            return;
        }
        let p = self.palette;
        let light = p.is_light();
        let white = Color::hex(0xffffff);
        let line = Gradient::linear(90., white.alpha(0.02), white.alpha(0.0))
            .via(white.alpha(if light { 1.0 } else { 0.72 }))
            .via_at(0.22);
        let radius = self.radii.group + 4.;
        let style = self
            .panel_background(base)
            .rounded(radius)
            .border(1., white.alpha(if light { 0.80 } else { 0.16 }))
            .shadow(21., 7., p.shadow.mix(p.primary, 0.08).alpha(if light { 0.21 } else { 0.46 }));
        ui.container(style).children(|ui| {
            let edge = Style::row().absolute().left(radius).right(radius).top(0.).h(1.5).bg_gradient(line);
            ui.container(edge).children(|_| {});
            body(ui);
        });
    }

    /// The Lilac theme at 100% UI scaling.
    pub const fn lilac() -> Self {
        Self {
            glass: false,
            palette: SegalPalette::lilac(),
            spacing: SegalSpacing::default_scale(),
            radii: SegalRadii::default_scale(),
            typography: SegalTypography::default_scale(),
            motion: SegalMotion::default_motion(),
            ui_scaling_percent: 100,
        }
    }

    /// The former name of [`SegalTheme::lilac`].
    #[deprecated(since = "0.3.0", note = "Dark Studio is now called Lilac: use `lilac()`, or `default()` for Graphite")]
    pub const fn dark_studio() -> Self {
        Self::lilac()
    }

    /// Returns a copy with the UI scale set to `percent`, clamped to `40..=200`.
    ///
    /// Each call scales spacing and typography from their defaults, replacing custom
    /// values even at 100%. Apply overrides after scaling. The palette, radii, and
    /// motion settings stay unchanged.
    #[must_use]
    pub fn with_ui_scaling(mut self, percent: i64) -> Self {
        let clamped = percent.clamp(UI_SCALING_MIN, UI_SCALING_MAX);
        let factor = clamped as f32 / 100.0;
        self.ui_scaling_percent = clamped;
        self.spacing = SegalSpacing::default_scale().scaled(factor);
        self.typography = SegalTypography::default_scale().scaled(factor);
        self
    }

    /// Applies the OS or user reduced-motion preference.
    ///
    /// When enabled, [`Self::to_cpui_theme`] sets CPUI's `Theme::motion` to zero.
    /// [`SegalMotion::preset`] still uses [`SegalMotion::fast`] for fades.
    /// [`ConfirmPress`](crate::MotionPreset::ConfirmPress) and
    /// [`DrawAttention`](crate::MotionPreset::DrawAttention) take effect immediately.
    #[must_use]
    pub fn with_reduced_motion(mut self, reduced: bool) -> Self {
        self.motion.reduced = reduced;
        self
    }

    /// Projects Segal tokens onto CPUI's global [`Theme`] so built-in CPUI widgets
    /// (`TextInput`, `Switch`, `Slider`, `Select`, `Button`, `Dialog`, `Tooltip`, `List`)
    /// match the theme.
    ///
    /// CPUI takes its colors from the palette. Glass tints control surfaces without changing
    /// the original theme or the semantic colors.
    /// `docs/design/components/segal-theme.md` lists where CPUI draws each one and what it
    /// stands on, and the tests below check those contrasts in every preset and in the sweep of
    /// the user's own colors. Where one color of CPUI's theme does several jobs, the role is the
    /// one that keeps every job readable; a widget scoped in [`crate::widgets`] narrows it.
    pub fn to_cpui_theme(&self) -> Theme {
        let p = self.control_palette();
        let factor = self.ui_scaling_percent as f32 / 100.0;
        let even = |v: f32| ((v * factor) / 2.0).round().max(12.0) * 2.0;

        Theme {
            background: p.canvas,
            foreground: p.text,
            surface: p.surface,
            // The fill under the pointer: a row of a menu, a list or a fold, the outline and ghost
            // buttons, a toggle. It is also the groove of a slider and a progress bar, as
            // `palette.track` is. A toggle that is on takes `secondary`, a step darker, so on and
            // the pointer over it are two looks.
            muted: p.secondary_hover,
            // Placeholders, icons and descriptions on the surface and the grounds.
            muted_foreground: p.description_text,
            // A field's edge at rest, and CPUI's separators and panel edges. The field's edge
            // must reach 3.5:1 on the surface (`DESIGN.md` "Colors"); a quiet hairline between
            // regions is `widgets::separator`.
            border: p.field_border,
            // CPUI draws the edge of the outline buttons, of a checkbox or radio while it is off,
            // a field's edge under the pointer and the track of a switch while it is off with this
            // one color. The field border is the edge `DESIGN.md` gives every outlined control,
            // and the white knob of a switch that is off (`paint.rs`) still reaches 3:1 on it. A
            // lighter step would leave the knob below 3:1, so a field's edge does not change
            // under the pointer.
            border_strong: p.field_border,
            switch_thumb_off: SWITCH_THUMB_OFF,
            accent: p.primary,
            accent_hover: p.primary_hover,
            accent_active: p.primary_active,
            accent_foreground: p.on_primary,
            secondary: p.surface_elevated,
            secondary_foreground: p.text,
            // CPUI writes errors, the danger rows of a menu and a required field's mark in this
            // color and draws an invalid field's edge with it, so it is the failed color, which
            // reads on every ground. ASTAROT's destructive action is red words on no fill
            // (`DESIGN.md` "Components", `widgets::danger_button`), so CPUI's filled danger
            // button is not used and keeps one color under the pointer and pressed.
            danger: p.state_failed,
            danger_hover: p.state_failed,
            danger_active: p.state_failed,
            // Text on a light fill is the dark text of the primary fill (the app badge's).
            danger_foreground: p.on_primary,
            success: p.success,
            success_foreground: p.on_success,
            warning: p.state_warning,
            warning_foreground: p.on_primary,
            ring: p.focus.alpha(FOCUS_RING_ALPHA),
            shadow: p.shadow,
            scrim: p.scrim,
            // A step lighter than what the panes stand on, so that a hint between two of them shows
            // its edge. On a panel of this very color it takes one more (`widgets::on_raised`).
            tooltip: p.surface_elevated,
            tooltip_foreground: p.text,
            selection: p.selection,
            font_size: self.typography.body,
            font_size_sm: self.typography.description,
            font_size_heading: self.typography.heading,
            font_size_title: self.typography.display,
            text_scale: 1.0,
            radius_sm: self.radii.small,
            radius: if self.glass { self.radii.group } else { self.radii.control },
            // CPUI uses `radius_lg` for popovers and toasts. Both use the control radius.
            // Dialogs use `radii.dialog` in their own scoped theme.
            radius_lg: self.radii.control,
            // Buttons and fields are 40 px high at 100% scaling (`DESIGN.md`, "Components").
            // Compact controls beside a field are 32 px high.
            control_height_sm: even(32.0),
            control_height: even(40.0),
            control_height_lg: even(40.0),
            row_height: even(32.0),
            spacing: self.spacing.small,
            motion: self.motion.effective_fast(),
            motion_effects: cpui::MotionEffects::all(),
            disabled_opacity: 0.5,
        }
    }

    /// Projects this theme onto a [`cpui::Theme`] with tightened control heights for dense
    /// settings pages: 30 px fields and primary buttons, 26 px compact controls and rows
    /// (scaled evenly with UI scaling).
    pub fn to_settings_cpui_theme(&self) -> cpui::Theme {
        let scale = (self.ui_scaling_percent as f32 / 100.0).max(0.4);
        let even = |base: f32| ((base * scale).max(20.0) / 2.0).round() * 2.0;
        cpui::Theme {
            control_height_sm: even(26.0),
            control_height: even(30.0),
            control_height_lg: even(30.0),
            row_height: even(26.0),
            disabled_opacity: if self.palette.is_light() { LIGHT_INACTIVE_OPACITY } else { 0.5 },
            ..self.to_cpui_theme()
        }
    }
}

/// Keep dark ink legible when dimming text against a light surface.
pub(crate) const LIGHT_INACTIVE_OPACITY: f32 = 0.82;

/// Graphite keeps the disabled action neutral even when its enabled fill is blue.
pub(crate) const GRAPHITE_DISABLED_EDGE: Color = Color::hex(0x969696);
pub(crate) const GRAPHITE_DISABLED_LABEL: Color = Color::hex(0xb5b5b5);

/// Opaque fill for a disabled primary action.
pub const DISABLED_PRIMARY: Color = Color::hex(0x3b3c46);
/// Outline for a disabled primary action.
pub const DISABLED_EDGE: Color = Color::hex(0x9294a4);
/// Label for a disabled primary action.
pub const DISABLED_LABEL: Color = Color::hex(0xb0b2c2);

/// Computes the WCAG 2.x contrast ratio (`1.0..=21.0`) between two opaque sRGB colors.
pub fn contrast_ratio(a: Color, b: Color) -> f32 {
    fn relative_luminance(c: Color) -> f32 {
        let linear = |v: f32| {
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * linear(c.r) + 0.7152 * linear(c.g) + 0.0722 * linear(c.b)
    }
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contrast_against_black_matches_known_ratios_in_either_order() {
        let black = Color::hex(0x000000);
        let cases = [
            (0x000000, 1.0),
            (0x0a0a0a, 1.0607054),
            (0x0b0b0b, 1.0669307),
            (0xffffff, 21.0),
            (0xff0000, 5.252),
            (0x00ff00, 15.304),
            (0x0000ff, 2.444),
        ];
        for (hex, expected) in cases {
            let color = Color::hex(hex);
            let ratio = contrast_ratio(black, color);
            assert!((ratio - expected).abs() < 1e-5, "#{hex:06x}: {ratio}");
            assert_eq!(ratio, contrast_ratio(color, black));
        }
    }

    #[test]
    fn lilac_palette_meets_design_md_contrast_targets() {
        let p = SegalPalette::lilac();
        // Text tiers >= 4.5:1 against canvas, surface, and rail.
        for ground in [p.canvas, p.surface, p.rail] {
            assert!(contrast_ratio(p.text, ground) >= 4.5);
            assert!(contrast_ratio(p.secondary_text, ground) >= 4.5);
            assert!(contrast_ratio(p.description_text, ground) >= 4.5);
            assert!(contrast_ratio(p.state_active, ground) >= 4.5);
            assert!(contrast_ratio(p.state_warning, ground) >= 4.5);
            assert!(contrast_ratio(p.state_failed, ground) >= 4.5);
            assert!(contrast_ratio(p.speaker_a, ground) >= 4.5);
            assert!(contrast_ratio(p.speaker_b, ground) >= 4.5);
            assert!(contrast_ratio(p.speaker_c, ground) >= 4.5);
            assert!(contrast_ratio(p.speaker_d, ground) >= 4.5);
        }
        // Text on the primary fill reaches 5:1.
        assert!(contrast_ratio(p.on_primary, p.primary) >= 5.0);
        // Field border reaches >= 3.5:1 on surface and >= 3.0:1 on canvas and rail.
        assert!(contrast_ratio(p.field_border, p.surface) >= 3.5);
        assert!(contrast_ratio(p.field_border, p.canvas) >= 3.0);
        assert!(contrast_ratio(p.field_border, p.rail) >= 3.0);
    }

    #[test]
    fn tint_over_an_opaque_ground_blends_rgb_and_stays_opaque() {
        let ground = Color::hex(0x0000ff);
        let red = Color::hex(0xff0000);
        assert_eq!(tint_over(red.alpha(0.0), ground), ground);
        assert_eq!(tint_over(red.alpha(0.25), ground), Color { r: 0.25, g: 0.0, b: 0.75, a: 1.0 });
        assert_eq!(tint_over(red.alpha(1.0), ground), red);
    }

    #[test]
    fn cpui_theme_projection_preserves_brand_colors_and_scaling() {
        let segal = SegalTheme::lilac().with_ui_scaling(125).with_reduced_motion(true);
        let cpui = segal.to_cpui_theme();
        assert!(cpui.is_dark());
        assert_eq!(cpui.background, SegalPalette::lilac().canvas);
        assert_eq!(cpui.selection, segal.palette.selection);
        assert_eq!(cpui.accent, SegalPalette::lilac().primary);
        assert_eq!(cpui.accent_foreground, SegalPalette::lilac().on_primary);
        assert_eq!(cpui.motion, 0.0);
        assert_eq!(cpui.font_size_sm, 15.0);
        assert_eq!(cpui.font_size, 18.0);
        assert_eq!(cpui.font_size_heading, 25.0);
        assert_eq!(cpui.font_size_title, 30.0);
        assert!(cpui.spacing > SegalSpacing::default_scale().small);
    }

    #[test]
    fn controls_and_panels_take_the_sizes_of_design_md() {
        let at = |percent: i64| SegalTheme::lilac().with_ui_scaling(percent).to_cpui_theme();
        let normal = at(100);
        // A button and a field are 40 px high, and the compact ones beside a field 32 px.
        assert_eq!((normal.control_height_sm, normal.control_height, normal.control_height_lg), (32.0, 40.0, 40.0));
        assert_eq!((at(40).row_height, normal.row_height, at(200).row_height), (24.0, 32.0, 64.0));
        // Controls, popovers and toasts take the control radius.
        assert_eq!((normal.radius_sm, normal.radius, normal.radius_lg), (4.0, 8.0, 8.0));
        assert_eq!((at(200).control_height_sm, at(200).control_height), (64.0, 80.0));
        // At the smallest scaling a control can still be hit, and every height is even, which
        // keeps centered text off half pixels.
        for percent in [40, 70, 90, 110, 125, 150, 175, 200] {
            let t = at(percent);
            for height in [t.control_height_sm, t.control_height, t.control_height_lg, t.row_height] {
                assert!(height >= 24.0 && height % 2.0 == 0.0, "{height} at {percent}%");
            }
            assert!(t.control_height_sm <= t.control_height && t.control_height <= t.control_height_lg);
        }
    }

    #[test]
    fn repeated_ui_scaling_is_absolute_and_reversible() {
        let original =
            SegalTheme::from_colors(crate::ThemeColors::from_rgb(0x10272b, 0x3fc8c2)).with_reduced_motion(true);
        let mut theme = original;
        for percent in [40, 200, 125, 125] {
            theme = theme.with_ui_scaling(percent);
            assert_eq!(theme, original.with_ui_scaling(percent), "{percent}%");
        }
        assert_eq!(theme.with_ui_scaling(100), original);
    }

    #[test]
    fn ui_scaling_clamps_to_safe_bounds() {
        let theme = SegalTheme::lilac();
        for (percent, bound) in [(5, UI_SCALING_MIN), (999, UI_SCALING_MAX)] {
            let scaled = theme.with_ui_scaling(percent);
            assert_eq!(scaled.ui_scaling_percent, bound);
            assert_eq!(scaled, theme.with_ui_scaling(bound), "{percent}%");
        }
    }

    #[test]
    fn motion_tokens_provide_consistent_durations_and_continuous_gate() {
        let normal = SegalMotion::default_motion();
        assert_eq!(normal.effective_fast(), 0.12);
        assert_eq!(normal.effective_normal(), 0.20);
        assert_eq!(normal.fast_motion(), cpui::Motion::new(0.12));
        assert_eq!(normal.normal_motion(), cpui::Motion::new(0.20));

        let reduced = SegalMotion { reduced: true, ..normal };
        assert_eq!(reduced.effective_fast(), 0.0);
        assert_eq!(reduced.effective_normal(), 0.0);
        assert_eq!(reduced.fast_motion(), cpui::Motion::new(0.0));
        assert_eq!(reduced.normal_motion(), cpui::Motion::new(0.0));

        struct Probe {
            theme: SegalTheme,
            enabled: bool,
        }
        impl cpui::App for Probe {
            fn ui(&mut self, ui: &mut cpui::Ui<'_>) {
                self.enabled = self.theme.motion.continuous_enabled(ui);
            }
        }
        let check = |theme: SegalTheme, cpui_theme: cpui::Theme, focused: bool| {
            let mut ctx = cpui::Context::new(cpui_theme);
            ctx.set_window_focused(focused);
            let mut target = cpui::Offscreen::new(64.0, 32.0, 1.0).unwrap();
            let mut app = Probe { theme, enabled: false };
            let _ = ctx.frame(&mut target, &mut app);
            app.enabled
        };

        let base = SegalTheme::lilac();
        assert!(check(base, base.to_cpui_theme(), true));
        assert!(!check(base, base.to_cpui_theme(), false));
        assert!(!check(base.with_reduced_motion(true), base.with_reduced_motion(true).to_cpui_theme(), true));
        assert!(!check(base, base.to_cpui_theme().with_motion_effect(cpui::MotionEffect::Feedback, false), true,));
    }

    #[test]
    fn dense_settings_and_graph_roles_follow_each_preset() {
        for preset in crate::ALL_PRESETS {
            let theme = SegalTheme::from_colors(preset.colors);
            let light = preset.colors.is_light();
            let p = theme.palette;
            assert_eq!(p.is_light(), light, "{}", preset.id);
            assert_eq!(p.graph_ground(), if light { p.surface_elevated } else { p.neutral.get(Step::S900) });
            for (percent, small, field) in [(40, 20., 20.), (100, 26., 30.), (125, 32., 38.), (200, 52., 60.)] {
                let scaled = theme.with_ui_scaling(percent);
                let t = scaled.to_settings_cpui_theme();
                assert_eq!((t.control_height_sm, t.row_height), (small, small));
                assert_eq!((t.control_height, t.control_height_lg), (field, field));
                assert_eq!(t.disabled_opacity, if light { 0.82 } else { 0.5 });
                assert_eq!(t.accent, scaled.to_cpui_theme().accent);
            }
        }
    }

    #[test]
    fn disabled_action_contrast() {
        assert!(contrast_ratio(DISABLED_LABEL, DISABLED_PRIMARY) >= 5.2);
        assert!(contrast_ratio(DISABLED_EDGE, DISABLED_PRIMARY) >= 3.5);
        let palette = SegalPalette::lilac();
        for ground in [palette.surface_elevated, palette.surface, palette.canvas, palette.rail] {
            assert!(contrast_ratio(DISABLED_EDGE, ground) >= 3.0);
        }
    }
}
