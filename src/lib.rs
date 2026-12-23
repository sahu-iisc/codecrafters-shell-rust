use std::fmt::{Debug, Formatter};
use std::fs;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ShellError {
    #[error("{0}: command not found")]
    CommandNotFound(String),

    #[error("cat: {path}: No such file or directory")]
    FileNotFound { path: String },

    #[error("cd: {path}: No such file or directory")]
    DirectoryNotFound { path: String },

    #[error("HOME is not defined in the environment.")]
    HomeNotSet,

    #[error("cd: missing argument")]
    MissingCdArgument,

    #[error("complete: {0}: no completion specification")]
    MissingCompleteArgument(String),

    #[error("{message}")]
    ExecutableFailed { message: String },

    #[error(transparent)]
    Io(#[from] std::io::Error),
}

pub struct ShellInput {
    pub command: String,
    pub args: Vec<String>,
    /// `(path, append)`: `true` for `>>` / `1>>` (append), `false` for `>` / `1>` (overwrite)
    pub standard_output_file: Option<(PathBuf, bool)>,
    /// `(path, append)`: `true` for `2>>` (append), `false` for `2>` (overwrite)
    pub standard_err_file: Option<(PathBuf, bool)>,
}

impl Debug for ShellInput {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ShellInput")
            .field("command", &self.command)
            .field("args", &self.args)
            .field("standard_output_file", &self.standard_output_file)
            .field("standard_err_file", &self.standard_err_file)
            .finish()
    }
}

struct Builder {
    command: String,
    args: Vec<String>,
    standard_output_file: Option<(PathBuf, bool)>,
    standard_err_file: Option<(PathBuf, bool)>,
}

impl Builder {
    fn new(command: String) -> Self {
        Builder {
            command,
            args: Vec::new(),
            standard_output_file: None,
            standard_err_file: None,
        }
    }

    fn standard_output_file(&mut self, standard_output_file: Option<(PathBuf, bool)>) -> &mut Self {
        self.standard_output_file = standard_output_file;
        self
    }

    fn standard_err_file(&mut self, standard_err_file: Option<(PathBuf, bool)>) -> &mut Self {
        self.standard_err_file = standard_err_file;
        self
    }

    fn build(&self) -> ShellInput {
        ShellInput {
            command: self.command.clone(),
            args: self.args.clone(),
            standard_output_file: self.standard_output_file.clone(),
            standard_err_file: self.standard_err_file.clone(),
        }
    }
}

pub fn str_reconstruct(s: &str) -> ShellInput {
    let mut new_s = Vec::new();
    let bytes_str = s.as_bytes();
    let mut idx = 0;
    let len = bytes_str.len();
    while idx < len {
        let ch = bytes_str[idx];

        if ch == b' ' {
            let start_idx = idx;
            while idx + 1 < len && bytes_str[idx + 1] == b' ' {
                idx += 1;
            }
            // Only push a single space if it wasn't leading whitespace
            if start_idx > 0 {
                new_s.push(" ".to_string());
            }
            idx += 1;
        } else {
            new_s.push(escape_delimiter(&mut idx, bytes_str, None));
        }
    }
    if new_s.is_empty() {
        return Builder::new(String::new()).build();
    }
    if new_s.len() == 1 {
        return Builder::new(new_s[0].clone()).build();
    }

    form_shell_input(&new_s)
}

fn form_shell_input(new_s: &[String]) -> ShellInput {
    let mut builder = Builder::new(new_s[0].clone());
    let mut idx = 2;

    // 1. Collect arguments until the first redirection operator
    while idx < new_s.len()
        && !matches!(new_s[idx].as_str(), "1>" | ">" | "1>>" | ">>" | "2>" | "2>>")
    {
        builder.args.push(new_s[idx].clone());
        idx += 1;
    }

    // Drop any trailing separator space immediately before a redirection operator
    if matches!(builder.args.last().map(String::as_str), Some(" ")) {
        builder.args.pop();
    }

    // 2. Parse redirection operators and target paths (supports multiple redirections)
    while idx < new_s.len() {
        match new_s[idx].as_str() {
            "1>" | ">" => {
                idx += 1;
                while idx < new_s.len() && new_s[idx] == " " {
                    idx += 1;
                }
                if idx < new_s.len() {
                    builder.standard_output_file(Some((PathBuf::from(&new_s[idx]), false)));
                    idx += 1;
                }
            }
            "1>>" | ">>" => {
                idx += 1;
                while idx < new_s.len() && new_s[idx] == " " {
                    idx += 1;
                }
                if idx < new_s.len() {
                    builder.standard_output_file(Some((PathBuf::from(&new_s[idx]), true)));
                    idx += 1;
                }
            }
            "2>" => {
                idx += 1;
                while idx < new_s.len() && new_s[idx] == " " {
                    idx += 1;
                }
                if idx < new_s.len() {
                    builder.standard_err_file(Some((PathBuf::from(&new_s[idx]), false)));
                    idx += 1;
                }
            }
            "2>>" => {
                idx += 1;
                while idx < new_s.len() && new_s[idx] == " " {
                    idx += 1;
                }
                if idx < new_s.len() {
                    builder.standard_err_file(Some((PathBuf::from(&new_s[idx]), true)));
                    idx += 1;
                }
            }
            " " => {
                idx += 1;
            }
            _ => {
                if !builder.args.is_empty() {
                    builder.args.push(" ".to_string());
                }
                builder.args.push(new_s[idx].clone());
                idx += 1;
            }
        }
    }

    builder.build()
}

pub fn escape_delimiter(
    idx: &mut usize,
    bytes_str: &[u8],
    delimiter: Option<char>,
) -> String {
    let mut buffer = String::new();
    let mut accept_without_check = false;
    let len = bytes_str.len();
    while *idx < len {
        let ch = bytes_str[*idx];

        if accept_without_check {
            buffer.push(ch as char);
            accept_without_check = false;
        } else if ch == b'\\' && delimiter != Some('\'') {
            accept_without_check = true;
        } else if let Some(delim) = delimiter {
            if ch == delim as u8 {
                *idx += 1; // Consume the closing quote before returning
                return buffer;
            }
            buffer.push(ch as char);
        } else if ch == b'"' || ch == b'\'' {
            *idx += 1; // Advance past the opening quote
            buffer.push_str(&escape_delimiter(idx, bytes_str, Some(ch as char)));
            continue; // `idx` is already positioned right after the closing quote
        } else if ch == b' ' {
            break;
        } else {
            buffer.push(ch as char);
        }
        *idx += 1;
    }

    buffer
}

pub fn find_file_in_paths(paths: &[PathBuf], target_file: &str) -> Option<PathBuf> {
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

pub fn find_executable_in_paths(paths: &[PathBuf], partial_cmd: &str) -> Option<Vec<String>> {
    let mut data = Vec::new();
    for dir in paths {
        if dir.is_dir() {
            for entry in fs::read_dir(dir).unwrap() {
                if entry.is_ok() {
                    let entry = entry.unwrap();
                    let path = entry.path();
                    if (path.is_file())
                        && path.file_name().unwrap().to_str().unwrap().starts_with(partial_cmd) {
                        data.push(path.file_name().unwrap().to_str().unwrap().to_string());
                    } else if (path.is_dir())
                        && path.file_name().unwrap().to_str().unwrap().starts_with(partial_cmd) {
                        data.push(format!("{}/", path.file_name().unwrap().to_str().unwrap()));
                    }
                }
            }
        }
    }
    if data.is_empty() {
        return None;
    }
    data.sort();
    Some(data)
}

pub fn is_executable(path: &Path) -> bool {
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
        use std::os::unix::fs::PermissionsExt;
        metadata.permissions().mode() & 0o111 != 0
    }

    // Fallback for non-Unix platforms (e.g., Windows)
    #[cfg(not(unix))]
    {
        true
    }
}

pub fn redirect_to_stand_output(
    text: impl AsRef<str>,
    file_info: &Option<(PathBuf, bool)>,
) -> Result<(), ShellError> {
    if let Some((file, append)) = file_info {
        if let Some(parent) = file.parent() && !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
        let mut options = OpenOptions::new();
        options.create(true);
        if *append {
            options.append(true);
        } else {
            options.write(true).truncate(true);
        }
        let mut file = options.open(file)?;
        file.write_all(text.as_ref().as_bytes())?;
    } else {
        print!("{}", text.as_ref());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_plain_args_and_redirects() {
        let input = str_reconstruct("echo Hello World");
        assert_eq!(input.command, "echo");
        assert_eq!(input.args, vec!["Hello", " ", "World"]);
        assert_eq!(input.standard_output_file, None);
        assert_eq!(input.standard_err_file, None);

        let input = str_reconstruct("echo Hello > tx.txt");
        assert_eq!(input.command, "echo");
        assert_eq!(input.args, vec!["Hello"]);
        assert_eq!(
            input.standard_output_file,
            Some((PathBuf::from("tx.txt"), false))
        );

        let input = str_reconstruct("echo Hello 1>> out.txt 2>> err.txt");
        assert_eq!(input.command, "echo");
        assert_eq!(input.args, vec!["Hello"]);
        assert_eq!(
            input.standard_output_file,
            Some((PathBuf::from("out.txt"), true))
        );
        assert_eq!(
            input.standard_err_file,
            Some((PathBuf::from("err.txt"), true))
        );

        let input = str_reconstruct("ls 2> err.txt");
        assert_eq!(input.command, "ls");
        assert!(input.args.is_empty());
        assert_eq!(
            input.standard_err_file,
            Some((PathBuf::from("err.txt"), false))
        );
    }

    #[test]
    fn parses_multiple_redirections() {
        let input = str_reconstruct("echo Hello 1> out.txt 2> err.txt");
        assert_eq!(input.command, "echo");
        assert_eq!(input.args, vec!["Hello"]);
        assert_eq!(
            input.standard_output_file,
            Some((PathBuf::from("out.txt"), false))
        );
        assert_eq!(
            input.standard_err_file,
            Some((PathBuf::from("err.txt"), false))
        );

        let input = str_reconstruct("cat file.txt 2>> err.txt 1> out.txt");
        assert_eq!(input.command, "cat");
        assert_eq!(input.args, vec!["file.txt"]);
        assert_eq!(
            input.standard_output_file,
            Some((PathBuf::from("out.txt"), false))
        );
        assert_eq!(
            input.standard_err_file,
            Some((PathBuf::from("err.txt"), true))
        );
    }

    #[test]
    fn redirect_respects_append_and_overwrite() {
        let path = std::env::temp_dir().join("codecrafters_shell_redirect_test.txt");
        let _ = fs::remove_file(&path);

        redirect_to_stand_output("first\n", &Some((path.clone(), false))).unwrap();
        redirect_to_stand_output("second\n", &Some((path.clone(), true))).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "first\nsecond\n");

        redirect_to_stand_output("reset\n", &Some((path.clone(), false))).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "reset\n");

        let _ = fs::remove_file(&path);
    }
}
