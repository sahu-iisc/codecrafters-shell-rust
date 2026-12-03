use codecrafters_shell::ShellError;
use std::env;
use std::path::Path;

pub fn run_cd(target_file: Option<&str>) -> Result<(), ShellError> {
    let Some(target_file) = target_file else {
        return Err(ShellError::MissingCdArgument);
    };

    if !target_file.is_empty() {
        match target_file {
            "~" => {
                let home_path = env::home_dir().ok_or(ShellError::HomeNotSet)?;
                env::set_current_dir(home_path)?;
            }
            _ => {
                let path = Path::new(target_file);
                if path.is_dir() {
                    env::set_current_dir(path)?;
                } else {
                    return Err(ShellError::DirectoryNotFound {
                        path: target_file.to_string(),
                    });
                }
            }
        }
    }
    Ok(())
}
