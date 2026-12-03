use codecrafters_shell::{ShellError, ShellInput, find_file_in_paths, redirect_to_stand_output};
use std::path::PathBuf;
use std::process::Command;

pub fn run_executable(paths: &[PathBuf], input: ShellInput) -> Result<(), ShellError> {
    let Some(path) = find_file_in_paths(paths, &input.command) else {
        return Err(ShellError::CommandNotFound(input.command));
    };

    let output = Command::new(&input.command)
        .args(input.args.iter().filter(|arg| !arg.trim().is_empty()))
        .output()?;

    if output.status.success() {
        redirect_to_stand_output(
            String::from_utf8_lossy(&output.stdout),
            &input.standard_output_file,
        )
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(ShellError::ExecutableFailed {
            path: path.display().to_string(),
            command: input.command,
            message: stderr.trim().to_string(),
        })
    }
}
