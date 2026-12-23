use crate::graph::GraphState;
use crate::repo_view::RepoView;
use gitcore::exec::{Cancel, CommandError};
use gitcore::remote::{PushPlan, fetch, plan_push, pull, push_to, push_upstream};
use gitcore::runner::RepoLocation;
use gitcore::status::Branch;
use gpui::{AnyElement, Context, Div, IntoElement, ParentElement, Styled, div, px};
use gpui::{InteractiveElement, StatefulInteractiveElement};
use gpui_component::ActiveTheme;
use gpui_component::Disableable;
use gpui_component::button::Button;
use std::time::Duration;

const EMPTY_NOTE: &str = "\u{00a0}";
const NOTE_MAX_HEIGHT: f32 = 120.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Remote {
    Fetch,
    Pull,
    Push,
}

impl Remote {
    fn running_text(self) -> &'static str {
        match self {
            Self::Fetch => "Fetching...",
            Self::Pull => "Pulling...",
            Self::Push => "Pushing...",
        }
    }
}

pub enum SyncNote {
    Done(Remote),
    Cancelled,
    NothingToMerge { from: String, into: String },
    Failed(String),
}

pub struct RunningRemote {
    remote: Remote,
    cancel: Cancel,
}

impl RunningRemote {
    fn cancel(&self) {
        self.cancel.cancel();
    }
}

impl Drop for RunningRemote {
    fn drop(&mut self) {
        self.cancel();
    }
}

impl SyncNote {
    fn text(&self) -> String {
        match self {
            Self::Done(Remote::Fetch) => "Fetched".to_owned(),
            Self::Done(Remote::Pull) => "Pulled".to_owned(),
            Self::Done(Remote::Push) => "Pushed".to_owned(),
            Self::Cancelled => "Cancelled".to_owned(),
            Self::NothingToMerge { from, into } => format!("Nothing to merge: {into} already has every commit of {from}"),
            Self::Failed(text) => text.clone(),
        }
    }
}

pub struct SyncLabels {
    pub pull: String,
    pub push: String,
}

pub fn sync_labels(branch: Option<&Branch>) -> SyncLabels {
    let (ahead, behind) = branch.and_then(|branch| branch.ahead_behind).unwrap_or((0, 0));
    let with = |name: &str, arrow: char, count: u32| {
        if count == 0 { name.to_owned() } else { format!("{name} {arrow}{count}") }
    };
    SyncLabels { pull: with("Pull", '↓', behind), push: with("Push", '↑', ahead) }
}

fn reloads_history(remote: Remote, succeeded: bool) -> bool {
    succeeded || remote != Remote::Push
}

enum SyncOutcome {
    Done,
    Cancelled,
    ChoosePushRemote(Vec<String>),
}

enum Settled {
    Choose(Vec<String>),
    Note(SyncNote),
}

fn settle(remote: Remote, result: Result<SyncOutcome, String>) -> Settled {
    match result {
        Ok(SyncOutcome::ChoosePushRemote(names)) => Settled::Choose(names),
        Ok(SyncOutcome::Done) => Settled::Note(SyncNote::Done(remote)),
        Ok(SyncOutcome::Cancelled) => Settled::Note(SyncNote::Cancelled),
        Err(text) => Settled::Note(SyncNote::Failed(text)),
    }
}

impl RepoView {
    fn idle_location(&mut self) -> Option<RepoLocation> {
        let graph = self.graph_mut()?;
        (!graph.working.busy()).then(|| graph.location.clone())
    }

    pub fn sync(&mut self, remote: Remote, cx: &mut Context<Self>) {
        let Some(location) = self.idle_location() else {
            return;
        };
        self.run_remote(remote, cx, move |cancel| match remote {
            Remote::Fetch => fetch(&location, cancel).map(|()| SyncOutcome::Done),
            Remote::Pull => pull(&location, cancel).map(|()| SyncOutcome::Done),
            Remote::Push => match plan_push(&location)? {
                _ if cancel.is_requested() => Err(CommandError::Cancelled),
                PushPlan::Upstream => push_upstream(&location, cancel).map(|()| SyncOutcome::Done),
                PushPlan::To(name) => push_to(&location, &name, cancel).map(|()| SyncOutcome::Done),
                PushPlan::Choose(names) => Ok(SyncOutcome::ChoosePushRemote(names)),
            },
        });
    }

    pub fn push_to_remote(&mut self, name: String, cx: &mut Context<Self>) {
        let Some(location) = self.idle_location() else {
            return;
        };
        self.run_remote(Remote::Push, cx, move |cancel| push_to(&location, &name, cancel).map(|()| SyncOutcome::Done));
    }

    pub fn cancel_remote(&mut self) {
        if let Some(graph) = self.graph_mut()
            && let Some(running) = &graph.running_remote
        {
            running.cancel();
        }
    }

    pub fn cancel_push_choice(&mut self, cx: &mut Context<Self>) {
        if let Some(graph) = self.graph_mut() {
            graph.push_choice = None;
            cx.notify();
        }
    }

    fn run_remote(
        &mut self,
        remote: Remote,
        cx: &mut Context<Self>,
        command: impl FnOnce(&Cancel) -> Result<SyncOutcome, CommandError> + Send + 'static,
    ) {
        let cancel = Cancel::default();
        let for_command = cancel.clone();
        let task = cx.background_executor().spawn(async move {
            match command(&for_command) {
                Err(CommandError::Cancelled) => Ok(SyncOutcome::Cancelled),
                other => other.map_err(|error| error.to_string()),
            }
        });
        let started = cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| this.finish_sync(remote, result, cx)).ok();
        });
        if let Some(graph) = self.graph_mut() {
            graph.running_remote = Some(RunningRemote { remote, cancel });
        }
        self.start_action_after(remote.running_text(), Duration::ZERO, started, cx);
    }

    fn finish_sync(&mut self, remote: Remote, result: Result<SyncOutcome, String>, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        graph.working.finish_action();
        graph.running_remote = None;
        match settle(remote, result) {
            Settled::Choose(names) => {
                graph.push_choice = Some(names);
                cx.notify();
            }
            Settled::Note(note) => {
                let succeeded = matches!(note, SyncNote::Done(_));
                graph.sync_note = Some(note);
                if reloads_history(remote, succeeded) {
                    self.reload_history(cx);
                }
                self.refresh_working(cx);
                cx.notify();
            }
        }
    }
}

pub fn sync_buttons(graph: &GraphState, cx: &mut Context<RepoView>) -> Div {
    let labels = sync_labels(graph.working.branch.as_ref());
    let idle = !graph.working.busy();
    let running = graph.running_remote.as_ref().map(|running| running.remote);
    let button = |remote: Remote, id: &'static str, label: String, cx: &mut Context<RepoView>| {
        if running == Some(remote) {
            Button::new(id)
                .label("Cancel")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.cancel_remote();
                    cx.notify();
                }))
        } else {
            Button::new(id)
                .label(label)
                .disabled(!idle)
                .on_click(cx.listener(move |this, _, _, cx| this.sync(remote, cx)))
        }
    };
    div()
        .flex()
        .flex_none()
        .gap_2()
        .child(button(Remote::Fetch, "fetch", "Fetch".to_owned(), cx))
        .child(button(Remote::Pull, "pull", labels.pull, cx))
        .child(button(Remote::Push, "push", labels.push, cx))
}

fn push_choice_line(names: &[String], cx: &mut Context<RepoView>) -> Div {
    let choices = names.iter().enumerate().map(|(index, name)| {
        let name = name.clone();
        Button::new(("push-remote", index))
            .label(name.clone())
            .on_click(cx.listener(move |this, _, _, cx| this.push_to_remote(name.clone(), cx)))
    });
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap_2()
        .text_xs()
        .child("Push to:")
        .children(choices)
        .child(
            Button::new("push-remote-cancel")
                .label("Cancel")
                .on_click(cx.listener(|this, _, _, cx| this.cancel_push_choice(cx))),
        )
}

pub fn sync_note_line(graph: &GraphState, cx: &mut Context<RepoView>) -> AnyElement {
    if let Some(names) = graph.push_choice.as_ref() {
        return push_choice_line(names, cx).into_any_element();
    }
    let note = graph.sync_note.as_ref();
    let shown_text = match note {
        Some(note) => note.text(),
        None => graph.working.busy_label().unwrap_or(EMPTY_NOTE).to_owned(),
    };
    let color = match note {
        Some(SyncNote::Failed(_)) => cx.theme().danger,
        _ => cx.theme().muted_foreground,
    };
    div()
        .id("sync-note")
        .flex_none()
        .max_h(px(NOTE_MAX_HEIGHT))
        .overflow_y_scroll()
        .text_xs()
        .text_color(color)
        .child(shown_text)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn branch(ahead_behind: Option<(u32, u32)>) -> Branch {
        Branch {
            head: Some("main".to_owned()),
            upstream: Some("origin/main".to_owned()),
            ahead_behind,
            ..Branch::default()
        }
    }

    fn labels(branch: Option<&Branch>) -> (String, String) {
        let labels = sync_labels(branch);
        (labels.pull, labels.push)
    }

    #[test]
    fn behind_shows_on_pull_and_ahead_shows_on_push() {
        assert_eq!(
            labels(Some(&branch(Some((2, 1))))),
            ("Pull ↓1".to_owned(), "Push ↑2".to_owned())
        );
    }

    #[test]
    fn a_zero_count_shows_no_number() {
        assert_eq!(labels(Some(&branch(Some((0, 0))))), ("Pull".to_owned(), "Push".to_owned()));
        assert_eq!(labels(Some(&branch(Some((3, 0))))), ("Pull".to_owned(), "Push ↑3".to_owned()));
        assert_eq!(labels(Some(&branch(Some((0, 4))))), ("Pull ↓4".to_owned(), "Push".to_owned()));
    }

    #[test]
    fn a_failed_fetch_or_pull_may_have_moved_refs_but_a_failed_push_has_not() {
        assert!(reloads_history(Remote::Fetch, false));
        assert!(reloads_history(Remote::Pull, false));
        assert!(!reloads_history(Remote::Push, false));
        assert!(reloads_history(Remote::Push, true));
    }


    #[test]
    fn a_push_that_needs_a_remote_asks_and_every_other_result_is_a_note() {
        let names = vec!["origin".to_owned(), "alpha".to_owned()];
        assert!(matches!(
            settle(Remote::Push, Ok(SyncOutcome::ChoosePushRemote(names.clone()))),
            Settled::Choose(chosen) if chosen == names
        ));
        assert!(matches!(
            settle(Remote::Fetch, Ok(SyncOutcome::Done)),
            Settled::Note(SyncNote::Done(Remote::Fetch))
        ));
        assert!(matches!(
            settle(Remote::Pull, Ok(SyncOutcome::Cancelled)),
            Settled::Note(SyncNote::Cancelled)
        ));
        assert!(matches!(
            settle(Remote::Push, Err("refused".to_owned())),
            Settled::Note(SyncNote::Failed(text)) if text == "refused"
        ));
    }

    #[test]
    fn dropping_a_running_remote_cancels_its_command() {
        let cancel = Cancel::default();
        let running = RunningRemote { remote: Remote::Fetch, cancel: cancel.clone() };
        assert!(!cancel.is_requested());

        drop(running);

        assert!(cancel.is_requested());
    }

    #[test]
    fn no_upstream_or_no_status_shows_no_number() {
        assert_eq!(labels(Some(&branch(None))), ("Pull".to_owned(), "Push".to_owned()));
        assert_eq!(labels(None), ("Pull".to_owned(), "Push".to_owned()));
    }
}
