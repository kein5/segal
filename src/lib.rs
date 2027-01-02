//! Segal is a design system for CPUI. The default feature selects CPUI 0.5.0.
//! For CPUI 0.4.1 through 0.4.3, disable default features and enable `cpui-04`.
//! Use [`segal_cpui::cpui`](cpui) to access the same types as Segal.
//!
//! Apply the same theme to CPUI controls and Segal widgets.
//!
//! ```
//! use segal_cpui::{cpui, FontConfig, SegalTheme};
//!
//! let theme = SegalTheme::default();
//! let options = cpui::Options::new("Settings")
//!     .theme(theme.to_cpui_theme())
//!     .fonts(FontConfig::default().to_cpui_font_set());
//! ```
//!
//! [`SegalTheme`] defines colors, typography, spacing, radii and motion.
//! [`themes`] provides twelve presets (six dark and six light) and derives palettes from custom colors.
//! [`fonts`] uses system fonts by default. Applications can supply their own fonts.
//!
//! Use [`components`] and [`setting_surface`] for responsive settings rows and status displays,
//! [`widgets`] for themed controls, [`mod@named_choice`] for searchable options with hidden aliases,
//! [`mod@working_field`] for in-field loading states and [`conversation`] for message views.
//! [`compact_controls`], [`compact_text`], [`state_mark`] and [`mod@step_meter`] fit tools, long
//! names, state rings and progress on one line, and [`waterfall`] shows when each task ran.
//! [`item_list`] shows rows with a switch and a [`point_menu`] above a pinned status card.
//! [`node_card`] shows and measures a graph node, and [`graph_canvas`] pans and zooms over cards
//! and wires. [`workspace`] and [`tool_strip`] put floating tools, islands, a status bar and a
//! details panel around it, [`property`] fills panels with compact fields, and [`command_list`]
//! searches grouped actions.
//! [`theme_preview`] draws a palette as a miniature interface. [`title_bar`] draws window frames
//! and controls for undecorated windows.
//! [`motion`] samples animation curves as the application advances each frame.

extern crate self as segal_cpui;

#[cfg(all(feature = "cpui-04", feature = "cpui-05"))]
compile_error!("choose one CPUI version: disable default features to use cpui-04");
#[cfg(not(any(feature = "cpui-04", feature = "cpui-05")))]
compile_error!("enable cpui-05 (default) or cpui-04");

#[cfg(all(feature = "cpui-04", not(feature = "cpui-05")))]
pub extern crate cpui04 as cpui;
#[cfg(feature = "cpui-05")]
pub extern crate cpui05 as cpui;

#[cfg(feature = "cpui-05")]
mod chat_input;
#[cfg(feature = "cpui-05")]
pub use chat_input::{
    MicStatus, Microphone, PromptAction, PromptInput, SpeechAction, SpeechLabels, SpeechState, mic_selector,
    prompt_input, speech_input,
};
mod color;
mod dates;
pub use dates::{DateOptions, calendar, calendar_range, date_picker, date_range_picker};
pub mod command_list;
pub mod compact_controls;
pub mod compact_text;
pub mod components;
pub mod conversation;
pub mod declarative;
pub mod fonts;
pub mod graph_canvas;
#[cfg(feature = "cpui-05")]
mod indicators;
pub mod item_list;
pub mod motion;
pub mod named_choice;
pub mod node_card;
pub mod point_menu;
pub mod preview_card;
pub mod property;
#[cfg(test)]
mod rules;
pub mod setting_surface;
pub mod state_mark;
pub mod step_meter;
pub mod theme_preview;
pub mod themes;
pub mod title_bar;
pub mod tokens;
pub mod tool_strip;
pub mod waterfall;
pub mod widgets;
#[cfg(feature = "cpui-05")]
pub use indicators::{copy_button, labeled_separator, popconfirm, progress_ring, rating, statistic, timeline};
pub mod working_field;
pub mod workspace;

pub use command_list::{CommandItem, CommandLabels, CommandList};
pub use compact_controls::{IconTools, notification_button, percent_slider};
pub use compact_text::{centered_line_top, identifier_label, middle_ellipsis, sentence_prefix};
pub use components::{
    BadgeStyle, NARROW_BREAKPOINT, ReadoutTone, RowDescription, RowInteraction, SETTING_CONTENT_MAX_WIDTH_BASE,
    TrailingControl, badge, card, compact_field_row, lead_description, loading_readout, page_header, restart_offer,
    section_header, setting_content_max_width, setting_group, setting_group_with_hint, setting_row,
    setting_row_label_width, setting_row_trailing, setting_row_trailing_with_lead, setting_row_with_focus,
    setting_row_with_lead, setting_toggle_row, setting_toggle_row_with_lead, state_chip, status_alert, status_badge,
    status_banner, status_readout, text_link, text_link_if, trailing_row_label_width,
};
pub use conversation::{
    action_row, empty_search, history_message, message_bubble, message_scroller, round_action, search_field,
    shortcut_hint,
};
pub use declarative::{style, view};
pub use fonts::{
    DEFAULT_LINUX_UI_FONTS, DEFAULT_MACOS_UI_FONTS, DEFAULT_MONO_FONTS, DEFAULT_WINDOWS_UI_FONTS, FontConfig,
    FontStrategy, PRESET_JAPANESE_FAMILIES, PackagedFont, chosen_family, packaged_font,
};
pub use graph_canvas::{GraphCanvas, GraphCanvasResponse, GraphView, Wire, WireShape, WireState};
pub use item_list::{
    ItemCommand, ItemConfirmation, ItemEvent, ItemFace, ItemLabels, ItemLine, ItemList, ItemRow, StatusCard,
    StatusLine, item_name_room, item_sidebar_width, list_detail,
};
pub use motion::{MotionCurve, MotionPreset, MotionSpec, MotionValues, Playback};
pub use named_choice::{NamedOption, named_choice};
pub use point_menu::{PointMenu, PointMenuItem, PointMenuResult};
pub use preview_card::preview_card;
pub use property::{NumberField, property_row};
pub use state_mark::{ItemMark, mark_turn, paint_item_mark, paint_mark_in};
pub use step_meter::step_meter;
pub use themes::{ALL_PRESETS, CUSTOM_PRESET, DEFAULT_PRESET, PRESETS, ThemeColors, ThemePreset};
pub use title_bar::{
    TITLE_BAR_BUTTON_WIDTH_BASE, TITLE_BAR_HEIGHT_BASE, TitleBarActions, TitleBarButton, TitleBarConfig,
    TitleBarLabels, TitleBarMetrics, TitleBarPointer, TitleBarState, window_border_color, window_frame,
};
pub use tokens::{
    SegalMotion, SegalPalette, SegalRadii, SegalScale, SegalSpacing, SegalTheme, SegalTypography, Step, UI_SCALING_MAX,
    UI_SCALING_MIN, contrast_ratio, tint_over,
};
pub use tool_strip::{ToolStrip, island_cell, island_command, island_height, tool_island};
pub use waterfall::{SpanKind, Waterfall, WaterfallLane, WaterfallSpan, shared_axis, waterfall_strip};
pub use widgets::popover;
pub use widgets::select;
pub use widgets::{
    AvatarSize, ConfirmDialog, DangerButton, DialogOptions, DialogSize, EditMode, RadioLayout,
    SIDEBAR_COMPACT_WIDTH_BASE, SIDEBAR_WIDTH_BASE, SidebarEntry, SkeletonShape, SpinnerPattern, SpinnerSize,
    SwitchOptions, ToastPlacement, ToastTone, Tooltip, avatar, checkbox, combobox, confirm_dialog, danger_button,
    danger_theme, dialog, dialog_footer, dialog_with, fading_tab_panel, focus_when_shown, fold, fold_with_hint, group,
    history_skeleton, idle_danger_theme, input, kbd, named_primary, on_raised, place_toasts, primary_action, progress,
    radio_group, scaled_switch, separator, settings_command, sidebar, sidebar_action, sidebar_compact_width,
    sidebar_entry, sidebar_group, sidebar_group_rule, sidebar_group_with_action, sidebar_item, sidebar_width, skeleton,
    slider, spinner, spinner_with_color, spinner_with_pattern, tab_panel, table, tabs, textarea, toast, tooltip,
    vertical_separator,
};
pub use widgets::{EmptyKind, empty};
pub use widgets::{FieldOptions, field};
pub use widgets::{MenuItemOptions, context_menu, dropdown_menu, menu_heading, menu_item, menu_separator};
pub use widgets::{Segment, segmented};
pub use widgets::{SheetEdge, sheet, sheet_footer};
pub use widgets::{ToggleOptions, toggle};
pub use working_field::{FieldWork, working_field};
pub use workspace::{
    DETAIL_PANEL_WIDTH_BASE, DetailPanel, DetailPanelResponse, ToolAxis, bottom_bar, detail_panel_width, tool_panel,
    tool_panel_cell, tool_panel_divider,
};

pub use theme_preview::{
    THEME_CARD_WIDTH_BASE, THEME_PREVIEW_HEIGHT_BASE, ThemeCardResponse, ThemePreviewCard, paint_theme_preview,
    theme_preview_card,
};
