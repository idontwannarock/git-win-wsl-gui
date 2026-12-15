use crate::keymap::{FocusNext, FocusPrevious, SettingsOpen, TabClose, TabNext, TabOpen, TabPrevious};
use crate::settings::Settings;
use crate::motion::follow_system;
use crate::repo_view::{Opened, RepoView};
use crate::tab_list::TabList;
use crate::tab_session;
use crate::tab_title::titles;
use gpui::{
    AppContext, Context, Entity, FocusHandle, InteractiveElement, IntoElement, MouseButton, ParentElement,
    PathPromptOptions, Render, StatefulInteractiveElement, Styled, Subscription, Task, Window, div, px,
};
use gitcore::runner::{RepoKey, RepoLocation};
use gpui_component::{Sizable, WindowExt};
use gpui_component::button::{Button, ButtonVariants};
use gpui_component::label::Label;
use gpui_component::notification::Notification;
use gpui_component::tab::{Tab as TabItem, TabBar};
use gpui_component::tooltip::Tooltip;
use std::path::PathBuf;
use std::time::Duration;

const POLL_INTERVAL: Duration = Duration::from_secs(2);

struct Tab {
    view: Entity<RepoView>,
    source: String,
    key: Option<RepoKey>,
    _opened: Subscription,
}

pub struct Shell {
    focus: FocusHandle,
    tabs: TabList<Tab>,
    _activation: Subscription,
    _poll: Task<()>,
    _focus_lost: Subscription,
}

impl Shell {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let activation = cx.observe_window_activation(window, |this, window, cx| {
            if window.is_window_active() {
                follow_system(cx);
                if let Some(view) = this.active_view() {
                    view.update(cx, |view, cx| view.refresh_working(cx));
                }
            }
        });
        let poll = cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(POLL_INTERVAL).await;
                let alive = this.update_in(cx, |this, window, cx| {
                    if window.is_window_active()
                        && let Some(view) = this.active_view()
                    {
                        view.update(cx, |view, cx| view.poll_working(cx));
                    }
                });
                if alive.is_err() {
                    break;
                }
            }
        });
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let focus_lost = cx.on_focus_lost(window, |this, window, cx| {
            if window.has_active_dialog(cx) {
                return;
            }
            match window.focus_lost_restore_target(cx) {
                Some(handle) => window.focus(&handle, cx),
                None => this.focus_active(window, cx),
            }
            cx.notify();
        });
        Self { focus, tabs: TabList::new(), _activation: activation, _poll: poll, _focus_lost: focus_lost }
    }

    fn active_view(&self) -> Option<Entity<RepoView>> {
        let index = self.tabs.active()?;
        self.tabs.entries().get(index).map(|tab| tab.view.clone())
    }

    fn focus_active(&self, window: &mut Window, cx: &mut Context<Self>) {
        let handle = match self.active_view() {
            Some(view) => view.read(cx).focus_handle().clone(),
            None => self.focus.clone(),
        };
        window.focus(&handle, cx);
    }

    fn find(&self, key: &RepoKey, except: Option<&Entity<RepoView>>) -> Option<usize> {
        self.tabs
            .entries()
            .iter()
            .position(|tab| tab.key.as_ref() == Some(key) && Some(&tab.view) != except)
    }

    fn add(&mut self, path: String, view: Entity<RepoView>, window: &mut Window, cx: &mut Context<Self>) {
        let opened = cx.subscribe_in(&view, window, Self::on_opened);
        let key = key_of(&path);
        self.tabs.open(Tab { view, source: path, key, _opened: opened });
    }

    pub fn open(&mut self, path: String, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(existing) = key_of(&path).and_then(|key| self.find(&key, None)) {
            if let Some(tab) = self.tabs.entries().get(existing) {
                tab.view.update(cx, |view, cx| {
                    if view.is_failed() {
                        view.open(path, cx);
                    }
                });
            }
            self.activate(existing, window, cx);
            return;
        }
        let view = cx.new(RepoView::new);
        view.update(cx, |view, cx| view.open(path.clone(), cx));
        self.add(path, view, window, cx);
        self.focus_active(window, cx);
        self.changed(cx);
    }

    pub fn restore(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (paths, active) = tab_session::load();
        let active_key = paths.get(active).and_then(|path| key_of(path));
        for path in paths {
            if key_of(&path).is_some_and(|key| self.find(&key, None).is_some()) {
                continue;
            }
            let view = cx.new(|cx| RepoView::pending(path.clone(), cx));
            self.add(path, view, window, cx);
        }
        let active = active_key.and_then(|key| self.find(&key, None)).unwrap_or(0);
        self.activate(active, window, cx);
    }

    fn changed(&self, cx: &mut Context<Self>) {
        let sources: Vec<String> = self.tabs.entries().iter().map(|tab| tab.source.clone()).collect();
        tab_session::save(&sources, self.tabs.active().unwrap_or(0));
        cx.notify();
    }

    fn show_active(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus_active(window, cx);
        if let Some(view) = self.active_view() {
            view.update(cx, |view, cx| view.activate(cx));
        }
        self.changed(cx);
    }

    fn on_opened(&mut self, view: &Entity<RepoView>, event: &Opened, window: &mut Window, cx: &mut Context<Self>) {
        let Some(index) = self.tabs.entries().iter().position(|tab| &tab.view == view) else {
            return;
        };
        let key = event.0.key();
        if let Some(existing) = self.find(&key, Some(view)) {
            let was_active = self.tabs.active() == Some(index);
            if self.tabs.close_in_favor_of(index, existing) {
                if was_active {
                    self.show_active(window, cx);
                } else {
                    self.changed(cx);
                }
            }
            return;
        }
        if let Some(tab) = self.tabs.entry_mut(index) {
            tab.key = Some(key);
            tab.source = event.0.open_path();
        }
        self.changed(cx);
    }

    fn activate(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.tabs.activate(index) {
            self.show_active(window, cx);
        }
    }

    fn close_active(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(index) = self.tabs.active() {
            self.close(index, window, cx);
        }
    }

    fn close(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let was_active = self.tabs.active() == Some(index);
        if self.tabs.close(index).is_none() {
            return;
        }
        if was_active {
            self.show_active(window, cx);
        } else {
            self.changed(cx);
        }
    }

    fn choose_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: None,
        });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(result) = picked.await else {
                return;
            };
            this.update_in(cx, |this, window, cx| match folder_choice(result) {
                FolderChoice::Open(path) => this.open(path, window, cx),
                FolderChoice::Failed(message) => window.push_notification(Notification::error(message), cx),
                FolderChoice::Cancelled => {}
            })
            .ok();
        })
        .detach();
    }

    fn open_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if window.has_active_dialog(cx) {
            return;
        }
        let settings = cx.new(Settings::new);
        window.open_dialog(cx, move |dialog, _, _| {
            let settings = settings.clone();
            dialog
                .title("Settings")
                .w(px(520.0))
                .content(move |content, _, _| content.child(settings.clone()))
        });
    }

    fn tab_bar(&self, cx: &mut Context<Self>) -> TabBar {
        let sources: Vec<String> = self.tabs.entries().iter().map(|tab| tab.source.clone()).collect();
        let items = titles(&sources).into_iter().zip(sources).enumerate().map(|(index, (title, source))| {
            TabItem::new()
                .label(title)
                .suffix(
                    Button::new(("close", index))
                        .ghost()
                        .small()
                        .label("×")
                        .on_click(cx.listener(move |this, _, window, cx| {
                            cx.stop_propagation();
                            this.close(index, window, cx);
                        })),
                )
                .on_mouse_up(
                    MouseButton::Middle,
                    cx.listener(move |this, _, window, cx| this.close(index, window, cx)),
                )
                .tooltip(move |window, cx| Tooltip::new(source.clone()).build(window, cx))
        });
        TabBar::new("tabs")
            .underline()
            .selected_index(self.tabs.active().unwrap_or(usize::MAX))
            .on_click(cx.listener(|this, index: &usize, window, cx| this.activate(*index, window, cx)))
            .children(items)
            .suffix(
                div()
                    .flex()
                    .items_center()
                    .child(
                        Button::new("open")
                            .ghost()
                            .label("+")
                            .on_click(cx.listener(|this, _, window, cx| this.choose_folder(window, cx))),
                    )
                    .child(
                        Button::new("settings")
                            .ghost()
                            .label("\u{2699}")
                            .tooltip("Settings")
                            .on_click(cx.listener(|this, _, window, cx| this.open_settings(window, cx))),
                    ),
            )
    }
}

impl Render for Shell {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match self.active_view() {
            Some(view) => div().flex().flex_col().flex_1().min_h_0().child(view).into_any_element(),
            None => div()
                .flex()
                .flex_col()
                .items_start()
                .gap_2()
                .child(Label::new("Open a repository to begin"))
                .child(
                    Button::new("open-empty")
                        .primary()
                        .label("Open repository...")
                        .on_click(cx.listener(|this, _, window, cx| this.choose_folder(window, cx))),
                )
                .into_any_element(),
        };
        div()
            .size_full()
            .track_focus(&self.focus)
            .on_action(cx.listener(|_, _: &FocusNext, window, cx| window.focus_next(cx)))
            .on_action(cx.listener(|_, _: &FocusPrevious, window, cx| window.focus_prev(cx)))
            .on_action(cx.listener(|this, _: &TabNext, window, cx| {
                if let Some(index) = this.tabs.next() {
                    this.activate(index, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &TabPrevious, window, cx| {
                if let Some(index) = this.tabs.previous() {
                    this.activate(index, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &TabClose, window, cx| this.close_active(window, cx)))
            .on_action(cx.listener(|this, _: &TabOpen, window, cx| this.choose_folder(window, cx)))
            .on_action(cx.listener(|this, _: &SettingsOpen, window, cx| this.open_settings(window, cx)))
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .child(self.tab_bar(cx))
            .child(body)
    }
}

fn key_of(path: &str) -> Option<RepoKey> {
    RepoLocation::parse(path).ok().map(|location| location.key())
}

#[derive(Debug, PartialEq, Eq)]
enum FolderChoice {
    Open(String),
    Cancelled,
    Failed(String),
}

fn folder_choice<E: std::fmt::Display>(result: Result<Option<Vec<PathBuf>>, E>) -> FolderChoice {
    match result {
        Ok(Some(paths)) => match paths.into_iter().next() {
            Some(path) => FolderChoice::Open(path.to_string_lossy().into_owned()),
            None => FolderChoice::Cancelled,
        },
        Ok(None) => FolderChoice::Cancelled,
        Err(error) => FolderChoice::Failed(format!("Cannot choose a folder: {error}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chosen_folder_opens() {
        let result: Result<_, String> = Ok(Some(vec![PathBuf::from("C:/repo")]));
        assert_eq!(folder_choice(result), FolderChoice::Open("C:/repo".to_owned()));
    }

    #[test]
    fn a_cancel_stays_silent() {
        assert_eq!(folder_choice(Ok::<_, String>(None)), FolderChoice::Cancelled);
        assert_eq!(folder_choice(Ok::<_, String>(Some(Vec::new()))), FolderChoice::Cancelled);
    }

    #[test]
    fn a_failed_picker_shows_the_reason() {
        let result: Result<Option<Vec<PathBuf>>, String> = Err("no shell".to_owned());
        assert_eq!(folder_choice(result), FolderChoice::Failed("Cannot choose a folder: no shell".to_owned()));
    }
}
