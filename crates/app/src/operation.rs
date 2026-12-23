use crate::repo_view::RepoView;
use crate::working::Working;
use gitcore::operation::{Operation, abort, continue_operation};
use gitcore::exec::CommandError;
use gitcore::runner::RepoLocation;
use gpui::{Context, Entity, InteractiveElement, IntoElement, ParentElement, Styled, Window, div};
use gpui_component::Disableable;
use gpui_component::button::{Button, ButtonVariants};
use gpui_component::label::Label;
use gpui_component::menu::{ContextMenuExt, PopupMenu, PopupMenuItem};

pub struct Stopped {
    operation: Operation,
    abort_asked: bool,
}

impl Stopped {
    pub fn updated(before: Option<Self>, now: Option<Operation>) -> Option<Self> {
        let operation = now?;
        let abort_asked = before.is_some_and(|before| before.operation == operation && before.abort_asked);
        Some(Self { operation, abort_asked })
    }
}

fn can_continue(conflicts: usize, busy: bool) -> bool {
    conflicts == 0 && !busy
}

fn progressive(operation: Operation) -> &'static str {
    match operation {
        Operation::Merge => "Merging",
        Operation::Rebase => "Rebasing",
        Operation::CherryPick => "Cherry-picking",
        Operation::Revert => "Reverting",
    }
}

fn conflict_count(working: &Working) -> usize {
    working
        .groups
        .as_ref()
        .map_or(0, |groups| groups.unstaged.iter().filter(|file| file.is_conflicted()).count())
}

fn status_line(operation: Operation, conflicts: usize) -> String {
    let word = progressive(operation);
    match conflicts {
        0 => format!("{word} · no conflicts left"),
        1 => format!("{word} · 1 conflict"),
        count => format!("{word} · {count} conflicts"),
    }
}

fn abort_question(operation: Operation) -> String {
    format!("Abort the {}? Everything done since it started is undone.", operation.command())
}

impl RepoView {
    fn set_abort_asked(&mut self, asked: bool, cx: &mut Context<Self>) {
        if let Some(stopped) = self.graph_mut().and_then(|graph| graph.working.stopped.as_mut()) {
            stopped.abort_asked = asked;
            cx.notify();
        }
    }

    fn confirm_abort(&mut self, cx: &mut Context<Self>) {
        self.set_abort_asked(false, cx);
        self.run_on_stopped("Aborting...", abort, cx);
    }

    fn continue_stopped(&mut self, cx: &mut Context<Self>) {
        self.run_on_stopped("Continuing...", continue_operation, cx);
    }

    fn run_on_stopped(
        &mut self,
        label: &'static str,
        action: fn(&RepoLocation, Operation) -> Result<(), CommandError>,
        cx: &mut Context<Self>,
    ) {
        let Some(graph) = self.graph_mut() else {
            return;
        };
        let Some(operation) = graph.working.stopped.as_ref().map(|stopped| stopped.operation) else {
            return;
        };
        graph.branches.clear_error();
        let finish = |this: &mut Self, result: Result<(), String>, cx: &mut Context<Self>| {
            this.finish_action(result, cx);
            this.reload_history(cx);
        };
        self.run_action(label, move |location| action(location, operation), finish, cx);
    }
}
fn operation_menu(
    view: Entity<RepoView>,
    operation: Operation,
    can_continue: bool,
    can_abort: bool,
) -> impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static {
    move |menu, _, _| {
        let (continue_view, abort_view) = (view.clone(), view.clone());
        menu.item(
            PopupMenuItem::new(format!("Continue the {}", operation.command()))
                .disabled(!can_continue)
                .on_click(move |_, _, cx| {
                    continue_view.update(cx, |this, cx| this.continue_stopped(cx));
                }),
        )
        .item(
            PopupMenuItem::new(format!("Abort the {}", operation.command()))
                .disabled(!can_abort)
                .on_click(move |_, _, cx| {
                    abort_view.update(cx, |this, cx| this.set_abort_asked(true, cx));
                }),
        )
    }
}

fn choice_buttons(can_continue: bool, busy: bool, cx: &mut Context<RepoView>) -> [Button; 2] {
    [
        Button::new("operation-abort")
            .label("Abort")
            .disabled(busy)
            .on_click(cx.listener(|this, _, _, cx| this.set_abort_asked(true, cx))),
        Button::new("operation-continue")
            .primary()
            .label("Continue")
            .disabled(!can_continue)
            .on_click(cx.listener(|this, _, _, cx| this.continue_stopped(cx))),
    ]
}

fn abort_confirm_buttons(busy: bool, cx: &mut Context<RepoView>) -> [Button; 2] {
    [
        Button::new("cancel-abort")
            .label("Cancel")
            .on_click(cx.listener(|this, _, _, cx| this.set_abort_asked(false, cx))),
        Button::new("confirm-abort")
            .danger()
            .label("Abort")
            .disabled(busy)
            .on_click(cx.listener(|this, _, _, cx| this.confirm_abort(cx))),
    ]
}

pub fn operation_bar(working: &Working, cx: &mut Context<RepoView>) -> Option<impl IntoElement> {
    let Stopped { operation, abort_asked } = *working.stopped.as_ref()?;
    let conflicts = conflict_count(working);
    let busy = working.busy();
    let can_continue = can_continue(conflicts, busy);
    let (text, buttons) = if abort_asked {
        (abort_question(operation), abort_confirm_buttons(busy, cx))
    } else {
        (status_line(operation, conflicts), choice_buttons(can_continue, busy, cx))
    };
    Some(
        div()
            .id("operation-bar")
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .gap_2()
            .child(Label::new(text))
            .child(div().flex().gap_2().children(buttons))
            .context_menu(operation_menu(cx.entity(), operation, can_continue, !busy)),
    )
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_status_line_names_the_operation_and_counts_the_conflicts() {
        assert_eq!(status_line(Operation::Merge, 2), "Merging · 2 conflicts");
        assert_eq!(status_line(Operation::Rebase, 1), "Rebasing · 1 conflict");
        assert_eq!(status_line(Operation::CherryPick, 0), "Cherry-picking · no conflicts left");
        assert_eq!(status_line(Operation::Revert, 3), "Reverting · 3 conflicts");
    }

    #[test]
    fn continue_waits_for_the_last_conflict_and_for_a_running_action() {
        assert!(can_continue(0, false));
        assert!(!can_continue(1, false));
        assert!(!can_continue(0, true));
    }

    fn asked(operation: Operation) -> Option<Stopped> {
        Some(Stopped { operation, abort_asked: true })
    }

    #[test]
    fn the_abort_question_stays_only_for_the_operation_it_was_asked_about() {
        let still_asked = |before, now| Stopped::updated(before, now).map(|stopped| stopped.abort_asked);
        assert_eq!(still_asked(asked(Operation::Merge), Some(Operation::Merge)), Some(true));
        assert_eq!(still_asked(asked(Operation::Merge), Some(Operation::Rebase)), Some(false));
        assert_eq!(still_asked(asked(Operation::Merge), None), None);
        assert_eq!(still_asked(None, Some(Operation::Merge)), Some(false));
    }

    #[test]
    fn the_abort_question_says_what_is_lost() {
        assert_eq!(
            abort_question(Operation::CherryPick),
            "Abort the cherry-pick? Everything done since it started is undone."
        );
    }
}