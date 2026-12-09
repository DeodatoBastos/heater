//! Self-updater that checks the latest upstream commit and runs `install.sh` when outdated.

use std::process::Command;

/// Embedded package version from `Cargo.toml`.
pub const CURRENT_PKG_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Embedded Git commit SHA captured at compile time by `build.rs`.
pub const CURRENT_BUILD_COMMIT: &str = env!("HEATER_BUILD_COMMIT");

/// GitHub API endpoint returning the latest commit SHA on `main`.
pub const LATEST_COMMIT_API_URL: &str =
    "https://api.github.com/repos/DeodatoBastos/heater/commits/main";

/// Upstream raw URL for the `heater` installation and update script.
pub const INSTALL_SCRIPT_URL: &str =
    "https://raw.githubusercontent.com/DeodatoBastos/heater/main/install.sh";

const FETCH_SHA_SHELL_SCRIPT: &str = "\
if command -v curl >/dev/null 2>&1; then \
    curl --proto '=https' --tlsv1.2 -fsSL -H 'Accept: application/vnd.github.sha' \"$1\"; \
elif command -v wget >/dev/null 2>&1; then \
    wget -qO- --header='Accept: application/vnd.github.sha' \"$1\"; \
else \
    echo '[heater] Error: Either curl or wget is required to check for updates.' >&2; \
    exit 1; \
fi";

const UPDATE_SHELL_SCRIPT: &str = "\
if command -v curl >/dev/null 2>&1; then \
    curl --proto '=https' --tlsv1.2 -fsSL \"$1\" | bash; \
elif command -v wget >/dev/null 2>&1; then \
    wget -qO- \"$1\" | bash; \
else \
    echo '[heater] Error: Either curl or wget is required to update.' >&2; \
    exit 1; \
fi";

/// Result of running a self-update check and optional installation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateOutcome {
    AlreadyUpToDate {
        commit: String,
    },
    Updated {
        previous_commit: String,
        latest_commit: String,
    },
}

/// Interface for executing external shell commands.
pub trait ShellCommandRunner {
    /// Runs `program` with `args` inheriting stdio and returns the exit code.
    fn run_command(&mut self, program: &str, args: &[&str]) -> Result<i32, String>;

    /// Runs `program` with `args` and returns captured UTF-8 stdout on exit code `0`.
    fn capture_stdout(&mut self, program: &str, args: &[&str]) -> Result<String, String>;
}

/// Default `ShellCommandRunner` backed by `std::process::Command`.
#[derive(Debug, Default)]
pub struct SystemShellRunner;

impl ShellCommandRunner for SystemShellRunner {
    fn run_command(&mut self, program: &str, args: &[&str]) -> Result<i32, String> {
        let status = Command::new(program)
            .args(args)
            .status()
            .map_err(|err| format!("Expected {program:?} to launch, got error: {err}"))?;
        Ok(status.code().unwrap_or(1))
    }

    fn capture_stdout(&mut self, program: &str, args: &[&str]) -> Result<String, String> {
        let output = Command::new(program)
            .args(args)
            .output()
            .map_err(|err| format!("Expected {program:?} to launch, got error: {err}"))?;
        if !output.status.success() {
            let code = output.status.code().unwrap_or(1);
            return Err(format!(
                "Expected {program:?} exit code 0 while checking updates, got exit code {code}"
            ));
        }
        String::from_utf8(output.stdout)
            .map_err(|err| format!("Expected UTF-8 stdout from {program:?}, got error: {err}"))
    }
}

/// Formats a short 7-character commit label for display.
///
/// # Examples
/// ```
/// use heater::updater::short_commit_sha;
/// assert_eq!(short_commit_sha("8ade9d8fbfb26828"), "8ade9d8");
/// ```
pub fn short_commit_sha(full_sha: &str) -> String {
    let trimmed = full_sha.trim();
    trimmed.chars().take(7).collect()
}

/// Formats a plain-text CLI status message for an `UpdateOutcome`.
///
/// # Examples
/// ```
/// use heater::updater::{UpdateOutcome, format_update_outcome};
/// let msg = format_update_outcome(&UpdateOutcome::AlreadyUpToDate {
///     commit: "8ade9d8".to_string(),
/// });
/// assert!(msg.contains("already up to date"));
/// ```
pub fn format_update_outcome(outcome: &UpdateOutcome) -> String {
    match outcome {
        UpdateOutcome::AlreadyUpToDate { commit } => {
            format!("heater is already up to date (v{CURRENT_PKG_VERSION}, commit {commit}).")
        }
        UpdateOutcome::Updated {
            previous_commit,
            latest_commit,
        } => format!("heater updated ({previous_commit} -> {latest_commit})."),
    }
}

/// Queries GitHub for the latest commit SHA on `main`.
pub fn fetch_latest_commit<R: ShellCommandRunner>(runner: &mut R) -> Result<String, String> {
    let args = ["-c", FETCH_SHA_SHELL_SCRIPT, "_", LATEST_COMMIT_API_URL];
    let raw = runner.capture_stdout("bash", &args)?;
    let trimmed = raw.trim();
    if trimmed.len() < 7 || !trimmed.chars().all(|ch| ch.is_ascii_hexdigit()) {
        return Err(format!(
            "Expected hex commit SHA from GitHub API, got {trimmed:?}"
        ));
    }
    Ok(trimmed.to_string())
}

/// Checks if a newer commit exists on `main`, and runs `install.sh` only when outdated.
///
/// # Examples
/// ```
/// use heater::updater::{ShellCommandRunner, UpdateOutcome, run_self_update};
///
/// struct UpToDateRunner;
/// impl ShellCommandRunner for UpToDateRunner {
///     fn run_command(&mut self, _program: &str, _args: &[&str]) -> Result<i32, String> {
///         Ok(0)
///     }
///     fn capture_stdout(&mut self, _program: &str, _args: &[&str]) -> Result<String, String> {
///         Ok("8ade9d8fbfb2682816edd13b842000ecb0c15938\n".to_string())
///     }
/// }
///
/// let res = run_self_update(&mut UpToDateRunner, "8ade9d8fbfb2682816edd13b842000ecb0c15938");
/// assert_eq!(
///     res,
///     Ok(UpdateOutcome::AlreadyUpToDate { commit: "8ade9d8".to_string() })
/// );
/// ```
pub fn run_self_update<R: ShellCommandRunner>(
    runner: &mut R,
    current_commit: &str,
) -> Result<UpdateOutcome, String> {
    let latest = fetch_latest_commit(runner)?;
    let current_trimmed = current_commit.trim();
    if current_trimmed != "unknown" && current_trimmed.eq_ignore_ascii_case(&latest) {
        return Ok(UpdateOutcome::AlreadyUpToDate {
            commit: short_commit_sha(&latest),
        });
    }
    let args = ["-c", UPDATE_SHELL_SCRIPT, "_", INSTALL_SCRIPT_URL];
    let code = runner.run_command("bash", &args)?;
    if code != 0 {
        return Err(format!(
            "Expected update script exit code 0, got exit code {code}"
        ));
    }
    Ok(UpdateOutcome::Updated {
        previous_commit: short_commit_sha(current_trimmed),
        latest_commit: short_commit_sha(&latest),
    })
}
