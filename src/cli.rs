//! Command-line argument parsing and help text formatting.

/// Parsed command-line configuration for the thermal regulator.
#[derive(Debug, Clone, PartialEq)]
pub struct CliConfig {
    pub target_temp_c: f64,
    pub ema_alpha: f64,
    pub cpu_threads: Option<usize>,
}

impl Default for CliConfig {
    fn default() -> Self {
        Self {
            target_temp_c: 65.0,
            ema_alpha: 0.2,
            cpu_threads: None,
        }
    }
}

/// Top-level action resolved from command-line arguments.
#[derive(Debug, Clone, PartialEq)]
pub enum CliAction {
    Run(CliConfig),
    ShowHelp,
    SelfUpdate,
}

/// Returns plain-text CLI usage, options, and TUI keybindings.
///
/// # Examples
/// ```
/// use heater::cli::format_cli_help;
/// assert!(format_cli_help().contains("--target"));
/// ```
pub fn format_cli_help() -> &'static str {
    "\
heater - PC Thermal Regulator TUI

USAGE:
    heater [OPTIONS]

OPTIONS:
    --target <CELSIUS>      Initial target temperature in Celsius, 30.0-82.0 (default: 65.0)
    --alpha <FLOAT>         EMA smoothing factor in (0.0, 1.0] (default: 0.2)
    --cpu-workers <COUNT>   Number of CPU heater threads (default: cores - 2)
    --update                Check for updates and install the latest version if available
    -h, --help              Print this help message and exit

TUI CONTROLS:
    Up / Down / k / j       Adjust target temperature by +/-1.0 C
    Right / Left            Adjust target temperature by +/-5.0 C
    Space                   Pause or resume heating
    m                       Cycle mode (AUTO -> MANUAL -> PAUSED)
    [ / ]                   Adjust manual duty cycle by +/-5%
    s                       Switch primary sensor (GPU <-> CPU)
    g / c                   Toggle GPU or CPU heater threads
    q / Esc                 Quit cleanly"
}

/// Parses command-line arguments into `Run`, `ShowHelp`, or `SelfUpdate`.
///
/// # Examples
/// ```
/// use heater::cli::{CliAction, parse_cli_args};
/// let args = vec!["--help".to_string()];
/// assert_eq!(parse_cli_args(&args), Ok(CliAction::ShowHelp));
/// ```
pub fn parse_cli_args(args: &[String]) -> Result<CliAction, String> {
    let mut cfg = CliConfig::default();
    let mut idx = 0;
    while idx < args.len() {
        let flag = args[idx].as_str();
        if flag == "-h" || flag == "--help" {
            return Ok(CliAction::ShowHelp);
        }
        if flag == "--update" {
            return Ok(CliAction::SelfUpdate);
        }
        if !matches!(flag, "--target" | "--alpha" | "--cpu-workers") {
            return Err(format!(
                "Expected [--target <f64>] [--alpha <f64>] [--cpu-workers <usize>] [--update] [-h|--help], got {flag:?}"
            ));
        }
        let value = next_flag_value(args, idx, flag)?;
        apply_flag_value(&mut cfg, flag, value)?;
        idx += 2;
    }
    Ok(CliAction::Run(cfg))
}

fn next_flag_value<'a>(args: &'a [String], idx: usize, flag: &str) -> Result<&'a str, String> {
    match args.get(idx + 1) {
        Some(val) => Ok(val.as_str()),
        None => Err(format!(
            "Expected value after {flag:?} (use --help for usage), got end of arguments"
        )),
    }
}

fn apply_flag_value(cfg: &mut CliConfig, flag: &str, value: &str) -> Result<(), String> {
    match flag {
        "--target" => {
            cfg.target_temp_c = value
                .parse()
                .map_err(|_| format!("Expected float for --target, got {value:?}"))?;
        }
        "--alpha" => {
            cfg.ema_alpha = value
                .parse()
                .map_err(|_| format!("Expected float for --alpha, got {value:?}"))?;
        }
        "--cpu-workers" => {
            cfg.cpu_threads = Some(
                value
                    .parse()
                    .map_err(|_| format!("Expected integer for --cpu-workers, got {value:?}"))?,
            );
        }
        other => {
            return Err(format!(
                "Expected [--target <f64>] [--alpha <f64>] [--cpu-workers <usize>] [-h|--help], got {other:?}"
            ));
        }
    }
    Ok(())
}
