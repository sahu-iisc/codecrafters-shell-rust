use codecrafters_shell::find_executable_in_paths;
use rustyline::completion::{Completer, Pair};
use rustyline::highlight::Highlighter;
use rustyline::hint::Hinter;
use rustyline::validate::Validator;
use rustyline::{Context, Helper, Result};
use std::path::PathBuf;

pub(crate) struct CommandCompleter {
    pub(crate) path: Vec<PathBuf>,
}

impl Helper for CommandCompleter {}
impl Highlighter for CommandCompleter {}
impl Hinter for CommandCompleter { type Hint = String; }

impl Validator for CommandCompleter {}

impl Completer for CommandCompleter {
    type Candidate = Pair;

    fn complete(
        &self,
        line: &str,
        pos: usize,
        _ctx: &Context<'_>,
    ) -> Result<(usize, Vec<Pair>)> {
        let up_to_cursor = &line[..pos];

        // Only complete the first word (stop once a space is typed)
        if up_to_cursor.contains(char::is_whitespace) {
            return Ok((pos, Vec::new()));
        }

        let commands = ["echo", "exit"];

        let matches: Vec<Pair> = commands
            .iter()
            .filter(|cmd| cmd.starts_with(up_to_cursor))
            .map(|&cmd| Pair {
                display: cmd.to_string(),
                replacement: format!("{} ", cmd), // adds trailing space upon completion
            })
            .collect();

        if matches.is_empty() {
            let cmd = find_executable_in_paths(&self.path, up_to_cursor);
            if let Some(commands) = cmd {
                return Ok((0, commands.iter().map(|x| Pair {
                    display: x.to_string(),
                    replacement: format!("{} ", x),
                }).collect()));
            }
        }

        Ok((0, matches))
    }
}