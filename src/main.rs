use std::{env, fs};
use std::fmt::{Display, Error, Formatter};
#[allow(unused_imports)]
use std::io::{self, Write};
use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

const BUILT_IN_COMMAND: [&str; 3] = ["echo", "exit", "type"];
const EXIT: &str = "exit";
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

        command = buffer.trim();
        if command == EXIT {
            break;
        }

        let arguments = command.split_once(' ').or(Some((command, "")));

        match arguments{
            Some(("type", state)) => {
                run_type(&paths, state);
            }
            Some(("echo", state)) => {
                println!("{}", state);
            }
            Some(("pwd", "")) => {
                run_pwd();
            }
            Some(("cd", state)) => {
                run_cd(state);
            }
            Some((cmd, state)) => {
                run_executable(&paths, cmd, state);
            }
            _ => {
                println!("{}: command not found",command);
            }
        }
        io::stdout().flush().unwrap();
        buffer.clear();
    }
}

fn run_executable(paths: &Vec<PathBuf>, cmd: &str, state: &str) {
    match find_file_in_paths(&paths, cmd) {
        Some(path) => {
            let args: Vec<&str> = state.split(' ').collect();
            let output = Command::new(cmd).args(args).output().unwrap();
            if output.status.success() {
                print!("{}", String::from_utf8_lossy(&output.stdout))
            } else {
                println!("{}", path.to_str().unwrap());
            }
        }
        None => {
            println!("{}: command not found", cmd);
        }
    }
}

fn run_type(paths: &Vec<PathBuf>, state: &str) {
    match state {
        "echo" | "exit" | "type" | "pwd" | "cd"=> {
            println!("{} is a shell builtin", state)
        }
        _ => {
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
}

fn run_pwd() {
    let path = std::env::current_dir().unwrap();
    println!("{}", path.display());
}

fn run_cd(target_file: &str) {
    if !target_file.is_empty(){
        match target_file {
            "~" => {
                let Some(home_path) = env::var_os("HOME") else {
                    println!("HOME is not defined in the environment.");
                    return;
                };
                env::set_current_dir(home_path).expect("could not change directory");
            }
            _ => {
                let path = Path::new(target_file);
                if path.is_dir(){
                    env::set_current_dir(path).expect("could not change directory");
                } else{
                    println!("cd: {}: No such file or directory", target_file);
                }
            }
        }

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
