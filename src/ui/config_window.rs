use crate::config::{
    AppConfig, CursorMode, HotkeyConfig, KeyBinding, ModifierSides, SeekButtons, SeekPresetError,
    UiLanguage, keyboard_shortcut, pressed_shortcut,
};
use egui::{Key, Modifiers};

const ACTIONS: &[(&str, &str, &str)] = &[
    ("toggle_fullscreen", "Toggle Fullscreen", "全画面切り替え"),
    ("open_settings", "Open Settings", "設定を開く"),
    ("play_pause", "Play / Pause", "再生・一時停止"),
    ("seek_backward", "Seek Backward", "5秒戻る"),
    ("seek_forward", "Seek Forward", "5秒進む"),
    ("seek_start", "Seek Start", "先頭に戻る"),
    ("seek_end", "Seek End", "末尾に移動"),
    ("frame_step", "Frame Step", "1フレーム進む"),
    ("frame_back_step", "Frame Back Step", "1フレーム戻る"),
    ("seek_marker", "Seek to Marker", "マーカーに移動"),
    ("open_chapters", "Open Chapter List", "チャプター一覧を開く"),
    (
        "set_selected_seek_start",
        "Set Selected Chapter as Seek Start",
        "選択したチャプターをシーク範囲の開始にする",
    ),
    (
        "set_current_seek_start",
        "Set Current Position as Seek Start",
        "再生位置をシーク範囲の開始にする",
    ),
    ("add_chapter", "Add Chapter", "チャプターを追加"),
    ("previous_chapter", "Previous Chapter", "前のチャプター"),
    ("next_chapter", "Next Chapter", "次のチャプター"),
    (
        "toggle_chapter_range",
        "Toggle Chapter-based Seek Range",
        "シーク範囲を切り替え",
    ),
    ("mute", "Mute", "ミュート"),
    ("zoom_quarter", "Window 1/4", "ウィンドウ 1/4"),
    ("zoom_half", "Window 1/2", "ウィンドウ 1/2"),
    ("zoom_original", "Window 1:1", "ウィンドウ 1:1"),
    ("zoom_double", "Window 2:1", "ウィンドウ 2:1"),
];

pub fn key_label(shortcut: KeyBinding) -> String {
    let key = match shortcut.logical_key {
        Key::ArrowRight => "Right",
        Key::ArrowLeft => "Left",
        Key::ArrowUp => "Up",
        Key::ArrowDown => "Down",
        key => key.symbol_or_name(),
    };
    let modifiers = shortcut.sides.label(shortcut.modifiers);
    if modifiers.is_empty() {
        key.to_owned()
    } else {
        format!("{modifiers}+{key}")
    }
}

#[derive(Default)]
pub struct ConfigWindow {
    pub open: bool,
    capturing: Option<&'static str>,
    conflict: Option<ConflictState>,
    seek_seconds_input: String,
    seek_seconds_error: Option<SeekPresetError>,
}

#[derive(Clone, Copy)]
struct ConflictState {
    action: &'static str,
    key: KeyBinding,
    conflicting: &'static str,
}

fn get_key(hotkeys: &HotkeyConfig, action: &str) -> KeyBinding {
    match action {
        "toggle_fullscreen" => hotkeys.toggle_fullscreen,
        "open_settings" => hotkeys.open_settings,
        "play_pause" => hotkeys.play_pause,
        "seek_backward" => hotkeys.seek_backward,
        "seek_forward" => hotkeys.seek_forward,
        "seek_start" => hotkeys.seek_start,
        "seek_end" => hotkeys.seek_end,
        "frame_step" => hotkeys.frame_step,
        "frame_back_step" => hotkeys.frame_back_step,
        "seek_marker" => hotkeys.seek_marker,
        "open_chapters" => hotkeys.open_chapters,
        "set_selected_seek_start" => hotkeys.set_selected_seek_start,
        "set_current_seek_start" => hotkeys.set_current_seek_start,
        "add_chapter" => hotkeys.add_chapter,
        "previous_chapter" => hotkeys.previous_chapter,
        "next_chapter" => hotkeys.next_chapter,
        "toggle_chapter_range" => hotkeys.toggle_chapter_range,
        "mute" => hotkeys.mute,
        "zoom_quarter" => hotkeys.zoom_quarter,
        "zoom_half" => hotkeys.zoom_half,
        "zoom_original" => hotkeys.zoom_original,
        "zoom_double" => hotkeys.zoom_double,
        _ => unreachable!("Unknown hotkey action: {action}"),
    }
}

fn set_key(hotkeys: &mut HotkeyConfig, action: &str, key: KeyBinding) {
    match action {
        "toggle_fullscreen" => hotkeys.toggle_fullscreen = key,
        "open_settings" => hotkeys.open_settings = key,
        "play_pause" => hotkeys.play_pause = key,
        "seek_backward" => hotkeys.seek_backward = key,
        "seek_forward" => hotkeys.seek_forward = key,
        "seek_start" => hotkeys.seek_start = key,
        "seek_end" => hotkeys.seek_end = key,
        "frame_step" => hotkeys.frame_step = key,
        "frame_back_step" => hotkeys.frame_back_step = key,
        "seek_marker" => hotkeys.seek_marker = key,
        "open_chapters" => hotkeys.open_chapters = key,
        "set_selected_seek_start" => hotkeys.set_selected_seek_start = key,
        "set_current_seek_start" => hotkeys.set_current_seek_start = key,
        "add_chapter" => hotkeys.add_chapter = key,
        "previous_chapter" => hotkeys.previous_chapter = key,
        "next_chapter" => hotkeys.next_chapter = key,
        "toggle_chapter_range" => hotkeys.toggle_chapter_range = key,
        "mute" => hotkeys.mute = key,
        "zoom_quarter" => hotkeys.zoom_quarter = key,
        "zoom_half" => hotkeys.zoom_half = key,
        "zoom_original" => hotkeys.zoom_original = key,
        "zoom_double" => hotkeys.zoom_double = key,
        _ => unreachable!("Unknown hotkey action: {action}"),
    }
}

fn find_conflict(hotkeys: &HotkeyConfig, action: &str, key: KeyBinding) -> Option<&'static str> {
    ACTIONS
        .iter()
        .find_map(|(id, _, _)| (*id != action && get_key(hotkeys, id) == key).then_some(*id))
}

pub fn matching_shortcut(hotkeys: &HotkeyConfig, pressed: KeyBinding) -> Option<KeyBinding> {
    ACTIONS
        .iter()
        .map(|(action, _, _)| get_key(hotkeys, action))
        .filter(|binding| binding.matches(pressed))
        .max_by_key(|binding| binding.specificity())
}

#[cfg(test)]
#[test]
fn conflicts_are_detected_for_the_complete_chord() {
    use crate::config::keyboard_shortcut;

    let hotkeys = HotkeyConfig::default();
    let plain = keyboard_shortcut(Key::L, Modifiers::NONE);
    let modified = keyboard_shortcut(Key::L, Modifiers::CTRL | Modifiers::SHIFT);
    assert_eq!(
        find_conflict(&hotkeys, "mute", plain),
        Some("open_chapters")
    );
    assert_eq!(find_conflict(&hotkeys, "mute", modified), None);
    assert_eq!(key_label(modified), "Ctrl+Shift+L");
}

#[cfg(test)]
#[test]
fn settings_renders_the_selected_language() {
    use egui::epaint::Shape;

    fn has_text(shape: &Shape, label: &str) -> bool {
        match shape {
            Shape::Text(text) => text.galley.text() == label,
            Shape::Vec(shapes) => shapes.iter().any(|shape| has_text(shape, label)),
            _ => false,
        }
    }

    let ctx = egui::Context::default();
    let mut settings = ConfigWindow {
        open: true,
        ..Default::default()
    };
    let mut config = AppConfig::default();
    for (language, window_title, section_title) in [
        (UiLanguage::Japanese, "設定", "シークボタン"),
        (UiLanguage::English, "Settings", "Seek Buttons"),
    ] {
        config.ui_language = language;
        let mut render = || {
            ctx.run_ui(egui::RawInput::default(), |ui| {
                settings.show_settings_window(ui, &mut config, ModifierSides::default());
            })
        };
        let _ = render();
        let output = render();
        for label in [window_title, section_title] {
            assert!(
                output
                    .shapes
                    .iter()
                    .any(|shape| has_text(&shape.shape, label)),
                "missing {label:?}"
            );
        }
    }
}

#[cfg(test)]
#[test]
fn arrow_shortcut_labels_use_text() {
    for (key, label) in [
        (Key::ArrowRight, "Right"),
        (Key::ArrowLeft, "Left"),
        (Key::ArrowUp, "Up"),
        (Key::ArrowDown, "Down"),
    ] {
        assert_eq!(key_label(keyboard_shortcut(key, Modifiers::NONE)), label);
    }
    assert_eq!(
        key_label(keyboard_shortcut(Key::ArrowRight, Modifiers::CTRL)),
        "Ctrl+Right"
    );
}

#[cfg(test)]
#[test]
fn settings_waits_for_a_key_and_saves_the_modifiers_from_that_press() {
    use egui::{Context, Event, RawInput};

    let mut config = AppConfig::default();
    let original = config.hotkeys.seek_forward;
    let mut window = ConfigWindow {
        open: true,
        capturing: Some("seek_forward"),
        ..Default::default()
    };
    let ctx = Context::default();
    let mut sides = ModifierSides::default();
    let key_event = |key, pressed, modifiers| Event::Key {
        key,
        physical_key: Some(key),
        pressed,
        repeat: false,
        modifiers,
    };
    for (key, held, preview) in [
        (Key::ShiftLeft, Modifiers::SHIFT, "Left Shift+…"),
        (Key::ShiftRight, Modifiers::SHIFT, "Right Shift+…"),
        (Key::AltLeft, Modifiers::ALT, "Left Alt+…"),
        (Key::AltRight, Modifiers::ALT, "Right Alt+…"),
        (Key::ControlLeft, Modifiers::CTRL, "Left Ctrl+…"),
        (Key::ControlRight, Modifiers::CTRL, "Right Ctrl+…"),
    ] {
        for (pressed, modifiers, preview) in [
            (true, held, preview),
            (false, Modifiers::NONE, "Press a key…"),
        ] {
            let initial = sides;
            let key_event = key_event(key, pressed, modifiers);
            sides.update(&key_event);
            let _ = ctx.run_ui(
                RawInput {
                    events: vec![key_event, Event::ModifiersChanged(modifiers)],
                    ..Default::default()
                },
                |ui| {
                    window.handle_shortcut_input(ui, &mut config.hotkeys, initial);
                    assert_eq!(
                        modifier_preview(
                            ui.input(|input| input.modifiers),
                            sides,
                            UiLanguage::English
                        ),
                        preview
                    );
                },
            );
            assert!(window.capturing_shortcut(), "{key:?} ended capture");
            assert_eq!(config.hotkeys.seek_forward, original);
        }
    }

    let modifiers = Modifiers::CTRL | Modifiers::ALT | Modifiers::SHIFT;
    let presses = [Key::ControlRight, Key::AltLeft, Key::ShiftRight]
        .map(|key| key_event(key, true, modifiers));
    let _ = ctx.run_ui(
        RawInput {
            events: presses.to_vec(),
            ..Default::default()
        },
        |ui| window.handle_shortcut_input(ui, &mut config.hotkeys, sides),
    );
    assert!(window.capturing_shortcut());
    for event in &presses {
        sides.update(event);
    }

    let _ = ctx.run_ui(
        RawInput {
            events: vec![Event::Key {
                key: Key::ShiftRight,
                physical_key: Some(Key::ShiftRight),
                pressed: true,
                repeat: true,
                modifiers,
            }],
            ..Default::default()
        },
        |ui| window.handle_shortcut_input(ui, &mut config.hotkeys, sides),
    );
    assert!(window.capturing_shortcut());

    let _ = ctx.run_ui(
        RawInput {
            events: vec![
                key_event(Key::F7, true, modifiers),
                key_event(Key::ControlRight, false, Modifiers::NONE),
                Event::ModifiersChanged(Modifiers::NONE),
            ],
            ..Default::default()
        },
        |ui| window.handle_shortcut_input(ui, &mut config.hotkeys, sides),
    );
    assert!(!window.editing_shortcut());
    assert_eq!(
        key_label(config.hotkeys.seek_forward),
        "Right Ctrl+Left Alt+Right Shift+F7"
    );
    let saved = serde_json::to_string(&config).unwrap();
    let restored: AppConfig = serde_json::from_str(&saved).unwrap();
    assert_eq!(restored.hotkeys.seek_forward, config.hotkeys.seek_forward);
}

// ── UI ───────────────────────────────────────────────────────────────────────

impl ConfigWindow {
    pub fn editing_shortcut(&self) -> bool {
        self.open && (self.capturing.is_some() || self.conflict.is_some())
    }

    pub fn capturing_shortcut(&self) -> bool {
        self.open && self.capturing.is_some()
    }

    pub fn show(
        &mut self,
        ctx: &mut egui::Ui,
        config: &mut AppConfig,
        initial_sides: ModifierSides,
        held_sides: ModifierSides,
    ) {
        if self.open {
            self.handle_shortcut_input(ctx, &mut config.hotkeys, initial_sides);
            self.show_settings_window(ctx, config, held_sides);
        }
        if !self.open {
            self.capturing = None;
            self.conflict = None;
        }
    }

    fn handle_shortcut_input(
        &mut self,
        ui: &egui::Ui,
        hotkeys: &mut HotkeyConfig,
        mut sides: ModifierSides,
    ) {
        const ESCAPE: KeyBinding = keyboard_shortcut(Key::Escape, Modifiers::NONE);
        if let Some(action) = self.capturing {
            let key = ui.ctx().input_mut(|input| {
                let mut key = None;
                input.events.retain(|event| {
                    sides.update(event);
                    if let Some((shortcut, repeat)) = pressed_shortcut(event, sides) {
                        if !repeat {
                            key.get_or_insert(shortcut);
                        }
                        false
                    } else {
                        true
                    }
                });
                key
            });
            if let Some(key) = key {
                self.capturing = None;
                if key != ESCAPE {
                    if let Some(conflicting) = find_conflict(hotkeys, action, key) {
                        self.conflict = Some(ConflictState {
                            action,
                            key,
                            conflicting,
                        });
                    } else {
                        set_key(hotkeys, action, key);
                    }
                }
            }
        } else if self.conflict.is_some()
            && ui
                .ctx()
                .input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape))
        {
            self.conflict = None;
        }
    }

    fn show_settings_window(
        &mut self,
        ctx: &mut egui::Ui,
        config: &mut AppConfig,
        held_sides: ModifierSides,
    ) {
        let mut open = self.open;
        let language = config.ui_language;
        egui::Window::new(language.text("Settings", "設定"))
            .id(egui::Id::unique("settings_window"))
            .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .vscroll(true)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Language / 言語");
                    egui::ComboBox::from_id_salt("ui_language")
                        .selected_text(language.text("English", "日本語"))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut config.ui_language,
                                UiLanguage::English,
                                "English",
                            );
                            ui.selectable_value(
                                &mut config.ui_language,
                                UiLanguage::Japanese,
                                "日本語",
                            );
                        });
                });
                ui.horizontal(|ui| {
                    ui.label(language.text("Cursor Mode", "カーソルモード"));
                    egui::ComboBox::from_id_salt("cursor_mode")
                        .selected_text(config.cursor_mode.label(language))
                        .show_ui(ui, |ui| {
                            for mode in [CursorMode::System, CursorMode::Software] {
                                ui.selectable_value(
                                    &mut config.cursor_mode,
                                    mode,
                                    mode.label(language),
                                );
                            }
                        });
                });
                ui.checkbox(
                    &mut config.hide_chapters_before_start,
                    language.text(
                        "Hide chapters before seek start",
                        "シーク範囲の開始より前のチャプターを隠す",
                    ),
                );
                egui::CollapsingHeader::new(language.text("Fullscreen", "全画面"))
                    .id_salt("fullscreen_settings")
                    .show(ui, |ui| {
                        let controls = &mut config.fullscreen_ui;
                        ui.checkbox(
                            &mut controls.seekbar,
                            language.text("Seek Bar", "シークバー"),
                        );
                        ui.checkbox(
                            &mut controls.chapter_markers,
                            language.text("Chapter Markers", "チャプターマーカー"),
                        );
                        ui.checkbox(
                            &mut controls.chapter_list,
                            language.text("Chapter List", "チャプター一覧"),
                        );
                        ui.checkbox(
                            &mut controls.play_pause,
                            language.text("Play / Pause", "再生・一時停止"),
                        );
                        ui.checkbox(
                            &mut controls.seek_buttons,
                            language.text("Seek Buttons", "シークボタン"),
                        );
                        ui.checkbox(
                            &mut controls.playback_time,
                            language.text("Playback Time", "再生時間"),
                        );
                        ui.checkbox(&mut controls.volume, language.text("Volume", "音量"));
                    });
                egui::CollapsingHeader::new(language.text("Seek Buttons", "シークボタン"))
                    .id_salt("seek_button_settings")
                    .show(ui, |ui| {
                        ui.checkbox(
                            &mut config.show_frame_seek_button,
                            language.text("Show frame button (f)", "フレーム移動ボタン (f) を表示"),
                        );
                        show_seek_buttons(
                            ui,
                            &mut config.seek_buttons,
                            &mut self.seek_seconds_input,
                            &mut self.seek_seconds_error,
                            language,
                        );
                    });
                let keybinds =
                    egui::CollapsingHeader::new(language.text("Keybinds", "キー割り当て"))
                        .id_salt("keybind_settings")
                        .show(ui, |ui| {
                            self.show_keybinds(ui, &mut config.hotkeys, held_sides, language)
                        });
                if keybinds.header_response.clicked() || keybinds.fully_closed() {
                    self.capturing = None;
                    self.conflict = None;
                }
            });
        self.open = open;
        if config.ui_language != language {
            ctx.request_repaint();
        }
    }

    fn show_keybinds(
        &mut self,
        ui: &mut egui::Ui,
        hotkeys: &mut HotkeyConfig,
        held_sides: ModifierSides,
        language: UiLanguage,
    ) {
        let held = ui.input(|input| input.modifiers);
        egui::Grid::new("hotkey_grid")
            .num_columns(3)
            .spacing([16.0, 8.0])
            .show(ui, |ui| {
                for &(action, english, japanese) in ACTIONS {
                    ui.label(language.text(english, japanese));
                    if self.capturing == Some(action) {
                        ui.label(modifier_preview(held, held_sides, language));
                        if ui.button(language.text("Cancel", "キャンセル")).clicked() {
                            self.capturing = None;
                        }
                    } else if let Some(conflict) =
                        self.conflict.filter(|item| item.action == action)
                    {
                        let key = key_label(conflict.key);
                        let action_name = action_label(conflict.conflicting, language);
                        ui.label(match language {
                            UiLanguage::English => format!("{key} is used by {action_name}"),
                            UiLanguage::Japanese => {
                                format!("{key} は「{action_name}」に割り当て済みです")
                            }
                        });
                        ui.horizontal(|ui| {
                            if ui.button(language.text("Swap", "入れ替え")).clicked() {
                                let old = get_key(hotkeys, action);
                                set_key(hotkeys, conflict.conflicting, old);
                                set_key(hotkeys, action, conflict.key);
                                self.conflict = None;
                            }
                            if ui.button(language.text("Cancel", "キャンセル")).clicked() {
                                self.conflict = None;
                            }
                        });
                    } else {
                        ui.label(key_label(get_key(hotkeys, action)));
                        if ui.button(language.text("Change", "変更")).clicked() {
                            self.conflict = None;
                            self.capturing = Some(action);
                        }
                    }
                    ui.end_row();
                }
            });
        ui.separator();
        if ui
            .button(language.text("Reset Hotkeys to Default", "キー割り当てを既定に戻す"))
            .clicked()
        {
            *hotkeys = HotkeyConfig::default();
            self.capturing = None;
            self.conflict = None;
        }
    }
}

fn modifier_preview(held: Modifiers, sides: ModifierSides, language: UiLanguage) -> String {
    let held = sides.label(held);
    if held.is_empty() {
        language
            .text("Press a key…", "キーを押してください…")
            .to_owned()
    } else {
        format!("{held}+…")
    }
}

fn action_label(action: &str, language: UiLanguage) -> &str {
    ACTIONS
        .iter()
        .find(|(name, _, _)| *name == action)
        .map_or(action, |(_, english, japanese)| {
            language.text(english, japanese)
        })
}

fn show_seek_buttons(
    ui: &mut egui::Ui,
    buttons: &mut SeekButtons,
    input: &mut String,
    error: &mut Option<SeekPresetError>,
    language: UiLanguage,
) {
    ui.horizontal(|ui| {
        ui.label(language.text("Seconds", "秒数"));
        let response = ui.add(
            egui::TextEdit::singleline(input)
                .desired_width(100.0)
                .hint_text(language.text("e.g. 2.5", "例 2.5")),
        );
        if response.changed() {
            *error = None;
        }
        let enter = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if ui.button(language.text("Add", "追加")).clicked() || enter {
            match buttons.add(input) {
                Ok(()) => {
                    input.clear();
                    *error = None;
                }
                Err(message) => *error = Some(message),
            }
        }
    });
    if let Some(error) = *error {
        let message = match error {
            SeekPresetError::InvalidSeconds => language.text(
                "Enter a finite number of seconds greater than zero.",
                "0より大きい有限の秒数を入力してください。",
            ),
            SeekPresetError::DuplicateSeconds => language.text(
                "A preset already uses this number of seconds.",
                "同じ秒数のプリセットが既にあります。",
            ),
        };
        ui.colored_label(ui.visuals().error_fg_color, message);
    }

    egui::ScrollArea::vertical()
        .id_salt("seek_button_presets")
        .max_height(200.0)
        .show(ui, |ui| {
            egui::Grid::new("seek_button_grid")
                .num_columns(4)
                .striped(true)
                .show(ui, |ui| {
                    ui.label(language.text("Seconds", "秒数"));
                    ui.label(language.text("Back", "戻る"));
                    ui.label(language.text("Forward", "進む"));
                    ui.label("");
                    ui.end_row();
                    buttons.presets.retain_mut(|preset| {
                        ui.label(preset.label());
                        ui.checkbox(&mut preset.backward, "").on_hover_text(
                            language.text("Show backward button", "戻るボタンを表示"),
                        );
                        ui.checkbox(&mut preset.forward, "").on_hover_text(
                            language.text("Show forward button", "進むボタンを表示"),
                        );
                        let remove = if preset.is_builtin() {
                            ui.label("");
                            false
                        } else {
                            ui.button(language.text("Remove", "削除")).clicked()
                        };
                        ui.end_row();
                        !remove
                    });
                });
        });
}
