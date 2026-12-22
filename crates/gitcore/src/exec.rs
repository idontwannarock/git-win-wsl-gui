use crate::runner::{RepoLocation, Runner};
use crate::trace;
use std::ffi::OsStr;
use std::fmt;
use std::io::{self, Read, Write};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const CANCEL_POLL: Duration = Duration::from_millis(25);
const NOT_REQUESTED: u8 = 0;
const REQUESTED: u8 = 1;
const KILLED: u8 = 2;

#[derive(Clone, Default)]
pub struct Cancel(Arc<AtomicU8>);

impl Cancel {
    pub fn cancel(&self) {
        let _ = self.0.compare_exchange(NOT_REQUESTED, REQUESTED, Ordering::SeqCst, Ordering::SeqCst);
    }

    pub fn is_requested(&self) -> bool {
        self.0.load(Ordering::SeqCst) != NOT_REQUESTED
    }

    fn mark_killed(&self) {
        self.0.store(KILLED, Ordering::SeqCst);
    }

    pub fn killed_the_command(&self) -> bool {
        self.0.load(Ordering::SeqCst) == KILLED
    }
}

#[derive(Debug)]
pub struct GitOutput {
    pub code: Option<i32>,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

impl GitOutput {
    pub fn success(&self) -> bool {
        self.code == Some(0)
    }

    pub(crate) fn into_result(self) -> Result<(), CommandError> {
        if self.success() {
            return Ok(());
        }
        let text = format!("{}{}", String::from_utf8_lossy(&self.stdout), String::from_utf8_lossy(&self.stderr));
        Err(CommandError::Failed(text.trim().to_owned()))
    }
}

#[derive(Debug)]
pub enum RunError {
    Spawn { program: String, distro: Option<String>, source: io::Error },
}

impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Spawn { program, distro: None, source } => write!(f, "cannot start {program}: {source}"),
            Self::Spawn { program, distro: Some(distro), source } => {
                write!(f, "cannot start {program} (for the WSL distro \"{distro}\"): {source}")
            }
        }
    }
}

impl std::error::Error for RunError {}

#[derive(Debug)]
pub enum CommandError {
    Run(RunError),
    Failed(String),
    Cancelled,
}

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Run(error) => write!(f, "{error}"),
            Self::Failed(message) => write!(f, "{message}"),
            Self::Cancelled => write!(f, "Cancelled"),
        }
    }
}

impl std::error::Error for CommandError {}

impl From<RunError> for CommandError {
    fn from(error: RunError) -> Self {
        Self::Run(error)
    }
}

const GIT_FLAVOR_FOLDERS: [&str; 3] = ["ucrt64", "mingw64", "clangarm64"];

fn find_git(path_dirs: &[PathBuf]) -> PathBuf {
    for dir in path_dirs {
        let candidate = dir.join("git.exe");
        if !candidate.is_file() {
            continue;
        }
        let real = (dir.file_name() == Some(OsStr::new("cmd")))
            .then(|| dir.parent())
            .flatten()
            .and_then(|root| {
                GIT_FLAVOR_FOLDERS
                    .iter()
                    .map(|flavor| root.join(flavor).join("bin").join("git.exe"))
                    .find(|real| real.is_file())
            });
        return real.unwrap_or(candidate);
    }
    PathBuf::from("git.exe")
}

fn windows_git() -> &'static Path {
    static GIT: OnceLock<PathBuf> = OnceLock::new();
    GIT.get_or_init(|| {
        let dirs: Vec<PathBuf> = std::env::var_os("PATH")
            .map(|path| std::env::split_paths(&path).collect())
            .unwrap_or_default();
        find_git(&dirs)
    })
}

impl RepoLocation {
    pub fn command(&self, args: &[&str]) -> Command {
        let mut command = match &self.runner {
            Runner::Windows => {
                let mut command = Command::new(windows_git());
                command.arg("-C").arg(&self.path);
                command
            }
            Runner::Wsl { distro } => {
                let mut command = Command::new("wsl.exe");
                command.args(["-d", distro, "--cd", &self.path, "--exec", "git"]);
                command
            }
        };
        command.args(args);
        command
    }

    pub(crate) fn command_with_env(&self, args: &[&str], name: &str, value: &str) -> Command {
        let mut command = self.command(args);
        command.env(name, value);
        if matches!(self.runner, Runner::Wsl { .. }) {
            let shared = match std::env::var("WSLENV") {
                Ok(existing) if !existing.is_empty() => format!("{existing}:{name}"),
                _ => name.to_owned(),
            };
            command.env("WSLENV", shared);
        }
        command
    }

    pub fn run(&self, args: &[&str]) -> Result<GitOutput, RunError> {
        self.name_distro(run_command(self.command(args)))
    }

    pub fn run_with_input(&self, args: &[&str], input: &[u8]) -> Result<GitOutput, RunError> {
        self.name_distro(execute(self.command(args), Some(input)))
    }

    pub(crate) fn name_distro(&self, result: Result<GitOutput, RunError>) -> Result<GitOutput, RunError> {
        let Runner::Wsl { distro } = &self.runner else {
            return result;
        };
        match result {
            Ok(output) => Ok(match wsl_failure(distro, &output) {
                Some(message) => GitOutput { code: output.code, stdout: Vec::new(), stderr: message.into_bytes() },
                None => output,
            }),
            Err(RunError::Spawn { program, source, .. }) => {
                Err(RunError::Spawn { program, distro: Some(distro.clone()), source })
            }
        }
    }

    pub(crate) fn run_cancellable(&self, command: Command, cancel: &Cancel) -> Result<GitOutput, RunError> {
        self.name_distro(execute_cancellable(command, cancel))
    }

    pub fn run_checked(&self, args: &[&str]) -> Result<Vec<u8>, CommandError> {
        let output = self.run(args)?;
        if output.success() {
            Ok(output.stdout)
        } else {
            Err(CommandError::Failed(
                String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            ))
        }
    }
}

const WSL_ERROR_MARKER: &str = "Wsl/";
const WSL_GIT_MISSING_MARKER: &str = "execvpe(git) failed";

fn wsl_failure(distro: &str, output: &GitOutput) -> Option<String> {
    if output.success() {
        return None;
    }
    if String::from_utf8_lossy(&output.stderr).contains(WSL_GIT_MISSING_MARKER) {
        return Some(format!("git is not installed in the WSL distro \"{distro}\""));
    }
    if !output.stderr.is_empty() || !output.stdout.len().is_multiple_of(2) {
        return None;
    }
    let (pairs, _) = output.stdout.as_chunks::<2>();
    let units: Vec<u16> = pairs.iter().map(|pair| u16::from_le_bytes(*pair)).collect();
    let text = String::from_utf16_lossy(&units);
    if !text.contains(WSL_ERROR_MARKER) {
        return None;
    }
    let reason = text.lines().map(str::trim).find(|line| !line.is_empty())?;
    Some(format!("the WSL distro \"{distro}\" cannot run git: {reason}"))
}

pub(crate) fn hide_window(command: &mut Command) {
    command.creation_flags(CREATE_NO_WINDOW);
}

fn output_with_input(command: &mut Command, input: &[u8]) -> io::Result<Output> {
    command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command.spawn()?;
    let mut stdin = child.stdin.take().expect("stdin is piped");
    std::thread::scope(|scope| {
        let writer = scope.spawn(move || stdin.write_all(input));
        let output = child.wait_with_output();
        writer.join().ok();
        output
    })
}

pub fn run_command(command: Command) -> Result<GitOutput, RunError> {
    execute(command, None)
}

fn kill_tree(child: &mut std::process::Child) {
    let mut taskkill = Command::new("taskkill");
    taskkill.args(["/PID", &child.id().to_string(), "/T", "/F"]).stdout(Stdio::null()).stderr(Stdio::null());
    hide_window(&mut taskkill);
    let _ = taskkill.status();
    let _ = child.kill();
}

fn output_cancellable(command: &mut Command, cancel: &Cancel) -> io::Result<Output> {
    command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command.spawn()?;
    let mut stdout = child.stdout.take().expect("stdout is piped");
    let mut stderr = child.stderr.take().expect("stderr is piped");
    std::thread::scope(|scope| {
        let out = scope.spawn(move || {
            let mut bytes = Vec::new();
            let _ = stdout.read_to_end(&mut bytes);
            bytes
        });
        let err = scope.spawn(move || {
            let mut bytes = Vec::new();
            let _ = stderr.read_to_end(&mut bytes);
            bytes
        });
        let status = loop {
            if let Some(status) = child.try_wait()? {
                break status;
            }
            if cancel.is_requested() {
                kill_tree(&mut child);
                let status = child.wait()?;
                if !status.success() {
                    cancel.mark_killed();
                }
                break status;
            }
            std::thread::sleep(CANCEL_POLL);
        };
        Ok(Output {
            status,
            stdout: out.join().unwrap_or_default(),
            stderr: err.join().unwrap_or_default(),
        })
    })
}

fn execute_cancellable(mut command: Command, cancel: &Cancel) -> Result<GitOutput, RunError> {
    hide_window(&mut command);
    let program = command.get_program().to_string_lossy().into_owned();
    let started = Instant::now();
    let result = output_cancellable(&mut command, cancel);
    traced_output(&command, program, started, result)
}

fn execute(mut command: Command, input: Option<&[u8]>) -> Result<GitOutput, RunError> {
    hide_window(&mut command);
    let program = command.get_program().to_string_lossy().into_owned();
    let started = Instant::now();
    let result = match input {
        Some(input) => output_with_input(&mut command, input),
        None => command.output(),
    };
    traced_output(&command, program, started, result)
}

fn traced_output(
    command: &Command,
    program: String,
    started: Instant,
    result: io::Result<Output>,
) -> Result<GitOutput, RunError> {
    trace::record(|| {
        format!(
            "{} -> {}",
            trace::describe_command(command),
            trace::describe_outcome(&result, started.elapsed())
        )
    });
    let output = result.map_err(|source| RunError::Spawn { program, distro: None, source })?;
    Ok(GitOutput {
        code: output.status.code(),
        stdout: output.stdout,
        stderr: output.stderr,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsStr;

    fn args_of(command: &Command) -> Vec<String> {
        command
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect()
    }

    fn windows_location(dir: &std::path::Path) -> RepoLocation {
        RepoLocation::parse(dir.to_str().expect("utf-8 temp path")).expect("absolute temp path")
    }

    #[test]
    fn windows_location_builds_a_git_exe_command() {
        let location = RepoLocation::parse(r"C:\dev\repo").unwrap();
        let command = location.command(&["status", "--short"]);
        assert_eq!(
            std::path::Path::new(command.get_program()).file_name(),
            Some(OsStr::new("git.exe"))
        );
        assert_eq!(args_of(&command), ["-C", r"C:\dev\repo", "status", "--short"]);
    }

    fn touch(path: &std::path::Path) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, b"").unwrap();
    }

    #[test]
    fn skips_the_cmd_redirector_for_the_real_git() {
        let root = tempfile::tempdir().unwrap();
        let cmd = root.path().join("Git").join("cmd");
        let real = root.path().join("Git").join("ucrt64").join("bin").join("git.exe");
        touch(&cmd.join("git.exe"));
        touch(&real);

        assert_eq!(find_git(&[cmd]), real);
    }

    #[test]
    fn keeps_a_git_that_is_not_in_a_cmd_folder() {
        let root = tempfile::tempdir().unwrap();
        let tools = root.path().join("tools");
        touch(&tools.join("git.exe"));

        assert_eq!(find_git(std::slice::from_ref(&tools)), tools.join("git.exe"));
    }

    #[test]
    fn keeps_the_cmd_git_when_no_real_git_sits_next_to_it() {
        let root = tempfile::tempdir().unwrap();
        let cmd = root.path().join("Git").join("cmd");
        touch(&cmd.join("git.exe"));

        assert_eq!(find_git(std::slice::from_ref(&cmd)), cmd.join("git.exe"));
    }

    #[test]
    fn uses_the_bare_name_when_git_is_not_on_the_path() {
        let empty = tempfile::tempdir().unwrap();

        assert_eq!(find_git(&[empty.path().to_path_buf()]), PathBuf::from("git.exe"));
    }

    #[test]
    fn wsl_location_builds_a_wsl_exe_command() {
        let location = RepoLocation::parse(r"\\wsl$\Ubuntu\home\me\repo").unwrap();
        let command = location.command(&["log"]);
        assert_eq!(command.get_program(), OsStr::new("wsl.exe"));
        assert_eq!(
            args_of(&command),
            ["-d", "Ubuntu", "--cd", "/home/me/repo", "--exec", "git", "log"]
        );
    }

    #[test]
    fn windows_runner_runs_git_in_a_real_repository() {
        let dir = tempfile::tempdir().unwrap();
        let location = windows_location(dir.path());
        assert_eq!(location.runner, Runner::Windows);

        let init = location.run(&["init", "-q"]).unwrap();
        assert!(init.success());

        let inside = location.run(&["rev-parse", "--is-inside-work-tree"]).unwrap();
        assert!(inside.success());
        assert_eq!(inside.stdout, b"true\n");
    }

    #[test]
    fn failing_git_command_reports_exit_code_and_stderr() {
        let dir = tempfile::tempdir().unwrap();
        let location = windows_location(dir.path());

        let output = location.run(&["rev-parse", "--git-dir"]).unwrap();
        assert!(!output.success());
        assert_eq!(output.code, Some(128));
        assert!(String::from_utf8_lossy(&output.stderr).contains("not a git repository"));
    }

    #[test]
    fn run_checked_returns_stdout_on_success_and_stderr_on_failure() {
        let dir = tempfile::tempdir().unwrap();
        let location = windows_location(dir.path());

        let error = location.run_checked(&["rev-parse", "--git-dir"]).unwrap_err();
        assert!(matches!(&error, CommandError::Failed(message) if message.contains("not a git repository")));

        location.run_checked(&["init", "-q"]).unwrap();
        let inside = location.run_checked(&["rev-parse", "--is-inside-work-tree"]).unwrap();
        assert_eq!(inside, b"true\n");
    }

    #[test]
    fn missing_program_names_the_program() {
        let error = run_command(Command::new("gitcore-no-such-program")).unwrap_err();
        let RunError::Spawn { program, .. } = error;
        assert_eq!(program, "gitcore-no-such-program");
    }

    fn failed(code: i32, stdout: Vec<u8>, stderr: &str) -> GitOutput {
        GitOutput { code: Some(code), stdout, stderr: stderr.as_bytes().to_vec() }
    }

    fn utf16(text: &str) -> Vec<u8> {
        text.encode_utf16().flat_map(u16::to_le_bytes).collect()
    }

    #[test]
    fn an_unknown_distro_is_named_with_the_reason_of_wsl() {
        let stdout = utf16("There is no distribution with the supplied name.\r\nError code: Wsl/Service/WSL_E_DISTRO_NOT_FOUND\r\n");

        assert_eq!(
            wsl_failure("Nope", &failed(-1, stdout, "")),
            Some("the WSL distro \"Nope\" cannot run git: There is no distribution with the supplied name.".to_owned())
        );
    }

    #[test]
    fn a_distro_without_git_is_named() {
        let stderr = "<3>WSL (651190 - Relay) ERROR: CreateProcessCommon:881: execvpe(git) failed: No such file or directory\n";

        assert_eq!(
            wsl_failure("Ubuntu", &failed(1, Vec::new(), stderr)),
            Some("git is not installed in the WSL distro \"Ubuntu\"".to_owned())
        );
    }

    #[test]
    fn a_failure_of_git_itself_is_left_alone() {
        assert_eq!(wsl_failure("Ubuntu", &failed(128, Vec::new(), "fatal: not a git repository")), None);
        assert_eq!(wsl_failure("Ubuntu", &failed(1, b"diff --git a b\n".to_vec(), "")), None);
        assert_eq!(wsl_failure("Ubuntu", &failed(1, b"abc".to_vec(), "")), None);
    }

    #[test]
    fn a_success_is_left_alone() {
        let ok = GitOutput { code: Some(0), stdout: utf16("Wsl/"), stderr: Vec::new() };

        assert_eq!(wsl_failure("Ubuntu", &ok), None);
    }

    #[test]
    fn a_wsl_location_names_its_distro_when_wsl_exe_cannot_start() {
        let location = RepoLocation::parse(r"\\wsl$\Ubuntu\home\me").unwrap();
        let spawn = RunError::Spawn {
            program: "wsl.exe".to_owned(),
            distro: None,
            source: io::Error::new(io::ErrorKind::NotFound, "not found"),
        };

        let error = location.name_distro(Err(spawn)).unwrap_err();

        assert_eq!(
            error.to_string(),
            "cannot start wsl.exe (for the WSL distro \"Ubuntu\"): not found"
        );
    }

    #[test]
    fn a_wsl_location_gives_its_callers_the_message_in_stderr() {
        let location = RepoLocation::parse(r"\\wsl$\Nope\home\me").unwrap();
        let stdout = utf16("There is no distribution with the supplied name.\r\nError code: Wsl/Service/WSL_E_DISTRO_NOT_FOUND\r\n");

        let output = location.name_distro(Ok(failed(-1, stdout, ""))).unwrap();

        assert_eq!(output.code, Some(-1));
        assert!(output.stdout.is_empty());
        assert_eq!(
            String::from_utf8_lossy(&output.stderr),
            "the WSL distro \"Nope\" cannot run git: There is no distribution with the supplied name."
        );
    }

    #[test]
    fn a_failure_of_git_in_a_wsl_location_keeps_its_output() {
        let location = RepoLocation::parse(r"\\wsl$\Ubuntu\home\me").unwrap();

        let output = location.name_distro(Ok(failed(128, Vec::new(), "fatal: not a git repository"))).unwrap();

        assert_eq!(String::from_utf8_lossy(&output.stderr), "fatal: not a git repository");
    }

    #[test]
    fn a_windows_location_leaves_a_result_alone() {
        let location = RepoLocation::parse(r"C:\dev\repo").unwrap();
        let spawn = RunError::Spawn {
            program: "git.exe".to_owned(),
            distro: None,
            source: io::Error::new(io::ErrorKind::NotFound, "not found"),
        };

        let error = location.name_distro(Err(spawn)).unwrap_err();

        assert_eq!(error.to_string(), "cannot start git.exe: not found");
    }

    #[test]
    fn opening_an_unknown_distro_names_it_and_the_reason() {
        let wsl_works = std::process::Command::new("wsl.exe")
            .arg("--status")
            .output()
            .is_ok_and(|output| output.status.success());
        if !wsl_works {
            return;
        }

        let error = crate::repo::locate_repository(r"\\wsl$\NoSuchDistroForGitcore\home\me").unwrap_err();

        let text = error.to_string();
        assert!(text.contains("NoSuchDistroForGitcore"), "{text}");
        assert!(text.contains("cannot run git:"), "{text}");
    }

    #[test]
    fn wsl_runner_runs_git_in_a_real_repository() {
        let Some(scratch) = crate::testutil::WslScratch::create() else {
            return;
        };

        let location = RepoLocation::parse(&scratch.unc()).unwrap();
        assert_eq!(
            location.runner,
            Runner::Wsl {
                distro: scratch.distro.clone()
            }
        );
        assert_eq!(location.path, scratch.linux_dir);

        let init = location.run(&["init", "-q"]).unwrap();
        let inside = location.run(&["rev-parse", "--is-inside-work-tree"]).unwrap();

        assert!(init.success(), "{}", String::from_utf8_lossy(&init.stderr));
        assert_eq!(inside.stdout, b"true\n");
    }
}
