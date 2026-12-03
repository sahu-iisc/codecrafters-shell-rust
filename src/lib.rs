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

    #[error("{path} ({command}): {message}")]
    ExecutableFailed {
        path: String,
        command: String,
        message: String,
    },

    #[error(transparent)]
    Io(#[from] std::io::Error),
}

pub struct ShellInput {
    pub command: String,
    pub args: Vec<String>,
    pub standard_output_file: Option<PathBuf>,
    pub standard_err_file: Option<PathBuf>,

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
    if new_s.len() == 1 {
        return ShellInput {
            command: new_s[0].clone(),
            args: Vec::new(),
            standard_output_file: None,
            standard_err_file: None,
        };
    }
    let split_point = new_s.iter().enumerate().position(|(_, s)| s == "1>" || s == ">");

    let standard_output_file = split_point.map(|index| PathBuf::from(&new_s[index + 2]));
    // let standard_err_file = split_point.map(|(i, _)| PathBuf::from(&new_s[i + 2]));

    ShellInput {
        command: new_s[0].clone(),
        args: new_s[2..split_point.unwrap_or(new_s.len() + 1) - 1].to_vec(),
        standard_output_file,
        standard_err_file: None,
    }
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


pub fn redirect_to_stand_output(text: impl AsRef<str>, file: &Option<PathBuf>) -> Result<(), ShellError> {
    if let Some(file) = file {
        if let Some(parent) = file.parent() && !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
        let mut file = OpenOptions::new().create(true).append(true).open(file)?;
        file.write_all(text.as_ref().as_bytes())?;
    } else {
        print!("{}", text.as_ref());
    }
    Ok(())
}
