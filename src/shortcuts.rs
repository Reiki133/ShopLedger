use super::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Action {
    Invoice, Estimate, Purchase, Customer, Supplier,
    Overview, Invoices, Employees,
    NewTab, CloseTab, NextTab, Back, Forward, Search, Fullscreen, Print,
}

pub(crate) type Bindings = BTreeMap<Action, Option<Chord>>;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Chord {
    key: String,
    ctrl: bool,
    alt: bool,
    shift: bool,
    cmd: bool,
}

impl Chord {
    fn new(key: Key, modifiers: Modifiers) -> Self {
        Self {
            key: key.name().into(),
            ctrl: modifiers.ctrl || (!cfg!(target_os = "macos") && modifiers.command && !modifiers.mac_cmd),
            alt: modifiers.alt,
            shift: modifiers.shift,
            cmd: modifiers.mac_cmd || (cfg!(target_os = "macos") && modifiers.command),
        }
    }

    pub(super) fn label(&self) -> String {
        let mut parts = Vec::new();
        for (enabled, label) in [(self.ctrl, "Ctrl"), (self.alt, "Alt"), (self.shift, "Shift"), (self.cmd, "Cmd")] {
            if enabled { parts.push(label); }
        }
        parts.push(&self.key);
        parts.join("+")
    }

    fn assignable(&self) -> bool {
        let Some(key) = Key::from_name(&self.key) else { return false };
        let function_key = self.key.strip_prefix('F').is_some_and(|n| n.parse::<u8>().is_ok());
        if !(self.ctrl || self.alt || self.cmd || function_key) || key == Key::Escape {
            return false;
        }
        // Leave text editing, selection, and clipboard commands to the focused widget.
        if (self.ctrl || self.cmd) && !self.alt && matches!(key,
            Key::A | Key::C | Key::V | Key::X | Key::Y | Key::Z | Key::ArrowLeft | Key::ArrowRight
            | Key::ArrowUp | Key::ArrowDown | Key::Backspace | Key::Delete | Key::Home | Key::End | Key::Insert)
        {
            return false;
        }
        true
    }
}

impl Action {
    pub(super) const ALL: [Self; 16] = [Self::Invoice, Self::Estimate, Self::Purchase, Self::Customer,
        Self::Supplier, Self::Overview, Self::Invoices, Self::Employees, Self::NewTab, Self::CloseTab,
        Self::NextTab, Self::Back, Self::Forward, Self::Search, Self::Fullscreen, Self::Print];

    fn label(self) -> &'static str {
        match self {
            Self::Invoice => "New invoice", Self::Estimate => "New estimate", Self::Purchase => "New purchase",
            Self::Customer => "New customer", Self::Supplier => "New supplier", Self::Overview => "Open Overview",
            Self::Invoices => "Open Invoices & estimates", Self::Employees => "Open Employees",
            Self::NewTab => "New workspace tab", Self::CloseTab => "Close workspace tab",
            Self::NextTab => "Next workspace tab", Self::Back => "Back", Self::Forward => "Forward",
            Self::Search => "Focus global search", Self::Fullscreen => "Toggle record fullscreen",
            Self::Print => "Prepare selected invoice to print",
        }
    }

    fn default_binding(self) -> Option<Chord> {
        let command = if cfg!(target_os = "macos") { Modifiers::MAC_CMD } else { Modifiers::CTRL };
        let (key, mods) = match self {
            Self::Invoice => (Key::I, Modifiers::CTRL),
            Self::NewTab => (Key::T, command), Self::CloseTab => (Key::W, command),
            Self::NextTab => (Key::Tab, Modifiers::CTRL), Self::Back => (Key::ArrowLeft, Modifiers::ALT),
            Self::Forward => (Key::ArrowRight, Modifiers::ALT), Self::Search => (Key::L, command),
            Self::Fullscreen => (Key::F11, Modifiers::NONE), Self::Print => (Key::P, command),
            _ => return None,
        };
        Some(Chord::new(key, mods))
    }

    pub(super) fn binding(self, bindings: &Bindings) -> Option<Chord> {
        bindings.get(&self).cloned().unwrap_or_else(|| self.default_binding())
    }
}

impl ShopApp {
    pub(super) fn shortcut_action(&mut self, ctx: &Context) -> Option<Action> {
        if self.page != 8 || self.settings_tab != 3 || !self.dialog.is_empty() {
            self.shortcut_capture = None;
        }
        if let Some(action) = self.shortcut_capture {
            let key = ctx.input_mut(|input| {
                let key = input.events.iter().find_map(|event| match event {
                    Event::Key { key, modifiers, pressed: true, repeat: false, .. } => Some((*key, *modifiers)),
                    _ => None,
                });
                if key.is_some() {
                    input.events.retain(|event| !matches!(event,
                        Event::Key { pressed: true, .. } | Event::Text(_) | Event::Copy | Event::Cut | Event::Paste(_)));
                }
                key
            });
            if let Some((key, modifiers)) = key {
                if key == Key::Escape {
                    self.shortcut_capture = None;
                    self.error.clear();
                } else {
                    let chord = Chord::new(key, modifiers);
                    if !chord.assignable() {
                        self.error = "Use a function key or a key with Ctrl, Alt, or Cmd. Standard text editing shortcuts are reserved.".into();
                    } else {
                        self.save_shortcut(action, Some(Some(chord)));
                    }
                }
            }
            return None;
        }

        ctx.input_mut(|input| {
            let (index, action) = input.events.iter().enumerate().find_map(|(index, event)| {
                match event {
                    Event::PointerButton { button: PointerButton::Extra1, pressed: true, .. } => return Some((index, Action::Back)),
                    Event::PointerButton { button: PointerButton::Extra2, pressed: true, .. } => return Some((index, Action::Forward)),
                    _ => {}
                }
                let Event::Key { key, modifiers, pressed: true, repeat: false, .. } = event else { return None };
                let chord = Chord::new(*key, *modifiers);
                Action::ALL.into_iter().find(|action| action.binding(&self.work.companies.shortcuts).as_ref() == Some(&chord))
                    .map(|action| (index, action))
            })?;
            input.events.remove(index);
            Some(action)
        })
    }

    fn shortcut_conflict(&self, action: Action, chord: Option<&Chord>) -> Option<Action> {
        let chord = chord?;
        Action::ALL.into_iter().find(|other| *other != action
            && other.binding(&self.work.companies.shortcuts).as_ref() == Some(chord))
    }

    fn save_shortcut(&mut self, action: Action, value: Option<Option<Chord>>) {
        let effective = value.clone().unwrap_or_else(|| action.default_binding());
        if let Some(other) = self.shortcut_conflict(action, effective.as_ref()) {
            self.error = format!("That shortcut is already assigned to {}.", other.label());
            return;
        }
        let mut companies = self.work.companies.clone();
        if let Some(value) = value { companies.shortcuts.insert(action, value); }
        else { companies.shortcuts.remove(&action); }
        match companies.save() {
            Ok(()) => {
                self.work.companies = companies;
                self.shortcut_capture = None;
                self.error.clear();
                self.notice = "Keyboard shortcut saved".into();
            }
            Err(error) => self.error = format!("Could not save keyboard shortcut: {error}"),
        }
    }

    pub(super) fn shortcut_settings(&mut self, ui: &mut Ui) {
        card().show(ui, |ui| {
            ui.heading("Keyboard shortcuts");
            muted(ui, "Shortcuts are saved on this computer and apply to every company. Choose Change, then press the shortcut. Escape cancels.");
            for action in Action::ALL {
                ui.push_id(action.label(), |ui| ui.horizontal_wrapped(|ui| {
                    ui.label(action.label());
                    let binding = action.binding(&self.work.companies.shortcuts);
                    ui.strong(binding.as_ref().map_or_else(|| "Not assigned".into(), Chord::label));
                    if self.shortcut_capture == Some(action) {
                        ui.label("Press a shortcut...");
                        if ui.small_button("Cancel").clicked() { self.shortcut_capture = None; self.error.clear(); }
                    } else if ui.small_button("Change").clicked() {
                        self.shortcut_capture = Some(action);
                        self.error.clear();
                    }
                    if binding.is_some() && ui.small_button("Clear").clicked() { self.save_shortcut(action, Some(None)); }
                    if self.work.companies.shortcuts.contains_key(&action) && ui.small_button("Restore default").clicked() {
                        self.save_shortcut(action, None);
                    }
                }));
            }
        });
    }
}
