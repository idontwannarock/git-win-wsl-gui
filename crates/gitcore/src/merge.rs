use crate::branch::StartPoint;
use crate::exec::CommandError;
use crate::operation::{Operation, stopped_on_conflicts};
use crate::runner::RepoLocation;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MergeOutcome {
    Merged,
    UpToDate,
    Stopped,
}

fn head(location: &RepoLocation) -> Result<Vec<u8>, CommandError> {
    location.run_checked(&["rev-parse", "HEAD"])
}

fn name_for_the_message(location: &RepoLocation, source: &StartPoint) -> Result<String, CommandError> {
    let full = source.revision();
    let (StartPoint::Local(short) | StartPoint::Remote(short)) = source else {
        return Ok(full);
    };
    let found = location.run(&["rev-parse", "--symbolic-full-name", short])?;
    let is_unique = found.success() && String::from_utf8_lossy(&found.stdout).trim() == full;
    Ok(if is_unique { short.clone() } else { full })
}

fn require_current_branch(location: &RepoLocation, branch: &str) -> Result<(), CommandError> {
    let current = location.run(&["symbolic-ref", "--quiet", "HEAD"])?;
    if String::from_utf8_lossy(&current.stdout).trim() == format!("refs/heads/{branch}") {
        return Ok(());
    }
    Err(CommandError::Failed(format!("{branch} is no longer the current branch. Nothing was merged.")))
}

pub fn merge(
    location: &RepoLocation,
    source: &StartPoint,
    into: &str,
    always_commit: bool,
) -> Result<MergeOutcome, CommandError> {
    require_current_branch(location, into)?;
    let name = name_for_the_message(location, source)?;
    let before = head(location)?;
    let mut args = vec!["merge", "--no-edit", "--commit", "--no-squash"];
    args.extend(always_commit.then_some("--no-ff"));
    args.push(&name);
    if stopped_on_conflicts(location, Operation::Merge, location.run(&args)?)? {
        return Ok(MergeOutcome::Stopped);
    }
    Ok(if head(location)? == before { MergeOutcome::UpToDate } else { MergeOutcome::Merged })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::operation::in_progress;
    use crate::testutil::TempRepo;

    fn with_topic() -> TempRepo {
        let repo = TempRepo::new();
        repo.write("a.txt", "base\n");
        repo.commit("base");
        repo.git(&["switch", "-q", "-c", "topic"]);
        repo.write("b.txt", "topic\n");
        repo.commit("topic");
        repo.git(&["switch", "-q", "main"]);
        repo
    }

    fn topic() -> StartPoint {
        StartPoint::Local("topic".to_owned())
    }

    fn text(repo: &TempRepo, args: &[&str]) -> String {
        String::from_utf8_lossy(&repo.location.run_checked(args).unwrap()).trim().to_owned()
    }

    fn parent_count(repo: &TempRepo) -> usize {
        text(repo, &["log", "-1", "--format=%P"]).split_whitespace().count()
    }

    #[test]
    fn a_merge_of_a_branch_that_is_ahead_moves_the_current_branch() {
        let repo = with_topic();

        assert_eq!(merge(&repo.location, &topic(), "main", false).unwrap(), MergeOutcome::Merged);

        assert_eq!(text(&repo, &["rev-parse", "main"]), text(&repo, &["rev-parse", "topic"]));
    }

    #[test]
    fn always_commit_makes_a_merge_commit_with_the_short_branch_name() {
        let repo = with_topic();

        assert_eq!(merge(&repo.location, &topic(), "main", true).unwrap(), MergeOutcome::Merged);

        assert_eq!(parent_count(&repo), 2);
        assert_eq!(text(&repo, &["log", "-1", "--format=%s"]), "Merge branch 'topic'");
    }

    #[test]
    fn a_remote_branch_can_be_merged() {
        let repo = with_topic();
        repo.git(&["update-ref", "refs/remotes/origin/far", "topic"]);

        merge(&repo.location, &StartPoint::Remote("origin/far".to_owned()), "main", true).unwrap();

        assert_eq!(text(&repo, &["log", "-1", "--format=%s"]), "Merge remote-tracking branch 'origin/far'");
    }

    #[test]
    fn a_tag_with_the_same_name_is_not_merged_in_place_of_the_branch() {
        let repo = with_topic();
        repo.git(&["tag", "topic", "main"]);

        assert_eq!(merge(&repo.location, &topic(), "main", false).unwrap(), MergeOutcome::Merged);

        assert_eq!(text(&repo, &["rev-parse", "main"]), text(&repo, &["rev-parse", "refs/heads/topic"]));
    }

    #[test]
    fn a_second_merge_of_the_same_branch_changes_nothing() {
        let repo = with_topic();
        merge(&repo.location, &topic(), "main", true).unwrap();

        assert_eq!(merge(&repo.location, &topic(), "main", true).unwrap(), MergeOutcome::UpToDate);
    }

    #[test]
    fn a_conflict_stops_the_merge_and_is_not_an_error() {
        let repo = with_topic();
        repo.write("b.txt", "main\n");
        repo.commit("main");

        assert_eq!(merge(&repo.location, &topic(), "main", false).unwrap(), MergeOutcome::Stopped);

        assert_eq!(in_progress(&repo.location).unwrap(), Some(Operation::Merge));
    }

    #[test]
    fn a_merge_that_would_overwrite_a_file_reports_the_git_error_and_changes_nothing() {
        let repo = with_topic();
        repo.write("b.txt", "mine\n");
        let before = text(&repo, &["rev-parse", "HEAD"]);

        let result = merge(&repo.location, &topic(), "main", false);

        assert!(matches!(&result, Err(CommandError::Failed(text)) if text.contains("b.txt")), "{result:?}");
        assert_eq!(text(&repo, &["rev-parse", "HEAD"]), before);
        assert_eq!(std::fs::read_to_string(repo.dir.path().join("b.txt")).unwrap(), "mine\n");
    }

    #[test]
    fn diverged_branches_get_a_merge_commit_without_the_box_whatever_the_branch_options_say() {
        let repo = with_topic();
        repo.write("c.txt", "main\n");
        repo.commit("main");
        repo.git(&["config", "branch.main.mergeOptions", "--no-commit"]);

        assert_eq!(merge(&repo.location, &topic(), "main", false).unwrap(), MergeOutcome::Merged);

        assert_eq!(parent_count(&repo), 2);
    }

    #[test]
    fn nothing_is_merged_when_the_current_branch_is_another_one() {
        let repo = with_topic();
        repo.git(&["switch", "-q", "-c", "other"]);
        let before = text(&repo, &["rev-parse", "HEAD"]);

        let result = merge(&repo.location, &topic(), "main", false);

        assert!(matches!(&result, Err(CommandError::Failed(text)) if text.contains("main")), "{result:?}");
        assert_eq!(text(&repo, &["rev-parse", "HEAD"]), before);
    }

    #[test]
    fn a_merge_refused_because_of_older_conflicts_is_an_error() {
        let repo = with_topic();
        repo.write("a.txt", "stashed\n");
        repo.git(&["stash", "-q"]);
        repo.write("a.txt", "main\n");
        repo.commit("main");
        assert!(!repo.location.run(&["stash", "pop"]).unwrap().success());

        let result = merge(&repo.location, &topic(), "main", false);

        assert!(matches!(result, Err(CommandError::Failed(_))), "{result:?}");
        assert_eq!(in_progress(&repo.location).unwrap(), None);
    }

    #[test]
    fn a_merge_stopped_by_a_hook_reports_the_message_of_the_hook() {
        let repo = with_topic();
        let hooks = repo.dir.path().join("hooks");
        std::fs::create_dir_all(&hooks).unwrap();
        std::fs::write(hooks.join("pre-merge-commit"), "#!/bin/sh\necho refused by hook >&2\nexit 1\n").unwrap();
        repo.git(&["config", "core.hooksPath", hooks.to_str().unwrap()]);

        let result = merge(&repo.location, &topic(), "main", true);

        assert!(matches!(&result, Err(CommandError::Failed(text)) if text.contains("refused by hook")), "{result:?}");
        assert_eq!(in_progress(&repo.location).unwrap(), Some(Operation::Merge));
    }
}
