use rustyline::completion::{Completer, Pair};
use rustyline::{Context, Helper, Result};
use rustyline::highlight::Highlighter;
use rustyline::hint::Hinter;
use rustyline::validate::Validator;

pub(crate) struct CommandCompleter;

impl Helper for CommandCompleter {}
impl Highlighter for CommandCompleter {}
impl Hinter for CommandCompleter { type Hint = String; }

impl Validator for CommandCompleter {
    
}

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

        Ok((0, matches))
    }
}