use crate::keymap::{self, Current, Failure, Keymap, Refusal};
use gpui::{
    Context, InteractiveElement, IntoElement, Keystroke, MouseButton, ParentElement, Render,
    StatefulInteractiveElement, Styled, Subscription, Window, div, px,
};
use gpui_component::ActiveTheme;
use gpui_component::label::Label;
use gpui_component::menu::{ContextMenuExt, PopupMenuItem};
use gpui_component::switch::Switch;
use std::collections::HashMap;

const LIST_HEIGHT: f32 = 420.0;
const MODIFIER_KEYS: [&str; 5] = ["shift", "control", "alt", "platform", "function"];

pub struct Settings {
    recording: Option<&'static str>,
    messages: HashMap<&'static str, String>,
    enabled_error: Option<String>,
    _interceptor: Subscription,
}

const UNSUPPORTED: &str = "this key cannot be used";

fn describe(key: &str, refusal: &Refusal) -> String {
    match refusal {
        Refusal::Action(owner) => format!("{key} is used by {owner}"),
        Refusal::Library(context) => format!("{key} is used by a UI library ({context})"),
        Refusal::Unsupported => UNSUPPORTED.to_owned(),
    }
}

fn no_folder() -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::NotFound, "the folder of keymap.txt is unknown")
}

fn save_failed(error: &std::io::Error) -> String {
    format!("cannot save keymap.txt: {error}")
}

impl Settings {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let this = cx.entity().downgrade();
        let interceptor = cx.intercept_keystrokes(move |event, _, cx| {
            this.update(cx, |this, cx| this.pressed(&event.keystroke, cx)).ok();
        });
        Self { recording: None, messages: HashMap::new(), enabled_error: None, _interceptor: interceptor }
    }

    fn start(&mut self, name: &'static str, cx: &mut Context<Self>) {
        self.recording = Some(name);
        self.messages.clear();
        cx.notify();
    }

    fn stop(&mut self, cx: &mut Context<Self>) {
        if let Some(name) = self.recording.take() {
            self.messages.remove(name);
            cx.notify();
        }
    }

    fn pressed(&mut self, stroke: &Keystroke, cx: &mut Context<Self>) {
        let Some(name) = self.recording else {
            return;
        };
        cx.stop_propagation();
        if MODIFIER_KEYS.contains(&stroke.key.as_str()) {
            return;
        }
        if stroke.key == "escape" && !stroke.modifiers.modified() {
            self.stop(cx);
            return;
        }
        match keymap::keystroke_text(stroke) {
            Some(text) => self.apply(name, Some(&text), cx),
            None => {
                self.messages.insert(name, UNSUPPORTED.to_owned());
                cx.notify();
            }
        }
    }

    fn apply(&mut self, name: &'static str, key: Option<&str>, cx: &mut Context<Self>) {
        let library = keymap::library_keys(cx);
        let current = cx.global::<Current>().0.clone();
        let result = match keymap::file_path() {
            Some(path) => keymap::change_key(&current, &path, name, key, &library),
            None => Err(Failure::Save(no_folder())),
        };
        match result {
            Ok(next) => {
                self.install(next, cx);
                self.messages.remove(name);
                self.recording = None;
            }
            Err(Failure::Refused(refusal)) => {
                self.messages.insert(name, describe(key.unwrap_or_default(), &refusal));
            }
            Err(Failure::Save(error)) => {
                self.messages.insert(name, save_failed(&error));
                self.recording = None;
            }
        }
        cx.notify();
    }

    fn install(&self, next: Keymap, cx: &mut Context<Self>) {
        keymap::rebind(&next, cx);
        cx.set_global(Current(next));
    }

    fn set_enabled(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.recording = None;
        let current = cx.global::<Current>().0.clone();
        let result = match keymap::file_path() {
            Some(path) => keymap::change_enabled(&current, &path, enabled),
            None => Err(no_folder()),
        };
        match result {
            Ok(next) => {
                self.install(next, cx);
                self.enabled_error = None;
            }
            Err(error) => self.enabled_error = Some(save_failed(&error)),
        }
        cx.notify();
    }

    fn reset(&mut self, name: &'static str, cx: &mut Context<Self>) {
        let default = cx.global::<Current>().0.bindings.iter().find(|binding| binding.row.name == name);
        let default = default.and_then(|binding| binding.row.key);
        self.recording = None;
        self.apply(name, default, cx);
    }

    fn clear(&mut self, name: &'static str, cx: &mut Context<Self>) {
        self.recording = None;
        self.apply(name, None, cx);
    }
}

impl Render for Settings {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let current = &cx.global::<Current>().0;
        let enabled = current.enabled;
        let rows: Vec<(&'static str, String)> = current
            .bindings
            .iter()
            .map(|binding| (binding.row.name, binding.key.clone().unwrap_or_else(|| "none".to_owned())))
            .collect();
        let muted = cx.theme().muted_foreground;
        let danger = cx.theme().danger;
        let accent = cx.theme().primary;
        let border = cx.theme().border;
        let view = cx.entity();
        let list = rows.into_iter().enumerate().map(|(index, (name, key))| {
            let recording = self.recording == Some(name);
            let shown = if recording { "Press a key...".to_owned() } else { key };
            let view = view.clone();
            div()
                .id(("setting", index))
                .w_full()
                .flex()
                .flex_col()
                .py_1()
                .child(
                    div()
                        .w_full()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .child(div().flex_1().child(name))
                        .child(
                            div()
                                .id(("key", index))
                                .flex_none()
                                .min_w(px(120.0))
                                .px_2()
                                .border_1()
                                .rounded_md()
                                .border_color(if recording { accent } else { border })
                                .cursor_pointer()
                                .child(shown)
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, _, cx| {
                                        cx.stop_propagation();
                                        this.start(name, cx);
                                    }),
                                ),
                        ),
                )
                .children(
                    self.messages
                        .get(name)
                        .map(|message| div().w_full().text_color(danger).child(message.clone())),
                )
                .context_menu(move |menu, _, _| {
                    let (clear_view, reset_view) = (view.clone(), view.clone());
                    menu.item(PopupMenuItem::new("Clear").on_click(move |_, _, cx| {
                        clear_view.update(cx, |this, cx| this.clear(name, cx));
                    }))
                    .item(PopupMenuItem::new("Reset to default").on_click(move |_, _, cx| {
                        reset_view.update(cx, |this, cx| this.reset(name, cx));
                    }))
                })
        }).collect::<Vec<_>>();
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap_2()
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.stop(cx)))
            .child(
                Switch::new("keys-enabled")
                    .checked(enabled)
                    .label("Keys on")
                    .on_click(move |checked, _, cx| {
                        let checked = *checked;
                        view.update(cx, |this, cx| this.set_enabled(checked, cx));
                    }),
            )
            .children(self.enabled_error.as_ref().map(|message| div().text_color(danger).child(message.clone())))
            .child(Label::new("Click a key, then press the new key. Escape cancels. Right-click a row to clear it or reset it.").text_color(muted))
            .child(
                div()
                    .id("settings-list")
                    .w_full()
                    .max_h(px(LIST_HEIGHT))
                    .overflow_y_scroll()
                    .children(list),
            )
    }
}
