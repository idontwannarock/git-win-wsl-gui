use crate::graph::GraphState;
use crate::repo_view::RepoView;
use gitcore::remote::{fetch, pull, push};
use gitcore::status::Branch;
use gpui::{Context, Div, IntoElement, ParentElement, Styled, div, px};
use gpui::{InteractiveElement, StatefulInteractiveElement};
use gpui_component::ActiveTheme;
use gpui_component::Disableable;
use gpui_component::button::Button;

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
    Running(Remote),
    Done(Remote),
    Failed(String),
}

impl SyncNote {
    fn text(&self) -> String {
        match self {
            Self::Running(remote) => remote.running_text().to_owned(),
            Self::Done(Remote::Fetch) => "Fetched".to_owned(),
            Self::Done(Remote::Pull) => "Pulled".to_owned(),
            Self::Done(Remote::Push) => "Pushed".to_owned(),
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

impl RepoView {
    pub fn sync(&mut self, remote: Remote, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        if graph.working.busy() {
            return;
        }
        let location = graph.location.clone();
        let task = cx.background_executor().spawn(async move {
            let result = match remote {
                Remote::Fetch => fetch(&location),
                Remote::Pull => pull(&location),
                Remote::Push => push(&location),
            };
            result.map_err(|error| error.to_string())
        });
        let started = cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| this.finish_sync(remote, result, cx)).ok();
        });
        self.start_action(remote.running_text(), started, cx);
        if let Some(graph) = self.graph_mut() {
            graph.sync_note = Some(SyncNote::Running(remote));
        }
    }

    fn finish_sync(&mut self, remote: Remote, result: Result<(), String>, cx: &mut Context<Self>) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        graph.working.finish_action();
        let succeeded = result.is_ok();
        graph.sync_note = Some(match result {
            Ok(()) => SyncNote::Done(remote),
            Err(text) => SyncNote::Failed(text),
        });
        if reloads_history(remote, succeeded) {
            self.reload_history(cx);
        }
        self.refresh_working(cx);
        cx.notify();
    }
}

pub fn sync_buttons(graph: &GraphState, cx: &mut Context<RepoView>) -> Div {
    let labels = sync_labels(graph.working.branch.as_ref());
    let idle = !graph.working.busy();
    div()
        .flex()
        .flex_none()
        .gap_2()
        .child(
            Button::new("fetch")
                .label("Fetch")
                .disabled(!idle)
                .on_click(cx.listener(|this, _, _, cx| this.sync(Remote::Fetch, cx))),
        )
        .child(
            Button::new("pull")
                .label(labels.pull)
                .disabled(!idle)
                .on_click(cx.listener(|this, _, _, cx| this.sync(Remote::Pull, cx))),
        )
        .child(
            Button::new("push")
                .label(labels.push)
                .disabled(!idle)
                .on_click(cx.listener(|this, _, _, cx| this.sync(Remote::Push, cx))),
        )
}

pub fn sync_note_line(graph: &GraphState, cx: &mut Context<RepoView>) -> impl IntoElement {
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
    fn a_running_remote_command_names_itself() {
        assert_eq!(SyncNote::Running(Remote::Fetch).text(), "Fetching...");
        assert_eq!(SyncNote::Running(Remote::Pull).text(), "Pulling...");
        assert_eq!(SyncNote::Running(Remote::Push).text(), "Pushing...");
    }

    #[test]
    fn no_upstream_or_no_status_shows_no_number() {
        assert_eq!(labels(Some(&branch(None))), ("Pull".to_owned(), "Push".to_owned()));
        assert_eq!(labels(None), ("Pull".to_owned(), "Push".to_owned()));
    }
}
