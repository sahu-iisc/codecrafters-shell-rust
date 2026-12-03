use codecrafters_shell::{ShellError, ShellInput, find_file_in_paths, redirect_to_stand_output};
use std::path::PathBuf;
use std::process::Command;

pub fn run_executable(paths: &[PathBuf], input: &ShellInput) -> Result<(), ShellError> {
    let Some(_path) = find_file_in_paths(paths, &input.command) else {
        return Err(ShellError::CommandNotFound(input.command.clone()));
    };

    let output = Command::new(&input.command)
        .args(input.args.iter().filter(|arg| !arg.trim().is_empty()))
        .output()?;

    if !output.stdout.is_empty() || input.standard_output_file.is_some() {
        redirect_to_stand_output(
            String::from_utf8_lossy(&output.stdout),
            &input.standard_output_file,
        )?;
    }

    if output.status.success() {
        if !output.stderr.is_empty() || input.standard_err_file.is_some() {
            redirect_to_stand_output(
                String::from_utf8_lossy(&output.stderr),
                &input.standard_err_file,
            )?;
        }
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let message = stderr.trim_end().to_string();
        if message.is_empty() {
            Ok(())
        } else {
            Err(ShellError::ExecutableFailed { message })
        }
    }
}
