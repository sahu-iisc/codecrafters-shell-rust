use crate::{ShellError, ShellInput, find_file_in_paths, redirect_to_stand_output};
use std::path::PathBuf;
use std::process::{Command, Stdio};

pub fn run_executable(paths: &[PathBuf], input: &mut ShellInput) -> Result<(), ShellError> {
    if !input.args.is_empty() && input.args.last().unwrap() == "&" {
        input.args.pop();
        return run_background_executable(input);
    }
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
        let message = String::from_utf8_lossy(output.stderr.trim_ascii()).to_string();
        if message.is_empty() {
            Ok(())
        } else {
            Err(ShellError::ExecutableFailed { message })
        }
    }
}

fn run_background_executable(shell_input: &mut ShellInput) -> Result<(), ShellError> {
    let output = Command::new(shell_input.command.as_str())
        .args(shell_input.args.iter().filter(|arg| !arg.trim().is_empty()))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    println!("[1] {}", output.id());
    Ok(())
}
