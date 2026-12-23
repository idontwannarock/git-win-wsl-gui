use crate::detail::{Load, file_row, name_and_folder};
use crate::operation::{Stopped, operation_bar};
use crate::repo_view::RepoView;
use crate::keyboard::{ListNav, Step, list_region, stepped};
use crate::keymap::{
    WorkingDiscardHunk, WorkingDiscardLines, ListNext, ListPrevious, Region, WorkingDiscard, WorkingDiscardAll,
    WorkingRemoveUntracked, WorkingToggle,
};
use gitcore::diff::worktree_file_patch;
use gitcore::exec::CommandError;
use gitcore::hunk::{LineSpan, PatchSide, discard_patch, hunk_at, hunk_patch, lines_patch};
use gitcore::operation::{Operation, in_progress};
use gitcore::index::{
    amend, commit, discard, discard_all, last_message, remove_untracked, stage, stage_all, unstage,
};
use gitcore::runner::RepoLocation;
use gitcore::status::{
    Branch, ChangeKind, FileState, Groups, Status, StatusError, WorkingFile, read_status,
};
use gpui::{
    AnyElement, App, AppContext, Context, Entity, Hsla, InteractiveElement, IntoElement,
    ParentElement, ScrollStrategy, StatefulInteractiveElement, Styled, Subscription,
    Div, Task, Window, div, prelude::FluentBuilder, px, uniform_list,
};
use gpui_component::ActiveTheme;
use gpui_component::Disableable;
use gpui_component::Selectable;
use gpui_component::button::{Button, ButtonVariants};
use gpui_component::diff::{Diff, DiffFile, DiffLinePosition, DiffLineRange, DiffSide, DiffState};
use gpui_component::input::{InputEvent, Textarea, TextareaState};
use gpui_component::label::Label;
use gpui_component::menu::{ContextMenuExt, PopupMenu, PopupMenuItem};
use std::ops::Range;
use std::time::{Duration, Instant};

pub const BUSY_DELAY: Duration = Duration::from_millis(100);

const REDRAW_MARGIN: Duration = Duration::from_millis(10);

struct RunningAction {
    label: &'static str,
    since: Instant,
    delay: Duration,
    _task: Task<()>,
}

fn label_when_due(label: &'static str, elapsed: Duration, delay: Duration) -> Option<&'static str> {
    (elapsed >= delay).then_some(label)
}

const LIST_WIDTH: f32 = 320.0;
const COMMIT_ERROR_MAX_HEIGHT: f32 = 120.0;
const PUSHED_AMEND_WARNING: &str = "Already pushed. Push is refused after the amend.";
const CONFLICT_DIFF_MESSAGE: &str = "This file has conflicts. Edit it in an editor, then stage it to mark it resolved.";

fn diff_unavailable(file: &WorkingFile) -> Option<&'static str> {
    file.is_conflicted().then_some(CONFLICT_DIFF_MESSAGE)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Staged,
    Unstaged,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FileAction {
    Stage,
    Unstage,
    Discard,
}

impl FileAction {
    fn label(self) -> &'static str {
        match self {
            FileAction::Stage => "Stage",
            FileAction::Unstage => "Unstage",
            FileAction::Discard => "Discard",
        }
    }
}

fn file_actions(side: Side, file: &WorkingFile, busy: bool) -> Vec<(FileAction, bool)> {
    match side {
        Side::Staged => vec![(FileAction::Unstage, !busy)],
        Side::Unstaged => vec![
            (FileAction::Stage, !busy),
            (FileAction::Discard, !busy && file.can_discard()),
        ],
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    History,
    Changes,
}

fn patch_side(side: DiffSide) -> PatchSide {
    match side {
        DiffSide::Original => PatchSide::Old,
        DiffSide::Modified => PatchSide::New,
    }
}

fn hunk_patch_at(patch_text: &str, ends: &[(DiffSide, usize)]) -> Option<String> {
    let index = ends.iter().filter_map(|&(side, line)| hunk_at(patch_text, patch_side(side), line)).min()?;
    hunk_patch(patch_text, index)
}

#[derive(Default)]
struct HoverTracker {
    depth: usize,
    line: Option<DiffLinePosition>,
}

impl HoverTracker {
    fn enter(&mut self, position: DiffLinePosition) {
        self.depth += 1;
        self.line = Some(position);
    }

    fn leave(&mut self) {
        self.depth = self.depth.saturating_sub(1);
        if self.depth == 0 {
            self.line = None;
        }
    }

    fn reset(&mut self) {
        *self = Self::default();
    }

    fn line(&self) -> Option<&DiffLinePosition> {
        self.line.as_ref()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PatchPart {
    Hunk,
    Lines,
}

#[derive(Debug, PartialEq, Eq)]
enum DiscardTarget {
    File(String),
    All,
    Untracked,
    Patch { part: PatchPart, path: String, patch: String },
}


#[derive(Default)]
struct DiscardPrompt(Option<DiscardTarget>);

fn restorable(unstaged: &[WorkingFile]) -> usize {
    unstaged.iter().filter(|file| file.can_restore()).count()
}

fn untracked_count(unstaged: &[WorkingFile]) -> usize {
    unstaged.iter().filter(|file| file.is_removable_untracked()).count()
}

impl DiscardPrompt {
    fn ask(&mut self, file: Option<&WorkingFile>) {
        if let Some(file) = file.filter(|file| file.can_discard()) {
            self.0 = Some(DiscardTarget::File(file.path.clone()));
        }
    }

    fn ask_patch(&mut self, file: &WorkingFile, patch: &str, part: PatchPart) {
        if file.can_restore() {
            let (path, patch) = (file.path.clone(), patch.to_owned());
            self.0 = Some(DiscardTarget::Patch { part, path, patch });
        }
    }

    fn ask_all(&mut self, unstaged: &[WorkingFile]) {
        if restorable(unstaged) > 0 {
            self.0 = Some(DiscardTarget::All);
        }
    }

    fn ask_untracked(&mut self, unstaged: &[WorkingFile]) {
        if untracked_count(unstaged) > 0 {
            self.0 = Some(DiscardTarget::Untracked);
        }
    }

    fn cancel(&mut self) {
        self.0 = None;
    }

    fn take(&mut self) -> Option<DiscardTarget> {
        self.0.take()
    }

    fn target(&self) -> Option<&DiscardTarget> {
        self.0.as_ref()
    }

    fn keep_if_discardable(&mut self, unstaged: &[WorkingFile]) {
        let still_there = match &self.0 {
            Some(DiscardTarget::File(path)) => {
                unstaged.iter().any(|file| file.path == *path && file.can_discard())
            }
            Some(DiscardTarget::Patch { path, .. }) => {
                unstaged.iter().any(|file| file.path == *path && file.can_restore())
            }
            Some(DiscardTarget::All) => restorable(unstaged) > 0,
            Some(DiscardTarget::Untracked) => untracked_count(unstaged) > 0,
            None => false,
        };
        if !still_there {
            self.cancel();
        }
    }
}

#[derive(Clone, Copy)]
struct CommitState {
    staged: bool,
    amending: bool,
    has_commit: bool,
    busy: bool,
}

fn keeps_amending(before: Option<&Branch>, after: &Branch) -> bool {
    let head = before.and_then(|branch| branch.oid.as_ref());
    head.is_some() && head == after.oid.as_ref()
}

fn head_is_pushed(branch: Option<&Branch>) -> bool {
    branch.is_some_and(|branch| matches!(branch.ahead_behind, Some((0, _))))
}

fn commit_ready(state: CommitState, message: &str) -> bool {
    let has_content = if state.amending { state.has_commit } else { state.staged };
    has_content && !state.busy && !message.trim().is_empty()
}

pub struct Working {
    pub groups: Option<Groups>,
    pub branch: Option<Branch>,
    pub selected: Option<(Side, String)>,
    pub patch: Option<Load<Entity<DiffState>>>,
    patch_text: String,
    hovered: HoverTracker,
    pub error: Option<String>,
    pub stopped: Option<Stopped>,
    action_error: Option<String>,
    staged_nav: ListNav,
    unstaged_nav: ListNav,
    pub message: Option<Entity<TextareaState>>,
    pub commit_error: Option<String>,
    discard: DiscardPrompt,
    amending: bool,
    message_subscription: Option<Subscription>,
    status_task: Option<Task<()>>,
    patch_task: Option<Task<()>>,
    running: Option<RunningAction>,
}

impl Working {
    pub fn new(cx: &App) -> Self {
        Self {
            groups: None,
            branch: None,
            selected: None,
            patch: None,
            patch_text: String::new(),
            hovered: HoverTracker::default(),
            error: None,
            stopped: None,
            action_error: None,
            staged_nav: ListNav::new(cx),
            unstaged_nav: ListNav::new(cx),
            message: None,
            commit_error: None,
            discard: DiscardPrompt::default(),
            amending: false,
            message_subscription: None,
            status_task: None,
            patch_task: None,
            running: None,
        }
    }

    pub fn start_action(&mut self, label: &'static str, delay: Duration, task: Task<()>) {
        self.running = Some(RunningAction { label, since: Instant::now(), delay, _task: task });
    }

    pub fn finish_action(&mut self) {
        self.running = None;
    }

    pub fn busy_label(&self) -> Option<&'static str> {
        let running = self.running.as_ref()?;
        label_when_due(running.label, running.since.elapsed(), running.delay)
    }

    pub fn change_count(&self) -> usize {
        self.groups
            .as_ref()
            .map_or(0, |groups| groups.staged.len() + groups.unstaged.len())
    }

    pub fn busy(&self) -> bool {
        self.running.is_some()
    }

    fn can_commit(&self, message: &str) -> bool {
        let state = CommitState {
            staged: self.groups.as_ref().is_some_and(|groups| !groups.staged.is_empty()),
            amending: self.amending,
            has_commit: self.has_commit(),
            busy: self.busy(),
        };
        commit_ready(state, message)
    }

    fn has_commit(&self) -> bool {
        self.branch.as_ref().is_some_and(|branch| branch.oid.is_some())
    }

    fn amends_a_pushed_commit(&self) -> bool {
        self.amending && head_is_pushed(self.branch.as_ref())
    }

    fn can_toggle_amend(&self) -> bool {
        !self.busy() && (self.amending || self.has_commit())
    }

    fn select(&mut self, selected: Option<(Side, String)>) {
        self.selected = selected;
        self.discard.cancel();
    }

    fn selected_unstaged(&self) -> Option<&WorkingFile> {
        match self.selected {
            Some((Side::Unstaged, _)) => self.selected_file(),
            _ => None,
        }
    }

    fn selected_restorable(&self) -> Option<&WorkingFile> {
        self.selected_unstaged().filter(|file| file.can_restore())
    }

    fn restorable_at(&self, path: &str) -> Option<&WorkingFile> {
        self.selected_restorable().filter(|file| file.path == path)
    }

    fn hovered_hunk(&self) -> Option<(WorkingFile, String)> {
        let position = self.hovered.line()?;
        let file = self.restorable_at(position.path())?;
        let patch = hunk_patch_at(&self.patch_text, &[(position.side(), position.line())])?;
        Some((file.clone(), patch))
    }

    fn selected_hunk(&self, range: &DiffLineRange) -> Option<(WorkingFile, String)> {
        let file = self.restorable_at(range.path())?;
        let ends = [(range.side(), range.start()), (range.end_side(), range.end())];
        Some((file.clone(), hunk_patch_at(&self.patch_text, &ends)?))
    }

    fn selected_change_lines(&self, range: &DiffLineRange) -> Option<(WorkingFile, String)> {
        let file = self.restorable_at(range.path())?;
        let span = LineSpan {
            start_side: patch_side(range.side()),
            start: range.start(),
            end_side: patch_side(range.end_side()),
            end: range.end(),
        };
        Some((file.clone(), lines_patch(&self.patch_text, span)?))
    }

    fn nav(&self, side: Side) -> &ListNav {
        match side {
            Side::Staged => &self.staged_nav,
            Side::Unstaged => &self.unstaged_nav,
        }
    }

    fn selected_index(&self, side: Side) -> Option<usize> {
        let (selected_side, path) = self.selected.as_ref()?;
        if *selected_side != side {
            return None;
        }
        self.list(side).iter().position(|file| &file.path == path)
    }

    fn list(&self, side: Side) -> &[WorkingFile] {
        match (&self.groups, side) {
            (None, _) => &[],
            (Some(groups), Side::Staged) => &groups.staged,
            (Some(groups), Side::Unstaged) => &groups.unstaged,
        }
    }

    fn selected_file(&self) -> Option<&WorkingFile> {
        let (side, path) = self.selected.as_ref()?;
        self.list(*side).iter().find(|file| &file.path == path)
    }

    fn next_after_selected(&self) -> Option<String> {
        let (side, path) = self.selected.as_ref()?;
        let list = self.list(*side);
        let index = list.iter().position(|file| &file.path == path)?;
        let neighbour = list
            .get(index + 1)
            .or_else(|| index.checked_sub(1).and_then(|before| list.get(before)))?;
        Some(neighbour.path.clone())
    }
}

fn badge(state: FileState, cx: &Context<RepoView>) -> (&'static str, Hsla) {
    let colors = cx.theme();
    match state {
        FileState::Changed(ChangeKind::Added) => ("A", colors.success),
        FileState::Changed(ChangeKind::Modified) => ("M", colors.warning),
        FileState::Changed(ChangeKind::Deleted) => ("D", colors.danger),
        FileState::Changed(ChangeKind::TypeChanged) => ("T", colors.muted_foreground),
        FileState::Changed(ChangeKind::Renamed) => ("R", colors.info),
        FileState::Changed(ChangeKind::Copied) => ("C", colors.info),
        FileState::Untracked => ("U", colors.success),
        FileState::Conflicted(_) => ("!", colors.danger),
    }
}

impl RepoView {
    pub fn show_history(&mut self, cx: &mut Context<Self>) {
        if let Some(graph) = self.graph_mut() {
            graph.mode = Mode::History;
            cx.notify();
        }
    }

    pub fn show_changes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(graph) = self.graph() {
            graph.working.unstaged_nav.focus.focus(window, cx);
        }
        self.show_changes_without_focus(window, cx);
    }

    pub fn show_changes_without_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        graph.mode = Mode::Changes;
        if graph.working.message.is_none() {
            let state = cx.new(|cx| {
                TextareaState::new(window, cx)
                    .auto_grow(3, 8)
                    .placeholder("Commit message")
            });
            graph.working.message_subscription = Some(cx.subscribe_in(
                &state,
                window,
                |_, _, event: &InputEvent, _, cx| {
                    if matches!(event, InputEvent::Change) {
                        cx.notify();
                    }
                },
            ));
            graph.working.message = Some(state);
        }
        self.refresh_working(cx);
        cx.notify();
    }

    pub fn commit_staged(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        let location = graph.location.clone();
        let Some(state) = &graph.working.message else {
            return;
        };
        let message = state.read(cx).value().to_string();
        if !graph.working.can_commit(&message) {
            return;
        }
        graph.working.commit_error = None;
        let amending = graph.working.amending;
        let task = cx.background_executor().spawn(async move {
            let result = if amending {
                amend(&location, &message)
            } else {
                commit(&location, &message)
            };
            result.map_err(|error| error.to_string())
        });
        let started = cx.spawn_in(window, async move |this, cx| {
            let result = task.await;
            this.update_in(cx, |this, window, cx| this.finish_commit(result, window, cx))
                .ok();
        });
        self.start_action(if amending { "Amending..." } else { "Committing..." }, started, cx);
    }

    fn finish_commit(&mut self, result: Result<(), String>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        graph.working.finish_action();
        match result {
            Ok(()) => {
                graph.working.amending = false;
                if let Some(state) = &graph.working.message {
                    state.update(cx, |state, cx| state.set_value("", window, cx));
                }
                self.reload_history(cx);
            }
            Err(text) => graph.working.commit_error = Some(text),
        }
        self.refresh_working(cx);
        cx.notify();
    }

    pub fn toggle_amend(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        let working = &mut graph.working;
        if !working.can_toggle_amend() {
            return;
        }
        working.amending = !working.amending;
        let empty = working
            .message
            .as_ref()
            .is_some_and(|state| state.read(cx).value().trim().is_empty());
        if working.amending && empty {
            let location = graph.location.clone();
            let task = cx
                .background_executor()
                .spawn(async move { last_message(&location) });
            cx.spawn_in(window, async move |this, cx| {
                if let Ok(text) = task.await {
                    this.update_in(cx, |this, window, cx| this.fill_message(text, window, cx)).ok();
                }
            })
            .detach();
        }
        cx.notify();
    }

    fn fill_message(&mut self, text: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(graph) = self.graph() else {
            return;
        };
        let Some(state) = graph.working.message.clone() else {
            return;
        };
        let still_empty = state.read(cx).value().trim().is_empty();
        if graph.working.amending && still_empty {
            state.update(cx, |state, cx| state.set_value(text, window, cx));
        }
    }

    pub fn ask_discard(&mut self, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        if graph.working.busy() {
            return;
        }
        let file = graph.working.selected_unstaged().cloned();
        graph.working.discard.ask(file.as_ref());
        cx.notify();
    }

    fn run_file_action(&mut self, side: Side, path: String, action: FileAction, cx: &mut Context<Self>) {
        self.select_working(side, path, cx);
        match action {
            FileAction::Stage | FileAction::Unstage => self.toggle_selected(side, cx),
            FileAction::Discard => self.ask_discard(cx),
        }
    }

    pub fn cancel_discard(&mut self, cx: &mut Context<Self>) {
        if let Some(graph) = self.graph_mut() {
            graph.working.discard.cancel();
            cx.notify();
        }
    }

    pub fn confirm_discard(&mut self, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        let working = &mut graph.working;
        if working.busy() {
            return;
        }
        let target = working.discard.take();
        let files = working.list(Side::Unstaged);
        match target {
            Some(DiscardTarget::File(path)) => {
                let file = files.iter().find(|file| file.path == path).cloned();
                if let Some(file) = file {
                    self.run_index_action("Discarding...", move |location| discard(location, &file), cx);
                }
            }
            Some(DiscardTarget::Patch { patch, .. }) => {
                self.run_index_action("Discarding...", move |location| discard_patch(location, &patch), cx);
            }
            Some(DiscardTarget::All) => {
                let files = files.to_vec();
                self.run_index_action("Discarding...", move |location| discard_all(location, &files), cx);
            }
            Some(DiscardTarget::Untracked) => {
                let files = files.to_vec();
                self.run_index_action("Removing untracked files...", move |location| remove_untracked(location, &files), cx);
            }
            None => {}
        }
    }

    pub fn set_hovered_line(&mut self, position: Option<DiffLinePosition>) {
        if let Some(graph) = self.graph_mut() {
            match position {
                Some(position) => graph.working.hovered.enter(position),
                None => graph.working.hovered.leave(),
            }
        }
    }

    pub fn hunk_under_pointer(&self) -> Option<(WorkingFile, String)> {
        let working = &self.graph()?.working;
        if working.busy() {
            return None;
        }
        working.hovered_hunk()
    }

    fn selected_range(&self, cx: &App) -> Option<DiffLineRange> {
        let working = &self.graph()?.working;
        if working.busy() {
            return None;
        }
        let Some(Load::Ready(state)) = &working.patch else {
            return None;
        };
        state.read(cx).selected_lines()
    }

    pub fn selected_lines_patch(&self, cx: &App) -> Option<(WorkingFile, String)> {
        let range = self.selected_range(cx)?;
        self.graph()?.working.selected_change_lines(&range)
    }

    fn ask_discard_selected_hunk(&mut self, cx: &mut Context<Self>) {
        let picked = self
            .selected_range(cx)
            .and_then(|range| self.graph()?.working.selected_hunk(&range));
        if let Some(picked) = picked {
            self.ask_discard_patch(picked, PatchPart::Hunk, cx);
        }
    }

    fn ask_discard_selected_lines(&mut self, cx: &mut Context<Self>) {
        if let Some(picked) = self.selected_lines_patch(cx) {
            self.ask_discard_patch(picked, PatchPart::Lines, cx);
        }
    }

    fn ask_discard_patch(&mut self, picked: (WorkingFile, String), part: PatchPart, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        graph.working.discard.ask_patch(&picked.0, &picked.1, part);
        cx.notify();
    }

    pub fn ask_discard_all(&mut self, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        if graph.working.busy() {
            return;
        }
        let unstaged = graph.working.list(Side::Unstaged).to_vec();
        graph.working.discard.ask_all(&unstaged);
        cx.notify();
    }

    pub fn ask_remove_untracked(&mut self, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        if graph.working.busy() {
            return;
        }
        let unstaged = graph.working.list(Side::Unstaged).to_vec();
        graph.working.discard.ask_untracked(&unstaged);
        cx.notify();
    }

    pub fn refresh_working(&mut self, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        let location = graph.location.clone();
        let task = cx
            .background_executor()
            .spawn(async move { (read_status(&location), in_progress(&location).ok().flatten()) });
        graph.working.status_task = Some(cx.spawn(async move |this, cx| {
            let (result, operation) = task.await;
            this.update(cx, |this, cx| this.finish_status(result, operation, cx)).ok();
        }));
    }

    fn finish_status(
        &mut self,
        result: Result<Status, StatusError>,
        operation: Option<Operation>,
        cx: &mut Context<Self>,
    ) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        let working = &mut graph.working;
        working.status_task = None;
        working.stopped = Stopped::updated(working.stopped.take(), operation);
        match result {
            Ok(status) => {
                let groups = status.groups();
                working.discard.keep_if_discardable(&groups.unstaged);
                working.groups = Some(groups);
                working.amending &= keeps_amending(working.branch.as_ref(), &status.branch);
                working.branch = Some(status.branch);
                working.error = None;
            }
            Err(error) => working.error = Some(error.to_string()),
        }
        if working.selected.is_some() && working.selected_file().is_none() {
            working.select(None);
            working.patch = None;
            working.patch_task = None;
        }
        if working.selected.is_some() && working.patch_task.is_none() {
            self.load_working_patch(cx);
        }
        cx.notify();
    }

    pub fn poll_working(&mut self, cx: &mut Context<Self>) {
        let Some(graph) = self.graph() else {
            return;
        };
        let busy = graph.working.status_task.is_some() || graph.working.busy();
        if !busy {
            self.refresh_all(cx);
        }
    }

    pub fn select_working(&mut self, side: Side, path: String, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        graph.working.select(Some((side, path)));
        graph.working.patch = None;
        self.load_working_patch(cx);
    }

    fn load_working_patch(&mut self, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        let location = graph.location.clone();
        let working = &mut graph.working;
        let Some(file) = working.selected_file() else {
            return;
        };
        if let Some(message) = diff_unavailable(file) {
            working.patch = Some(Load::Failed(message.to_owned()));
            working.patch_task = None;
            cx.notify();
            return;
        }
        let kind = file.diff;
        let paths: Vec<String> = file.patch_paths().into_iter().map(str::to_owned).collect();
        let task = cx.background_executor().spawn(async move {
            let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
            let patch = worktree_file_patch(&location, kind, &paths).map_err(|error| error.to_string())?;
            let files = DiffFile::parse(&patch).map_err(|error| error.to_string())?;
            Ok((patch, files))
        });
        working.patch.get_or_insert(Load::Loading);
        working.patch_task = Some(cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| this.finish_working_patch(result, cx)).ok();
        }));
        cx.notify();
    }

    fn finish_working_patch(&mut self, result: Result<(String, Vec<DiffFile>), String>, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        let working = &mut graph.working;
        working.patch_task = None;
        let showing = matches!(working.patch, Some(Load::Ready(_)));
        match result {
            Ok((text, files)) => {
                if !showing || working.patch_text != text {
                    working.patch = Some(Load::Ready(cx.new(|cx| DiffState::new(files, cx))));
                    working.patch_text = text;
                    working.hovered.reset();
                }
            }
            Err(message) if !showing => working.patch = Some(Load::Failed(message)),
            Err(_) => {}
        }
        cx.notify();
    }

    pub fn step_working(&mut self, side: Side, step: Step, cx: &mut Context<Self>) {
        let Some(graph) = self.graph() else {
            return;
        };
        let working = &graph.working;
        let list = working.list(side);
        let Some(index) = stepped(list.len(), working.selected_index(side), step) else {
            return;
        };
        let path = list[index].path.clone();
        working.nav(side).scroll.scroll_to_item(index, ScrollStrategy::Nearest);
        self.select_working(side, path, cx);
    }

    pub fn toggle_selected(&mut self, focused: Side, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        let working = &mut graph.working;
        if working.busy() {
            return;
        }
        let Some((side, _)) = working.selected.clone() else {
            return;
        };
        if side != focused {
            return;
        }
        let Some(file) = working.selected_file() else {
            return;
        };
        let paths: Vec<String> = file.patch_paths().into_iter().map(str::to_owned).collect();
        let next = working.next_after_selected();
        working.select(next.map(|path| (side, path)));
        working.patch = None;
        working.patch_task = None;
        let label = match side {
            Side::Staged => "Unstaging...",
            Side::Unstaged => "Staging...",
        };
        self.run_index_action(
            label,
            move |location| {
                let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
                match side {
                    Side::Staged => unstage(location, &paths),
                    Side::Unstaged => stage(location, &paths),
                }
            },
            cx,
        );
    }

    pub fn stage_everything(&mut self, cx: &mut Context<Self>) {
        self.run_index_action("Staging...", stage_all, cx);
    }

    fn run_index_action(
        &mut self,
        label: &'static str,
        action: impl FnOnce(&RepoLocation) -> Result<(), CommandError> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        self.run_action(label, action, Self::finish_action, cx);
    }

    pub fn run_action(
        &mut self,
        label: &'static str,
        action: impl FnOnce(&RepoLocation) -> Result<(), CommandError> + Send + 'static,
        finish: fn(&mut Self, Result<(), String>, &mut Context<Self>),
        cx: &mut Context<Self>,
    ) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        if graph.working.busy() {
            return;
        }
        let location = graph.location.clone();
        let task = cx.background_executor().spawn(async move {
            action(&location).map_err(|error| error.to_string())
        });
        let started = cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| finish(this, result, cx)).ok();
        });
        self.start_action(label, started, cx);
    }

    pub fn start_action(&mut self, label: &'static str, task: Task<()>, cx: &mut Context<Self>) {
        self.start_action_after(label, BUSY_DELAY, task, cx);
    }

    pub fn start_action_after(&mut self, label: &'static str, delay: Duration, task: Task<()>, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        graph.sync_note = None;
        graph.push_choice = None;
        graph.working.start_action(label, delay, task);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(delay + REDRAW_MARGIN).await;
            this.update(cx, |_, cx| cx.notify()).ok();
        })
        .detach();
        cx.notify();
    }

    pub fn finish_action(&mut self, result: Result<(), String>, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        graph.working.finish_action();
        graph.working.action_error = result.err();
        self.refresh_working(cx);
        cx.notify();
    }

    pub fn working_rows(&mut self, side: Side, range: Range<usize>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let selected_background = cx.theme().list_active;
        let muted = cx.theme().muted_foreground;
        let Some(graph) = self.graph() else {
            return Vec::new();
        };
        let working = &graph.working;
        let busy = working.busy();
        let selected_path = working
            .selected
            .as_ref()
            .filter(|(selected_side, _)| *selected_side == side)
            .map(|(_, path)| path.as_str());
        let id = match side {
            Side::Staged => "staged",
            Side::Unstaged => "unstaged",
        };
        let list = working.list(side);
        range
            .filter_map(|index| list.get(index).map(|file| (index, file)))
            .map(|(index, file)| {
                let (name, folder) = name_and_folder(&file.path, file.renamed_from.as_deref());
                let selected = (selected_path == Some(file.path.as_str())).then_some(selected_background);
                let path = file.path.clone();
                let menu = file_row_menu(cx.entity(), side, file.path.clone(), file_actions(side, file, busy));
                file_row((id, index), badge(file.state, cx), name, folder, selected, muted)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.select_working(side, path.clone(), cx);
                    }))
                    .context_menu(menu)
                    .into_any_element()
            })
            .collect()
    }
}

fn discard_question(target: &DiscardTarget, unstaged: &[WorkingFile]) -> String {
    match target {
        DiscardTarget::File(path) => {
            let (name, _) = name_and_folder(path, None);
            format!("Discard changes to {name}?")
        }
        DiscardTarget::Patch { part, path, .. } => {
            let (name, _) = name_and_folder(path, None);
            match part {
                PatchPart::Hunk => format!("Discard this hunk of {name}?"),
                PatchPart::Lines => format!("Discard the selected lines of {name}?"),
            }
        }
        DiscardTarget::All => {
            let count = restorable(unstaged);
            let noun = if count == 1 { "file" } else { "files" };
            format!("Discard changes to {count} {noun}?")
        }
        DiscardTarget::Untracked => {
            let count = untracked_count(unstaged);
            let noun = if count == 1 { "file" } else { "files" };
            format!("Remove {count} untracked {noun}?")
        }
    }
}

fn file_row_menu(
    view: Entity<RepoView>,
    side: Side,
    path: String,
    actions: Vec<(FileAction, bool)>,
) -> impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static {
    move |menu, _, _| {
        actions.iter().fold(menu, |menu, &(action, enabled)| {
            let (view, path) = (view.clone(), path.clone());
            menu.item(PopupMenuItem::new(action.label()).disabled(!enabled).on_click(move |_, _, cx| {
                let path = path.clone();
                view.update(cx, |this, cx| this.run_file_action(side, path, action, cx));
            }))
        })
    }
}

fn unstaged_header_menu(
    view: Entity<RepoView>,
    can_restore: bool,
    can_remove: bool,
) -> impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static {
    move |menu, _, _| {
        let (restore_view, remove_view) = (view.clone(), view.clone());
        menu.item(
            PopupMenuItem::new("Discard all changes")
                .disabled(!can_restore)
                .on_click(move |_, _, cx| {
                    restore_view.update(cx, |this, cx| this.ask_discard_all(cx));
                }),
        )
        .item(
            PopupMenuItem::new("Remove all untracked files")
                .disabled(!can_remove)
                .on_click(move |_, _, cx| {
                    remove_view.update(cx, |this, cx| this.ask_remove_untracked(cx));
                }),
        )
    }
}

fn discard_diff_menu(
    view: Entity<RepoView>,
) -> impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static {
    move |menu, _, cx| {
        let hunk = view.read(cx).hunk_under_pointer();
        let lines = view.read(cx).selected_lines_patch(cx);
        let hunk_view = view.clone();
        let lines_view = view.clone();
        menu.item(
            PopupMenuItem::new("Discard this hunk")
                .disabled(hunk.is_none())
                .on_click(move |_, _, cx| {
                    if let Some(picked) = hunk.clone() {
                        hunk_view.update(cx, |this, cx| this.ask_discard_patch(picked, PatchPart::Hunk, cx));
                    }
                }),
        )
        .item(
            PopupMenuItem::new("Discard selected lines")
                .disabled(lines.is_none())
                .on_click(move |_, _, cx| {
                    if let Some(picked) = lines.clone() {
                        lines_view.update(cx, |this, cx| this.ask_discard_patch(picked, PatchPart::Lines, cx));
                    }
                }),
        )
    }
}

fn discard_confirm_label(target: &DiscardTarget) -> &'static str {
    match target {
        DiscardTarget::Untracked => "Remove",
        DiscardTarget::File(_) | DiscardTarget::All | DiscardTarget::Patch { .. } => "Discard",
    }
}

fn discard_prompt(
    question: String,
    confirm: &'static str,
    busy: bool,
    cx: &mut Context<RepoView>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .flex_none()
        .gap_1()
        .child(Label::new(question))
        .child(
            div()
                .flex()
                .gap_2()
                .child(
                    Button::new("confirm-discard")
                        .danger()
                        .label(confirm)
                        .disabled(busy)
                        .on_click(cx.listener(|this, _, _, cx| this.confirm_discard(cx))),
                )
                .child(
                    Button::new("cancel-discard")
                        .label("Cancel")
                        .on_click(cx.listener(|this, _, _, cx| this.cancel_discard(cx))),
                ),
        )
}

fn group_header(title: String, action: Option<AnyElement>) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_between()
        .child(Label::new(title))
        .children(action)
}

fn group_list(side: Side, count: usize, nav: &ListNav, cx: &mut Context<RepoView>) -> AnyElement {
    if count == 0 {
        return Label::new("No files").into_any_element();
    }
    let (region, id, context) = match side {
        Side::Staged => ("staged-region", "staged-list", Region::StagedList.context()),
        Side::Unstaged => ("unstaged-region", "unstaged-list", Region::UnstagedList.context()),
    };
    list_region(region, &nav.focus, cx.theme().ring)
        .size_full()
        .key_context(context)
        .on_action(cx.listener(move |this, _: &ListPrevious, _, cx| this.step_working(side, Step::Previous, cx)))
        .on_action(cx.listener(move |this, _: &ListNext, _, cx| this.step_working(side, Step::Next, cx)))
        .on_action(cx.listener(move |this, _: &WorkingToggle, _, cx| this.toggle_selected(side, cx)))
        .when(side == Side::Unstaged, |list| {
            list.on_action(cx.listener(|this, _: &WorkingDiscard, _, cx| this.ask_discard(cx)))
                .on_action(cx.listener(|this, _: &WorkingDiscardAll, _, cx| this.ask_discard_all(cx)))
                .on_action(cx.listener(|this, _: &WorkingRemoveUntracked, _, cx| this.ask_remove_untracked(cx)))
        })
        .child(
            uniform_list(
                id,
                count,
                cx.processor(move |this, range, _, cx| this.working_rows(side, range, cx)),
            )
            .track_scroll(&nav.scroll)
            .size_full(),
        )
        .into_any_element()
}

pub fn changes_view(working: &Working, cx: &mut Context<RepoView>) -> AnyElement {
    let Some(groups) = &working.groups else {
        let message = working.error.clone().unwrap_or_else(|| "Reading changes...".to_owned());
        return Label::new(message).into_any_element();
    };
    let patch = match &working.patch {
        None => div().into_any_element(),
        Some(Load::Loading) => Label::new("Loading diff...").into_any_element(),
        Some(Load::Failed(message)) => Label::new(message.clone()).into_any_element(),
        Some(Load::Ready(state)) => {
            let view = cx.entity();
            let hovering = view.clone();
            let keyed = div()
                .size_full()
                .key_context(Region::ChangesDiff.context())
                .on_action(cx.listener(|this, _: &WorkingDiscardHunk, _, cx| this.ask_discard_selected_hunk(cx)))
                .on_action(cx.listener(|this, _: &WorkingDiscardLines, _, cx| this.ask_discard_selected_lines(cx)))
                .child(Diff::new(state).size_full().on_line_hover(move |position, _, cx| {
                    let position = position.cloned();
                    hovering.update(cx, |this, _| this.set_hovered_line(position));
                }));
            div()
                .id("working-diff")
                .size_full()
                .child(keyed)
                .context_menu(discard_diff_menu(view))
                .into_any_element()
        }
    };
    let stage_all_button = Button::new("stage-all")
        .label("Stage all")
        .on_click(cx.listener(|this, _, _, cx| this.stage_everything(cx)));
    let text = working
        .message
        .as_ref()
        .map(|state| state.read(cx).value().to_string())
        .unwrap_or_default();
    let danger = cx.theme().danger;
    let commit_box = div()
        .flex()
        .flex_col()
        .flex_none()
        .gap_1()
        .children(working.message.as_ref().map(Textarea::new))
        .children(working.commit_error.clone().map(|error| {
            div()
                .id("commit-error")
                .max_h(px(COMMIT_ERROR_MAX_HEIGHT))
                .overflow_y_scroll()
                .text_xs()
                .text_color(danger)
                .child(error)
        }))
        .children(working.amends_a_pushed_commit().then(|| {
            div()
                .text_xs()
                .text_color(cx.theme().warning)
                .child(PUSHED_AMEND_WARNING)
        }))
        .child(
            div()
                .flex()
                .gap_2()
                .child(
                    Button::new("amend")
                        .label("Amend")
                        .selected(working.amending)
                        .disabled(!working.can_toggle_amend())
                        .on_click(cx.listener(|this, _, window, cx| this.toggle_amend(window, cx))),
                )
                .child(
                    Button::new("commit")
                        .primary()
                        .label(if working.amending { "Amend commit" } else { "Commit" })
                        .disabled(!working.can_commit(&text))
                        .on_click(cx.listener(|this, _, window, cx| this.commit_staged(window, cx))),
                ),
        );
    let unstaged_actions = stage_all_button.into_any_element();
    let busy = working.busy();
    let lists = div()
        .flex()
        .flex_col()
        .flex_none()
        .w(px(LIST_WIDTH))
        .h_full()
        .min_h_0()
        .gap_1()
        .child(group_header(format!("Staged ({})", groups.staged.len()), None))
        .child(
            div()
                .flex_1()
                .min_h_0()
                .child(group_list(Side::Staged, groups.staged.len(), working.nav(Side::Staged), cx)),
        )
        .child(
            group_header(format!("Unstaged ({})", groups.unstaged.len()), Some(unstaged_actions))
                .id("unstaged-header")
                .context_menu(unstaged_header_menu(
                    cx.entity(),
                    !busy && restorable(&groups.unstaged) > 0,
                    !busy && untracked_count(&groups.unstaged) > 0,
                )),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .gap_1()
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .child(group_list(Side::Unstaged, groups.unstaged.len(), working.nav(Side::Unstaged), cx)),
                )
                .children(working.discard.target().map(|target| {
                    let question = discard_question(target, &groups.unstaged);
                    discard_prompt(question, discard_confirm_label(target), busy, cx)
                })),
        )
        .child(commit_box);
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .gap_1()
        .children(working.error.clone().map(Label::new))
        .children(working.action_error.clone().map(Label::new))
        .children(operation_bar(working, cx))
        .child(
            div()
                .flex()
                .flex_1()
                .min_h_0()
                .gap_2()
                .child(lists)
                .child(div().flex_1().min_w_0().h_full().min_h_0().child(patch)),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use gitcore::diff::WorktreeDiff;
    use gitcore::status::ConflictKind;

    #[test]
    fn a_conflicted_file_shows_a_message_in_place_of_its_diff() {
        let conflicted = file(
            "a.txt",
            FileState::Conflicted(ConflictKind::BothModified),
            WorktreeDiff::Unstaged,
        );
        assert_eq!(diff_unavailable(&conflicted), Some(CONFLICT_DIFF_MESSAGE));
        assert_eq!(diff_unavailable(&modified()), None);
    }

    #[test]
    fn a_fast_action_shows_no_busy_text() {
        assert_eq!(label_when_due("Staging...", Duration::ZERO, BUSY_DELAY), None);
        assert_eq!(label_when_due("Staging...", BUSY_DELAY - Duration::from_millis(1), BUSY_DELAY), None);
    }

    #[test]
    fn an_action_that_takes_longer_than_the_delay_shows_its_text() {
        assert_eq!(label_when_due("Committing...", BUSY_DELAY, BUSY_DELAY), Some("Committing..."));
        assert_eq!(label_when_due("Committing...", Duration::from_secs(3), BUSY_DELAY), Some("Committing..."));
    }

    #[test]
    fn a_zero_delay_shows_the_text_at_once() {
        assert_eq!(label_when_due("Fetching...", Duration::ZERO, Duration::ZERO), Some("Fetching..."));
    }

    fn file(path: &str, state: FileState, diff: WorktreeDiff) -> WorkingFile {
        WorkingFile { path: path.to_owned(), renamed_from: None, state, diff }
    }

    fn modified() -> WorkingFile {
        file("a.txt", FileState::Changed(ChangeKind::Modified), WorktreeDiff::Unstaged)
    }

    fn ready(staged: bool, amending: bool, has_commit: bool, message: &str, busy: bool) -> bool {
        commit_ready(CommitState { staged, amending, has_commit, busy }, message)
    }

    fn branch_at(oid: Option<&str>) -> Branch {
        Branch {
            head: Some("main".to_owned()),
            oid: oid.map(|text| gitcore::log::Oid::parse(text).unwrap()),
            ..Branch::default()
        }
    }

    const TWO_HUNKS: &str = "diff --git a/a.txt b/a.txt\n\
index 1111111..2222222 100644\n\
--- a/a.txt\n\
+++ b/a.txt\n\
@@ -1,3 +1,3 @@\n\
 one\n\
-two\n\
+TWO\n\
 three\n\
@@ -20,3 +20,3 @@\n\
 twenty\n\
-x\n\
+X\n\
 y\n";

    #[test]
    fn a_line_of_the_second_hunk_gives_the_patch_of_the_second_hunk_only() {
        for side in [DiffSide::Modified, DiffSide::Original] {
            let patch = hunk_patch_at(TWO_HUNKS, &[(side, 21)]).unwrap();

            assert!(patch.contains("@@ -20,3 +20,3 @@"), "{patch}");
            assert!(!patch.contains("@@ -1,3 +1,3 @@"), "{patch}");
        }
    }

    #[test]
    fn a_line_outside_every_hunk_gives_no_patch() {
        assert_eq!(hunk_patch_at(TWO_HUNKS, &[(DiffSide::Modified, 10)]), None);
    }

    #[test]
    fn a_selection_that_crosses_sides_gives_the_first_hunk_whichever_end_is_the_anchor() {
        let ends = [(DiffSide::Modified, 21), (DiffSide::Original, 2)];

        for ends in [ends, [ends[1], ends[0]]] {
            let patch = hunk_patch_at(TWO_HUNKS, &ends).unwrap();

            assert!(patch.contains("@@ -1,3 +1,3 @@"), "{patch}");
            assert!(!patch.contains("@@ -20,3 +20,3 @@"), "{patch}");
        }
    }

    #[test]
    fn a_selection_with_one_end_outside_every_hunk_uses_the_other_end() {
        let ends = [(DiffSide::Modified, 10), (DiffSide::Modified, 21)];

        let patch = hunk_patch_at(TWO_HUNKS, &ends).unwrap();

        assert!(patch.contains("@@ -20,3 +20,3 @@"), "{patch}");
    }

    const FIRST: &str = "1111111111111111111111111111111111111111";
    const SECOND: &str = "2222222222222222222222222222222222222222";

    #[test]
    fn an_amend_ends_when_the_head_commit_changes() {
        let before = Some(branch_at(Some(FIRST)));

        assert!(keeps_amending(before.as_ref(), &branch_at(Some(FIRST))));
        assert!(!keeps_amending(before.as_ref(), &branch_at(Some(SECOND))));
        assert!(!keeps_amending(before.as_ref(), &branch_at(None)));
        assert!(!keeps_amending(None, &branch_at(Some(FIRST))));
    }

    fn branch_with(ahead_behind: Option<(u32, u32)>) -> Branch {
        Branch { ahead_behind, ..branch_at(Some(FIRST)) }
    }

    #[test]
    fn the_head_commit_is_pushed_when_the_branch_is_not_ahead_of_its_upstream() {
        assert!(head_is_pushed(Some(&branch_with(Some((0, 0))))));
        assert!(head_is_pushed(Some(&branch_with(Some((0, 3))))));
    }

    #[test]
    fn the_head_commit_is_not_pushed_when_the_branch_is_ahead() {
        assert!(!head_is_pushed(Some(&branch_with(Some((1, 0))))));
        assert!(!head_is_pushed(Some(&branch_with(Some((2, 5))))));
    }

    #[test]
    fn the_head_commit_is_not_pushed_without_counts() {
        assert!(!head_is_pushed(Some(&branch_with(None))));
        assert!(!head_is_pushed(None));
    }

    #[test]
    fn a_commit_needs_staged_files_and_a_message() {
        assert!(ready(true, false, true, "msg", false));
        assert!(!ready(false, false, true, "msg", false));
        assert!(!ready(true, false, true, "  ", false));
        assert!(!ready(true, false, true, "msg", true));
    }

    #[test]
    fn an_amend_needs_a_commit_and_a_message_but_no_staged_file() {
        assert!(ready(false, true, true, "msg", false));
        assert!(!ready(false, true, false, "msg", false));
        assert!(!ready(true, true, false, "msg", false));
        assert!(!ready(false, true, true, "", false));
        assert!(!ready(false, true, true, "msg", true));
    }

    #[test]
    fn a_discard_is_asked_only_for_a_file_that_can_be_discarded() {
        let mut prompt = DiscardPrompt::default();
        prompt.ask(None);
        assert_eq!(prompt.target(), None);

        let staged = file("a.txt", FileState::Changed(ChangeKind::Modified), WorktreeDiff::Staged);
        prompt.ask(Some(&staged));
        assert_eq!(prompt.target(), None);

        prompt.ask(Some(&modified()));
        assert_eq!(prompt.target(), Some(&DiscardTarget::File("a.txt".to_owned())));

        prompt.cancel();
        assert_eq!(prompt.target(), None);
    }

    #[test]
    fn a_discard_question_ends_when_its_file_is_gone_or_cannot_be_discarded_any_more() {
        let mut prompt = DiscardPrompt::default();
        prompt.ask(Some(&modified()));

        prompt.keep_if_discardable(&[modified()]);
        assert_eq!(prompt.target(), Some(&DiscardTarget::File("a.txt".to_owned())));

        let conflicted = file(
            "a.txt",
            FileState::Conflicted(gitcore::status::ConflictKind::BothModified),
            WorktreeDiff::Unstaged,
        );
        prompt.keep_if_discardable(&[conflicted]);
        assert_eq!(prompt.target(), None);

        prompt.ask(Some(&modified()));
        prompt.keep_if_discardable(&[]);
        assert_eq!(prompt.target(), None);
    }

    fn untracked() -> WorkingFile {
        file("new.txt", FileState::Untracked, WorktreeDiff::Untracked)
    }

    fn staged_file() -> WorkingFile {
        file("a.txt", FileState::Changed(ChangeKind::Modified), WorktreeDiff::Staged)
    }

    #[test]
    fn a_staged_row_offers_unstage_only() {
        assert_eq!(file_actions(Side::Staged, &staged_file(), false), [(FileAction::Unstage, true)]);
    }

    #[test]
    fn an_unstaged_row_offers_stage_and_discard() {
        assert_eq!(
            file_actions(Side::Unstaged, &modified(), false),
            [(FileAction::Stage, true), (FileAction::Discard, true)]
        );
    }

    #[test]
    fn every_item_is_off_while_a_command_runs() {
        assert_eq!(file_actions(Side::Staged, &staged_file(), true), [(FileAction::Unstage, false)]);
        assert_eq!(
            file_actions(Side::Unstaged, &modified(), true),
            [(FileAction::Stage, false), (FileAction::Discard, false)]
        );
    }

    #[test]
    fn discard_is_on_for_a_modified_a_deleted_and_an_untracked_file() {
        let deleted = file("a.txt", FileState::Changed(ChangeKind::Deleted), WorktreeDiff::Unstaged);
        for candidate in [modified(), deleted, untracked()] {
            let items = file_actions(Side::Unstaged, &candidate, false);
            assert!(items.contains(&(FileAction::Discard, true)), "{candidate:?}");
        }
    }

    #[test]
    fn discard_is_off_for_a_conflicted_an_added_and_a_renamed_file_but_stage_stays_on() {
        let conflicted = file(
            "a.txt",
            FileState::Conflicted(ConflictKind::BothModified),
            WorktreeDiff::Unstaged,
        );
        let added = file("a.txt", FileState::Changed(ChangeKind::Added), WorktreeDiff::Unstaged);
        let renamed = file("b.txt", FileState::Changed(ChangeKind::Renamed), WorktreeDiff::Unstaged);
        for candidate in [conflicted, added, renamed] {
            assert_eq!(
                file_actions(Side::Unstaged, &candidate, false),
                [(FileAction::Stage, true), (FileAction::Discard, false)],
                "{candidate:?}"
            );
        }
    }

    #[test]
    fn discard_all_is_asked_only_when_a_tracked_file_can_be_restored() {
        let mut prompt = DiscardPrompt::default();

        prompt.ask_all(&[]);
        assert_eq!(prompt.target(), None);

        prompt.ask_all(&[untracked()]);
        assert_eq!(prompt.target(), None);

        prompt.ask_all(&[untracked(), modified()]);
        assert_eq!(prompt.target(), Some(&DiscardTarget::All));

        prompt.cancel();
        assert_eq!(prompt.target(), None);
    }

    #[test]
    fn a_discard_all_question_ends_when_no_tracked_file_can_be_restored_any_more() {
        let mut prompt = DiscardPrompt::default();
        prompt.ask_all(&[modified()]);

        prompt.keep_if_discardable(&[modified(), untracked()]);
        assert_eq!(prompt.target(), Some(&DiscardTarget::All));

        prompt.keep_if_discardable(&[untracked()]);
        assert_eq!(prompt.target(), None);
    }

    #[test]
    fn the_newest_discard_question_replaces_the_older_one() {
        let mut prompt = DiscardPrompt::default();
        prompt.ask(Some(&modified()));
        prompt.ask_all(&[modified()]);
        assert_eq!(prompt.target(), Some(&DiscardTarget::All));

        prompt.ask(Some(&modified()));
        assert_eq!(prompt.target(), Some(&DiscardTarget::File("a.txt".to_owned())));
    }

    #[test]
    fn removing_untracked_files_is_asked_only_when_an_untracked_file_exists() {
        let mut prompt = DiscardPrompt::default();

        prompt.ask_untracked(&[]);
        assert_eq!(prompt.target(), None);

        prompt.ask_untracked(&[modified()]);
        assert_eq!(prompt.target(), None);

        prompt.ask_untracked(&[modified(), untracked()]);
        assert_eq!(prompt.target(), Some(&DiscardTarget::Untracked));

        prompt.cancel();
        assert_eq!(prompt.target(), None);
    }

    #[test]
    fn a_remove_untracked_question_ends_when_no_untracked_file_is_left() {
        let mut prompt = DiscardPrompt::default();
        prompt.ask_untracked(&[untracked()]);

        prompt.keep_if_discardable(&[modified(), untracked()]);
        assert_eq!(prompt.target(), Some(&DiscardTarget::Untracked));

        prompt.keep_if_discardable(&[modified()]);
        assert_eq!(prompt.target(), None);
    }

    #[test]
    fn the_remove_untracked_question_counts_only_untracked_files() {
        let other = file("b.txt", FileState::Untracked, WorktreeDiff::Untracked);

        assert_eq!(
            discard_question(&DiscardTarget::Untracked, &[modified(), untracked()]),
            "Remove 1 untracked file?"
        );
        assert_eq!(
            discard_question(&DiscardTarget::Untracked, &[modified(), untracked(), other]),
            "Remove 2 untracked files?"
        );
    }

    #[test]
    fn a_folder_that_holds_another_repository_is_not_counted_as_an_untracked_file() {
        let nested = file("vendor/", FileState::Untracked, WorktreeDiff::Untracked);

        let mut prompt = DiscardPrompt::default();
        prompt.ask_untracked(std::slice::from_ref(&nested));
        assert_eq!(prompt.target(), None);

        assert_eq!(
            discard_question(&DiscardTarget::Untracked, &[nested, untracked()]),
            "Remove 1 untracked file?"
        );
    }

    #[test]
    fn the_confirm_button_says_remove_for_untracked_files_and_discard_for_the_rest() {
        assert_eq!(discard_confirm_label(&DiscardTarget::Untracked), "Remove");
        assert_eq!(discard_confirm_label(&DiscardTarget::All), "Discard");
        assert_eq!(discard_confirm_label(&DiscardTarget::File("a.txt".to_owned())), "Discard");
    }

    #[test]
    fn the_newest_question_replaces_a_remove_untracked_question() {
        let mut prompt = DiscardPrompt::default();
        prompt.ask_untracked(&[untracked()]);
        prompt.ask_all(&[modified()]);
        assert_eq!(prompt.target(), Some(&DiscardTarget::All));

        prompt.ask_untracked(&[untracked()]);
        assert_eq!(prompt.target(), Some(&DiscardTarget::Untracked));
    }

    fn at(line: usize) -> DiffLinePosition {
        DiffLinePosition::new("a.txt", DiffSide::Modified, line)
    }

    #[test]
    fn a_line_stays_hovered_until_the_pointer_leaves_it() {
        let mut hover = HoverTracker::default();
        assert_eq!(hover.line(), None);

        hover.enter(at(3));
        assert_eq!(hover.line(), Some(&at(3)));

        hover.leave();
        assert_eq!(hover.line(), None);
    }

    #[test]
    fn moving_to_the_next_line_keeps_it_when_the_leave_of_the_old_line_comes_last() {
        let mut hover = HoverTracker::default();
        hover.enter(at(3));

        hover.enter(at(4));
        hover.leave();

        assert_eq!(hover.line(), Some(&at(4)));
    }

    #[test]
    fn moving_to_the_next_line_keeps_it_when_the_leave_of_the_old_line_comes_first() {
        let mut hover = HoverTracker::default();
        hover.enter(at(3));

        hover.leave();
        hover.enter(at(4));

        assert_eq!(hover.line(), Some(&at(4)));
    }

    #[test]
    fn leaving_the_last_line_clears_it_and_an_extra_leave_changes_nothing() {
        let mut hover = HoverTracker::default();
        hover.enter(at(3));
        hover.enter(at(4));
        hover.leave();
        hover.leave();
        assert_eq!(hover.line(), None);

        hover.leave();
        hover.enter(at(5));
        assert_eq!(hover.line(), Some(&at(5)));
    }

    #[test]
    fn a_reset_forgets_the_line_and_the_pending_leaves() {
        let mut hover = HoverTracker::default();
        hover.enter(at(3));
        hover.enter(at(4));

        hover.reset();
        assert_eq!(hover.line(), None);

        hover.enter(at(6));
        hover.leave();
        assert_eq!(hover.line(), None);
    }

    fn hunk_target() -> DiscardTarget {
        DiscardTarget::Patch {
            part: PatchPart::Hunk,
            path: "a.txt".to_owned(),
            patch: "patch".to_owned(),
        }
    }

    #[test]
    fn a_hunk_discard_is_asked_only_for_a_tracked_unstaged_file_that_changed() {
        let mut prompt = DiscardPrompt::default();

        assert_eq!(prompt.target(), None);

        let staged = file("a.txt", FileState::Changed(ChangeKind::Modified), WorktreeDiff::Staged);
        prompt.ask_patch(&staged, "patch", PatchPart::Hunk);
        assert_eq!(prompt.target(), None);

        prompt.ask_patch(&untracked(), "patch", PatchPart::Hunk);
        assert_eq!(prompt.target(), None);

        prompt.ask_patch(&modified(), "patch", PatchPart::Hunk);
        assert_eq!(prompt.target(), Some(&hunk_target()));

        prompt.cancel();
        assert_eq!(prompt.target(), None);
    }

    #[test]
    fn a_hunk_question_ends_when_its_file_can_no_longer_be_restored() {
        let mut prompt = DiscardPrompt::default();
        prompt.ask_patch(&modified(), "patch", PatchPart::Hunk);

        prompt.keep_if_discardable(&[modified()]);
        assert_eq!(prompt.target(), Some(&hunk_target()));

        prompt.keep_if_discardable(&[untracked()]);
        assert_eq!(prompt.target(), None);

        prompt.ask_patch(&modified(), "patch", PatchPart::Hunk);
        prompt.keep_if_discardable(&[]);
        assert_eq!(prompt.target(), None);
    }

    #[test]
    fn a_hunk_question_keeps_the_patch_that_was_shown_when_it_was_asked() {
        let mut prompt = DiscardPrompt::default();
        prompt.ask_patch(&modified(), "first patch", PatchPart::Hunk);
        prompt.ask_patch(&modified(), "second patch", PatchPart::Hunk);

        assert_eq!(
            prompt.target(),
            Some(&DiscardTarget::Patch {
                part: PatchPart::Hunk,
                path: "a.txt".to_owned(),
                patch: "second patch".to_owned(),
            })
        );
    }

    #[test]
    fn the_hunk_question_names_the_file() {
        assert_eq!(discard_question(&hunk_target(), &[]), "Discard this hunk of a.txt?");
    }

    fn lines_target() -> DiscardTarget {
        DiscardTarget::Patch {
            part: PatchPart::Lines,
            path: "a.txt".to_owned(),
            patch: "patch".to_owned(),
        }
    }

    #[test]
    fn a_lines_discard_is_asked_only_for_a_tracked_unstaged_file_that_changed() {
        let mut prompt = DiscardPrompt::default();

        let staged = file("a.txt", FileState::Changed(ChangeKind::Modified), WorktreeDiff::Staged);
        prompt.ask_patch(&staged, "patch", PatchPart::Lines);
        assert_eq!(prompt.target(), None);

        prompt.ask_patch(&untracked(), "patch", PatchPart::Lines);
        assert_eq!(prompt.target(), None);

        prompt.ask_patch(&modified(), "patch", PatchPart::Lines);
        assert_eq!(prompt.target(), Some(&lines_target()));

        prompt.cancel();
        assert_eq!(prompt.target(), None);
    }

    #[test]
    fn a_lines_question_ends_when_its_file_can_no_longer_be_restored() {
        let mut prompt = DiscardPrompt::default();
        prompt.ask_patch(&modified(), "patch", PatchPart::Lines);

        prompt.keep_if_discardable(&[modified()]);
        assert_eq!(prompt.target(), Some(&lines_target()));

        prompt.keep_if_discardable(&[untracked()]);
        assert_eq!(prompt.target(), None);
    }

    #[test]
    fn the_lines_question_names_the_file() {
        assert_eq!(discard_question(&lines_target(), &[]), "Discard the selected lines of a.txt?");
    }

    #[test]
    fn the_discard_all_question_counts_only_files_that_can_be_restored() {
        let other = file("b.txt", FileState::Changed(ChangeKind::Deleted), WorktreeDiff::Unstaged);

        assert_eq!(
            discard_question(&DiscardTarget::All, &[modified(), untracked()]),
            "Discard changes to 1 file?"
        );
        assert_eq!(
            discard_question(&DiscardTarget::All, &[modified(), other, untracked()]),
            "Discard changes to 2 files?"
        );
        assert_eq!(
            discard_question(&DiscardTarget::File("dir/a.txt".to_owned()), &[]),
            "Discard changes to a.txt?"
        );
    }
}
