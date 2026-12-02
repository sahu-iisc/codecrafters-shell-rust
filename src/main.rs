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

        let arguments = str_reconstruct(&command);
        let cmd = arguments.first().unwrap().as_str();
        let mut args = Vec::new();
        for i in 2..arguments.len(){
            args.push(<std::string::String as Clone>::clone(&arguments[i]));
        }
        // println!("{:?} {:?}", cmd, args);
        match cmd{
            "type" => {
                run_type(&paths, args.first().unwrap());
            }
            "echo" => {
                for str in args{
                    print!("{}", str);
                }
                println!();
            }
            "pwd" => {
                run_pwd();
            }
            "cd" => {
                run_cd(args.first().unwrap());
            }
            "cat" => {
                run_cat(args);
            }
            _ => {
                run_executable(&paths, cmd, args);
            }
            _ => {
                print!("{}: command not found",command);
            }
        }
        io::stdout().flush()?;
        buffer.clear();
    }
}

fn run_cat(args: Vec<String>) {
    for mut file_path in args {
        file_path = file_path.trim().parse().unwrap();
        if file_path.is_empty(){
            continue;
        }
        let output = fs::read_to_string(&file_path).map_err(|_| format!("{} could not be opened", file_path)).unwrap();
        print!("{}", output);
        io::stdout().flush().unwrap();
    }
}
fn str_reconstruct(s: &str) -> Vec<String> {
    let mut new_s = Vec::new();
    let chars: Vec<(usize, char)> = s.char_indices().collect();
    let mut idx = 0;

    while idx < chars.len() {
        let (_, ch) = chars[idx];

        if ch == ' ' {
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
            new_s.push(escape_delimiter(&mut idx, &chars, None));
        }
    }

    new_s
}

fn escape_delimiter(
    idx: &mut usize,
    chars: &[(usize, char)],
    delimiter: Option<char>,
) -> String {
    let mut buffer = String::new();
    let mut accept_without_check = false;

    while *idx < chars.len() {
        let (_, ch) = chars[*idx];

        if accept_without_check {
            buffer.push(ch);
            accept_without_check = false;
        } else if ch == '\\' && delimiter != Some('\'') {
            accept_without_check = true;
        } else if let Some(delim) = delimiter {
            if ch == delim {
                *idx += 1; // Consume the closing quote before returning
                return buffer;
            }
            buffer.push(ch);
        } else if ch == '"' || ch == '\'' {
            *idx += 1; // Advance past the opening quote
            buffer.push_str(&escape_delimiter(idx, chars, Some(ch)));
            continue; // `idx` is already positioned right after the closing quote
        } else if ch == ' ' {
            break;
        } else {
            buffer.push(ch);
        }
        *idx += 1;
    }

    buffer
}
fn print_dollar(buffer: &mut String) {
    print!("$ ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(buffer).unwrap();;
}

fn run_executable(paths: &Vec<PathBuf>, cmd: &str, args: Vec<String>) {
    match find_file_in_paths(paths, cmd) {
        Some(path) => {
            
            let output = Command::new(cmd).args(args.iter().filter(|arg| !arg.trim().is_empty())).output().unwrap();
            if output.status.success() {
                print!("{}", String::from_utf8_lossy(&output.stdout))
            } else {
                println!("{} {}", path.to_str().unwrap(), cmd);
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
