use crate::command::complete::CONFIG;
use crate::{find_executable_in_paths, is_executable};
use rustyline::completion::Completer;
use rustyline::highlight::Highlighter;
use rustyline::hint::Hinter;
use rustyline::validate::Validator;
use rustyline::{Context, Helper, Result};
use std::path::PathBuf;
use std::process::Command;

pub struct CommandCompleter {
    pub path: Vec<PathBuf>,
}

impl Helper for CommandCompleter {}
impl Highlighter for CommandCompleter {}
impl Hinter for CommandCompleter {
    type Hint = String;
}

impl Validator for CommandCompleter {}

impl Completer for CommandCompleter {
    type Candidate = String;

    fn complete(
        &self,
        line: &str,
        pos: usize,
        _ctx: &Context<'_>,
    ) -> Result<(usize, Vec<Self::Candidate>)> {
        let up_to_cursor = &line[..pos];

        // Only complete the first word (stop once a space is typed)
        if up_to_cursor.contains(char::is_whitespace) {
            let index_after_last_whitespace = up_to_cursor.rfind(char::is_whitespace).unwrap();
            if let Some(path) = user_registered_script(&up_to_cursor[..index_after_last_whitespace]) {
                return run_command(pos, path);
            }
            return file_dir_completion(index_after_last_whitespace + 1, line);
        }

        let commands = ["echo", "exit"];

        let matches: Vec<String> = commands
            .iter()
            .filter(|cmd| cmd.starts_with(up_to_cursor))
            .map(|&cmd| format!("{} ", cmd)) // adds trailing space upon completion
            .collect();

        if matches.is_empty() {
            let cmd = find_executable_in_paths(&self.path, up_to_cursor);
            if let Some(commands) = cmd {
                return Ok((0, commands.iter().map(|x| format!("{} ", x)).collect()));
            }
        }

        Ok((0, matches))
    }
}

fn user_registered_script(command: &str) -> Option<String> {
    let key = String::from(command);
    if CONFIG.with(|config| config.borrow().contains_key(&key)) {
        let path = CONFIG.with(|config| config.borrow().get(&key).unwrap().clone());
        return Some(path);
    }
    None
}

fn run_command(pos: usize, path: String) -> Result<(usize, Vec<String>)> {
    if !is_executable(path.as_ref()) {
        return Ok((pos, vec![]));
    }
    let cmd = Command::new(path).output()?;
    let output = String::from_utf8_lossy(&cmd.stdout);
    Ok((pos, output.lines().map(|x| format!("{} ", x)).collect()))
}

fn file_dir_completion(start_index: usize, path: &str) -> Result<(usize, Vec<String>)> {
    //find the last back-slash
    let pos_last_back_slash = path[start_index..].rfind('/');
    match pos_last_back_slash {
        Some(index) => {
            let dir = &path[start_index..(start_index + index)];
            let cmd = find_executable_in_paths(&[PathBuf::new().join(dir)], &path[(start_index + index + 1)..]);
            if let Some(commands) = cmd {
                if commands.len() == 1 && !commands.first().unwrap().contains('.') {
                    return Ok((start_index + index + 1, commands.iter().map(|x| x.to_string()).collect()));
                }
                return Ok((start_index + index + 1, commands.iter().map(|x| format!("{} ", x)).collect()));
            }
        }
        None => {
            let pwd = std::env::current_dir()?;
            let cmd = find_executable_in_paths(&[PathBuf::new().join(pwd)], &path[start_index..]);
            if let Some(commands) = cmd {
                if commands.len() == 1 && !commands.first().unwrap().contains('.') {
                    return Ok((start_index, commands.iter().map(|x| x.to_string()).collect()));
                }
                return Ok((start_index, commands.iter().map(|x| format!("{} ", x)).collect()));
            }
        }
    }
    Ok((0, Vec::new()))
}