use crate::error::{Result, CommandError};
use std::fs;
use std::path::Path;
use std::process::Command; // For system patch
use std::io::Write; // For pipe

pub fn apply_patch_to_file_system(project_root: &str, diff_string: &str) -> Result<()> {
    log::info!("Applying patch string to project: {}", project_root);

    // Use system's `patch` command
    let mut child = Command::new("patch")
        .arg("-p1") // Assume diff is generated relative to project root (e.g. git diff --src-prefix=a/ --dst-prefix=b/)
                   // -p1 strips the 'a/' and 'b/' prefixes.
        .arg("--input=-") // Read patch from stdin
        .current_dir(project_root) // Execute in the project root directory
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(diff_string.as_bytes())?;
    } else {
        return Err(CommandError::CommandExec("Failed to open stdin for patch command".into()));
    }

    let output = child.wait_with_output()?;

    if output.status.success() {
        log::info!("Patch command successful.");
        if !output.stdout.is_empty() {
            log::info!("Patch stdout: {}", String::from_utf8_lossy(&output.stdout));
        }
        if !output.stderr.is_empty() {
            log::warn!("Patch stderr: {}", String::from_utf8_lossy(&output.stderr)); // Some patch versions output info to stderr
        }
        Ok(())
    } else {
        let err_msg = format!(
            "Patch command failed with status: {}.\nStdout: {}\nStderr: {}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        log::error!("{}", err_msg);
        Err(CommandError::CommandExec(err_msg))
    }
}