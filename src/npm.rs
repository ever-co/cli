use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use crate::error::{RouterError, RouterResult};
use crate::fs::ever_home_dir;

#[derive(Debug, PartialEq, Eq)]
pub enum InstallOutcome {
    Installed,
    /// Another program already owns a command name the package ships, so npm installed nothing.
    CommandTaken,
}

/// Where the router installs a package whose command names are already taken in npm's global folder.
/// This folder is not on PATH, so nothing in it can replace another program's command.
pub fn private_prefix() -> RouterResult<PathBuf> {
    Ok(ever_home_dir()?.join("npm"))
}

/// The path npm gives a package's command inside `prefix`.
pub fn binary_in_prefix(prefix: &Path, binary_name: &str) -> PathBuf {
    if cfg!(windows) {
        prefix.join(format!("{binary_name}.cmd"))
    } else {
        prefix.join("bin").join(binary_name)
    }
}

/// `prefix` is `None` for npm's own global folder.
fn npm_command(action: &str, prefix: Option<&Path>) -> RouterResult<Command> {
    // On Windows npm is `npm.cmd`, which `Command::new("npm")` does not find.
    let npm = which::which("npm").map_err(|_| {
        RouterError::Message(
            "npm was not found in PATH. Install Node.js/npm and try again.".to_string(),
        )
    })?;

    let mut command = Command::new(npm);
    // Colour codes would split the words `is_command_taken` looks for.
    command.args([action, "-g", "--color=false"]);
    if let Some(prefix) = prefix {
        command.arg("--prefix").arg(prefix);
    }
    Ok(command)
}

/// npm reports a taken command name as EEXIST without a system call. An EEXIST from the file system,
/// such as a broken cache, names the call that failed.
fn is_command_taken(stderr: &str) -> bool {
    stderr.contains(" code EEXIST") && !stderr.contains(" syscall ")
}

pub fn detect_global_package_version(
    package_name: &str,
    prefix: Option<&Path>,
) -> RouterResult<Option<String>> {
    let output = npm_command("list", prefix)?
        .args([package_name, "--depth=0", "--json"])
        .output()?;

    if !output.status.success() {
        return Ok(None);
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let parsed: serde_json::Value = serde_json::from_str(&stdout)?;

    let version = parsed
        .get("dependencies")
        .and_then(|deps| deps.get(package_name))
        .and_then(|pkg| pkg.get("version"))
        .and_then(|value| value.as_str())
        .map(|value| value.to_string());

    Ok(version)
}

pub fn install_global_package(
    package_name: &str,
    prefix: Option<&Path>,
) -> RouterResult<InstallOutcome> {
    let Output { status, stderr, .. } = npm_command("install", prefix)?
        .arg(package_name)
        .stdout(Stdio::inherit())
        .stderr(Stdio::piped())
        .spawn()?
        .wait_with_output()?;
    let stderr = String::from_utf8_lossy(&stderr);

    if status.success() {
        eprint!("{stderr}");
        return Ok(InstallOutcome::Installed);
    }
    if is_command_taken(&stderr) {
        return Ok(InstallOutcome::CommandTaken);
    }

    eprint!("{stderr}");
    Err(RouterError::Message(format!(
        "npm install failed for '{package_name}'"
    )))
}

pub fn update_global_packages(package_names: &[&str], prefix: Option<&Path>) -> RouterResult<()> {
    let status = npm_command("update", prefix)?.args(package_names).status()?;

    if !status.success() {
        return Err(RouterError::Message(format!(
            "npm update failed for {}",
            package_names.join(", ")
        )));
    }

    Ok(())
}

pub fn uninstall_global_package(package_name: &str, prefix: Option<&Path>) -> RouterResult<()> {
    let status = npm_command("uninstall", prefix)?.arg(package_name).status()?;

    if !status.success() {
        return Err(RouterError::Message(format!(
            "npm uninstall failed for '{package_name}'"
        )));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_a_taken_command_name() {
        let stderr = "npm error code EEXIST\nnpm error path /usr/local/bin/one\nnpm error EEXIST: file already exists";
        assert!(is_command_taken(stderr));
        assert!(!is_command_taken("npm error code E404\nnpm error 404 Not Found"));
        let broken_cache = "npm error code EEXIST\nnpm error syscall mkdir\nnpm error path /home/me/.npm/_cacache\nnpm error EEXIST: file already exists, mkdir '/home/me/.npm/_cacache'";
        assert!(!is_command_taken(broken_cache));
    }

    #[test]
    fn finds_the_command_where_npm_puts_it() {
        let expected = if cfg!(windows) { "ever-one.cmd" } else { "bin/ever-one" };
        assert_eq!(
            binary_in_prefix(Path::new("prefix"), "ever-one"),
            Path::new("prefix").join(expected)
        );
    }
}
