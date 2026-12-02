use std::{env, fs};
use std::fmt::{Display, Error, Formatter};
#[allow(unused_imports)]
use std::io::{self, Write};
use std::io::ErrorKind::FileTooLarge;
use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::process::{Command, ExitCode};

const BUILT_IN_COMMAND: [&str; 3] = ["echo", "exit", "type"];
const EXIT: &str = "exit";
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let paths: Vec<PathBuf> = env::var_os("PATH")
        .map(|paths| env::split_paths(&paths).collect())
        .unwrap_or_default();

    let mut buffer = String::new();
    let mut command;

    loop{
        print_dollar(&mut buffer);

        command = buffer.trim();
        if command == EXIT {
            return Ok(());
        }

        let arguments = command.split_once(' ').or(Some((command, "")));

        match arguments{
            Some(("type", state)) => {
                run_type(&paths, state);
            }
            Some(("echo", state)) => {
                println!("{}", str_reconstruct(state).join(""));
            }
            Some(("pwd", "")) => {
                run_pwd();
            }
            Some(("cd", state)) => {
                run_cd(state);
            }
            Some(("cat", state)) => {
                run_cat(state);
            }
            Some((cmd, state)) => {
                run_executable(&paths, cmd, state);
            }
            _ => {
                println!("{}: command not found",command);
            }
        }
        io::stdout().flush()?;
        buffer.clear();
    }
}

fn run_cat(state: &str) {
    let args: Vec<String> = str_reconstruct(state);
    for mut file_path in args {
        file_path = file_path.trim().parse().unwrap();
        if file_path.is_empty(){
            continue;
        }
        let output = fs::read_to_string(file_path).expect("{} could not be opened");
        print!("{}", output);
        io::stdout().flush().unwrap();
    }
}
fn str_reconstruct(s: &str) -> Vec<String> {
    let mut new_s = Vec::new();
    let chars: Vec<(usize, char)> = s.char_indices().collect();
    let mut idx = 0;

    while idx < chars.len() {
        let (byte_pos, ch) = chars[idx];

        if ch == '"' {
            let mut buffer = String::new();
            idx += 1; // skip opening quote

            while idx < chars.len() {
                let start_byte = chars[idx].0;
                while idx < chars.len() && chars[idx].1 != '"' {
                    idx += 1;
                }
                let end_byte = if idx < chars.len() { chars[idx].0 } else { s.len() };
                buffer.push_str(&s[start_byte..end_byte]);

                idx += 1; // skip closing quote
                if idx < chars.len() && chars[idx].1 == ' ' {
                    break;
                }
            }
            new_s.push(buffer);
        }
        else if ch == '\'' {
            idx += 1; // skip opening quote
            let start_byte = if idx < chars.len() { chars[idx].0 } else { s.len() };

            while idx < chars.len() && chars[idx].1 != '\'' {
                idx += 1;
            }
            let end_byte = if idx < chars.len() { chars[idx].0 } else { s.len() };
            new_s.push(s[start_byte..end_byte].to_string());
            idx += 1; // skip closing quote
        }
        else if ch == ' ' {
            let start_idx = idx;
            while idx + 1 < chars.len() && chars[idx + 1].1 == ' ' {
                idx += 1;
            }
            // Only push a single space if it wasn't leading whitespace
            if start_idx > 0 {
                new_s.push(" ".to_string());
            }
            idx += 1;
        }
        else {
            let mut buffer = String::new();
            let mut accept_without_check = false;
            while idx < chars.len() {
                let (_, ch) = chars[idx];
                if !accept_without_check && ch == '\\'{
                    accept_without_check = true;

                } else if (ch == '"' || ch == '\'' || ch == ' ') && !accept_without_check{
                    break;
                }
                else {
                    buffer.push(ch);
                    accept_without_check = false;
                }
                idx += 1;

            }
            new_s.push(buffer);
        }
    }

    new_s
}

fn print_dollar(buffer: &mut String) {
    print!("$ ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(buffer).unwrap();;
}

fn run_executable(paths: &Vec<PathBuf>, cmd: &str, state: &str) {
    match find_file_in_paths(paths, cmd) {
        Some(path) => {
            let args = Vec::from_iter(state.split(' '));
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
                let Some(home_path) = std::env::home_dir()  else {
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
