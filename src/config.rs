use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

const CONFIG_FILE: &str = "config.json";

#[derive(Debug, Default, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(transparent)]
pub struct ModifierSides(u8);

impl ModifierSides {
    const CTRL: u8 = 0b00_00_11;
    const ALT: u8 = 0b00_11_00;
    const SHIFT: u8 = 0b11_00_00;

    pub fn update(&mut self, event: &egui::Event) {
        use egui::{Event, Key::*};
        match event {
            Event::WindowFocused(false) => *self = Self::default(),
            Event::Key {
                key,
                physical_key,
                pressed,
                ..
            } => {
                let bit = match physical_key.unwrap_or(*key) {
                    ControlLeft => 1 << 0,
                    ControlRight => 1 << 1,
                    AltLeft => 1 << 2,
                    AltRight => 1 << 3,
                    ShiftLeft => 1 << 4,
                    ShiftRight => 1 << 5,
                    _ => return,
                };
                if *pressed {
                    self.0 |= bit;
                } else {
                    self.0 &= !bit;
                }
            }
            _ => {}
        }
    }

    pub fn label(self, modifiers: egui::Modifiers) -> String {
        let mut labels = Vec::new();
        for (name, active, mask) in [
            ("Ctrl", modifiers.ctrl, Self::CTRL),
            ("Alt", modifiers.alt, Self::ALT),
            ("Shift", modifiers.shift, Self::SHIFT),
        ] {
            if !active && self.0 & mask == 0 {
                continue;
            }
            labels.push(match (self.0 & mask) >> mask.trailing_zeros() {
                1 => format!("Left {name}"),
                2 => format!("Right {name}"),
                3 => format!("Left {name}+Right {name}"),
                _ => name.to_owned(),
            });
        }
        labels.join("+")
    }

    fn matches(self, pressed: Self) -> bool {
        [Self::CTRL, Self::ALT, Self::SHIFT]
            .into_iter()
            .all(|mask| {
                let required = self.0 & mask;
                required == 0 || required == pressed.0 & mask
            })
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
pub struct KeyBinding {
    pub logical_key: egui::Key,
    pub modifiers: egui::Modifiers,
    #[serde(default)]
    pub sides: ModifierSides,
}

impl KeyBinding {
    const fn new(modifiers: egui::Modifiers, logical_key: egui::Key) -> Self {
        Self {
            logical_key,
            modifiers,
            sides: ModifierSides(0),
        }
    }

    pub fn matches(self, pressed: Self) -> bool {
        self.logical_key == pressed.logical_key
            && self.modifiers == pressed.modifiers
            && self.sides.matches(pressed.sides)
    }

    pub fn specificity(self) -> u32 {
        self.sides.0.count_ones()
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy)]
#[serde(default)]
pub struct HotkeyConfig {
    pub toggle_fullscreen: KeyBinding,
    pub open_settings: KeyBinding,
    pub open_chapters: KeyBinding,
    pub set_selected_seek_start: KeyBinding,
    pub set_current_seek_start: KeyBinding,
    pub add_chapter: KeyBinding,
    pub previous_chapter: KeyBinding,
    pub next_chapter: KeyBinding,
    pub toggle_chapter_range: KeyBinding,
    pub play_pause: KeyBinding,
    pub seek_backward: KeyBinding,
    pub seek_forward: KeyBinding,
    pub seek_start: KeyBinding,
    pub seek_end: KeyBinding,
    pub frame_step: KeyBinding,
    pub frame_back_step: KeyBinding,
    pub seek_marker: KeyBinding,
    pub mute: KeyBinding,
    pub zoom_quarter: KeyBinding,
    pub zoom_half: KeyBinding,
    pub zoom_original: KeyBinding,
    pub zoom_double: KeyBinding,
}

impl Default for HotkeyConfig {
    fn default() -> Self {
        use egui::{Key::*, Modifiers};
        Self {
            toggle_fullscreen: KeyBinding::new(Modifiers::NONE, F11),
            open_settings: keyboard_shortcut(Comma, Modifiers::CTRL),
            open_chapters: KeyBinding::new(Modifiers::NONE, L),
            set_selected_seek_start: KeyBinding::new(Modifiers::NONE, B),
            set_current_seek_start: KeyBinding::new(Modifiers::NONE, S),
            add_chapter: KeyBinding::new(Modifiers::NONE, C),
            previous_chapter: KeyBinding::new(Modifiers::NONE, PageUp),
            next_chapter: KeyBinding::new(Modifiers::NONE, PageDown),
            toggle_chapter_range: KeyBinding::new(Modifiers::NONE, R),
            play_pause: KeyBinding::new(Modifiers::NONE, Space),
            seek_backward: KeyBinding::new(Modifiers::NONE, ArrowLeft),
            seek_forward: KeyBinding::new(Modifiers::NONE, ArrowRight),
            seek_start: KeyBinding::new(Modifiers::NONE, Home),
            seek_end: KeyBinding::new(Modifiers::NONE, End),
            frame_step: KeyBinding::new(Modifiers::NONE, Period),
            frame_back_step: KeyBinding::new(Modifiers::NONE, Comma),
            seek_marker: KeyBinding::new(Modifiers::NONE, Z),
            mute: KeyBinding::new(Modifiers::NONE, M),
            zoom_quarter: KeyBinding::new(Modifiers::ALT, Num1),
            zoom_half: KeyBinding::new(Modifiers::ALT, Num2),
            zoom_original: KeyBinding::new(Modifiers::ALT, Num3),
            zoom_double: KeyBinding::new(Modifiers::ALT, Num4),
        }
    }
}

pub const fn keyboard_shortcut(key: egui::Key, modifiers: egui::Modifiers) -> KeyBinding {
    KeyBinding::new(
        egui::Modifiers {
            alt: modifiers.alt,
            ctrl: modifiers.ctrl,
            shift: modifiers.shift,
            command: modifiers.ctrl,
            mac_cmd: false,
        },
        key,
    )
}

fn is_modifier_key(key: egui::Key) -> bool {
    use egui::Key::*;
    matches!(
        key,
        ShiftLeft
            | ShiftRight
            | ControlLeft
            | ControlRight
            | AltLeft
            | AltRight
            | SuperLeft
            | SuperRight
    )
}

pub fn pressed_shortcut(event: &egui::Event, sides: ModifierSides) -> Option<(KeyBinding, bool)> {
    if let egui::Event::Key {
        key,
        physical_key,
        pressed: true,
        repeat,
        modifiers,
    } = event
        && !modifiers.mac_cmd
        && !is_modifier_key(*key)
        && !physical_key.is_some_and(is_modifier_key)
    {
        let mut modifiers = *modifiers;
        modifiers.ctrl |= sides.0 & ModifierSides::CTRL != 0;
        modifiers.alt |= sides.0 & ModifierSides::ALT != 0;
        modifiers.shift |= sides.0 & ModifierSides::SHIFT != 0;
        Some((
            KeyBinding {
                sides,
                ..keyboard_shortcut(*key, modifiers)
            },
            *repeat,
        ))
    } else {
        None
    }
}

#[derive(Debug, Default, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UiLanguage {
    English,
    #[default]
    Japanese,
}

impl UiLanguage {
    pub fn text<'a>(self, english: &'a str, japanese: &'a str) -> &'a str {
        match self {
            Self::English => english,
            Self::Japanese => japanese,
        }
    }
}

#[derive(Debug, Default, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CursorMode {
    #[default]
    System,
    Software,
}

impl CursorMode {
    pub fn label(self, language: UiLanguage) -> &'static str {
        match self {
            Self::System => language.text("System Cursor", "システムカーソル"),
            Self::Software => language.text("Software Cursor", "ソフトウェアカーソル"),
        }
    }
}

pub const SHORT_SEEK_SECONDS: f64 = 5.0;
const BUILTIN_SEEK_SECONDS: &[f64] = &[
    1.0,
    3.0,
    SHORT_SEEK_SECONDS,
    10.0,
    15.0,
    30.0,
    60.0,
    90.0,
    120.0,
    180.0,
    270.0,
];

#[derive(Debug, Serialize, Deserialize, Clone, Copy)]
pub struct SeekPreset {
    pub seconds: f64,
    pub backward: bool,
    pub forward: bool,
}

impl SeekPreset {
    fn new(seconds: f64) -> Self {
        Self {
            seconds,
            backward: true,
            forward: true,
        }
    }

    pub fn is_builtin(self) -> bool {
        BUILTIN_SEEK_SECONDS.contains(&self.seconds)
    }

    pub fn label(self) -> String {
        if (0.001..1e9).contains(&self.seconds) {
            self.seconds.to_string()
        } else {
            format!("{:e}", self.seconds)
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(transparent)]
pub struct SeekButtons {
    pub presets: Vec<SeekPreset>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeekPresetError {
    InvalidSeconds,
    DuplicateSeconds,
}

impl Default for SeekButtons {
    fn default() -> Self {
        Self {
            presets: BUILTIN_SEEK_SECONDS
                .iter()
                .copied()
                .map(SeekPreset::new)
                .collect(),
        }
    }
}

impl SeekButtons {
    pub fn add(&mut self, input: &str) -> Result<(), SeekPresetError> {
        let seconds = input
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|seconds| seconds.is_finite() && *seconds > 0.0)
            .ok_or(SeekPresetError::InvalidSeconds)?;
        match self
            .presets
            .binary_search_by(|preset| preset.seconds.total_cmp(&seconds))
        {
            Ok(_) => Err(SeekPresetError::DuplicateSeconds),
            Err(index) => {
                self.presets.insert(index, SeekPreset::new(seconds));
                Ok(())
            }
        }
    }

    fn normalize(&mut self) {
        self.presets
            .retain(|preset| preset.seconds.is_finite() && preset.seconds > 0.0);
        self.presets.sort_by(|a, b| a.seconds.total_cmp(&b.seconds));
        self.presets.dedup_by(|a, b| a.seconds == b.seconds);
        for seconds in BUILTIN_SEEK_SECONDS {
            if let Err(index) = self
                .presets
                .binary_search_by(|preset| preset.seconds.total_cmp(seconds))
            {
                self.presets.insert(index, SeekPreset::new(*seconds));
            }
        }
    }
}

#[derive(Debug, Default, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(default)]
pub struct FullscreenUi {
    pub seekbar: bool,
    pub chapter_markers: bool,
    pub chapter_list: bool,
    pub play_pause: bool,
    pub seek_buttons: bool,
    pub playback_time: bool,
    pub volume: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AppConfig {
    #[serde(default = "window_x")]
    pub window_x: i32,
    #[serde(default = "window_y")]
    pub window_y: i32,
    #[serde(default = "window_width")]
    pub window_width: i32,
    #[serde(default = "window_height")]
    pub window_height: i32,
    #[serde(default)]
    pub is_maximized: bool,
    #[serde(default = "volume")]
    pub volume: u32,
    #[serde(default)]
    pub cursor_mode: CursorMode,
    #[serde(default)]
    pub ui_language: UiLanguage,
    #[serde(default)]
    pub hide_chapters_before_start: bool,
    #[serde(default)]
    pub hotkeys: HotkeyConfig,
    #[serde(default)]
    pub seek_buttons: SeekButtons,
    #[serde(default = "show_frame_seek_button")]
    pub show_frame_seek_button: bool,
    #[serde(default)]
    pub fullscreen_ui: FullscreenUi,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            window_x: window_x(),
            window_y: window_y(),
            window_width: window_width(),
            window_height: window_height(),
            is_maximized: false,
            volume: volume(),
            cursor_mode: CursorMode::default(),
            ui_language: UiLanguage::default(),
            hide_chapters_before_start: false,
            hotkeys: HotkeyConfig::default(),
            seek_buttons: SeekButtons::default(),
            show_frame_seek_button: show_frame_seek_button(),
            fullscreen_ui: FullscreenUi::default(),
        }
    }
}

fn window_x() -> i32 {
    100
}
fn window_y() -> i32 {
    100
}
fn window_width() -> i32 {
    1300
}
fn window_height() -> i32 {
    900
}
fn volume() -> u32 {
    40
}

fn show_frame_seek_button() -> bool {
    true
}

fn config_path() -> Result<PathBuf> {
    Ok(crate::app_paths::data_directory()?.join(CONFIG_FILE))
}

impl AppConfig {
    pub fn load() -> (Self, bool) {
        match Self::load_inner() {
            Ok(config) => (config, true),
            Err(e) => {
                log::warn!("Failed to load config, using default values: {}", e);
                (Self::default(), false)
            }
        }
    }

    fn load_inner() -> Result<Self> {
        let path = config_path()?;
        if !path.exists() {
            return Err(anyhow::anyhow!("config not found"));
        }
        let data = fs::read_to_string(&path).context("Failed to read config.json")?;
        let config = Self::parse(&data).context("Failed to parse config.json")?;
        Ok(config)
    }

    fn parse(data: &str) -> Result<Self> {
        let mut json: serde_json::Value = serde_json::from_str(data)?;
        if let Some(keys) = json.get_mut("hotkeys").and_then(|v| v.as_object_mut()) {
            let new_shortcuts = [
                "open_chapters",
                "set_selected_seek_start",
                "set_current_seek_start",
                "add_chapter",
                "previous_chapter",
                "next_chapter",
                "toggle_chapter_range",
                "toggle_fullscreen",
                "open_settings",
            ];
            let defaults = serde_json::to_value(HotkeyConfig::default())?;
            let mut missing = Vec::from(new_shortcuts);
            let mut used = Vec::new();
            for (name, default) in defaults.as_object().into_iter().flatten() {
                let default: KeyBinding = serde_json::from_value(default.clone())?;
                if let Some(value) = keys.get_mut(name) {
                    let binding = if value.is_string() {
                        // Legacy zoom keys used Alt, even for user-chosen keys.
                        keyboard_shortcut(serde_json::from_value(value.clone())?, default.modifiers)
                    } else {
                        let binding: KeyBinding = serde_json::from_value(value.clone())?;
                        KeyBinding {
                            sides: binding.sides,
                            ..keyboard_shortcut(binding.logical_key, binding.modifiers)
                        }
                    };
                    if is_modifier_key(binding.logical_key) {
                        keys.remove(name);
                        if !missing.contains(&name.as_str()) {
                            missing.push(name);
                        }
                    } else {
                        *value = serde_json::to_value(binding)?;
                        used.push(binding);
                    }
                } else if !new_shortcuts.contains(&name.as_str()) {
                    used.push(default);
                }
            }
            // Fill new actions and replace modifier-only bindings written by earlier builds.
            for name in missing {
                if keys.contains_key(name) {
                    continue;
                }
                let default: KeyBinding = serde_json::from_value(defaults[name].clone())?;
                let shortcut = std::iter::once(default.logical_key)
                    .chain([
                        egui::Key::F5,
                        egui::Key::F6,
                        egui::Key::F7,
                        egui::Key::F8,
                        egui::Key::F9,
                        egui::Key::F10,
                        egui::Key::F11,
                        egui::Key::F12,
                    ])
                    .chain(egui::Key::ALL.iter().copied())
                    .filter(|key| *key != egui::Key::Escape && !is_modifier_key(*key))
                    .map(|key| keyboard_shortcut(key, default.modifiers))
                    .find(|shortcut| !used.contains(shortcut))
                    .unwrap_or(default);
                keys.insert(name.to_owned(), serde_json::to_value(shortcut)?);
                used.push(shortcut);
            }
        }
        let mut config: Self = serde_json::from_value(json)?;
        config.seek_buttons.normalize();
        Ok(config)
    }

    pub fn save(&self) -> Result<()> {
        let path = config_path()?;
        let data = serde_json::to_string_pretty(self).context("Failed to serialize config")?;
        fs::write(path, data).context("Failed to write config.json")?;
        Ok(())
    }
}

#[cfg(test)]
mod fullscreen_tests {
    use super::*;

    #[test]
    fn fullscreen_defaults_to_video_only_and_preserves_existing_f11_binding() {
        let defaults = AppConfig::parse("{}").unwrap();
        assert_eq!(
            defaults.hotkeys.toggle_fullscreen.logical_key,
            egui::Key::F11
        );
        assert_eq!(defaults.fullscreen_ui, FullscreenUi::default());

        let mut legacy =
            AppConfig::parse(r#"{"hotkeys":{"mute":"F11","add_chapter":"F5"}}"#).unwrap();
        assert_eq!(legacy.hotkeys.mute.logical_key, egui::Key::F11);
        assert_eq!(legacy.hotkeys.add_chapter.logical_key, egui::Key::F5);
        assert_eq!(legacy.hotkeys.toggle_fullscreen.logical_key, egui::Key::F6);
        legacy.fullscreen_ui.chapter_markers = true;
        legacy.fullscreen_ui.playback_time = true;

        let reloaded = AppConfig::parse(&serde_json::to_string(&legacy).unwrap()).unwrap();
        assert_eq!(
            reloaded.hotkeys.toggle_fullscreen,
            legacy.hotkeys.toggle_fullscreen
        );
        assert_eq!(reloaded.fullscreen_ui, legacy.fullscreen_ui);
        assert!(!reloaded.fullscreen_ui.seekbar);
        assert!(!reloaded.fullscreen_ui.chapter_list);
    }
}

#[cfg(test)]
#[test]
fn hotkey_migration_preserves_legacy_zoom_and_new_chords() {
    use egui::{Key, Modifiers};

    let mut config = AppConfig::parse(r#"{"hotkeys":{"zoom_original":"K","mute":"K"}}"#).unwrap();
    assert_eq!(
        config.hotkeys.zoom_original,
        keyboard_shortcut(Key::K, Modifiers::ALT)
    );
    assert_eq!(
        config.hotkeys.mute,
        keyboard_shortcut(Key::K, Modifiers::NONE)
    );
    assert_eq!(
        config.hotkeys.open_settings,
        keyboard_shortcut(Key::Comma, Modifiers::CTRL)
    );

    config.hotkeys.open_chapters =
        keyboard_shortcut(Key::K, Modifiers::CTRL | Modifiers::ALT | Modifiers::SHIFT);
    let restored = AppConfig::parse(&serde_json::to_string(&config).unwrap()).unwrap();
    assert_eq!(restored.hotkeys.open_chapters, config.hotkeys.open_chapters);
}

#[cfg(test)]
#[test]
fn hotkey_migration_repairs_only_modifier_keys_without_overwriting_valid_chords() {
    use egui::{Key, Modifiers};

    let mut config = AppConfig::default();
    config.hotkeys.seek_forward = keyboard_shortcut(Key::ControlRight, Modifiers::CTRL);
    config.hotkeys.seek_backward = keyboard_shortcut(Key::AltLeft, Modifiers::ALT);
    config.hotkeys.mute = keyboard_shortcut(Key::ArrowLeft, Modifiers::NONE);
    let restored = AppConfig::parse(&serde_json::to_string(&config).unwrap()).unwrap();

    assert_eq!(
        restored.hotkeys.seek_forward,
        HotkeyConfig::default().seek_forward
    );
    assert_eq!(
        restored.hotkeys.seek_backward,
        keyboard_shortcut(Key::F5, Modifiers::NONE)
    );
    assert_eq!(restored.hotkeys.mute, config.hotkeys.mute);
}

#[cfg(test)]
mod chapter_shortcut_tests {
    use super::*;

    #[test]
    fn preserve_custom_keys_when_adding_chapter_defaults() {
        let config =
            AppConfig::parse(r#"{"hotkeys":{"mute":"C","add_chapter":"L","next_chapter":"S"}}"#)
                .unwrap();
        assert_eq!(config.hotkeys.mute.logical_key, egui::Key::C);
        assert_eq!(config.hotkeys.add_chapter.logical_key, egui::Key::L);
        assert_ne!(config.hotkeys.open_chapters, config.hotkeys.add_chapter);
        assert_ne!(
            config.hotkeys.set_current_seek_start,
            config.hotkeys.next_chapter
        );
        assert!(!config.hide_chapters_before_start);
        let reloaded = AppConfig::parse(&serde_json::to_string(&config).unwrap()).unwrap();
        assert_eq!(config.hotkeys.add_chapter, reloaded.hotkeys.add_chapter);
    }
}

#[cfg(test)]
#[test]
fn cursor_mode_defaults_and_round_trips() {
    let mut config = AppConfig::parse(r#"{"volume":25}"#).unwrap();
    assert_eq!(config.cursor_mode, CursorMode::System);
    assert_eq!(config.volume, 25);

    config.cursor_mode = CursorMode::Software;
    config.hide_chapters_before_start = true;
    let saved = serde_json::to_string(&config).unwrap();
    assert!(AppConfig::parse(&saved).unwrap().hide_chapters_before_start);
    assert_eq!(
        AppConfig::parse(&saved).unwrap().cursor_mode,
        CursorMode::Software
    );
}

#[cfg(test)]
#[test]
fn ui_language_defaults_to_japanese_and_restores_english() {
    let mut config = AppConfig::parse(r#"{"volume":23}"#).unwrap();
    assert_eq!(config.ui_language, UiLanguage::Japanese);
    config.ui_language = UiLanguage::English;
    let restored = AppConfig::parse(&serde_json::to_string(&config).unwrap()).unwrap();
    assert_eq!(restored.ui_language, UiLanguage::English);
    assert_eq!(restored.volume, 23);
}

#[cfg(test)]
mod seek_button_tests {
    use super::*;

    #[test]
    fn legacy_settings_get_seek_defaults_without_losing_other_preferences() {
        let config = AppConfig::parse(
            r#"{"volume":23,"window_width":1040,"cursor_mode":"software","hotkeys":{"mute":"Q"}}"#,
        )
        .unwrap();
        assert_eq!(config.volume, 23);
        assert_eq!(config.window_width, 1040);
        assert_eq!(config.cursor_mode, CursorMode::Software);
        assert_eq!(config.hotkeys.mute.logical_key, egui::Key::Q);
        assert!(config.show_frame_seek_button);
        let presets = &config.seek_buttons.presets;
        assert_eq!(
            presets
                .iter()
                .map(|preset| preset.seconds)
                .collect::<Vec<_>>(),
            [
                1.0, 3.0, 5.0, 10.0, 15.0, 30.0, 60.0, 90.0, 120.0, 180.0, 270.0
            ]
        );
        assert!(
            presets
                .iter()
                .all(|preset| preset.backward && preset.forward)
        );
    }

    #[test]
    fn seek_buttons_round_trip_in_order_with_independent_direction_settings() {
        let mut config = AppConfig::default();
        config.show_frame_seek_button = false;
        let buttons = &mut config.seek_buttons;
        let custom_seconds = "2.1234567890123457";
        buttons.add(custom_seconds).unwrap();
        buttons.add(" 0.75 ").unwrap();
        buttons.add("4.25").unwrap();
        let custom = buttons.presets[2];
        assert_eq!(custom.seconds, custom_seconds.parse::<f64>().unwrap());
        assert!(!custom.is_builtin() && custom.backward && custom.forward);
        buttons.presets[2].backward = false;
        buttons.presets[3].forward = false;
        buttons.presets.retain(|preset| preset.seconds != 4.25);

        let reloaded = AppConfig::parse(&serde_json::to_string(&config).unwrap()).unwrap();
        assert!(!reloaded.show_frame_seek_button);
        let presets = &reloaded.seek_buttons.presets;
        assert_eq!(presets[0].seconds, 0.75);
        assert_eq!(presets[2].seconds, custom.seconds);
        assert!(!presets[2].backward && presets[2].forward);
        assert_eq!(presets[3].seconds, 3.0);
        assert!(presets[3].backward && !presets[3].forward);
        assert!(presets.iter().all(|preset| preset.seconds != 4.25));
    }

    #[test]
    fn seek_buttons_reject_invalid_and_duplicate_seconds() {
        let mut buttons = SeekButtons::default();
        for invalid in [
            "", "abc", "2,5", "0", "-0.0", "-1", "NaN", "inf", "1e309", "1e-500",
        ] {
            assert!(buttons.add(invalid).is_err(), "accepted {invalid:?}");
        }
        assert!(buttons.add("10.0").is_err());
        buttons.add("2.5").unwrap();
        assert!(buttons.add("25e-1").is_err());
        assert_eq!(buttons.presets.len(), BUILTIN_SEEK_SECONDS.len() + 1);
    }
}
