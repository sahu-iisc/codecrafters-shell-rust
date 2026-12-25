use crate::{find_file_in_paths, redirect_to_stand_output, ShellError, ShellInput};
use std::path::PathBuf;
use std::process::Command;

pub fn run_executable(paths: &[PathBuf], input: &ShellInput) -> Result<(), ShellError> {
    let command_name = input.command.as_str();
    let Some(_path) = find_file_in_paths(paths, command_name) else {
        return Err(ShellError::CommandNotFound(command_name.to_string()));
    };

    let output = Command::new(command_name)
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
