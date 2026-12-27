use crate::command::history::history_command_builder::{HistoryCommandArgs, parse_history_args};
use crate::{ShellError, ShellInput, redirect_to_stand_output};
use std::cell::RefCell;
use std::fmt::Display;
use std::fmt::Write as _;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::{fs, io};

thread_local! {
    pub static HISTORY: RefCell<Vec<History>> = const { RefCell::new(Vec::new()) };
    pub static HISTORY_FILE: RefCell<PathBuf> = const { RefCell::new(PathBuf::new()) };
    pub static LAST_CHECKPOINT: RefCell<usize> = const { RefCell::new(0) };
}

#[derive(Debug)]
struct History {
    commands: String,
}

impl Display for History {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.commands)
    }
}

pub fn save_history_file_path(path: PathBuf) {
    HISTORY_FILE.with(|file| {
        *file.borrow_mut() = path;
    });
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
        for mut entry in entries {
            save_history(entry.as_mut());
        }
        return Ok(());
    }

    if let Some(file_path) = history_command_args.write_file {
        HISTORY.with(|history| {
            history.borrow().iter().for_each(|entry| {
                let _ = redirect_to_stand_output(format!("{entry}\n"), &Some((file_path.clone(), true)));
            });
        });
        return Ok(());
    }

    if let Some(file_path) = history_command_args.append_file {
        let entries: Vec<String> = load_history_from_memory(Some(LAST_CHECKPOINT.with(|checkpoint| { *checkpoint.borrow() })));
        entries.iter().for_each(|entry| {
            let _ = redirect_to_stand_output(format!("{entry}\n"), &Some((file_path.clone(), true)));
        });
        LAST_CHECKPOINT.with(|checkpoint| { *checkpoint.borrow_mut() = entries.len() });
        return Ok(());
    }

    let entries: Vec<String> = load_history_data()?;

    print_history_data(&input, history_command_args, entries)
}

fn print_history_data(input: &&ShellInput, history_command_args: HistoryCommandArgs, entries: Vec<String>) -> Result<(), ShellError> {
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

    Ok(())
}

fn load_history_data() -> Result<Vec<String>, ShellError> {
    HISTORY_FILE.with(|file| {
        let path = file.borrow();
        if path.is_file() {
            load_history_from_file(&path)
        } else {
            Ok(load_history_from_memory(None))
        }
    })
}

fn load_history_from_memory(skip_index: Option<usize>) -> Vec<String> {
    HISTORY.with(|history| {
        history
            .borrow()
            .iter()
            .skip(skip_index.unwrap_or(0))
            .map(|entry| entry.commands.clone())
            .collect()
    })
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