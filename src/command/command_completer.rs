#[cfg(feature = "complete")]
use crate::command::complete::CONFIG;
use crate::find_executable_in_paths;
#[cfg(feature = "complete")]
use crate::is_executable;
use rustyline::completion::Completer;
use rustyline::highlight::Highlighter;
use rustyline::hint::Hinter;
use rustyline::validate::Validator;
use rustyline::{Context, Helper, Result};
use std::path::PathBuf;
#[cfg(feature = "complete")]
use std::process::Command;

#[derive(Debug, Clone, Default, PartialEq, PartialOrd)]
pub struct CommandCompleter {
    pub path: Vec<PathBuf>,
}

#[cfg(feature = "complete")]
struct ScriptInput {
    command: String,
    argument_one: String,
    argument_two: String,
    script_path: String,
    comp_line: String,
    comp_point: String,
}

#[cfg(feature = "complete")]
impl ScriptInput {
    fn new(line: &str, pos: usize, script_path: String) -> Self {
        let up_to_cursor = &line[..pos];
        let words: Vec<&str> = up_to_cursor.split_whitespace().collect();
        let command = words.first().copied().unwrap_or_default().to_string();

        let (argument_one, argument_two) = if up_to_cursor.ends_with(char::is_whitespace) {
            (
                String::new(),
                words.last().copied().unwrap_or_default().to_string(),
            )
        } else {
            let cur = words.last().copied().unwrap_or_default().to_string();
            let prev = words
                .len()
                .checked_sub(2)
                .and_then(|i| words.get(i))
                .copied()
                .unwrap_or_default()
                .to_string();
            (cur, prev)
        };

        Self {
            command,
            argument_one,
            argument_two,
            script_path,
            comp_line: line.to_string(),
            comp_point: pos.to_string(),
        }
    }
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
            #[cfg(feature = "complete")]
            if let Some(script_path) = user_registered_script(up_to_cursor) {
                let script_input = ScriptInput::new(line, pos, script_path);
                return run_command(index_after_last_whitespace + 1, script_input);
            }
            return file_dir_completion(index_after_last_whitespace + 1, line);
        }

        let commands: &[&str] = &[
            #[cfg(feature = "echo")]
            "echo",
            "exit",
        ];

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

#[cfg(feature = "complete")]
fn user_registered_script(command: &str) -> Option<String> {
    let key = command.split_whitespace().next()?;
    CONFIG.with(|config| config.borrow().get(key).cloned())
}

#[cfg(feature = "complete")]
fn run_command(replace_start: usize, script_input: ScriptInput) -> Result<(usize, Vec<String>)> {
    if !is_executable(script_input.script_path.as_ref()) {
        return Ok((replace_start, vec![]));
    }
    let cmd = Command::new(&script_input.script_path)
        .args([
            &script_input.command,
            &script_input.argument_one,
            &script_input.argument_two,
        ])
        .env("COMP_LINE", &script_input.comp_line)
        .env("COMP_POINT", &script_input.comp_point)
        .output()?;
    let output = String::from_utf8_lossy(&cmd.stdout);
    Ok((
        replace_start,
        output.lines().map(|x| format!("{} ", x)).collect(),
    ))
}

fn file_dir_completion(start_index: usize, path: &str) -> Result<(usize, Vec<String>)> {
    let (search_dir, replace_start) = match path[start_index..].rfind('/') {
        Some(index) => {
            let dir = &path[start_index..=start_index + index];
            (PathBuf::from(dir), start_index + index + 1)
        }
        None => (std::env::current_dir()?, start_index),
    };

    let partial = &path[replace_start..];
    let Some(commands) = find_executable_in_paths(&[search_dir], partial) else {
        return Ok((0, Vec::new()));
    };

    let candidates = if commands.len() == 1 && !commands[0].contains('.') {
        commands
    } else {
        commands.into_iter().map(|x| format!("{x} ")).collect()
    };

    Ok((replace_start, candidates))
}