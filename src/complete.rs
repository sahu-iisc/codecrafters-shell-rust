use codecrafters_shell::{ShellError, ShellInput};

pub fn run_complete(input: &ShellInput) -> Result<(), ShellError> {
    for file_path in input.args.iter() {
        let file_path = file_path.trim();
        if file_path.is_empty() {
            continue;
        }
        if file_path == "-p" {
            return Err(ShellError::MissingCompleteArgument(input.args.get(2).unwrap_or(&"".to_string()).clone()));
        }
    }
    Ok(())
}