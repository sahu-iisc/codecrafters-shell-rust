use crate::find_file_in_paths;
use crate::shell_input::shell_command::ShellCommand;
use std::path::PathBuf;

pub fn run_type(paths: &[PathBuf], state: &ShellCommand) {
    match state {
        ShellCommand::Echo | ShellCommand::Exit | ShellCommand::Type | ShellCommand::Pwd | ShellCommand::Cd |
        ShellCommand::Complete | ShellCommand::Jobs | ShellCommand::History | ShellCommand::Declare => {
            println!("{} is a shell builtin", state)
        }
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
