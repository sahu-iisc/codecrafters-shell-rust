use std::{env, fs};
use std::fmt::{Display, Formatter};
#[allow(unused_imports)]
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const BUILT_IN_COMMAND: [&str; 3] = ["echo", "exit", "type"];
fn main() {
    let paths: Vec<PathBuf> = env::var_os("PATH")
        .map(|paths| env::split_paths(&paths).collect())
        .unwrap_or_default();

    let mut buffer = String::new();
    let mut command;
    loop{
        print!("$ ");
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut buffer).unwrap();;
        // let argument: Vec<String> = std::env::args().collect();
        command = buffer.trim();
        if command == "exit"{
            break;
        }

        let arguments = command.split_once(' ');

        match arguments{
            Some(("type", state)) => {
                if BUILT_IN_COMMAND.contains(&state) {
                    println!("{} is a shell builtin", state);
                } else {
                    match find_file_in_paths(&paths, state) {
                        Some(path) => {
                            println!("{} is {}", state, path.to_str().unwrap());
                        }
                        None => {
                            println!("{}: not found", state);
                        }
                    }
                }
            }
            Some(("echo", state)) => {
                println!("{}", state);
            }
            Some((cmd, state)) => {
                match find_file_in_paths(&paths, &cmd){
                    Some(path) => {
                        let args: Vec<&str> = state.split(' ').collect();
                        let output = Command::new(cmd).args(args).output().unwrap();
                        if output.status.success(){
                            print!("{}", String::from_utf8_lossy(&output.stdout))
                        } else{
                            println!("{}", path.to_str().unwrap());
                        }
                    }
                    None => {
                        println!("{}: not found", state);
                    }
                }
            }
            
            _ => {
                println!("{}: command not found",command);
            }
        }

        io::stdout().flush().unwrap();
        buffer.clear();
    }
}

fn find_file_in_paths(paths: &Vec<PathBuf>, target_file: &str) -> Option<PathBuf> {
    for dir in paths {
        if dir.is_dir() {
            let candidate = dir.join(target_file);
            if is_executable(&candidate) {
                return Some(candidate);
            }
        }
    }
    None
}

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

fn is_executable(path: &Path) -> bool {
    // 1. Ensure it exists and is a file (not a directory)
    let Ok(metadata) = fs::metadata(path) else {
        return false;
    };
    if !metadata.is_file() {
        return false;
    }

    // 2. Check execute permission bits on Unix (owner, group, or others)
    #[cfg(unix)]
    {
        metadata.permissions().mode() & 0o111 != 0
    }

    // Fallback for non-Unix platforms (e.g., Windows)
    #[cfg(not(unix))]
    {
        true
    }
}
