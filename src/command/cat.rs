use crate::command::executable::run_background_executable;
use crate::{ShellError, ShellInput, redirect_to_stand_output};
use std::io::Write;
use std::{fs, io};

pub fn run_cat(input: &mut ShellInput) -> Result<(), ShellError> {
    if input.background.0 {
        return run_background_executable(input);
    }
    let mut target = input.standard_output_file.take();
    for file_path in input.args.iter() {
        let file_path = file_path.trim();
        if file_path.is_empty() {
            continue;
        }
        match fs::read_to_string(file_path) {
            Ok(output) => {
                redirect_to_stand_output(output, &target)?;
                if let Some((_, append)) = &mut target {
                    *append = true;
                }
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                return Err(ShellError::FileNotFound {
                    path: file_path.to_string(),
                });
            }
            Err(e) => return Err(ShellError::Io(e)),
        }
        io::stdout().flush()?;
    }
    Ok(())
}
