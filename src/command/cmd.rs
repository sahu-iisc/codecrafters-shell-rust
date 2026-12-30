use crate::find_file_in_paths;
use crate::shell_input::shell_command::ShellCommand;
use std::path::PathBuf;

pub fn run_type(paths: &[PathBuf], state: &ShellCommand) {
    match state {
        #[cfg(feature = "echo")]
        ShellCommand::Echo => println!("{} is a shell builtin", state),
        ShellCommand::Exit => println!("{} is a shell builtin", state),
        ShellCommand::Type => println!("{} is a shell builtin", state),
        #[cfg(feature = "pwd")]
        ShellCommand::Pwd => println!("{} is a shell builtin", state),
        #[cfg(feature = "cd")]
        ShellCommand::Cd => println!("{} is a shell builtin", state),
        #[cfg(feature = "complete")]
        ShellCommand::Complete => println!("{} is a shell builtin", state),
        #[cfg(feature = "jobs")]
        ShellCommand::Jobs => println!("{} is a shell builtin", state),
        #[cfg(feature = "history")]
        ShellCommand::History => println!("{} is a shell builtin", state),
        #[cfg(feature = "declare")]
        ShellCommand::Declare => println!("{} is a shell builtin", state),
        _ => {
            match find_file_in_paths(paths, state.as_str()) {
                Some(path) => {
                    println!("{} is {}", state, path.display());
                }
                None => {
                    println!("{}: not found", state);
                }
            }
        }
    }
}
