pub mod shell_input;
mod shell_error;

mod command;
pub use crate::shell_error::ShellError;
#[cfg(feature = "cat")]
use crate::command::cat::run_cat;
#[cfg(feature = "cd")]
use crate::command::cd::run_cd;
#[cfg(feature = "type")]
use crate::command::cmd::run_type;
#[cfg(feature = "history")]
pub use crate::command::history::history_command;
use rustyline::error::ReadlineError;
use rustyline::history::DefaultHistory;
use rustyline::{CompletionType, Config, Editor};
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::{env, fs};
pub use shell_input::builder::Builder;
pub use shell_input::shell_command::ShellCommand;
pub use shell_input::shell_input::ShellInput;
pub use crate::command::command_completer::CommandCompleter;
#[cfg(feature = "complete")]
use crate::command::complete::run_complete;
#[cfg(feature = "declare")]
use crate::command::declare::{key_is_present_return_value, load_variable};
use crate::command::executable::run_executable;
#[cfg(feature = "jobs")]
pub use crate::command::job::{run_jobs, check_background_jobs_status};
#[cfg(feature = "pwd")]
use crate::command::pwd::run_pwd;
#[cfg(feature = "history")]
use crate::history_command::load_history;
use crate::shell_input::shell_input::BackgroundTask;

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
        #[cfg(feature = "declare")]
        if new_s[idx].contains('$') {
            let replace_str = replace_dollar(&new_s[idx]);
            if !replace_str.is_empty() {
                builder.args.push(replace_str);
            } else if new_s.get(idx + 1).map(String::as_str) == Some(" ") {
                idx += 1;
            }
        } else {
            builder.args.push(new_s[idx].clone());
        }
        #[cfg(not(feature = "declare"))]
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
                    builder.standard_output_file(Some(FileAppendOrNot {
                        file_name: PathBuf::from(&new_s[idx]),
                        append_allowed: false,
                    }));
                    idx += 1;
                }
            }
            "1>>" | ">>" => {
                idx += 1;
                while idx < new_s.len() && new_s[idx] == " " {
                    idx += 1;
                }
                if idx < new_s.len() {
                    builder.standard_output_file(Some(FileAppendOrNot {
                        file_name: PathBuf::from(&new_s[idx]),
                        append_allowed: true,
                    }));
                    idx += 1;
                }
            }
            "2>" => {
                idx += 1;
                while idx < new_s.len() && new_s[idx] == " " {
                    idx += 1;
                }
                if idx < new_s.len() {
                    builder.standard_err_file(Some(FileAppendOrNot {
                        file_name: PathBuf::from(&new_s[idx]),
                        append_allowed: false,
                    }));
                    idx += 1;
                }
            }
            "2>>" => {
                idx += 1;
                while idx < new_s.len() && new_s[idx] == " " {
                    idx += 1;
                }
                if idx < new_s.len() {
                    builder.standard_err_file(Some(FileAppendOrNot {
                        file_name: PathBuf::from(&new_s[idx]),
                        append_allowed: true,
                    }));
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
    if new_s[new_s.len() - 1] == "&" {
        builder.background = BackgroundTask(true);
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
    file_present: &Option<FileAppendOrNot>,
) -> Result<(), ShellError> {
    if let Some(file) = file_present {
       let mut file = create_file_option(file)?;
        file.write_all(text.as_ref().as_bytes())?;
    } else {
        print!("{}", text.as_ref());
    }
    Ok(())
}


#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct FileAppendOrNot {
    pub file_name: PathBuf,
    pub append_allowed: bool,
}

pub fn write_buffer_to_file(buffer: Vec<String>, file_info: FileAppendOrNot) -> Result<(), ShellError> {
    let mut file = create_file_option(&file_info)?;
    if !buffer.is_empty() {
        file.write_all(format!("{}\n", buffer.join("\n")).as_bytes())?;
    }
    Ok(())
}

fn create_file_option(file_info: &FileAppendOrNot) -> Result<File, ShellError> {
    if let Some(parent) = file_info.file_name.parent() && !parent.as_os_str().is_empty() {
        fs::create_dir_all(parent)?;
    }
    let mut options = OpenOptions::new();
    options.create(true);
    if file_info.append_allowed {
        options.append(true);
    } else {
        options.write(true).truncate(true);
    }
    let file = options.open(&file_info.file_name)?;
    Ok(file)
}

pub fn match_input_cmd(paths: &[PathBuf], input: &mut ShellInput) -> Result<(), ShellError> {
    match &input.command {
        #[cfg(feature = "type")]
        ShellCommand::Type => {
            let target = input
                .args
                .first()
                .map(|arg| ShellCommand::parse(arg))
                .unwrap_or_else(|| input.command.clone());
            run_type(paths, &target);
            if input.standard_err_file.is_some() {
                redirect_to_stand_output("", &input.standard_err_file)?;
            }
        }
        #[cfg(feature = "echo")]
        ShellCommand::Echo => {
            let mut output = input.args.concat();
            output.push('\n');
            redirect_to_stand_output(output, &input.standard_output_file)?;
            if input.standard_err_file.is_some() {
                redirect_to_stand_output("", &input.standard_err_file)?;
            }
        }
        #[cfg(feature = "pwd")]
        ShellCommand::Pwd => {
            run_pwd()?;
            if input.standard_err_file.is_some() {
                redirect_to_stand_output("", &input.standard_err_file)?;
            }
        }
        #[cfg(feature = "cd")]
        ShellCommand::Cd => {
            run_cd(input.args.first().map(String::as_str))?;
            if input.standard_err_file.is_some() {
                redirect_to_stand_output("", &input.standard_err_file)?;
            }
        }
        #[cfg(feature = "cat")]
        ShellCommand::Cat => {
            run_cat(input)?;
            if input.standard_err_file.is_some() {
                redirect_to_stand_output("", &input.standard_err_file)?;
            }
        }
        #[cfg(feature = "complete")]
        ShellCommand::Complete => {
            run_complete(input)?;
            if input.standard_err_file.is_some() {
                redirect_to_stand_output("", &input.standard_err_file)?;
            }
        }
        ShellCommand::Executable(_) => {
            run_executable(paths, input)?;
        }
        #[cfg(feature = "jobs")]
        ShellCommand::Jobs => {
            run_jobs(input)?;
        }
        #[cfg(feature = "history")]
        ShellCommand::History => {
            load_history(input)?;
        }
        #[cfg(feature = "declare")]
        ShellCommand::Declare => {
            load_variable(input)?;
        }
        ShellCommand::Exit => {}
    }
    Ok(())
}

pub fn print_dollar(
    rl: &mut Editor<CommandCompleter, DefaultHistory>,
) -> Result<Option<String>, ReadlineError> {
    loop {
        match rl.readline("$ ") {
            Ok(line) => return Ok(Some(line)),
            Err(ReadlineError::Interrupted) => continue,
            Err(ReadlineError::Eof) => return Ok(None),
            Err(err) => return Err(err),
        }
    }
}

#[cfg(feature = "declare")]
fn replace_dollar(s: &str) -> String {
    let (str_before_dollar, str_after_dollar) = s.split_once('$').unwrap();
    let temporary_str: Vec<&str> = str_after_dollar.split('$').collect();
    let new_array: Vec<String> = temporary_str
        .iter()
        .map(|part| {
            if let Some(rest) = part.strip_prefix('{') {
                if let Some((var_name, suffix)) = rest.split_once('}') {
                    return match key_is_present_return_value(var_name) {
                        Some(val) => format!("{val}{suffix}"),
                        None => suffix.to_string(),
                    };
                }
                return format!("${part}");
            }

            if let Some(value) = key_is_present_return_value(part) {
                return value.to_string();
            }
            "".to_string()
        })
        .collect();
    format!("{}{}", str_before_dollar, new_array.join(""))
}

pub fn load_path_variables() -> Vec<PathBuf> {
    let paths: Vec<PathBuf> = env::var_os("PATH")
        .map(|paths| env::split_paths(&paths).collect())
        .unwrap_or_default();
    paths
}

#[cfg(feature = "history")]
pub fn load_hist_file_data() -> Option<PathBuf> {
    env::var_os("HISTFILE").map(PathBuf::from)
}

pub fn read_line() -> Result<Editor<CommandCompleter, DefaultHistory>, ReadlineError> {
    let config = Config::builder()
        .completion_type(CompletionType::List)
        .build();
    let mut rl = Editor::with_config(config)?;
    rl.set_helper(Some(CommandCompleter { path: load_path_variables() }));
    Ok(rl)
}