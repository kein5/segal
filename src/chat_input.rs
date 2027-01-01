//! Conversation input. The host owns drafts, audio sessions and device discovery.
use crate::cpui::{IconName, Ui};
use crate::{EditMode, ReadoutTone, SegalTheme, combobox, round_action, status_readout, textarea};

/// Labels and choices supplied by the application. Suggestions fill an empty draft.
#[derive(Clone, Copy)]
pub struct PromptInput<'a> {
    pub label: &'a str,
    pub send: &'a str,
    pub stop: &'a str,
    pub suggestions: &'a [&'a str],
    pub sending: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PromptAction {
    Send,
    Stop,
}

/// Enter inserts a newline. Only the action button submits the draft.
/// Keep the draft until the host acknowledges delivery.
pub fn prompt_input(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    draft: &mut String,
    options: PromptInput<'_>,
) -> Option<PromptAction> {
    let composing = !ui.input().preedit.is_empty();
    let mut action = None;
    ui.column().w_fill().gap(theme.spacing.small).children(|ui| {
        let mut suggested = false;
        if !options.sending && draft.is_empty() && !composing && !options.suggestions.is_empty() {
            ui.flow().w_fill().gap(theme.spacing.xsmall).children(|ui| {
                for (index, suggestion) in options.suggestions.iter().enumerate() {
                    ui.key(index, |ui| {
                        if ui.button(*suggestion).small().outline().clicked() {
                            draft.push_str(suggestion);
                            suggested = true;
                        }
                    });
                }
            });
        }
        ui.row().w_fill().items_center().gap(theme.spacing.small).children(|ui| {
            ui.key("draft", |ui| {
                let mode = if options.sending { EditMode::ReadOnly } else { EditMode::Editable };
                let field = textarea(ui, theme, options.label, draft, 2, mode);
                if suggested {
                    ui.focus(&field);
                }
            });
            let (icon, label, event, disabled) = if options.sending {
                (IconName::Stop, options.stop, PromptAction::Stop, false)
            } else {
                (IconName::Send, options.send, PromptAction::Send, composing || suggested || draft.trim().is_empty())
            };
            if round_action(ui, icon, label, disabled).clicked() {
                action = Some(event);
            }
        });
    });
    action
}

/// Only the host can promote an interim transcript to a reviewable result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpeechState<'a> {
    Idle,
    Listening(&'a str),
    Processing,
    Review { transcript: &'a str, playing: bool },
    Failed(&'a str),
    Unavailable(&'a str),
}

#[derive(Clone, Copy)]
pub struct SpeechLabels<'a> {
    pub start: &'a str,
    pub listening: &'a str,
    pub finish: &'a str,
    pub processing: &'a str,
    pub cancel: &'a str,
    pub retry: &'a str,
    pub play: &'a str,
    pub stop: &'a str,
    pub insert: &'a str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpeechAction {
    Start,
    Finish,
    Cancel,
    Play,
    Stop,
    Insert,
}

/// Render the current recording state and return an intent. On Cancel, discard the
/// recording and ignore late results. On Insert, edit the draft without submitting it.
pub fn speech_input(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    state: SpeechState<'_>,
    labels: SpeechLabels<'_>,
) -> Option<SpeechAction> {
    use SpeechAction as A;
    use SpeechState as S;
    let mut action = None;
    ui.column().w_fill().gap(theme.spacing.small).children(|ui| {
        match state {
            S::Listening(partial) => {
                ui.row().items_center().gap(theme.spacing.xsmall).children(|ui| {
                    ui.icon(IconName::Mic).size(theme.typography.body).text_color(theme.palette.primary);
                    ui.text(labels.listening).text_sm();
                });
                if !partial.is_empty() {
                    ui.text(partial).w_fill().text_color(theme.palette.description_text);
                }
            }
            S::Review { transcript, .. } => {
                ui.text(transcript).w_fill();
            }
            S::Processing => status_readout(ui, theme, ReadoutTone::Info, labels.processing),
            S::Failed(reason) | S::Unavailable(reason) => status_readout(ui, theme, ReadoutTone::Failed, reason),
            S::Idle => {}
        }
        ui.flow().w_fill().items_center().gap(theme.spacing.small).children(|ui| {
            let mut button = |ui: &mut Ui<'_>, event: A, label: &str, icon: IconName, disabled: bool| {
                if ui.button(label).outline().icon(icon).disabled(disabled).clicked() {
                    action = Some(event);
                }
            };
            match state {
                S::Idle => button(ui, A::Start, labels.start, IconName::Mic, false),
                S::Unavailable(_) => button(ui, A::Start, labels.start, IconName::MicOff, true),
                S::Failed(_) => button(ui, A::Start, labels.retry, IconName::Mic, false),
                S::Listening(_) => button(ui, A::Finish, labels.finish, IconName::Stop, false),
                S::Processing => {}
                S::Review { transcript, playing } => {
                    if playing {
                        button(ui, A::Stop, labels.stop, IconName::Stop, false);
                    } else {
                        button(ui, A::Play, labels.play, IconName::Play, false);
                    }
                    button(ui, A::Insert, labels.insert, IconName::Check, playing || transcript.trim().is_empty());
                }
            }
            if !matches!(state, S::Idle | S::Unavailable(_)) && ui.button(labels.cancel).ghost().clicked() {
                action = Some(A::Cancel);
            }
        });
    });
    action
}

/// A stable device ID and its last known display name. IDs must be unique.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Microphone {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MicStatus {
    Unselected,
    Available,
    Missing,
    Changed,
}

/// Search the live list. A disconnected selection stays visible until the user
/// picks a replacement. Never open a device as a side effect of rendering.
pub fn mic_selector(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    label: &str,
    placeholder: &str,
    missing: &str,
    selected: &mut Option<Microphone>,
    devices: &[Microphone],
) -> MicStatus {
    let mut status = MicStatus::Unselected;
    ui.column().w_fill().gap(theme.spacing.xsmall).children(|ui| {
        let options: Vec<_> = devices.iter().map(|d| (Some(d.id.as_str()), d.name.as_str())).collect();
        let mut id = selected.as_ref().map(|d| d.id.as_str());
        let changed = combobox(ui, theme, label, placeholder, &mut id, &options).changed();
        if let Some(device) = devices.iter().find(|d| Some(d.id.as_str()) == id) {
            if changed || selected.as_ref() != Some(device) {
                *selected = Some(device.clone());
            }
            status = if changed { MicStatus::Changed } else { MicStatus::Available };
        } else if let Some(device) = selected {
            status = MicStatus::Missing;
            status_readout(ui, theme, ReadoutTone::Warning, &format!("{} · {}", device.name, missing));
        } else if devices.is_empty() {
            status_readout(ui, theme, ReadoutTone::Warning, missing);
        }
    });
    status
}
