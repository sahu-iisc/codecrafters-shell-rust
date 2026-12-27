use crate::{ShellError, ShellInput, redirect_to_stand_output};
use once_cell::sync::Lazy;
use std::cell::RefCell;
use std::fmt::{Display, Write as _};
use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

thread_local! {
    pub static HISTORY: Lazy<RefCell<Vec<History>>> = Lazy::new(|| {
        let data = Vec::new();
        RefCell::new(data)
    });
    pub static HISTORY_FILE: Lazy<RefCell<PathBuf>> = Lazy::new(|| {
        let data = PathBuf::new();
        RefCell::new(data)
    });
}

#[derive(Debug)]
struct History {
    commands: String,
}

#[derive(Debug)]
struct HistoryCommandArgs {
    read_file: Option<String>,
    limit: Option<usize>,
    write_file: Option<String>,
}

impl Display for History {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.commands)
    }
}

pub fn save_history(input: &str) {
    HISTORY.with(|history| {
        history.borrow_mut().push(History {
            commands: input.to_string(),
        });
    });

    HISTORY_FILE.with(|file| {
        let path = file.borrow();
        if path.is_file() {
            let _ = redirect_to_stand_output(format!("{input}\n"), &Some((path.clone(), true)));
        }
    });
}

pub fn load_history(input: &ShellInput) -> Result<(), ShellError> {
    let history_command_args = parse_history_args(&input.args);

    if let Some(file_path) = history_command_args.read_file {
        let entries: Vec<String> = load_history_from_file(file_path.as_ref())?;
        for entry in entries {
            save_history(&entry);
        }
        return Ok(());
    }

    if let Some(file_path) = history_command_args.write_file {
        HISTORY.with(|history| {
            history.borrow().iter().for_each(|entry| {
                let _ = redirect_to_stand_output(format!("{entry}\n"), &Some((file_path.clone().parse().unwrap(), true)));
            });
        });
        return Ok(());
    }

    let entries: Vec<String> = HISTORY_FILE.with(|file| {
        let path = file.borrow();
        if path.is_file() {
            load_history_from_file(&path)
        } else {
            Ok(HISTORY.with(|history| {
                history
                    .borrow()
                    .iter()
                    .map(|entry| entry.commands.clone())
                    .collect()
            }))
        }
    })?;

    let mut output = String::new();
    let len = entries.len();
    let start_index = match history_command_args.limit {
        Some(n) => len.saturating_sub(n),
        None => 0,
    };
    for (offset, entry) in entries.iter().skip(start_index).enumerate() {
        let _ = writeln!(output, "{:>5}  {}", start_index + offset + 1, entry);
    }

    if !output.is_empty() || input.standard_output_file.is_some() {
        redirect_to_stand_output(&output, &input.standard_output_file)?;
        if input.standard_output_file.is_none() {
            let _ = io::stdout().flush();
        }
    }
    if input.standard_err_file.is_some() {
        redirect_to_stand_output("", &input.standard_err_file)?;
    }

    Ok(())
}

fn load_history_from_file(file_path: &Path) -> Result<Vec<String>, ShellError> {
    let contents = fs::read_to_string(file_path)?;
    let entries = contents
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(String::from)
        .collect();
    Ok(entries)
}

fn parse_history_args(args: &[String]) -> HistoryCommandArgs {
    let mut iter = args
        .iter()
        .map(String::as_str)
        .filter(|arg| !arg.trim().is_empty());

    let mut read_file = None;
    let mut write_file = None;
    let mut limit = None;

    if let Some(arg) = iter.next() {
        if arg == "-r" {
            if let Some(path) = iter.next() {
                read_file = Some(path.to_string());
            }
        } else if let Ok(n) = arg.parse::<usize>() {
            limit = Some(n);
        } else if arg == "-w" {
            if let Some(path) = iter.next() {
                write_file = Some(path.to_string());
            }
        }
    }

    HistoryCommandArgs { read_file, write_file, limit }
}