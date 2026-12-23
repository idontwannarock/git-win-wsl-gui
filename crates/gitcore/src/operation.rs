use crate::exec::{CommandError, GitOutput, run_command};
use crate::runner::RepoLocation;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    Merge,
    Rebase,
    CherryPick,
    Revert,
}

impl Operation {
    pub fn command(self) -> &'static str {
        match self {
            Self::Merge => "merge",
            Self::Rebase => "rebase",
            Self::CherryPick => "cherry-pick",
            Self::Revert => "revert",
        }
    }
}

fn state_files<const N: usize>(location: &RepoLocation, names: [&str; N]) -> Result<[PathBuf; N], CommandError> {
    let mut args = vec!["rev-parse"];
    args.extend(names.iter().flat_map(|name| ["--git-path", name]));
    let output = location.run_checked(&args)?;
    let paths: Vec<PathBuf> =
        String::from_utf8_lossy(&output).lines().map(|line| location.open_git_path(line)).collect();
    paths.try_into().map_err(|_| CommandError::Failed("git printed an unexpected number of paths".to_owned()))
}

fn sequence_kind(todo: &str) -> Option<Operation> {
    match todo.split_whitespace().next()? {
        "pick" => Some(Operation::CherryPick),
        "revert" => Some(Operation::Revert),
        _ => None,
    }
}

pub fn in_progress(location: &RepoLocation) -> Result<Option<Operation>, CommandError> {
    let [rebase_merge, rebase_apply, git_am, merge, cherry_pick, revert, sequence] = state_files(
        location,
        [
            "rebase-merge",
            "rebase-apply",
            "rebase-apply/applying",
            "MERGE_HEAD",
            "CHERRY_PICK_HEAD",
            "REVERT_HEAD",
            "sequencer/todo",
        ],
    )?;
    Ok(if rebase_merge.exists() || (rebase_apply.exists() && !git_am.exists()) {
        Some(Operation::Rebase)
    } else if merge.exists() {
        Some(Operation::Merge)
    } else if cherry_pick.exists() {
        Some(Operation::CherryPick)
    } else if revert.exists() {
        Some(Operation::Revert)
    } else {
        std::fs::read_to_string(sequence).ok().and_then(|todo| sequence_kind(&todo))
    })
}

pub fn abort(location: &RepoLocation, operation: Operation) -> Result<(), CommandError> {
    location.run(&[operation.command(), "--abort"])?.into_result()
}

fn has_conflicts(location: &RepoLocation) -> Result<bool, CommandError> {
    Ok(!location.run_checked(&["ls-files", "--unmerged"])?.is_empty())
}

pub(crate) fn stopped_on_conflicts(
    location: &RepoLocation,
    operation: Operation,
    output: GitOutput,
) -> Result<bool, CommandError> {
    if !output.success() && has_conflicts(location)? && in_progress(location)? == Some(operation) {
        return Ok(true);
    }
    output.into_result().map(|()| false)
}

pub fn continue_operation(location: &RepoLocation, operation: Operation) -> Result<(), CommandError> {
    let command = location.command_with_env(&[operation.command(), "--continue"], "GIT_EDITOR", "true");
    let output = location.name_distro(run_command(command))?;
    stopped_on_conflicts(location, operation, output).map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::TempRepo;

    const ALL: [Operation; 4] =
        [Operation::Merge, Operation::Rebase, Operation::CherryPick, Operation::Revert];

    fn head(repo: &TempRepo) -> Vec<u8> {
        repo.location.run_checked(&["rev-parse", "HEAD"]).unwrap()
    }

    fn content(repo: &TempRepo) -> String {
        std::fs::read_to_string(repo.dir.path().join("a.txt")).unwrap().replace("\r\n", "\n")
    }

    fn resolve(repo: &TempRepo, text: &str) {
        repo.write("a.txt", text);
        repo.git(&["add", "a.txt"]);
    }

    fn topic_with_two_commits() -> TempRepo {
        let repo = base();
        repo.git(&["switch", "-q", "-c", "topic"]);
        for text in ["first\n", "second\n"] {
            repo.write("a.txt", text);
            repo.commit(text.trim());
        }
        repo.git(&["switch", "-q", "main"]);
        repo.write("a.txt", "main\n");
        repo.commit("main");
        repo
    }

    fn run_allowing_failure(repo: &TempRepo, args: &[&str]) {
        repo.location.run(args).unwrap();
    }

    fn base() -> TempRepo {
        let repo = TempRepo::new();
        repo.write("a.txt", "base\n");
        repo.commit("base");
        repo
    }

    fn conflicting(operation: Operation) -> TempRepo {
        let repo = base();
        match operation {
            Operation::Merge | Operation::Rebase | Operation::CherryPick => {
                repo.git(&["switch", "-q", "-c", "topic"]);
                repo.write("a.txt", "topic\n");
                repo.commit("topic");
                repo.git(&["switch", "-q", "main"]);
                repo.write("a.txt", "main\n");
                repo.commit("main");
            }
            Operation::Revert => {
                repo.write("a.txt", "one\n");
                repo.commit("one");
                repo.write("a.txt", "two\n");
                repo.commit("two");
            }
        }
        match operation {
            Operation::Merge => run_allowing_failure(&repo, &["merge", "topic"]),
            Operation::Rebase => {
                repo.git(&["switch", "-q", "topic"]);
                run_allowing_failure(&repo, &["rebase", "main"]);
            }
            Operation::CherryPick => run_allowing_failure(&repo, &["cherry-pick", "topic"]),
            Operation::Revert => run_allowing_failure(&repo, &["revert", "HEAD~1"]),
        }
        repo
    }

    #[test]
    fn a_quiet_repository_has_no_operation_in_progress() {
        assert_eq!(in_progress(&base().location).unwrap(), None);
    }

    #[test]
    fn each_kind_of_stopped_operation_is_found() {
        for operation in ALL {
            let repo = conflicting(operation);
            assert_eq!(in_progress(&repo.location).unwrap(), Some(operation), "{operation:?}");
        }
    }

    #[test]
    fn abort_ends_each_kind_and_restores_the_files() {
        for (operation, before) in ALL.into_iter().zip(["main\n", "topic\n", "main\n", "two\n"]) {
            let repo = conflicting(operation);

            abort(&repo.location, operation).unwrap();

            assert_eq!(in_progress(&repo.location).unwrap(), None, "{operation:?}");
            assert_eq!(content(&repo), before, "{operation:?}");
            assert!(repo.status().entries.is_empty(), "{operation:?}");
        }
    }

    #[test]
    fn a_sequence_stays_in_progress_after_a_plain_commit_of_the_first_part() {
        let repo = topic_with_two_commits();
        run_allowing_failure(&repo, &["cherry-pick", "topic~1", "topic"]);
        assert_eq!(in_progress(&repo.location).unwrap(), Some(Operation::CherryPick));

        resolve(&repo, "both\n");
        repo.git(&["commit", "-q", "-m", "first by hand"]);

        assert_eq!(in_progress(&repo.location).unwrap(), Some(Operation::CherryPick));
    }

    #[test]
    fn a_sequence_of_reverts_is_a_revert() {
        assert_eq!(sequence_kind("revert 1234 one\nrevert 5678 two\n"), Some(Operation::Revert));
        assert_eq!(sequence_kind(""), None);
    }

    #[test]
    fn a_rebase_that_stops_on_a_failed_command_is_a_rebase() {
        let repo = topic_with_two_commits();
        run_allowing_failure(&repo, &["rebase", "--exec", "false", "HEAD~1"]);
        assert_eq!(in_progress(&repo.location).unwrap(), Some(Operation::Rebase));
    }

    #[test]
    fn a_merge_inside_a_rebase_is_a_rebase() {
        let repo = base();
        repo.git(&["switch", "-q", "-c", "topic"]);
        repo.write("t.txt", "t\n");
        repo.commit("t");
        repo.git(&["switch", "-q", "-c", "side"]);
        repo.write("a.txt", "side\n");
        repo.commit("side");
        repo.git(&["switch", "-q", "topic"]);
        repo.write("a.txt", "top\n");
        repo.commit("top");
        run_allowing_failure(&repo, &["merge", "side"]);
        resolve(&repo, "merged\n");
        repo.git(&["commit", "-q", "-m", "merged"]);
        repo.git(&["switch", "-q", "main"]);
        repo.write("z.txt", "z\n");
        repo.commit("z");
        repo.git(&["switch", "-q", "topic"]);
        run_allowing_failure(&repo, &["rebase", "--rebase-merges", "main"]);
        assert!(repo.dir.path().join(".git/MERGE_HEAD").exists());

        assert_eq!(in_progress(&repo.location).unwrap(), Some(Operation::Rebase));
    }

    #[test]
    fn a_ref_named_like_a_state_file_is_not_an_operation() {
        let repo = base();
        repo.git(&["branch", "MERGE_HEAD"]);
        repo.git(&["update-ref", "REBASE_HEAD", "HEAD"]);
        assert_eq!(in_progress(&repo.location).unwrap(), None);
    }

    #[test]
    fn an_operation_in_a_linked_worktree_shows_only_there() {
        let repo = conflicting(Operation::Merge);
        abort(&repo.location, Operation::Merge).unwrap();
        let folder = tempfile::tempdir().unwrap();
        let tree = folder.path().join("tree");
        repo.git(&["worktree", "add", "-q", "-b", "extra", tree.to_str().unwrap(), "main"]);
        let linked = RepoLocation::parse(tree.to_str().unwrap()).unwrap();
        linked.run(&["merge", "topic"]).unwrap();

        assert_eq!(in_progress(&linked).unwrap(), Some(Operation::Merge));
        assert_eq!(in_progress(&repo.location).unwrap(), None);
    }

    #[test]
    fn continue_of_a_rebase_that_stops_on_the_next_commit_is_not_an_error() {
        let repo = topic_with_two_commits();
        repo.git(&["switch", "-q", "topic"]);
        run_allowing_failure(&repo, &["rebase", "main"]);
        let stopped_at = head(&repo);
        resolve(&repo, "both\n");

        continue_operation(&repo.location, Operation::Rebase).unwrap();

        assert_ne!(head(&repo), stopped_at);
        assert!(has_conflicts(&repo.location).unwrap());
        assert_eq!(in_progress(&repo.location).unwrap(), Some(Operation::Rebase));
    }

    #[test]
    fn continue_finishes_a_merge_after_the_conflict_is_resolved() {
        let repo = conflicting(Operation::Merge);
        repo.write("a.txt", "both\n");
        repo.git(&["add", "a.txt"]);

        continue_operation(&repo.location, Operation::Merge).unwrap();

        assert_eq!(in_progress(&repo.location).unwrap(), None);
        let parents = repo.location.run_checked(&["rev-list", "--parents", "-n", "1", "HEAD"]).unwrap();
        assert_eq!(String::from_utf8_lossy(&parents).split_whitespace().count(), 3);
    }

    #[test]
    fn continue_finishes_a_rebase_a_cherry_pick_and_a_revert() {
        for operation in [Operation::Rebase, Operation::CherryPick, Operation::Revert] {
            let repo = conflicting(operation);
            repo.write("a.txt", "resolved\n");
            repo.git(&["add", "a.txt"]);

            continue_operation(&repo.location, operation).unwrap();

            assert_eq!(in_progress(&repo.location).unwrap(), None, "{operation:?}");
        }
    }

    #[test]
    fn continue_that_git_refuses_reports_the_git_error() {
        let result = continue_operation(&base().location, Operation::Merge);

        assert!(matches!(&result, Err(CommandError::Failed(text)) if text.contains("MERGE_HEAD")), "{result:?}");
    }

    #[test]
    fn a_wsl_repository_reports_aborts_and_continues_a_merge() {
        let Some(scratch) = crate::testutil::WslScratch::create() else {
            return;
        };
        let root = RepoLocation::parse(&scratch.unc()).unwrap();
        root.run_checked(&["init", "-q", "-b", "main", "work"]).unwrap();
        let work = RepoLocation::parse(&format!(r"{}\work", scratch.unc())).unwrap();
        for setting in [["user.name", "Tester"], ["user.email", "t@example.com"]] {
            work.run_checked(&["config", setting[0], setting[1]]).unwrap();
        }
        let write = |text: &str| {
            std::fs::write(std::path::Path::new(&scratch.unc()).join("work").join("a.txt"), text).unwrap();
        };
        let commit = |message: &str| {
            work.run_checked(&["add", "-A"]).unwrap();
            work.run_checked(&["commit", "-q", "-m", message]).unwrap();
        };
        write("base\n");
        commit("base");
        work.run_checked(&["switch", "-q", "-c", "topic"]).unwrap();
        write("topic\n");
        commit("topic");
        work.run_checked(&["switch", "-q", "main"]).unwrap();
        write("main\n");
        commit("main");
        work.run(&["merge", "topic"]).unwrap();

        assert_eq!(in_progress(&work).unwrap(), Some(Operation::Merge));
        abort(&work, Operation::Merge).unwrap();
        assert_eq!(in_progress(&work).unwrap(), None);

        work.run(&["merge", "topic"]).unwrap();
        write("both\n");
        work.run_checked(&["add", "-A"]).unwrap();
        continue_operation(&work, Operation::Merge).unwrap();
        assert_eq!(in_progress(&work).unwrap(), None);
        assert!(work.run(&["rev-parse", "--verify", "--quiet", "HEAD^2"]).unwrap().success());
    }
}