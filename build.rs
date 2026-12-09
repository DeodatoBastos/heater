//! Build script that embeds the Git commit SHA into `HEATER_BUILD_COMMIT`.

use std::env;
use std::path::Path;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-env-changed=HEATER_BUILD_COMMIT");
    if Path::new(".git/HEAD").exists() {
        println!("cargo:rerun-if-changed=.git/HEAD");
    }
    let commit = resolve_build_commit();
    println!("cargo:rustc-env=HEATER_BUILD_COMMIT={commit}");
}

fn resolve_build_commit() -> String {
    if let Ok(from_env) = env::var("HEATER_BUILD_COMMIT") {
        let trimmed = from_env.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    read_git_head_sha().unwrap_or_else(|| "unknown".to_string())
}

fn read_git_head_sha() -> Option<String> {
    let output = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let sha = String::from_utf8(output.stdout).ok()?;
    let trimmed = sha.trim();
    if trimmed.is_empty() {
        return None;
    }
    Some(trimmed.to_string())
}
