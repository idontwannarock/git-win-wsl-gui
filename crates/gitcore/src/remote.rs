use crate::exec::{Cancel, CommandError};
use crate::runner::{RepoLocation, Runner};
use std::process::Command;

const NO_PROMPT: &str = "GIT_TERMINAL_PROMPT";

fn network_command(location: &RepoLocation, args: &[&str]) -> Command {
    let mut command = location.command(args);
    command.env(NO_PROMPT, "0");
    if matches!(location.runner, Runner::Wsl { .. }) {
        let shared = match std::env::var("WSLENV") {
            Ok(existing) if !existing.is_empty() => format!("{existing}:{NO_PROMPT}"),
            _ => NO_PROMPT.to_owned(),
        };
        command.env("WSLENV", shared);
    }
    command
}

fn run_network(location: &RepoLocation, args: &[&str], cancel: &Cancel) -> Result<(), CommandError> {
    let output = location.run_cancellable(network_command(location, args), cancel)?;
    if cancel.killed_the_command() {
        Err(CommandError::Cancelled)
    } else if output.success() {
        Ok(())
    } else {
        Err(CommandError::Failed(error_text(&output.stderr)))
    }
}

fn error_text(stderr: &[u8]) -> String {
    let text = String::from_utf8_lossy(stderr);
    let cause: Vec<&str> = text.lines().filter(|line| !line.starts_with("hint:")).collect();
    let cause = cause.join("\n");
    if cause.trim().is_empty() { text.trim().to_owned() } else { cause.trim().to_owned() }
}

pub fn fetch(location: &RepoLocation, cancel: &Cancel) -> Result<(), CommandError> {
    run_network(location, &["fetch", "--all", "--prune"], cancel)
}

pub fn pull(location: &RepoLocation, cancel: &Cancel) -> Result<(), CommandError> {
    run_network(location, &["pull", "--ff-only"], cancel)
}

#[derive(Debug, PartialEq, Eq)]
pub enum PushPlan {
    Upstream,
    To(String),
    Choose(Vec<String>),
}

const PREFERRED_REMOTE: &str = "origin";

fn order_remotes(listed: &str) -> Vec<String> {
    let mut remotes: Vec<String> = listed
        .lines()
        .map(str::trim)
        .filter(|remote| !remote.is_empty())
        .map(str::to_owned)
        .collect();
    remotes.sort_by_key(|remote| (remote != PREFERRED_REMOTE, remote.clone()));
    remotes
}

pub fn plan_push(location: &RepoLocation) -> Result<PushPlan, CommandError> {
    let upstream = location.run(&["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{u}"])?;
    if upstream.success() {
        return Ok(PushPlan::Upstream);
    }
    let listed = location.run_checked(&["remote"])?;
    let mut remotes = order_remotes(&String::from_utf8_lossy(&listed));
    match remotes.len() {
        0 => Err(CommandError::Failed(
            "This repository has no remote. Add one in a terminal with: git remote add <name> <url>".to_owned(),
        )),
        1 => Ok(PushPlan::To(remotes.remove(0))),
        _ => Ok(PushPlan::Choose(remotes)),
    }
}

pub fn push_upstream(location: &RepoLocation, cancel: &Cancel) -> Result<(), CommandError> {
    run_network(location, &["push"], cancel)
}

pub fn push_to(location: &RepoLocation, remote: &str, cancel: &Cancel) -> Result<(), CommandError> {
    run_network(location, &["push", "--set-upstream", remote, "HEAD"], cancel)
}

pub fn delete_remote_branch(location: &RepoLocation, remote_branch: &str) -> Result<(), CommandError> {
    let listed = location.run_checked(&["remote"])?;
    let listed = String::from_utf8_lossy(&listed);
    let (remote, branch) = listed
        .lines()
        .filter_map(|remote| {
            let branch = remote_branch.strip_prefix(remote)?.strip_prefix('/')?;
            Some((remote, branch))
        })
        .max_by_key(|(remote, _)| remote.len())
        .ok_or_else(|| CommandError::Failed(format!("no remote matches {remote_branch}")))?;
    run_network(location, &["push", remote, "--delete", &format!("refs/heads/{branch}")], &Cancel::default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::TempRepo;

    struct Pair {
        _bare: tempfile::TempDir,
        bare_path: String,
        mine: TempRepo,
        other: TempRepo,
    }

    fn pair() -> Pair {
        let bare = tempfile::tempdir().unwrap();
        let bare_path = bare.path().to_str().unwrap().to_owned();
        RepoLocation::parse(&bare_path)
            .unwrap()
            .run_checked(&["init", "--bare", "-q", "-b", "main"])
            .unwrap();
        let mine = TempRepo::new();
        mine.write("a.txt", "one");
        mine.commit("one");
        mine.git(&["remote", "add", "origin", &bare_path]);
        mine.git(&["push", "-q", "-u", "origin", "main"]);
        let other = TempRepo::new();
        other.git(&["remote", "add", "origin", &bare_path]);
        other.git(&["pull", "-q", "origin", "main"]);
        other.git(&["branch", "--set-upstream-to", "origin/main"]);
        Pair { _bare: bare, bare_path, mine, other }
    }

    fn rev(repo: &TempRepo, name: &str) -> String {
        let out = repo.location.run_checked(&["rev-parse", name]).unwrap();
        String::from_utf8_lossy(&out).trim().to_owned()
    }

    fn remote_branches(repo: &TempRepo) -> String {
        let out = repo.location.run_checked(&["branch", "-r"]).unwrap();
        String::from_utf8_lossy(&out).into_owned()
    }

    #[test]
    fn fetch_brings_a_new_remote_commit_and_leaves_the_files() {
        let pair = pair();
        pair.other.write("b.txt", "two");
        pair.other.commit("two");
        pair.other.git(&["push", "-q"]);

        fetch(&pair.mine.location, &Cancel::default()).unwrap();

        assert_eq!(rev(&pair.mine, "origin/main"), rev(&pair.other, "HEAD"));
        assert_ne!(rev(&pair.mine, "main"), rev(&pair.other, "HEAD"));
        assert!(!pair.mine.dir.path().join("b.txt").exists());
    }

    #[test]
    fn fetch_removes_a_branch_deleted_on_the_remote() {
        let pair = pair();
        pair.other.git(&["push", "-q", "origin", "main:topic"]);
        fetch(&pair.mine.location, &Cancel::default()).unwrap();
        assert!(remote_branches(&pair.mine).contains("origin/topic"));

        pair.other.git(&["push", "-q", "origin", "--delete", "topic"]);
        fetch(&pair.mine.location, &Cancel::default()).unwrap();

        assert!(!remote_branches(&pair.mine).contains("origin/topic"));
    }

    #[test]
    fn fetch_from_a_missing_remote_reports_the_git_error() {
        let pair = pair();
        let missing = pair.mine.dir.path().join("nowhere");
        pair.mine.git(&["remote", "set-url", "origin", missing.to_str().unwrap()]);

        let error = fetch(&pair.mine.location, &Cancel::default()).unwrap_err();

        assert!(matches!(&error, CommandError::Failed(text) if !text.is_empty()), "{error:?}");
    }

    #[test]
    fn fetch_in_a_repository_with_no_remote_succeeds() {
        let repo = TempRepo::new();
        assert!(fetch(&repo.location, &Cancel::default()).is_ok());
    }

    #[test]
    fn a_remote_command_never_asks_at_a_terminal() {
        let windows = RepoLocation::parse(r"C:\dev\repo").unwrap();
        let command = network_command(&windows, &["fetch"]);
        let value = command
            .get_envs()
            .find(|(name, _)| *name == "GIT_TERMINAL_PROMPT")
            .and_then(|(_, value)| value);
        assert_eq!(value, Some(std::ffi::OsStr::new("0")));
    }

    #[test]
    fn a_wsl_command_passes_the_no_prompt_variable_through_wsl() {
        let wsl = RepoLocation::parse(r"\\wsl$\Ubuntu\home\me\repo").unwrap();
        let command = network_command(&wsl, &["fetch"]);
        let wslenv = command
            .get_envs()
            .find(|(name, _)| *name == "WSLENV")
            .and_then(|(_, value)| value)
            .map(|value| value.to_string_lossy().into_owned())
            .unwrap_or_default();
        assert!(wslenv.split(':').any(|name| name == "GIT_TERMINAL_PROMPT"), "{wslenv}");
    }

    fn remote_rev(pair: &Pair, name: &str) -> String {
        let bare = RepoLocation::parse(&pair.bare_path).unwrap();
        let out = bare.run_checked(&["rev-parse", name]).unwrap();
        String::from_utf8_lossy(&out).trim().to_owned()
    }

    fn other_pushes_a_commit(pair: &Pair) {
        pair.other.write("b.txt", "two");
        pair.other.commit("two");
        pair.other.git(&["push", "-q"]);
    }

    fn push_planned(location: &RepoLocation) -> Result<(), CommandError> {
        match plan_push(location)? {
            PushPlan::Upstream => push_upstream(location, &Cancel::default()),
            PushPlan::To(remote) => push_to(location, &remote, &Cancel::default()),
            PushPlan::Choose(remotes) => panic!("the test repository has several remotes: {remotes:?}"),
        }
    }

    fn failed_with_text(result: Result<(), CommandError>) -> bool {
        matches!(&result, Err(CommandError::Failed(text)) if !text.is_empty())
    }

    #[test]
    fn pull_fast_forwards_the_branch_and_the_files() {
        let pair = pair();
        other_pushes_a_commit(&pair);

        pull(&pair.mine.location, &Cancel::default()).unwrap();

        assert_eq!(rev(&pair.mine, "main"), rev(&pair.other, "HEAD"));
        assert_eq!(std::fs::read_to_string(pair.mine.dir.path().join("b.txt")).unwrap(), "two");
    }

    #[test]
    fn pull_on_diverged_branches_reports_the_git_error_and_changes_nothing() {
        let pair = pair();
        other_pushes_a_commit(&pair);
        pair.mine.write("c.txt", "local");
        pair.mine.commit("local");
        let before = rev(&pair.mine, "HEAD");

        let result = pull(&pair.mine.location, &Cancel::default());

        let Err(CommandError::Failed(text)) = result else {
            panic!("pull should fail");
        };
        assert!(text.contains("fast-forward"), "{text}");
        assert!(!text.contains("hint:"), "{text}");
        assert_eq!(rev(&pair.mine, "HEAD"), before);
        assert!(!pair.mine.dir.path().join("b.txt").exists());
    }

    #[test]
    fn an_error_keeps_the_cause_and_drops_the_hints() {
        let stderr = b"hint: one\nhint:\nhint: two\nfatal: the cause\n";
        assert_eq!(error_text(stderr), "fatal: the cause");
        assert_eq!(error_text(b"hint: only a hint\n"), "hint: only a hint");
    }

    #[test]
    fn pull_when_up_to_date_succeeds() {
        let pair = pair();
        assert!(pull(&pair.mine.location, &Cancel::default()).is_ok());
    }

    #[test]
    fn pull_on_a_branch_with_no_upstream_reports_the_git_error() {
        let pair = pair();
        pair.mine.git(&["switch", "-q", "-c", "solo"]);
        assert!(failed_with_text(pull(&pair.mine.location, &Cancel::default())));
    }

    #[test]
    fn push_sends_the_commit_to_the_upstream() {
        let pair = pair();
        pair.mine.write("b.txt", "two");
        pair.mine.commit("two");

        push_planned(&pair.mine.location).unwrap();

        assert_eq!(remote_rev(&pair, "main"), rev(&pair.mine, "HEAD"));
    }

    #[test]
    fn push_of_a_branch_with_no_upstream_creates_it_and_sets_the_upstream() {
        let pair = pair();
        pair.mine.git(&["switch", "-q", "-c", "feature"]);
        pair.mine.write("b.txt", "two");
        pair.mine.commit("two");

        push_planned(&pair.mine.location).unwrap();

        assert_eq!(remote_rev(&pair, "feature"), rev(&pair.mine, "HEAD"));
        assert_eq!(rev(&pair.mine, "feature@{u}"), rev(&pair.mine, "origin/feature"));
    }

    #[test]
    fn a_refused_push_reports_the_git_error_and_leaves_the_remote() {
        let pair = pair();
        other_pushes_a_commit(&pair);
        pair.mine.write("c.txt", "local");
        pair.mine.commit("local");

        let result = push_planned(&pair.mine.location);

        assert!(failed_with_text(result));
        assert_eq!(remote_rev(&pair, "main"), rev(&pair.other, "HEAD"));
    }

    #[test]
    fn a_wsl_repository_pushes_fetches_and_pulls() {
        let Some(scratch) = crate::testutil::WslScratch::create() else {
            return;
        };
        let root = RepoLocation::parse(&scratch.unc()).unwrap();
        root.run_checked(&["init", "--bare", "-q", "-b", "main", "remote.git"]).unwrap();
        root.run_checked(&["clone", "-q", "remote.git", "work"]).unwrap();
        root.run_checked(&["clone", "-q", "remote.git", "peer"]).unwrap();
        let work = RepoLocation::parse(&format!(r"{}\work", scratch.unc())).unwrap();
        let peer = RepoLocation::parse(&format!(r"{}\peer", scratch.unc())).unwrap();
        for repo in [&work, &peer] {
            repo.run_checked(&["config", "user.name", "Tester"]).unwrap();
            repo.run_checked(&["config", "user.email", "t@example.com"]).unwrap();
        }
        let write = |name: &str, repo: &str| {
            std::fs::write(std::path::Path::new(&scratch.unc()).join(repo).join(name), "x\n").unwrap();
        };
        write("a.txt", "work");
        work.run_checked(&["add", "-A"]).unwrap();
        work.run_checked(&["commit", "-q", "-m", "one"]).unwrap();

        push_planned(&work).unwrap();
        peer.run_checked(&["pull", "-q", "origin", "main"]).unwrap();
        peer.run_checked(&["branch", "--set-upstream-to", "origin/main"]).unwrap();
        write("b.txt", "peer");
        peer.run_checked(&["add", "-A"]).unwrap();
        peer.run_checked(&["commit", "-q", "-m", "two"]).unwrap();
        push_planned(&peer).unwrap();
        fetch(&work, &Cancel::default()).unwrap();
        pull(&work, &Cancel::default()).unwrap();

        let head = |repo: &RepoLocation| repo.run_checked(&["rev-parse", "HEAD"]).unwrap();
        assert_eq!(head(&work), head(&peer));
    }

    #[test]
    fn push_in_a_repository_with_no_origin_reports_the_git_error() {
        let repo = TempRepo::new();
        repo.write("a.txt", "one");
        repo.commit("one");
        assert!(failed_with_text(push_planned(&repo.location)));
    }

    fn stall_the_remote(repo: &TempRepo) {
        repo.git(&["config", "protocol.ext.allow", "always"]);
        repo.git(&["remote", "set-url", "origin", "ext::sleep 60"]);
    }

    fn cancel_after(cancel: &Cancel, delay: std::time::Duration) -> std::thread::JoinHandle<()> {
        let cancel = cancel.clone();
        std::thread::spawn(move || {
            std::thread::sleep(delay);
            cancel.cancel();
        })
    }

    #[test]
    fn cancel_stops_a_fetch_that_waits_for_the_remote() {
        let pair = pair();
        stall_the_remote(&pair.mine);
        let cancel = Cancel::default();
        let canceller = cancel_after(&cancel, std::time::Duration::from_millis(700));
        let started = std::time::Instant::now();

        let result = fetch(&pair.mine.location, &cancel);

        canceller.join().unwrap();
        assert!(matches!(result, Err(CommandError::Cancelled)), "{result:?}");
        assert!(started.elapsed() < std::time::Duration::from_secs(20), "{:?}", started.elapsed());
    }

    #[test]
    fn cancel_stops_a_push_and_a_pull_too() {
        let pair = pair();
        stall_the_remote(&pair.mine);
        pair.mine.write("b.txt", "two");
        pair.mine.commit("two");
        for run in [push_upstream, pull] {
            let cancel = Cancel::default();
            let canceller = cancel_after(&cancel, std::time::Duration::from_millis(700));

            let started = std::time::Instant::now();
            let result = run(&pair.mine.location, &cancel);

            canceller.join().unwrap();
            assert!(matches!(result, Err(CommandError::Cancelled)), "{result:?}");
            assert!(started.elapsed() < std::time::Duration::from_secs(20), "{:?}", started.elapsed());
        }
    }

    #[test]
    fn cancel_stops_a_fetch_in_a_wsl_repository() {
        let Some(scratch) = crate::testutil::WslScratch::create() else {
            return;
        };
        let root = RepoLocation::parse(&scratch.unc()).unwrap();
        root.run_checked(&["init", "-q", "work"]).unwrap();
        let work = RepoLocation::parse(&format!(r"{}\work", scratch.unc())).unwrap();
        work.run_checked(&["config", "protocol.ext.allow", "always"]).unwrap();
        work.run_checked(&["remote", "add", "origin", "ext::sleep 60"]).unwrap();
        let cancel = Cancel::default();
        let canceller = cancel_after(&cancel, std::time::Duration::from_millis(2500));

        let started = std::time::Instant::now();
        let result = fetch(&work, &cancel);

        canceller.join().unwrap();
        assert!(matches!(result, Err(CommandError::Cancelled)), "{result:?}");
        assert!(started.elapsed() < std::time::Duration::from_secs(30), "{:?}", started.elapsed());
    }
    #[test]
    fn a_branch_with_an_upstream_pushes_to_it() {
        let pair = pair();
        assert_eq!(plan_push(&pair.mine.location).unwrap(), PushPlan::Upstream);
    }

    #[test]
    fn a_branch_without_an_upstream_and_one_remote_pushes_to_that_remote() {
        let pair = pair();
        pair.mine.git(&["remote", "rename", "origin", "backup"]);
        pair.mine.git(&["switch", "-q", "-c", "feature"]);

        assert_eq!(plan_push(&pair.mine.location).unwrap(), PushPlan::To("backup".to_owned()));
    }

    #[test]
    fn a_branch_without_an_upstream_and_two_remotes_asks_with_origin_first() {
        let pair = pair();
        pair.mine.git(&["remote", "add", "alpha", &pair.bare_path]);
        pair.mine.git(&["switch", "-q", "-c", "feature"]);

        assert_eq!(
            plan_push(&pair.mine.location).unwrap(),
            PushPlan::Choose(vec!["origin".to_owned(), "alpha".to_owned()])
        );
    }

    #[test]
    fn the_other_remotes_are_sorted_by_name_after_origin() {
        assert_eq!(order_remotes("zeta\r\nbeta\n\norigin \n"), vec!["origin", "beta", "zeta"]);
    }

    #[test]
    fn a_repository_without_a_remote_says_so() {
        let repo = TempRepo::new();
        repo.write("a.txt", "one");
        repo.commit("one");

        let result = plan_push(&repo.location);

        assert!(matches!(&result, Err(CommandError::Failed(text)) if text.contains("no remote")), "{result:?}");
    }

    #[test]
    fn pushing_to_a_chosen_remote_creates_the_branch_and_sets_the_upstream() {
        let pair = pair();
        pair.mine.git(&["remote", "add", "alpha", &pair.bare_path]);
        pair.mine.git(&["switch", "-q", "-c", "feature"]);
        pair.mine.write("b.txt", "two");
        pair.mine.commit("two");

        push_to(&pair.mine.location, "alpha", &Cancel::default()).unwrap();

        assert_eq!(remote_rev(&pair, "feature"), rev(&pair.mine, "HEAD"));
        assert_eq!(rev(&pair.mine, "feature@{u}"), rev(&pair.mine, "alpha/feature"));
    }

    fn remote_has_branch(pair: &Pair, name: &str) -> bool {
        let bare = RepoLocation::parse(&pair.bare_path).unwrap();
        let full = format!("refs/heads/{name}");
        bare.run(&["rev-parse", "--verify", "--quiet", &full]).unwrap().success()
    }

    #[test]
    fn delete_remote_branch_removes_it_from_the_remote_and_from_the_list() {
        let pair = pair();
        pair.mine.git(&["push", "-q", "origin", "main:topic"]);
        assert!(remote_has_branch(&pair, "topic"));
        assert!(remote_branches(&pair.mine).contains("origin/topic"));

        delete_remote_branch(&pair.mine.location, "origin/topic").unwrap();

        assert!(!remote_has_branch(&pair, "topic"));
        assert!(!remote_branches(&pair.mine).contains("origin/topic"));
        assert!(remote_has_branch(&pair, "main"));
    }

    #[test]
    fn delete_remote_branch_keeps_the_slash_of_the_branch_name() {
        let pair = pair();
        pair.mine.git(&["push", "-q", "origin", "main:feature/x"]);

        delete_remote_branch(&pair.mine.location, "origin/feature/x").unwrap();

        assert!(!remote_has_branch(&pair, "feature/x"));
    }

    #[test]
    fn delete_remote_branch_works_for_a_name_that_looks_like_an_option() {
        let pair = pair();
        let bare = RepoLocation::parse(&pair.bare_path).unwrap();
        bare.run_checked(&["update-ref", "refs/heads/-x", "refs/heads/main"]).unwrap();
        fetch(&pair.mine.location, &Cancel::default()).unwrap();
        assert!(remote_branches(&pair.mine).contains("origin/-x"));

        delete_remote_branch(&pair.mine.location, "origin/-x").unwrap();

        assert!(!remote_has_branch(&pair, "-x"));
        assert!(remote_has_branch(&pair, "main"));
    }

    #[test]
    fn delete_remote_branch_does_not_touch_a_tag_with_the_same_name() {
        let pair = pair();
        pair.mine.git(&["push", "-q", "origin", "main:topic"]);
        pair.mine.git(&["tag", "topic"]);
        pair.mine.git(&["push", "-q", "origin", "refs/tags/topic"]);

        delete_remote_branch(&pair.mine.location, "origin/topic").unwrap();

        assert!(!remote_has_branch(&pair, "topic"));
        let bare = RepoLocation::parse(&pair.bare_path).unwrap();
        assert!(bare.run(&["rev-parse", "--verify", "--quiet", "refs/tags/topic"]).unwrap().success());
    }

    #[test]
    fn delete_remote_branch_finds_a_remote_whose_name_has_a_slash() {
        let pair = pair();
        pair.mine.git(&["remote", "add", "my/remote", &pair.bare_path]);
        pair.mine.git(&["push", "-q", "my/remote", "main:topic"]);
        assert!(remote_branches(&pair.mine).contains("my/remote/topic"));

        delete_remote_branch(&pair.mine.location, "my/remote/topic").unwrap();

        assert!(!remote_has_branch(&pair, "topic"));
    }

    #[test]
    fn delete_remote_branch_of_a_branch_that_is_gone_clears_the_stale_entry() {
        let pair = pair();
        pair.mine.git(&["push", "-q", "origin", "main:topic"]);
        let bare = RepoLocation::parse(&pair.bare_path).unwrap();
        bare.run_checked(&["branch", "-D", "topic"]).unwrap();
        assert!(remote_branches(&pair.mine).contains("origin/topic"));

        delete_remote_branch(&pair.mine.location, "origin/topic").unwrap();

        assert!(!remote_branches(&pair.mine).contains("origin/topic"));
        assert!(remote_has_branch(&pair, "main"));
    }

    #[test]
    fn delete_remote_branch_of_a_gone_branch_leaves_a_tag_with_the_same_name() {
        let pair = pair();
        pair.mine.git(&["push", "-q", "origin", "main:topic"]);
        pair.mine.git(&["tag", "topic"]);
        pair.mine.git(&["push", "-q", "origin", "refs/tags/topic"]);
        let bare = RepoLocation::parse(&pair.bare_path).unwrap();
        bare.run_checked(&["branch", "-D", "topic"]).unwrap();

        delete_remote_branch(&pair.mine.location, "origin/topic").unwrap();

        assert!(bare.run(&["rev-parse", "--verify", "--quiet", "refs/tags/topic"]).unwrap().success());
    }

    #[test]
    fn delete_remote_branch_on_a_remote_that_cannot_be_reached_reports_the_git_error() {
        let pair = pair();
        pair.mine.git(&["push", "-q", "origin", "main:topic"]);
        let missing = pair.mine.dir.path().join("nowhere");
        pair.mine.git(&["remote", "set-url", "origin", missing.to_str().unwrap()]);

        let result = delete_remote_branch(&pair.mine.location, "origin/topic");

        assert!(failed_with_text(result));
        assert!(remote_branches(&pair.mine).contains("origin/topic"));
    }

    #[test]
    fn delete_remote_branch_with_no_matching_remote_runs_no_push() {
        let pair = pair();
        pair.mine.git(&["push", "-q", "origin", "main:topic"]);

        let result = delete_remote_branch(&pair.mine.location, "nowhere/topic");

        assert!(matches!(&result, Err(CommandError::Failed(text)) if text.contains("nowhere/topic")));
        assert!(remote_has_branch(&pair, "topic"));
    }
}
