use std::ffi::OsStr;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

/// Prevents console-subsystem child executables from allocating a visible
/// console window when they are launched by the Tauri GUI process.
#[cfg(windows)]
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Creates a synchronous background command using the application's standard
/// Windows window-suppression policy. Callers still choose stdout/stderr/stdin
/// handling so diagnostics, progress reporting and cancellation stay intact.
pub fn std_command<S: AsRef<OsStr>>(program: S) -> std::process::Command {
    let mut command = std::process::Command::new(program);
    #[cfg(windows)]
    command.creation_flags(CREATE_NO_WINDOW);
    command
}

/// Creates an asynchronous background command using the same policy as
/// [`std_command`]. Tokio's process API continues to expose piped output,
/// kill-on-drop and child handles to the caller.
pub fn tokio_command<S: AsRef<OsStr>>(program: S) -> tokio::process::Command {
    let mut command = tokio::process::Command::new(program);
    #[cfg(windows)]
    command.creation_flags(CREATE_NO_WINDOW);
    command.kill_on_drop(true);
    command
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synchronous_commands_keep_captured_diagnostics() {
        #[cfg(windows)]
        let output = std_command("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "[Console]::Out.Write('stdout-ok'); [Console]::Error.Write('stderr-ok')",
            ])
            .output()
            .expect("PowerShell should start without a visible console");

        #[cfg(not(windows))]
        let output = std_command("sh")
            .args(["-c", "printf stdout-ok; printf stderr-ok >&2"])
            .output()
            .expect("shell should start");

        assert!(output.status.success());
        assert_eq!(String::from_utf8_lossy(&output.stdout), "stdout-ok");
        assert_eq!(String::from_utf8_lossy(&output.stderr), "stderr-ok");
    }

    #[tokio::test]
    async fn asynchronous_commands_keep_captured_diagnostics() {
        #[cfg(windows)]
        let output = tokio_command("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "[Console]::Out.Write('stdout-ok'); [Console]::Error.Write('stderr-ok')",
            ])
            .output()
            .await
            .expect("PowerShell should start without a visible console");

        #[cfg(not(windows))]
        let output = tokio_command("sh")
            .args(["-c", "printf stdout-ok; printf stderr-ok >&2"])
            .output()
            .await
            .expect("shell should start");

        assert!(output.status.success());
        assert_eq!(String::from_utf8_lossy(&output.stdout), "stdout-ok");
        assert_eq!(String::from_utf8_lossy(&output.stderr), "stderr-ok");
    }

    #[test]
    fn backend_does_not_bypass_the_central_command_policy() {
        let source_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        for entry in std::fs::read_dir(source_dir).expect("backend source directory should exist") {
            let path = entry.expect("source entry should be readable").path();
            if path.extension().and_then(OsStr::to_str) != Some("rs")
                || path.file_name().and_then(OsStr::to_str) == Some("subprocess.rs")
            {
                continue;
            }
            let source = std::fs::read_to_string(&path).expect("Rust source should be readable");
            assert!(
                !source.contains("Command::new("),
                "{} bypasses the centralized subprocess helper",
                path.display()
            );
        }
    }
}
