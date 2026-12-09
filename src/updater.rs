//! Self-updater that fetches and executes the upstream installation script.

use std::process::Command;

/// Upstream raw URL for the `heater` installation and update script.
pub const INSTALL_SCRIPT_URL: &str =
    "https://raw.githubusercontent.com/DeodatoBastos/heater/main/install.sh";

const UPDATE_SHELL_SCRIPT: &str = "\
if command -v curl >/dev/null 2>&1; then \
    curl --proto '=https' --tlsv1.2 -fsSL \"$1\" | bash; \
elif command -v wget >/dev/null 2>&1; then \
    wget -qO- \"$1\" | bash; \
else \
    echo '[heater] Error: Either curl or wget is required to update.' >&2; \
    exit 1; \
fi";

/// Interface for executing an external shell command and returning its exit status code.
pub trait ShellCommandRunner {
    /// Runs `program` with `args` and returns the process exit code.
    fn run_command(&mut self, program: &str, args: &[&str]) -> Result<i32, String>;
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
}

/// Downloads and runs the upstream `install.sh` script to update `heater` in place.
///
/// # Examples
/// ```
/// use heater::updater::{ShellCommandRunner, run_self_update};
///
/// struct OkRunner;
/// impl ShellCommandRunner for OkRunner {
///     fn run_command(&mut self, _program: &str, _args: &[&str]) -> Result<i32, String> {
///         Ok(0)
///     }
/// }
///
/// assert_eq!(run_self_update(&mut OkRunner), Ok(()));
/// ```
pub fn run_self_update<R: ShellCommandRunner>(runner: &mut R) -> Result<(), String> {
    let args = ["-c", UPDATE_SHELL_SCRIPT, "_", INSTALL_SCRIPT_URL];
    let code = runner.run_command("bash", &args)?;
    if code != 0 {
        return Err(format!(
            "Expected update script exit code 0, got exit code {code}"
        ));
    }
    Ok(())
}
