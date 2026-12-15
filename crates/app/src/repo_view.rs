use crate::bench::ScrollBench;
use crate::branches::{branches_view, create_branch_here};
use crate::keyboard::{Step, list_region, stepped};
use crate::keymap::{BranchCreateHere, ListNext, ListPrevious, Region};
use crate::sync::{sync_buttons, sync_note_line};
use crate::theme::{MONO, chip_colors};
use crate::detail::{Detail, Load, detail_view, file_rows};
use crate::graph::{CommitRow, GraphState, ROW_HEIGHT, lane_cell};
use chrono::{DateTime, Local};
use gitcore::branch::StartPoint;
use gitcore::changes::{ChangesError, FileChange, commit_changes};
use gitcore::diff::commit_file_patch;
use gitcore::log::Oid;
use gitcore::refs::{RefLabel, by_commit, list_refs};
use gitcore::repo::open_repository;
use gitcore::runner::{RepoLocation, Runner};
use gpui::{
    AnyElement, AppContext, Context, Div, EventEmitter, FocusHandle, Hsla, InteractiveElement, IntoElement,
    ParentElement, Render, ScrollStrategy, StatefulInteractiveElement, Styled, Window,
    UniformListScrollHandle, div, prelude::FluentBuilder, px, uniform_list,
};
use crate::working::{Mode, changes_view};
use gpui_component::ActiveTheme;
use gpui_component::Selectable;
use gpui_component::button::Button;
use gpui_component::diff::{DiffFile, DiffState};
use gpui_component::label::Label;
use gpui_component::menu::ContextMenuExt;
use std::collections::HashMap;
use std::ops::Range;
use std::time::Instant;

const BATCH_SIZE: usize = 500;
const PREFETCH_ROWS: usize = 100;
const SHORT_ID_LENGTH: usize = 7;
const AUTHOR_WIDTH: f32 = 140.0;
const DATE_WIDTH: f32 = 150.0;
const ID_WIDTH: f32 = 76.0;
const LABEL_MAX_WIDTH: f32 = 180.0;

enum Screen {
    Pending(String),
    Loading,
    Loaded(Box<GraphState>),
    Failed(String),
}

pub struct Opened(pub RepoLocation);

impl EventEmitter<Opened> for RepoView {}

pub struct RepoView {
    focus: FocusHandle,
    screen: Screen,
    scroll: UniformListScrollHandle,
    bench: Option<ScrollBench>,
}

impl RepoView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus: cx.focus_handle(),
            screen: Screen::Loading,
            scroll: UniformListScrollHandle::new(),
            bench: ScrollBench::from_env(),
        }
    }

    pub fn pending(path: String, cx: &mut Context<Self>) -> Self {
        Self { screen: Screen::Pending(path), ..Self::new(cx) }
    }

    pub fn is_failed(&self) -> bool {
        matches!(self.screen, Screen::Failed(_))
    }

    pub fn activate(&mut self, cx: &mut Context<Self>) {
        match &self.screen {
            Screen::Pending(path) => self.open(path.clone(), cx),
            _ => self.refresh_all(cx),
        }
    }

    pub fn focus_handle(&self) -> &FocusHandle {
        &self.focus
    }

    pub fn graph(&self) -> Option<&GraphState> {
        match &self.screen {
            Screen::Loaded(graph) => Some(graph),
            _ => None,
        }
    }

    pub fn graph_mut(&mut self) -> Option<&mut GraphState> {
        match &mut self.screen {
            Screen::Loaded(graph) => Some(graph),
            _ => None,
        }
    }

    pub fn open(&mut self, path: String, cx: &mut Context<Self>) {
        if let Some(bench) = &mut self.bench {
            bench.start();
        }
        self.screen = Screen::Loading;
        cx.notify();
        let source = path.clone();
        let task = cx
            .background_executor()
            .spawn(async move { open_repository(&path, BATCH_SIZE) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| {
                this.screen = match result {
                    Ok(opened) => {
                        Screen::Loaded(Box::new(GraphState::new(opened, source, cx)))
                    }
                    Err(error) => Screen::Failed(error.to_string()),
                };
                if let Screen::Loaded(graph) = &this.screen {
                    cx.emit(Opened(graph.location.clone()));
                }
                this.load_more(cx);
                this.refresh_working(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn check_refs(&mut self, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        if graph.working.busy() || graph.refs_task.is_some() {
            return;
        }
        let location = graph.location.clone();
        let task = cx
            .background_executor()
            .spawn(async move { list_refs(&location).map(by_commit).ok() });
        graph.refs_task = Some(cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| this.finish_refs_check(result, cx)).ok();
        }));
    }

    fn finish_refs_check(&mut self, fresh: Option<HashMap<Oid, Vec<RefLabel>>>, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        graph.refs_task = None;
        if refs_changed(fresh.as_ref(), &graph.refs) {
            self.reload_history(cx);
        }
    }

    pub fn refresh_all(&mut self, cx: &mut Context<Self>) {
        self.refresh_working(cx);
        self.check_refs(cx);
    }

    pub fn reload_history(&mut self, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        let source = graph.source.clone();
        let task = cx
            .background_executor()
            .spawn(async move { open_repository(&source, BATCH_SIZE) });
        graph.refs_task = Some(cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| {
                let scroll = this.scroll.clone();
                if let Some(graph) = this.graph_mut() {
                    graph.refs_task = None;
                    match result {
                        Ok(opened) => graph.replace_history(opened),
                        Err(error) => graph.error = Some(error.to_string()),
                    }
                    scroll.scroll_to_item(0, ScrollStrategy::Top);
                }
                this.load_more(cx);
                cx.notify();
            })
            .ok();
        }));
    }

    fn load_more(&mut self, cx: &mut Context<Self>) {
        let Screen::Loaded(graph) = &mut self.screen else {
            return;
        };
        if graph.reading.is_some() {
            return;
        }
        let Some(mut stream) = graph.stream.take() else {
            return;
        };
        let task = cx.background_executor().spawn(async move {
            let batch = stream.next_batch();
            (stream, batch)
        });
        graph.reading = Some(cx.spawn(async move |this, cx| {
            let (stream, batch) = task.await;
            this.update(cx, |this, cx| {
                if let Some(bench) = &mut this.bench {
                    bench.on_batch();
                }
                if let Screen::Loaded(graph) = &mut this.screen {
                    graph.finish_read(stream, batch);
                }
                cx.notify();
            })
            .ok();
        }));
    }

    fn rows_in(&mut self, range: Range<usize>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Screen::Loaded(graph) = &self.screen else {
            return Vec::new();
        };
        let started = Instant::now();
        let selected_row = graph.detail.as_ref().map(|detail| detail.row);
        let selected_background = cx.theme().list_active;
        let rows = range
            .clone()
            .filter_map(|index| graph.rows.get(index).map(|row| (index, row)))
            .map(|(index, row)| {
                let labels = graph.refs.get(&row.commit.id).map(Vec::as_slice);
                let background = (selected_row == Some(index)).then_some(selected_background);
                commit_row(row, labels.unwrap_or_default(), background)
                    .id(("commit", index))
                    .on_click(cx.listener(move |this, _, _, cx| this.select_commit(index, cx)))
                    .context_menu(create_branch_here(
                        cx.entity(),
                        StartPoint::Commit(row.commit.id.clone()),
                        start_label(&row.commit),
                    ))
                    .into_any_element()
            })
            .collect();
        if let Some(bench) = &mut self.bench {
            bench.record_row_build(started.elapsed());
        }
        if range.end + PREFETCH_ROWS >= graph.rows.len() {
            self.load_more(cx);
        }
        rows
    }

    pub fn select_commit(&mut self, index: usize, cx: &mut Context<Self>) {
        let Screen::Loaded(graph) = &mut self.screen else {
            return;
        };
        let Some(row) = graph.rows.get(index) else {
            return;
        };
        let commit = row.commit.clone();
        let location = graph.location.clone();
        let id = commit.id.clone();
        let task = cx
            .background_executor()
            .spawn(async move { commit_changes(&location, &id) });
        let mut detail = Detail::new(index, commit);
        detail.files_task = Some(cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| this.finish_changes(result, cx)).ok();
        }));
        graph.detail = Some(detail);
        cx.notify();
    }

    fn step_commit(&mut self, step: Step, cx: &mut Context<Self>) {
        let Screen::Loaded(graph) = &self.screen else {
            return;
        };
        let current = graph.detail.as_ref().map(|detail| detail.row);
        let Some(index) = stepped(graph.rows.len(), current, step) else {
            return;
        };
        self.scroll.scroll_to_item(index, ScrollStrategy::Nearest);
        self.select_commit(index, cx);
    }

    fn start_branch_from_selected_commit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Screen::Loaded(graph) = &self.screen else {
            return;
        };
        let Some(detail) = &graph.detail else {
            return;
        };
        let (point, label) = (StartPoint::Commit(detail.commit.id.clone()), start_label(&detail.commit));
        self.start_branch_from(point, label, window, cx);
    }

    pub fn step_file(&mut self, step: Step, cx: &mut Context<Self>) {
        let Screen::Loaded(graph) = &self.screen else {
            return;
        };
        let Some(detail) = &graph.detail else {
            return;
        };
        let Load::Ready(files) = &detail.files else {
            return;
        };
        let Some(index) = stepped(files.len(), detail.selected_file, step) else {
            return;
        };
        graph.files_nav.scroll.scroll_to_item(index, ScrollStrategy::Nearest);
        self.select_file(index, cx);
    }

    fn finish_changes(&mut self, result: Result<Vec<FileChange>, ChangesError>, cx: &mut Context<Self>) {
        let Screen::Loaded(graph) = &mut self.screen else {
            return;
        };
        let Some(detail) = &mut graph.detail else {
            return;
        };
        detail.files_task = None;
        let has_files = matches!(&result, Ok(files) if !files.is_empty());
        detail.files = match result {
            Ok(files) => Load::Ready(files),
            Err(error) => Load::Failed(error.to_string()),
        };
        if has_files {
            self.select_file(0, cx);
        }
        cx.notify();
    }

    pub fn select_file(&mut self, file_index: usize, cx: &mut Context<Self>) {
        let Screen::Loaded(graph) = &mut self.screen else {
            return;
        };
        let location = graph.location.clone();
        let Some(detail) = &mut graph.detail else {
            return;
        };
        let Load::Ready(files) = &detail.files else {
            return;
        };
        let Some(change) = files.get(file_index) else {
            return;
        };
        let paths: Vec<String> = change.patch_paths().into_iter().map(str::to_owned).collect();
        let id = detail.commit.id.clone();
        detail.selected_file = Some(file_index);
        detail.patch = Some(Load::Loading);
        let task = cx.background_executor().spawn(async move {
            let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
            let patch = commit_file_patch(&location, &id, &paths).map_err(|error| error.to_string())?;
            DiffFile::parse(&patch).map_err(|error| error.to_string())
        });
        detail.patch_task = Some(cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| this.finish_patch(result, cx)).ok();
        }));
        cx.notify();
    }

    fn finish_patch(&mut self, result: Result<Vec<DiffFile>, String>, cx: &mut Context<Self>) {
        let patch = match result {
            Ok(files) => Load::Ready(cx.new(|cx| DiffState::new(files, cx))),
            Err(message) => Load::Failed(message),
        };
        let Screen::Loaded(graph) = &mut self.screen else {
            return;
        };
        let Some(detail) = &mut graph.detail else {
            return;
        };
        detail.patch_task = None;
        detail.patch = Some(patch);
        cx.notify();
    }

    pub fn file_rows(&mut self, range: Range<usize>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        match &self.screen {
            Screen::Loaded(graph) => graph
                .detail
                .as_ref()
                .map(|detail| file_rows(detail, range, cx))
                .unwrap_or_default(),
            _ => Vec::new(),
        }
    }

    fn graph_view(&self, graph: &GraphState, cx: &mut Context<Self>) -> AnyElement {
        let status = match (&graph.error, graph.rows.len()) {
            (Some(error), _) => error.clone(),
            (None, 0) if graph.stream.is_none() && graph.reading.is_none() => {
                "No commits yet".to_owned()
            }
            (None, 0) => "Loading commits...".to_owned(),
            (None, count) => format!("{} - {count} commits loaded", describe(graph)),
        };
        let history = graph.mode == Mode::History;
        let tabs = div()
            .flex()
            .flex_none()
            .gap_2()
            .child(
                Button::new("history")
                    .label("History")
                    .selected(history)
                    .on_click(cx.listener(|this, _, _, cx| this.show_history(cx))),
            )
            .child(
                Button::new("changes")
                    .label(format!("Changes ({})", graph.working.change_count()))
                    .selected(!history)
                    .on_click(cx.listener(|this, _, window, cx| this.show_changes(window, cx))),
            );
        let body = if history {
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .gap_1()
                .child(Label::new(status))
                .child(
                    list_region("history-region", &graph.history_focus, cx.theme().ring)
                        .flex_1()
                        .min_h_0()
                        .key_context(Region::HistoryList.context())
                        .on_action(cx.listener(|this, _: &ListPrevious, _, cx| this.step_commit(Step::Previous, cx)))
                        .on_action(cx.listener(|this, _: &ListNext, _, cx| this.step_commit(Step::Next, cx)))
                        .on_action(cx.listener(|this, _: &BranchCreateHere, window, cx| {
                            this.start_branch_from_selected_commit(window, cx)
                        }))
                        .child(
                            uniform_list(
                                "graph",
                                graph.rows.len(),
                                cx.processor(|this, range, _, cx| this.rows_in(range, cx)),
                            )
                            .size_full()
                            .track_scroll(&self.scroll),
                        ),
                )
                .children(
                    graph
                        .detail
                        .as_ref()
                        .map(|detail| detail_view(detail, &graph.files_nav, cx)),
                )
                .into_any_element()
        } else {
            changes_view(&graph.working, cx)
        };
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .gap_1()
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_between()
                    .child(tabs)
                    .child(sync_buttons(graph, cx)),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .gap_2()
                    .child(branches_view(graph, cx))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .min_h_0()
                            .child(body),
                    ),
            )
            .child(sync_note_line(graph, cx))
            .into_any_element()
    }
}

impl Render for RepoView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let (Screen::Loaded(graph), Some(bench)) = (&self.screen, &mut self.bench) {
            let finished = graph.stream.is_none() && graph.reading.is_none();
            match bench.on_frame(graph.rows.len(), finished, &self.scroll) {
                Some(report) => {
                    println!("{report}");
                    cx.quit();
                }
                None => window.request_animation_frame(),
            }
        }
        let body = match &self.screen {
            Screen::Pending(_) | Screen::Loading => Label::new("Opening...").into_any_element(),
            Screen::Failed(message) => Label::new(message.clone()).into_any_element(),
            Screen::Loaded(graph) => self.graph_view(graph, cx),
        };
        div()
            .size_full()
            .track_focus(&self.focus)
            .flex()
            .flex_col()
            .child(body)
    }
}

fn describe(graph: &GraphState) -> String {
    match &graph.location.runner {
        Runner::Windows => graph.location.path.clone(),
        Runner::Wsl { distro } => format!("wsl:{distro}:{}", graph.location.path),
    }
}

fn short_id(commit: &gitcore::log::Commit) -> String {
    commit.id.as_str().chars().take(SHORT_ID_LENGTH).collect()
}

fn start_label(commit: &gitcore::log::Commit) -> String {
    format!("{} {}", short_id(commit), commit.subject)
}

fn commit_row(row: &CommitRow, labels: &[RefLabel], background: Option<Hsla>) -> Div {
    let commit = &row.commit;
    let short_id = short_id(commit);
    div()
        .w_full()
        .h(px(ROW_HEIGHT))
        .flex()
        .items_center()
        .gap_3()
        .when_some(background, |row, color| row.bg(color))
        .child(lane_cell(row))
        .children(labels.iter().map(label_chip))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .child(commit.subject.clone()),
        )
        .child(fixed_column(AUTHOR_WIDTH, commit.author.clone()))
        .child(fixed_column(DATE_WIDTH, format_time(commit.time)))
        .child(fixed_column(ID_WIDTH, short_id).font_family(MONO))
}

fn label_chip(label: &RefLabel) -> impl IntoElement {
    let (background, text) = chip_colors(label.kind, label.is_head);
    div()
        .flex_none()
        .max_w(px(LABEL_MAX_WIDTH))
        .px_1()
        .rounded_sm()
        .text_xs()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .bg(background)
        .text_color(text)
        .child(label.name.clone())
}

fn fixed_column(width: f32, text: String) -> Div {
    div()
        .w(px(width))
        .flex_none()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .child(text)
}

pub fn format_time(unix_seconds: i64) -> String {
    DateTime::from_timestamp(unix_seconds, 0)
        .map(|utc| utc.with_timezone(&Local).format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_default()
}

fn refs_changed(fresh: Option<&HashMap<Oid, Vec<RefLabel>>>, shown: &HashMap<Oid, Vec<RefLabel>>) -> bool {
    fresh.is_some_and(|fresh| fresh != shown)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gitcore::refs::RefKind;

    fn grouped(names: &[&str]) -> HashMap<Oid, Vec<RefLabel>> {
        let target = Oid::parse(&"a".repeat(40)).unwrap();
        let labels = names
            .iter()
            .map(|name| RefLabel {
                name: (*name).to_owned(),
                kind: RefKind::Branch,
                target: target.clone(),
                is_head: false,
                upstream: None,
            })
            .collect();
        by_commit(labels)
    }

    #[test]
    fn equal_refs_do_not_reload() {
        assert!(!refs_changed(Some(&grouped(&["main", "topic"])), &grouped(&["main", "topic"])));
    }

    #[test]
    fn a_different_set_of_refs_reloads() {
        assert!(refs_changed(Some(&grouped(&["main", "topic", "outside"])), &grouped(&["main", "topic"])));
        assert!(refs_changed(Some(&grouped(&["main"])), &grouped(&["main", "topic"])));
    }

    #[test]
    fn a_failed_listing_does_not_reload() {
        assert!(!refs_changed(None, &grouped(&["main"])));
    }
}