use codecrafters_shell::find_file_in_paths;
use std::path::PathBuf;

pub fn run_type(paths: &[PathBuf], state: &str) {
    match state {
        "echo" | "exit" | "type" | "pwd" | "cd" | "complete" => {
            println!("{} is a shell builtin", state)
        }
        _ => {
            match find_file_in_paths(paths, state) {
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
