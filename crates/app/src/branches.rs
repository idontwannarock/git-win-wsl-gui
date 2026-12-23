use crate::graph::GraphState;
use crate::repo_view::RepoView;
use crate::sync::SyncNote;
use crate::keyboard::{Step, list_region, stepped};
use crate::keymap::{
    BranchCheckout, BranchCreate, BranchCreateHere, BranchDelete, BranchMerge, BranchRename, ListNext,
    ListPrevious, Region,
};
use gitcore::branch::{
    DeleteMode, StartPoint, checkout_local, checkout_remote, create, delete, remote_counterpart,
    rename, same_branch_name,
};
use gitcore::log::Oid;
use gitcore::merge::{MergeOutcome, merge};
use gitcore::refs::{RefKind, RefLabel};
use gitcore::remote::delete_remote_branch;
use gpui::{
    AnyElement, AppContext, ClickEvent, Context, Entity, Hsla, InteractiveElement, IntoElement,
    ParentElement, ScrollStrategy, StatefulInteractiveElement, Styled, Subscription, Window, div,
    prelude::FluentBuilder, px, uniform_list,
};
use gpui_component::ActiveTheme;
use gpui_component::Disableable;
use gpui_component::StyledExt;
use gpui_component::button::Button;
use gpui_component::checkbox::Checkbox;
use gpui_component::input::{Input, InputEvent, InputState};
use gpui_component::label::Label;
use gpui_component::menu::{ContextMenuExt, PopupMenu, PopupMenuItem};
use std::collections::HashMap;
use std::ops::Range;

const PANEL_WIDTH: f32 = 220.0;
const ROW_HEIGHT: f32 = 22.0;
const ERROR_MAX_HEIGHT: f32 = 120.0;

pub enum Entry {
    Header(&'static str),
    Branch(RefLabel),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct AlsoRemote {
    name: String,
    ticked: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum DeletePrompt {
    Local { name: String, mode: DeleteMode, remote: Option<AlsoRemote> },
    Remote { name: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Start {
    point: StartPoint,
    label: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct MergePrompt {
    kind: RefKind,
    from: String,
    into: String,
    always_commit: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Prompt {
    Merge(MergePrompt),
    Delete(DeletePrompt),
    Rename(String),
    Create(Option<Start>),
}

pub struct BranchPanel {
    entries: Vec<Entry>,
    selected: Option<(RefKind, String)>,
    error: Option<String>,
    prompt: Option<Prompt>,
    input: Option<Entity<InputState>>,
    input_subscription: Option<Subscription>,
}

impl BranchPanel {
    pub fn new(refs: &HashMap<Oid, Vec<RefLabel>>) -> Self {
        Self {
            entries: entries(refs),
            selected: None,
            error: None,
            prompt: None,
            input: None,
            input_subscription: None,
        }
    }

    fn select(&mut self, kind: RefKind, name: String) {
        self.selected = Some((kind, name));
        self.prompt = None;
    }

    fn deletable_branch(&self) -> Option<&RefLabel> {
        self.selected_branch()
            .filter(|label| label.kind == RefKind::RemoteBranch || !label.is_head)
    }

    fn can_delete(&self) -> bool {
        self.deletable_branch().is_some()
    }

    fn ask_delete(&mut self) {
        let Some(label) = self.deletable_branch() else {
            return;
        };
        let prompt = match label.kind {
            RefKind::RemoteBranch => DeletePrompt::Remote { name: label.name.clone() },
            _ => {
                let remote = remote_counterpart(
                    &label.name,
                    label.upstream.as_deref(),
                    &remote_branch_names(&self.entries),
                );
                DeletePrompt::Local {
                    name: label.name.clone(),
                    mode: DeleteMode::IfMerged,
                    remote: remote.map(|name| AlsoRemote { name, ticked: false }),
                }
            }
        };
        self.prompt = Some(Prompt::Delete(prompt));
    }

    pub fn clear_error(&mut self) {
        self.error = None;
    }

    fn current_branch(&self) -> Option<&str> {
        self.entries.iter().find_map(|entry| match entry {
            Entry::Branch(label) if label.is_head => Some(label.name.as_str()),
            _ => None,
        })
    }

    fn ask_merge(&mut self) {
        let (Some(into), Some(source)) = (self.current_branch(), self.selected_branch()) else {
            return;
        };
        if source.is_head {
            return;
        }
        self.prompt = Some(Prompt::Merge(MergePrompt {
            kind: source.kind,
            from: source.name.clone(),
            into: into.to_owned(),
            always_commit: false,
        }));
    }

    fn toggle_always_commit(&mut self) {
        if let Some(Prompt::Merge(prompt)) = self.prompt.as_mut() {
            prompt.always_commit = !prompt.always_commit;
        }
    }

    fn take_merge(&mut self) -> Option<MergePrompt> {
        match self.prompt.take() {
            Some(Prompt::Merge(prompt)) => Some(prompt),
            other => {
                self.prompt = other;
                None
            }
        }
    }

    fn ask_rename(&mut self, name: &str) -> bool {
        let exists = self.find_branch(RefKind::Branch, name).is_some();
        if exists {
            self.prompt = Some(Prompt::Rename(name.to_owned()));
        }
        exists
    }

    fn ask_create(&mut self, start: Option<Start>) {
        self.prompt = Some(Prompt::Create(start));
    }

    fn cancel_prompt(&mut self) {
        self.prompt = None;
    }

    fn end_rename(&mut self, name: &str) {
        if self.renaming() == Some(name) {
            self.prompt = None;
        }
    }

    fn end_create(&mut self, used: Option<&Start>) {
        if self.creating() == Some(used) {
            self.prompt = None;
        }
    }

    fn renaming(&self) -> Option<&str> {
        match &self.prompt {
            Some(Prompt::Rename(name)) => Some(name.as_str()),
            _ => None,
        }
    }

    fn creating(&self) -> Option<Option<&Start>> {
        match &self.prompt {
            Some(Prompt::Create(start)) => Some(start.as_ref()),
            _ => None,
        }
    }

    fn find_branch(&self, kind: RefKind, name: &str) -> Option<&RefLabel> {
        self.entries.iter().find_map(|entry| match entry {
            Entry::Branch(label) if label.kind == kind && label.name == name => Some(label),
            _ => None,
        })
    }

    fn ask_again(&mut self, name: &str) {
        if self.prompt.is_none() && self.selected.as_ref().is_some_and(|(_, selected)| selected == name) {
            self.ask_delete();
        }
    }

    fn delete_mut(&mut self) -> Option<&mut DeletePrompt> {
        match self.prompt.as_mut() {
            Some(Prompt::Delete(prompt)) => Some(prompt),
            _ => None,
        }
    }

    fn toggle_remote(&mut self) {
        if let Some(DeletePrompt::Local { remote: Some(remote), .. }) = self.delete_mut() {
            remote.ticked = !remote.ticked;
        }
    }

    fn toggle_force(&mut self) {
        if let Some(DeletePrompt::Local { mode, .. }) = self.delete_mut() {
            *mode = match *mode {
                DeleteMode::IfMerged => DeleteMode::Force,
                DeleteMode::Force => DeleteMode::IfMerged,
            };
        }
    }

    fn confirming_delete(&self) -> Option<&DeletePrompt> {
        match &self.prompt {
            Some(Prompt::Delete(prompt)) => Some(prompt),
            _ => None,
        }
    }

    fn stepped_selection(&self, step: Step) -> Option<(usize, RefKind, String)> {
        stepped_branch(&self.entries, self.selected.as_ref(), step)
    }

    pub fn show_refs(&mut self, refs: &HashMap<Oid, Vec<RefLabel>>) {
        self.entries = entries(refs);
        let stale = match &self.prompt {
            Some(Prompt::Delete(_)) => !self.can_delete(),
            Some(Prompt::Rename(name)) => self.find_branch(RefKind::Branch, name).is_none(),
            Some(Prompt::Merge(MergePrompt { kind, from, into, .. })) => {
                self.find_branch(*kind, from).is_none() || self.current_branch() != Some(into)
            }
            _ => false,
        };
        if stale {
            self.prompt = None;
        }
        let names = remote_branch_names(&self.entries);
        if let Some(Prompt::Delete(DeletePrompt::Local { remote, .. })) = self.prompt.as_mut()
            && remote.as_ref().is_some_and(|also| !names.contains(&also.name.as_str()))
        {
            *remote = None;
        }
    }

    fn selected_branch(&self) -> Option<&RefLabel> {
        let (kind, name) = self.selected.as_ref()?;
        self.find_branch(*kind, name)
    }

    fn selected_start(&self) -> Option<Start> {
        let label = self.selected_branch()?;
        Some(Start { point: start_point(label.kind, &label.name), label: label.name.clone() })
    }

    fn can_check_out(&self) -> bool {
        self.selected_branch().is_some_and(|label| !label.is_head)
    }
}

fn remote_branch_names(entries: &[Entry]) -> Vec<&str> {
    entries
        .iter()
        .filter_map(|entry| match entry {
            Entry::Branch(label) if label.kind == RefKind::RemoteBranch => Some(label.name.as_str()),
            _ => None,
        })
        .collect()
}

fn stepped_branch(
    entries: &[Entry],
    selected: Option<&(RefKind, String)>,
    step: Step,
) -> Option<(usize, RefKind, String)> {
    let branches: Vec<(usize, &RefLabel)> = entries
        .iter()
        .enumerate()
        .filter_map(|(index, entry)| match entry {
            Entry::Branch(label) => Some((index, label)),
            Entry::Header(_) => None,
        })
        .collect();
    let current = selected.and_then(|(kind, name)| {
        branches
            .iter()
            .position(|(_, label)| label.kind == *kind && label.name == *name)
    });
    let (entry, label) = branches[stepped(branches.len(), current, step)?];
    Some((entry, label.kind, label.name.clone()))
}

fn entries(refs: &HashMap<Oid, Vec<RefLabel>>) -> Vec<Entry> {
    let mut local = Vec::new();
    let mut remote = Vec::new();
    for label in refs.values().flatten() {
        match label.kind {
            RefKind::Branch => local.push(label),
            RefKind::RemoteBranch => remote.push(label),
            RefKind::Tag => {}
        }
    }
    let mut entries = Vec::new();
    for (title, mut group) in [("Local", local), ("Remote", remote)] {
        if group.is_empty() {
            continue;
        }
        group.sort_by(|a, b| a.name.cmp(&b.name));
        entries.push(Entry::Header(title));
        entries.extend(group.into_iter().map(|label| Entry::Branch(label.clone())));
    }
    entries
}

impl RepoView {
    pub fn select_branch(&mut self, kind: RefKind, name: String, cx: &mut Context<Self>) {
        if let Some(graph) = self.graph_mut() {
            graph.branches.select(kind, name);
            cx.notify();
        }
    }

    fn step_branch(&mut self, step: Step, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        let Some((entry, kind, name)) = graph.branches.stepped_selection(step) else {
            return;
        };
        graph.branches_nav.scroll.scroll_to_item(entry, ScrollStrategy::Nearest);
        self.select_branch(kind, name, cx);
    }

    pub fn checkout_selected(&mut self, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        if graph.working.busy() || !graph.branches.can_check_out() {
            return;
        }
        let Some((kind, name)) = graph.branches.selected.clone() else {
            return;
        };
        let location = graph.location.clone();
        graph.branches.error = None;
        let task = cx.background_executor().spawn(async move {
            let result = match kind {
                RefKind::RemoteBranch => checkout_remote(&location, &name),
                _ => checkout_local(&location, &name),
            };
            result.map_err(|error| error.to_string())
        });
        let started = cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| this.finish_branch_command(result, cx)).ok();
        });
        self.start_action("Checking out...", started, cx);
    }

    fn open_input(&mut self, text: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        if graph.branches.input.is_none() {
            let state = cx.new(|cx| InputState::new(window, cx).placeholder("New branch name"));
            graph.branches.input_subscription = Some(cx.subscribe_in(
                &state,
                window,
                |this, _, event: &InputEvent, _, cx| match event {
                    InputEvent::Change => cx.notify(),
                    InputEvent::PressEnter { .. } => this.confirm_input(cx),
                    _ => {}
                },
            ));
            graph.branches.input = Some(state);
        }
        if let Some(state) = &graph.branches.input {
            state.update(cx, |state, cx| {
                state.set_value(text, window, cx);
                state.focus(window, cx);
            });
        }
        cx.notify();
    }

    fn confirm_input(&mut self, cx: &mut Context<Self>) {
        let Some(graph) = self.graph() else {
            return;
        };
        if graph.branches.creating().is_some() {
            self.create_branch(cx);
        } else if graph.branches.renaming().is_some() {
            self.confirm_rename(cx);
        }
    }

    fn start_create(&mut self, start: Option<Start>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        if graph.working.busy() {
            return;
        }
        graph.branches.ask_create(start);
        self.open_input(String::new(), window, cx);
    }

    fn start_create_at_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(start) = self.graph().and_then(|graph| graph.branches.selected_start()) else {
            return;
        };
        self.start_create(Some(start), window, cx);
    }

    pub fn start_branch_from(&mut self, point: StartPoint, label: String, window: &mut Window, cx: &mut Context<Self>) {
        self.start_create(Some(Start { point, label }), window, cx);
    }

    pub fn create_branch(&mut self, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        let (Some(used), Some(state)) = (
            graph.branches.creating().map(|start| start.cloned()),
            graph.branches.input.clone(),
        ) else {
            return;
        };
        let name = state.read(cx).value().trim().to_owned();
        if graph.working.busy() || name.is_empty() {
            return;
        }
        let location = graph.location.clone();
        let start = used.as_ref().map(|start| start.point.clone());
        graph.branches.error = None;
        let task = cx.background_executor().spawn(async move {
            create(&location, &name, start.as_ref()).map_err(|error| error.to_string())
        });
        let started = cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| this.finish_create(used.as_ref(), result, cx)).ok();
        });
        self.start_action("Creating branch...", started, cx);
    }

    fn finish_create(&mut self, used: Option<&Start>, result: Result<(), String>, cx: &mut Context<Self>) {
        if let (Ok(()), Some(graph)) = (&result, self.graph_mut()) {
            graph.branches.end_create(used);
        }
        self.finish_branch_command(result, cx);
    }

    pub fn start_rename(&mut self, name: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        if graph.working.busy() {
            return;
        }
        if graph.branches.ask_rename(&name) {
            self.open_input(name, window, cx);
        }
    }

    pub fn rename_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(graph) = self.graph() else {
            return;
        };
        if let Some((RefKind::Branch, name)) = graph.branches.selected.clone() {
            self.start_rename(name, window, cx);
        }
    }

    pub fn cancel_prompt(&mut self, cx: &mut Context<Self>) {
        if let Some(graph) = self.graph_mut() {
            graph.branches.cancel_prompt();
            cx.notify();
        }
    }

    pub fn confirm_rename(&mut self, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        let (Some(from), Some(state)) = (graph.branches.renaming(), graph.branches.input.clone()) else {
            return;
        };
        let (from, to) = (from.to_owned(), state.read(cx).value().trim().to_owned());
        if graph.working.busy() || to.is_empty() {
            return;
        }
        let location = graph.location.clone();
        let renamed = from.clone();
        graph.branches.error = None;
        let task = cx.background_executor().spawn(async move {
            rename(&location, &from, &to).map_err(|error| error.to_string())
        });
        let started = cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| this.finish_rename(&renamed, result, cx)).ok();
        });
        self.start_action("Renaming branch...", started, cx);
    }

    fn finish_rename(&mut self, from: &str, result: Result<(), String>, cx: &mut Context<Self>) {
        if let (Ok(()), Some(graph)) = (&result, self.graph_mut()) {
            graph.branches.end_rename(from);
        }
        self.finish_branch_command(result, cx);
    }

    pub fn ask_merge(&mut self, cx: &mut Context<Self>) {
        if let Some(graph) = self.graph_mut()
            && !graph.working.busy()
            && graph.working.stopped.is_none()
        {
            graph.branches.ask_merge();
            cx.notify();
        }
    }

    fn toggle_always_commit(&mut self, cx: &mut Context<Self>) {
        if let Some(graph) = self.graph_mut() {
            graph.branches.toggle_always_commit();
            cx.notify();
        }
    }

    fn confirm_merge(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        if graph.working.busy() || graph.working.stopped.is_some() {
            return;
        }
        let Some(prompt) = graph.branches.take_merge() else {
            return;
        };
        graph.branches.error = None;
        let location = graph.location.clone();
        let source = start_point(prompt.kind, &prompt.from);
        let task = cx.background_executor().spawn(async move {
            merge(&location, &source, &prompt.into, prompt.always_commit)
                .map(|outcome| (outcome, prompt))
                .map_err(|error| error.to_string())
        });
        let started = cx.spawn_in(window, async move |this, cx| {
            let result = task.await;
            this.update_in(cx, |this, window, cx| this.finish_merge(result, window, cx)).ok();
        });
        self.start_action("Merging...", started, cx);
    }

    fn finish_merge(
        &mut self,
        result: Result<(MergeOutcome, MergePrompt), String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match result {
            Ok((MergeOutcome::UpToDate, MergePrompt { from, into, .. })) => {
                if let Some(graph) = self.graph_mut() {
                    graph.working.finish_action();
                    graph.sync_note = Some(SyncNote::NothingToMerge { from, into });
                }
                self.refresh_working(cx);
                cx.notify();
            }
            Ok((MergeOutcome::Merged, _)) => self.finish_branch_command(Ok(()), cx),
            Ok((MergeOutcome::Stopped, _)) => {
                self.finish_branch_command(Ok(()), cx);
                self.show_changes_without_focus(window, cx);
            }
            Err(text) => self.finish_branch_command(Err(text), cx),
        }
    }
    pub fn ask_delete(&mut self, cx: &mut Context<Self>) {
        if let Some(graph) = self.graph_mut()
            && !graph.working.busy()
        {
            graph.branches.ask_delete();
            cx.notify();
        }
    }

    pub fn toggle_force(&mut self, cx: &mut Context<Self>) {
        if let Some(graph) = self.graph_mut() {
            graph.branches.toggle_force();
            cx.notify();
        }
    }

    pub fn toggle_remote(&mut self, cx: &mut Context<Self>) {
        if let Some(graph) = self.graph_mut() {
            graph.branches.toggle_remote();
            cx.notify();
        }
    }

    pub fn confirm_delete(&mut self, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        let Some(prompt) = graph.branches.confirming_delete().cloned() else {
            return;
        };
        if graph.working.busy() {
            return;
        }
        graph.branches.cancel_prompt();
        graph.branches.error = None;
        match prompt {
            DeletePrompt::Local { name, mode, remote } => {
                let also = remote.filter(|remote| remote.ticked).map(|remote| remote.name);
                self.start_local_delete(name, mode, also, cx);
            }
            DeletePrompt::Remote { name } => self.start_remote_delete(name, cx),
        }
    }

    fn start_local_delete(
        &mut self,
        name: String,
        mode: DeleteMode,
        also_remote: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        let location = graph.location.clone();
        let deleted = name.clone();
        let task = cx.background_executor().spawn(async move {
            delete(&location, &deleted, mode).map_err(|error| error.to_string())
        });
        let started = cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| this.finish_delete(&name, mode, also_remote, result, cx)).ok();
        });
        self.start_action("Deleting branch...", started, cx);
    }

    fn finish_delete(
        &mut self,
        name: &str,
        mode: DeleteMode,
        also_remote: Option<String>,
        result: Result<(), String>,
        cx: &mut Context<Self>,
    ) {
        if let (Ok(()), Some(remote)) = (&result, also_remote) {
            self.start_remote_delete(remote, cx);
            return;
        }
        if let (Err(_), DeleteMode::IfMerged, Some(graph)) = (&result, mode, self.graph_mut()) {
            graph.branches.ask_again(name);
        }
        self.finish_branch_command(result, cx);
    }

    fn start_remote_delete(&mut self, remote_branch: String, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        let location = graph.location.clone();
        let task = cx.background_executor().spawn(async move {
            delete_remote_branch(&location, &remote_branch).map_err(|error| error.to_string())
        });
        let started = cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| this.finish_remote_delete(result, cx)).ok();
        });
        self.start_action("Deleting remote branch...", started, cx);
    }

    fn finish_remote_delete(&mut self, result: Result<(), String>, cx: &mut Context<Self>) {
        let failure = result.err();
        self.finish_branch_command(Ok(()), cx);
        if let (Some(text), Some(graph)) = (failure, self.graph_mut()) {
            graph.branches.error = Some(text);
            cx.notify();
        }
    }

    fn finish_branch_command(&mut self, result: Result<(), String>, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        graph.working.finish_action();
        match result {
            Ok(()) => self.reload_history(cx),
            Err(text) => graph.branches.error = Some(text),
        }
        self.refresh_working(cx);
        cx.notify();
    }

    pub fn branch_rows(&mut self, range: Range<usize>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let selected_background = cx.theme().list_active;
        let muted = cx.theme().muted_foreground;
        let accent = cx.theme().primary;
        let Some(graph) = self.graph() else {
            return Vec::new();
        };
        let busy = graph.working.busy();
        let panel = &graph.branches;
        let can_merge = !busy && graph.working.stopped.is_none() && panel.current_branch().is_some();
        range
            .filter_map(|index| panel.entries.get(index).map(|entry| (index, entry)))
            .map(|(index, entry)| match entry {
                Entry::Header(title) => div()
                    .h(px(ROW_HEIGHT))
                    .flex()
                    .items_center()
                    .px_2()
                    .text_xs()
                    .text_color(muted)
                    .child(*title)
                    .into_any_element(),
                Entry::Branch(label) => {
                    let selected = panel
                        .selected
                        .as_ref()
                        .is_some_and(|(kind, name)| *kind == label.kind && *name == label.name);
                    let kind = label.kind;
                    let name = label.name.clone();
                    div()
                        .id(("branch", index))
                        .w_full()
                        .h(px(ROW_HEIGHT))
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_2()
                        .when(selected, |row| row.bg(selected_background))
                        .child(
                            div()
                                .flex_none()
                                .w(px(10.0))
                                .text_color(accent)
                                .child(if label.is_head { "●" } else { "" }),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .child(label.name.clone()),
                        )
                        .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                            this.select_branch(kind, name.clone(), cx);
                            if event.click_count() >= 2 {
                                this.checkout_selected(cx);
                            }
                        }))
                        .context_menu(branch_row_menu(
                            cx.entity(),
                            kind,
                            label.name.clone(),
                            label.is_head,
                            busy,
                            can_merge,
                        ))
                        .into_any_element()
                }
            })
            .collect()
    }
}

fn start_point(kind: RefKind, name: &str) -> StartPoint {
    match kind {
        RefKind::RemoteBranch => StartPoint::Remote(name.to_owned()),
        RefKind::Branch | RefKind::Tag => StartPoint::Local(name.to_owned()),
    }
}

pub fn create_branch_here(
    view: Entity<RepoView>,
    point: StartPoint,
    label: String,
) -> impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static {
    move |menu, _, _| {
        let (view, point, label) = (view.clone(), point.clone(), label.clone());
        menu.item(PopupMenuItem::new("Create branch here").on_click(move |_, window, cx| {
            let (point, label) = (point.clone(), label.clone());
            view.update(cx, |this, cx| this.start_branch_from(point, label, window, cx));
        }))
    }
}

fn branch_row_menu(
    view: Entity<RepoView>,
    kind: RefKind,
    name: String,
    is_head: bool,
    busy: bool,
    can_merge: bool,
) -> impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static {
    let create = create_branch_here(view.clone(), start_point(kind, &name), name.clone());
    move |menu, window, cx| {
        let local = kind == RefKind::Branch;
        let (checkout_view, checkout_name) = (view.clone(), name.clone());
        let (merge_view, merge_name) = (view.clone(), name.clone());
        let (rename_view, rename_name) = (view.clone(), name.clone());
        let (delete_view, delete_name) = (view.clone(), name.clone());
        let mut menu = menu.item(
            PopupMenuItem::new("Checkout")
                .disabled(busy || is_head)
                .on_click(move |_, _, cx| {
                    let name = checkout_name.clone();
                    checkout_view.update(cx, |this, cx| {
                        this.select_branch(kind, name, cx);
                        this.checkout_selected(cx);
                    });
                }),
        )
        .item(
            PopupMenuItem::new("Merge into current branch")
                .disabled(is_head || !can_merge)
                .on_click(move |_, _, cx| {
                    let name = merge_name.clone();
                    merge_view.update(cx, |this, cx| {
                        this.select_branch(kind, name, cx);
                        this.ask_merge(cx);
                    });
                }),
        );
        if local {
            menu = menu.item(PopupMenuItem::new("Rename").disabled(busy).on_click(move |_, window, cx| {
                let name = rename_name.clone();
                rename_view.update(cx, |this, cx| {
                    this.select_branch(kind, name.clone(), cx);
                    this.start_rename(name, window, cx);
                });
            }));
        }
        menu = menu.item(
            PopupMenuItem::new("Delete")
                .disabled(busy || (local && is_head))
                .on_click(move |_, _, cx| {
                    let name = delete_name.clone();
                    delete_view.update(cx, |this, cx| {
                        this.select_branch(kind, name, cx);
                        this.ask_delete(cx);
                    });
                }),
        );
        create(menu.separator(), window, cx)
    }
}

fn new_branch_menu(
    view: Entity<RepoView>,
    busy: bool,
) -> impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static {
    move |menu, _, _| {
        let view = view.clone();
        menu.item(PopupMenuItem::new("New branch").disabled(busy).on_click(move |_, window, cx| {
            view.update(cx, |this, cx| this.start_create(None, window, cx));
        }))
    }
}

fn delete_controls(prompt: &DeletePrompt, danger: Hsla, cx: &mut Context<RepoView>) -> Vec<AnyElement> {
    match prompt {
        DeletePrompt::Local { name, mode, remote } => {
            let mut controls = vec![
                Checkbox::new("force-delete")
                    .label("Force (delete even if not merged)")
                    .checked(*mode == DeleteMode::Force)
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_force(cx)))
                    .into_any_element(),
            ];
            if let Some(remote) = remote {
                let other_name = !same_branch_name(name, &remote.name);
                controls.push(
                    Checkbox::new("also-delete-remote")
                        .label(format!("Also delete the remote branch {}", remote.name))
                        .checked(remote.ticked)
                        .when(other_name, |checkbox| checkbox.font_semibold())
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_remote(cx)))
                        .into_any_element(),
                );
                if other_name {
                    controls.push(
                        div()
                            .text_xs()
                            .font_semibold()
                            .text_color(danger)
                            .child(format!("Its name is not {name}."))
                            .into_any_element(),
                    );
                }
            }
            controls
        }
        DeletePrompt::Remote { .. } => vec![
            div()
                .text_xs()
                .text_color(danger)
                .child("This removes the branch from the remote server.")
                .into_any_element(),
        ],
    }
}

fn prompt_box(
    title: String,
    controls: Vec<AnyElement>,
    confirm: Button,
    cx: &mut Context<RepoView>,
) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(Label::new(title))
        .children(controls)
        .child(
            div().flex().gap_2().child(confirm).child(
                Button::new("cancel-prompt")
                    .label("Cancel")
                    .on_click(cx.listener(|this, _, _, cx| this.cancel_prompt(cx))),
            ),
        )
        .into_any_element()
}

fn input_box(
    title: String,
    line: Option<String>,
    confirm_label: &'static str,
    can_confirm: bool,
    graph: &GraphState,
    cx: &mut Context<RepoView>,
) -> AnyElement {
    let line = line.map(|line| {
        div()
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .text_ellipsis()
            .child(line)
            .into_any_element()
    });
    let input = graph.branches.input.as_ref().map(|input| Input::new(input).into_any_element());
    let confirm = Button::new("confirm-input")
        .label(confirm_label)
        .disabled(!can_confirm)
        .on_click(cx.listener(|this, _, _, cx| this.confirm_input(cx)));
    prompt_box(title, line.into_iter().chain(input).collect(), confirm, cx)
}

fn merge_box(prompt: &MergePrompt, can_confirm: bool, cx: &mut Context<RepoView>) -> AnyElement {
    let always_commit = Checkbox::new("always-merge-commit")
        .label("Always create a merge commit")
        .checked(prompt.always_commit)
        .on_click(cx.listener(|this, _, _, cx| this.toggle_always_commit(cx)))
        .into_any_element();
    let confirm = Button::new("confirm-merge")
        .label("Merge")
        .disabled(!can_confirm)
        .on_click(cx.listener(|this, _, window, cx| this.confirm_merge(window, cx)));
    let title = format!("Merge {} into {}?", prompt.from, prompt.into);
    prompt_box(title, vec![always_commit], confirm, cx)
}

fn delete_box(prompt: &DeletePrompt, danger: Hsla, busy: bool, cx: &mut Context<RepoView>) -> AnyElement {
    let title = match prompt {
        DeletePrompt::Local { name, .. } => format!("Delete {name}?"),
        DeletePrompt::Remote { name } => format!("Delete the remote branch {name}?"),
    };
    let confirm = Button::new("confirm-delete")
        .label("Delete")
        .disabled(busy)
        .on_click(cx.listener(|this, _, _, cx| this.confirm_delete(cx)));
    prompt_box(title, delete_controls(prompt, danger, cx), confirm, cx)
}
pub fn branches_view(
graph: &GraphState, cx: &mut Context<RepoView>) -> AnyElement {
    let panel = &graph.branches;
    let danger = cx.theme().danger;
    let busy = graph.working.busy();
    let can_confirm = !busy
        && panel
            .input
            .as_ref()
            .is_some_and(|state| !state.read(cx).value().trim().is_empty());
    let prompt = match &panel.prompt {
        None => None,
        Some(Prompt::Merge(prompt)) => Some(merge_box(prompt, !busy && graph.working.stopped.is_none(), cx)),
        Some(Prompt::Delete(prompt)) => Some(delete_box(prompt, danger, busy, cx)),
        Some(Prompt::Rename(from)) => {
            Some(input_box(format!("Rename {from}"), None, "Rename", can_confirm, graph, cx))
        }
        Some(Prompt::Create(start)) => {
            let line = match start {
                Some(start) => format!("Start: {}", start.label),
                None => "Start: the current commit".to_owned(),
            };
            Some(input_box("New branch".to_owned(), Some(line), "Create", can_confirm, graph, cx))
        }
    };
    div()
        .flex()
        .flex_col()
        .flex_none()
        .w(px(PANEL_WIDTH))
        .h_full()
        .min_h_0()
        .gap_1()
        .child(
            div()
                .id("branches-header")
                .child(Label::new("Branches"))
                .context_menu(new_branch_menu(cx.entity(), busy)),
        )
        .child(
            list_region("branches-region", &graph.branches_nav.focus, cx.theme().ring)
                .flex_1()
                .min_h_0()
                .key_context(Region::BranchList.context())
                .on_action(cx.listener(|this, _: &ListPrevious, _, cx| this.step_branch(Step::Previous, cx)))
                .on_action(cx.listener(|this, _: &ListNext, _, cx| this.step_branch(Step::Next, cx)))
                .on_action(cx.listener(|this, _: &BranchCheckout, _, cx| this.checkout_selected(cx)))
                .on_action(cx.listener(|this, _: &BranchDelete, _, cx| this.ask_delete(cx)))
                .on_action(cx.listener(|this, _: &BranchMerge, _, cx| this.ask_merge(cx)))
                .on_action(cx.listener(|this, _: &BranchRename, window, cx| this.rename_selected(window, cx)))
                .on_action(cx.listener(|this, _: &BranchCreate, window, cx| this.start_create(None, window, cx)))
                .on_action(cx.listener(|this, _: &BranchCreateHere, window, cx| this.start_create_at_selected(window, cx)))
                .child(
                    uniform_list(
                        "branches",
                        panel.entries.len(),
                        cx.processor(|this, range, _, cx| this.branch_rows(range, cx)),
                    )
                    .track_scroll(&graph.branches_nav.scroll)
                    .size_full(),
                )
                .context_menu(new_branch_menu(cx.entity(), busy)),
        )
        .children(panel.error.clone().map(|error| {
            div()
                .id("checkout-error")
                .max_h(px(ERROR_MAX_HEIGHT))
                .overflow_y_scroll()
                .text_xs()
                .text_color(danger)
                .child(error)
        }))
        .children(prompt)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn label(name: &str, kind: RefKind, is_head: bool) -> RefLabel {
        RefLabel {
            name: name.to_owned(),
            kind,
            target: Oid::parse("1111111111111111111111111111111111111111").unwrap(),
            is_head,
            upstream: None,
        }
    }

    fn describe(entries: &[Entry]) -> Vec<String> {
        entries
            .iter()
            .map(|entry| match entry {
                Entry::Header(title) => format!("# {title}"),
                Entry::Branch(label) => label.name.clone(),
            })
            .collect()
    }

    fn by_commit(labels: Vec<RefLabel>) -> HashMap<Oid, Vec<RefLabel>> {
        gitcore::refs::by_commit(labels)
    }

    #[test]
    fn lists_local_then_remote_branches_by_name_and_skips_tags() {
        let refs = by_commit(vec![
            label("v1", RefKind::Tag, false),
            label("origin/main", RefKind::RemoteBranch, false),
            label("topic", RefKind::Branch, false),
            label("main", RefKind::Branch, true),
        ]);
        assert_eq!(
            describe(&entries(&refs)),
            ["# Local", "main", "topic", "# Remote", "origin/main"]
        );
    }

    #[test]
    fn arrow_steps_skip_headers_and_report_the_entry_index_to_scroll_to() {
        let refs = by_commit(vec![
            label("main", RefKind::Branch, true),
            label("topic", RefKind::Branch, false),
            label("origin/main", RefKind::RemoteBranch, false),
        ]);
        let entries = entries(&refs);
        let step = |selected: Option<(RefKind, &str)>, step| {
            let selected = selected.map(|(kind, name)| (kind, name.to_owned()));
            stepped_branch(&entries, selected.as_ref(), step).map(|(index, _, name)| (index, name))
        };
        assert_eq!(step(None, Step::Next), Some((1, "main".to_owned())));
        assert_eq!(
            step(Some((RefKind::Branch, "topic")), Step::Next),
            Some((4, "origin/main".to_owned()))
        );
        assert_eq!(
            step(Some((RefKind::RemoteBranch, "origin/main")), Step::Previous),
            Some((2, "topic".to_owned()))
        );
        assert_eq!(
            step(Some((RefKind::RemoteBranch, "origin/main")), Step::Next),
            Some((4, "origin/main".to_owned()))
        );
        assert_eq!(stepped_branch(&[], None, Step::Next), None);
    }

    #[test]
    fn a_repository_without_remotes_has_no_remote_header() {
        let refs = by_commit(vec![label("main", RefKind::Branch, true)]);
        assert_eq!(describe(&entries(&refs)), ["# Local", "main"]);
    }

    fn panel_with_selection(kind: RefKind, name: &str) -> BranchPanel {
        let refs = by_commit(vec![
            label("main", RefKind::Branch, true),
            label("topic", RefKind::Branch, false),
            label("other", RefKind::Branch, false),
            label("origin/topic", RefKind::RemoteBranch, false),
        ]);
        let mut panel = BranchPanel::new(&refs);
        panel.select(kind, name.to_owned());
        panel
    }

    #[test]
    fn a_branch_created_here_starts_at_the_selected_branch() {
        assert_eq!(
            panel_with_selection(RefKind::Branch, "topic").selected_start(),
            Some(Start { point: StartPoint::Local("topic".to_owned()), label: "topic".to_owned() })
        );
        assert_eq!(
            panel_with_selection(RefKind::RemoteBranch, "origin/topic").selected_start(),
            Some(Start { point: StartPoint::Remote("origin/topic".to_owned()), label: "origin/topic".to_owned() })
        );
        assert_eq!(BranchPanel::new(&HashMap::new()).selected_start(), None);
    }

    #[test]
    fn a_branch_that_is_not_current_can_be_deleted_and_nothing_else() {
        assert!(panel_with_selection(RefKind::Branch, "topic").can_delete());
        assert!(!panel_with_selection(RefKind::Branch, "main").can_delete());
        assert!(panel_with_selection(RefKind::RemoteBranch, "origin/topic").can_delete());
        assert!(!BranchPanel::new(&HashMap::new()).can_delete());
    }

    #[test]
    fn a_delete_asks_first_and_selecting_another_branch_cancels_it() {
        let mut panel = panel_with_selection(RefKind::Branch, "topic");
        assert_eq!(panel.confirming_delete(), None);

        panel.ask_delete();
        assert_eq!(panel.confirming_delete(), Some(&prompt_with_origin("topic", DeleteMode::IfMerged)));

        panel.select(RefKind::Branch, "other".to_owned());
        assert_eq!(panel.confirming_delete(), None);
    }

    fn prompt(name: &str, mode: DeleteMode) -> DeletePrompt {
        DeletePrompt::Local { name: name.to_owned(), mode, remote: None }
    }

    fn prompt_with_remote(name: &str, mode: DeleteMode, remote: &str, ticked: bool) -> DeletePrompt {
        let remote = AlsoRemote { name: remote.to_owned(), ticked };
        DeletePrompt::Local { name: name.to_owned(), mode, remote: Some(remote) }
    }

    fn prompt_with_origin(name: &str, mode: DeleteMode) -> DeletePrompt {
        prompt_with_remote(name, mode, "origin/topic", false)
    }

    fn remote_prompt(name: &str) -> DeletePrompt {
        DeletePrompt::Remote { name: name.to_owned() }
    }

    fn label_with_upstream(name: &str, upstream: &str) -> RefLabel {
        RefLabel { upstream: Some(upstream.to_owned()), ..label(name, RefKind::Branch, false) }
    }

    #[test]
    fn a_remote_branch_asks_without_a_force_mode() {
        let mut panel = panel_with_selection(RefKind::RemoteBranch, "origin/topic");

        panel.ask_delete();
        assert_eq!(panel.confirming_delete(), Some(&remote_prompt("origin/topic")));

        panel.toggle_force();
        panel.toggle_remote();
        assert_eq!(panel.confirming_delete(), Some(&remote_prompt("origin/topic")));
    }

    #[test]
    fn a_local_branch_with_a_remote_branch_of_the_same_name_gets_the_box_off() {
        let mut panel = panel_with_selection(RefKind::Branch, "topic");

        panel.ask_delete();

        assert_eq!(panel.confirming_delete(), Some(&prompt_with_origin("topic", DeleteMode::IfMerged)));
    }

    #[test]
    fn a_local_branch_without_a_remote_branch_gets_no_box() {
        let mut panel = panel_with_selection(RefKind::Branch, "other");

        panel.ask_delete();

        assert_eq!(panel.confirming_delete(), Some(&prompt("other", DeleteMode::IfMerged)));
    }

    #[test]
    fn the_upstream_decides_which_remote_branch_the_box_names() {
        let refs = by_commit(vec![
            label("main", RefKind::Branch, true),
            label_with_upstream("topic", "backup/work"),
            label("origin/topic", RefKind::RemoteBranch, false),
            label("backup/work", RefKind::RemoteBranch, false),
        ]);
        let mut panel = BranchPanel::new(&refs);
        panel.select(RefKind::Branch, "topic".to_owned());

        panel.ask_delete();

        assert_eq!(
            panel.confirming_delete(),
            Some(&prompt_with_remote("topic", DeleteMode::IfMerged, "backup/work", false))
        );
    }

    #[test]
    fn the_remote_box_flips_and_leaves_the_force_box_alone() {
        let mut panel = panel_with_selection(RefKind::Branch, "topic");
        panel.ask_delete();

        panel.toggle_remote();
        assert_eq!(
            panel.confirming_delete(),
            Some(&prompt_with_remote("topic", DeleteMode::IfMerged, "origin/topic", true))
        );

        panel.toggle_force();
        assert_eq!(
            panel.confirming_delete(),
            Some(&prompt_with_remote("topic", DeleteMode::Force, "origin/topic", true))
        );

        panel.toggle_remote();
        assert_eq!(
            panel.confirming_delete(),
            Some(&prompt_with_remote("topic", DeleteMode::Force, "origin/topic", false))
        );
    }

    #[test]
    fn the_remote_box_does_nothing_without_a_box_or_a_question() {
        let mut panel = panel_with_selection(RefKind::Branch, "other");
        panel.toggle_remote();
        assert_eq!(panel.confirming_delete(), None);

        panel.ask_delete();
        panel.toggle_remote();
        assert_eq!(panel.confirming_delete(), Some(&prompt("other", DeleteMode::IfMerged)));
    }

    #[test]
    fn a_refused_delete_asks_again_with_the_remote_box_off() {
        let mut panel = panel_with_selection(RefKind::Branch, "topic");
        panel.ask_delete();
        panel.toggle_remote();

        panel.cancel_prompt();
        panel.ask_again("topic");

        assert_eq!(panel.confirming_delete(), Some(&prompt_with_origin("topic", DeleteMode::IfMerged)));
    }

    #[test]
    fn new_refs_drop_the_remote_box_when_its_branch_is_gone_and_keep_the_tick_when_it_stays() {
        let kept = by_commit(vec![
            label("main", RefKind::Branch, true),
            label("topic", RefKind::Branch, false),
            label("origin/topic", RefKind::RemoteBranch, false),
        ]);
        let gone = by_commit(vec![
            label("main", RefKind::Branch, true),
            label("topic", RefKind::Branch, false),
        ]);
        let mut panel = panel_with_selection(RefKind::Branch, "topic");
        panel.ask_delete();
        panel.toggle_remote();

        panel.show_refs(&kept);
        assert_eq!(
            panel.confirming_delete(),
            Some(&prompt_with_remote("topic", DeleteMode::IfMerged, "origin/topic", true))
        );

        panel.show_refs(&gone);
        assert_eq!(panel.confirming_delete(), Some(&prompt("topic", DeleteMode::IfMerged)));
    }

    #[test]
    fn new_refs_end_the_question_about_a_remote_branch_that_is_gone() {
        let gone = by_commit(vec![label("main", RefKind::Branch, true)]);
        let mut panel = panel_with_selection(RefKind::RemoteBranch, "origin/topic");
        panel.ask_delete();

        panel.show_refs(&gone);

        assert_eq!(panel.confirming_delete(), None);
    }

    #[test]
    fn the_box_flips_the_mode_of_the_question() {
        let mut panel = panel_with_selection(RefKind::Branch, "topic");
        panel.ask_delete();

        panel.toggle_force();
        assert_eq!(panel.confirming_delete(), Some(&prompt_with_origin("topic", DeleteMode::Force)));

        panel.toggle_force();
        assert_eq!(panel.confirming_delete(), Some(&prompt_with_origin("topic", DeleteMode::IfMerged)));
    }

    #[test]
    fn the_box_does_nothing_when_no_question_shows() {
        let mut panel = panel_with_selection(RefKind::Branch, "topic");

        panel.toggle_force();

        assert_eq!(panel.confirming_delete(), None);
    }

    #[test]
    fn a_refused_delete_asks_again_with_the_box_off_for_the_same_branch() {
        let mut panel = panel_with_selection(RefKind::Branch, "topic");
        panel.ask_delete();
        panel.toggle_force();

        panel.cancel_prompt();
        panel.ask_again("topic");

        assert_eq!(panel.confirming_delete(), Some(&prompt_with_origin("topic", DeleteMode::IfMerged)));
    }

    #[test]
    fn a_refused_delete_does_not_replace_a_box_that_the_user_opened_meanwhile() {
        let mut panel = panel_with_selection(RefKind::Branch, "topic");
        panel.ask_create(None);

        panel.ask_again("topic");

        assert_eq!(panel.creating(), Some(None));
        assert_eq!(panel.confirming_delete(), None);
    }

    #[test]
    fn a_refused_delete_does_not_ask_again_for_a_branch_that_is_no_longer_selected() {
        let mut panel = panel_with_selection(RefKind::Branch, "topic");
        panel.ask_delete();
        panel.select(RefKind::Branch, "other".to_owned());

        panel.ask_again("topic");

        assert_eq!(panel.confirming_delete(), None);
    }

    #[test]
    fn new_refs_keep_the_question_and_the_box_while_the_branch_can_still_be_deleted() {
        let refs = by_commit(vec![
            label("main", RefKind::Branch, true),
            label("topic", RefKind::Branch, false),
        ]);
        let mut panel = panel_with_selection(RefKind::Branch, "topic");
        panel.ask_delete();
        panel.toggle_force();

        panel.show_refs(&refs);

        assert_eq!(panel.confirming_delete(), Some(&prompt("topic", DeleteMode::Force)));
    }

    fn asked_merge(kind: RefKind, name: &str) -> BranchPanel {
        let mut panel = panel_with_selection(kind, name);
        panel.ask_merge();
        panel
    }

    fn merge_prompt(kind: RefKind, from: &str, always_commit: bool) -> MergePrompt {
        MergePrompt { kind, from: from.to_owned(), into: "main".to_owned(), always_commit }
    }

    #[test]
    fn a_merge_asks_with_both_branch_names_and_the_box_off() {
        for (kind, name) in [(RefKind::Branch, "topic"), (RefKind::RemoteBranch, "origin/topic")] {
            assert_eq!(asked_merge(kind, name).take_merge(), Some(merge_prompt(kind, name, false)));
        }
    }

    #[test]
    fn the_current_branch_is_not_merged_into_itself() {
        assert_eq!(asked_merge(RefKind::Branch, "main").take_merge(), None);
    }

    #[test]
    fn a_merge_is_not_asked_without_a_current_branch() {
        let refs = by_commit(vec![label("topic", RefKind::Branch, false)]);
        let mut panel = BranchPanel::new(&refs);
        panel.select(RefKind::Branch, "topic".to_owned());

        panel.ask_merge();

        assert_eq!(panel.take_merge(), None);
    }

    #[test]
    fn the_merge_commit_box_flips_and_the_question_is_taken_once() {
        let mut panel = asked_merge(RefKind::Branch, "topic");

        panel.toggle_always_commit();

        assert_eq!(panel.take_merge(), Some(merge_prompt(RefKind::Branch, "topic", true)));
        assert_eq!(panel.take_merge(), None);
    }

    #[test]
    fn taking_a_merge_leaves_another_question_open() {
        let mut panel = panel_with_selection(RefKind::Branch, "topic");
        panel.ask_delete();

        assert_eq!(panel.take_merge(), None);

        assert!(panel.confirming_delete().is_some());
    }

    #[test]
    fn new_refs_keep_the_merge_question_while_both_branches_stay() {
        let refs = by_commit(vec![
            label("main", RefKind::Branch, true),
            label("topic", RefKind::Branch, false),
        ]);
        let mut panel = asked_merge(RefKind::Branch, "topic");

        panel.show_refs(&refs);

        assert_eq!(panel.take_merge(), Some(merge_prompt(RefKind::Branch, "topic", false)));
    }

    #[test]
    fn new_refs_end_the_merge_question_when_the_source_is_gone_or_the_current_branch_changed() {
        let source_gone = vec![label("main", RefKind::Branch, true)];
        let other_current = vec![
            label("main", RefKind::Branch, false),
            label("topic", RefKind::Branch, false),
            label("other", RefKind::Branch, true),
        ];
        for labels in [source_gone, other_current] {
            let mut panel = asked_merge(RefKind::Branch, "topic");

            panel.show_refs(&by_commit(labels));

            assert_eq!(panel.take_merge(), None);
        }
    }

    #[test]
    fn new_refs_end_the_question_when_the_branch_became_current() {
        let refs = by_commit(vec![
            label("main", RefKind::Branch, false),
            label("topic", RefKind::Branch, true),
        ]);
        let mut panel = panel_with_selection(RefKind::Branch, "topic");
        panel.ask_delete();

        panel.show_refs(&refs);

        assert_eq!(panel.confirming_delete(), None);
    }

    #[test]
    fn cancel_and_new_refs_end_the_question_with_the_box_on() {
        let mut panel = panel_with_selection(RefKind::Branch, "topic");
        panel.ask_delete();
        panel.toggle_force();
        panel.cancel_prompt();
        assert_eq!(panel.confirming_delete(), None);

        panel.ask_delete();
        panel.toggle_force();
        panel.show_refs(&HashMap::new());
        assert_eq!(panel.confirming_delete(), None);
    }

    #[test]
    fn a_delete_is_not_asked_for_a_branch_that_cannot_be_deleted() {
        let mut panel = panel_with_selection(RefKind::Branch, "main");

        panel.ask_delete();

        assert_eq!(panel.confirming_delete(), None);
    }

    #[test]
    fn a_local_branch_can_be_renamed_the_current_one_included() {
        let mut panel = panel_with_selection(RefKind::Branch, "topic");
        assert_eq!(panel.renaming(), None);

        panel.ask_rename("topic");
        assert_eq!(panel.renaming(), Some("topic"));

        panel.ask_rename("main");
        assert_eq!(panel.renaming(), Some("main"));
    }

    #[test]
    fn a_remote_branch_or_a_missing_name_cannot_be_renamed() {
        let mut panel = panel_with_selection(RefKind::Branch, "topic");

        panel.ask_rename("origin/topic");
        assert_eq!(panel.renaming(), None);

        panel.ask_rename("nope");
        assert_eq!(panel.renaming(), None);
    }

    #[test]
    fn a_rename_asks_for_a_branch_that_is_not_selected() {
        let mut panel = panel_with_selection(RefKind::Branch, "topic");

        panel.ask_rename("other");

        assert_eq!(panel.renaming(), Some("other"));
    }

    #[test]
    fn the_rename_box_and_the_delete_box_close_each_other() {
        let mut panel = panel_with_selection(RefKind::Branch, "topic");

        panel.ask_delete();
        panel.ask_rename("topic");
        assert_eq!(panel.renaming(), Some("topic"));
        assert_eq!(panel.confirming_delete(), None);

        panel.ask_delete();
        assert_eq!(panel.renaming(), None);
        assert!(panel.confirming_delete().is_some());
    }

    #[test]
    fn cancel_and_selecting_a_branch_close_the_rename_box() {
        let mut panel = panel_with_selection(RefKind::Branch, "topic");

        panel.ask_rename("topic");
        panel.cancel_prompt();
        assert_eq!(panel.renaming(), None);

        panel.ask_rename("topic");
        panel.select(RefKind::Branch, "other".to_owned());
        assert_eq!(panel.renaming(), None);
    }

    #[test]
    fn new_refs_close_the_rename_box_when_the_branch_is_gone_and_keep_it_when_it_stays() {
        let mut panel = panel_with_selection(RefKind::Branch, "topic");
        panel.ask_rename("topic");

        panel.show_refs(&by_commit(vec![
            label("main", RefKind::Branch, true),
            label("topic", RefKind::Branch, false),
        ]));
        assert_eq!(panel.renaming(), Some("topic"));

        panel.show_refs(&by_commit(vec![
            label("main", RefKind::Branch, true),
            label("topic2", RefKind::Branch, false),
        ]));
        assert_eq!(panel.renaming(), None);
    }

    #[test]
    fn a_finished_rename_closes_only_its_own_box() {
        let mut panel = panel_with_selection(RefKind::Branch, "topic");

        panel.ask_rename("topic");
        panel.ask_rename("other");
        panel.end_rename("topic");
        assert_eq!(panel.renaming(), Some("other"));

        panel.end_rename("other");
        assert_eq!(panel.renaming(), None);
    }

    #[test]
    fn asking_to_rename_says_whether_the_box_opened() {
        let mut panel = panel_with_selection(RefKind::Branch, "topic");

        assert!(panel.ask_rename("topic"));
        assert!(!panel.ask_rename("nope"));
        assert_eq!(panel.renaming(), Some("topic"));
    }

    #[test]
    fn a_remote_branch_with_the_name_of_the_renamed_branch_does_not_keep_the_box() {
        let mut panel = panel_with_selection(RefKind::Branch, "topic");
        panel.ask_rename("topic");

        panel.show_refs(&by_commit(vec![
            label("main", RefKind::Branch, true),
            label("topic", RefKind::RemoteBranch, false),
        ]));

        assert_eq!(panel.renaming(), None);
    }

    fn local_start(name: &str) -> StartPoint {
        StartPoint::Local(name.to_owned())
    }

    fn start(name: &str) -> Start {
        Start { point: local_start(name), label: name.to_owned() }
    }

    #[test]
    fn a_create_box_opens_at_the_current_commit_or_at_a_start() {
        let mut panel = BranchPanel::new(&HashMap::new());
        assert_eq!(panel.creating(), None);

        panel.ask_create(None);
        assert_eq!(panel.creating(), Some(None));

        panel.ask_create(Some(start("topic")));
        assert_eq!(panel.creating().flatten().map(|start| start.label.as_str()), Some("topic"));
        assert_eq!(panel.creating().flatten().map(|start| &start.point), Some(&local_start("topic")));
    }

    #[test]
    fn a_new_create_box_replaces_the_old_one() {
        let mut panel = BranchPanel::new(&HashMap::new());
        panel.ask_create(Some(start("one")));

        panel.ask_create(Some(start("two")));

        assert_eq!(panel.creating().flatten().map(|start| start.label.as_str()), Some("two"));
    }

    #[test]
    fn a_finished_create_closes_only_its_own_box() {
        let mut panel = BranchPanel::new(&HashMap::new());
        let one = start("one");
        panel.ask_create(Some(one.clone()));
        panel.ask_create(Some(start("two")));

        panel.end_create(Some(&one));
        assert_eq!(panel.creating().flatten().map(|start| start.label.as_str()), Some("two"));

        panel.end_create(Some(&start("two")));
        assert_eq!(panel.creating(), None);
    }

    #[test]
    fn a_finished_create_without_a_start_closes_the_box_without_a_start_only() {
        let mut panel = BranchPanel::new(&HashMap::new());
        panel.ask_create(Some(start("two")));

        panel.end_create(None);
        assert_eq!(panel.creating().flatten().map(|start| start.label.as_str()), Some("two"));

        panel.ask_create(None);
        panel.end_create(None);
        assert_eq!(panel.creating(), None);
    }

    #[test]
    fn the_create_box_and_the_other_boxes_close_each_other() {
        let mut panel = panel_with_selection(RefKind::Branch, "topic");

        panel.ask_delete();
        panel.ask_create(None);
        assert_eq!(panel.confirming_delete(), None);
        assert_eq!(panel.creating(), Some(None));

        panel.ask_rename("topic");
        assert_eq!(panel.creating(), None);
        assert_eq!(panel.renaming(), Some("topic"));

        panel.ask_create(None);
        assert_eq!(panel.renaming(), None);

        panel.ask_delete();
        assert_eq!(panel.creating(), None);
        assert!(panel.confirming_delete().is_some());
    }

    #[test]
    fn selecting_a_branch_and_cancel_close_the_create_box() {
        let mut panel = panel_with_selection(RefKind::Branch, "topic");

        panel.ask_create(None);
        panel.select(RefKind::Branch, "other".to_owned());
        assert_eq!(panel.creating(), None);

        panel.ask_create(None);
        panel.cancel_prompt();
        assert_eq!(panel.creating(), None);
    }

    #[test]
    fn new_refs_keep_the_create_box_with_its_start() {
        let mut panel = BranchPanel::new(&HashMap::new());
        panel.ask_create(Some(start("topic")));

        panel.show_refs(&HashMap::new());

        assert_eq!(panel.creating().flatten().map(|start| start.label.as_str()), Some("topic"));
    }

    #[test]
    fn a_branch_row_starts_at_a_local_or_a_remote_branch_by_its_kind() {
        assert_eq!(start_point(RefKind::Branch, "topic"), StartPoint::Local("topic".to_owned()));
        assert_eq!(
            start_point(RefKind::RemoteBranch, "origin/topic"),
            StartPoint::Remote("origin/topic".to_owned())
        );
    }

    #[test]
    fn new_refs_and_cancel_end_the_question() {
        let mut panel = panel_with_selection(RefKind::Branch, "topic");
        panel.ask_delete();
        panel.cancel_prompt();
        assert_eq!(panel.confirming_delete(), None);

        panel.ask_delete();
        panel.show_refs(&HashMap::new());
        assert_eq!(panel.confirming_delete(), None);
    }

    #[test]
    fn the_current_branch_cannot_be_checked_out_again() {
        let refs = by_commit(vec![
            label("main", RefKind::Branch, true),
            label("topic", RefKind::Branch, false),
        ]);
        let mut panel = BranchPanel::new(&refs);
        assert!(!panel.can_check_out());
        panel.selected = Some((RefKind::Branch, "main".to_owned()));
        assert!(!panel.can_check_out());
        panel.selected = Some((RefKind::Branch, "topic".to_owned()));
        assert!(panel.can_check_out());
    }
}
