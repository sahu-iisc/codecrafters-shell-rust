// #![warn(rust_2018_idioms)]
// #![warn(missing_debug_implementations)]
// #![warn(missing_docs)]

use codecrafters_shell::{CommandCompleter, ShellCommand, ShellInput, check_background_jobs_status, redirect_to_stand_output, str_reconstruct};

use codecrafters_shell::history_command::{save_history, save_history_file_path};
use rustyline::{CompletionType, Config, Editor};
use std::env;
use std::error::Error;
use std::io::{self, Write};
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn Error>> {
    let paths: Vec<PathBuf> = env::var_os("PATH")
        .map(|paths| env::split_paths(&paths).collect())
        .unwrap_or_default();
    if let Some(histfile) = env::var_os("HISTFILE").map(PathBuf::from) {
        save_history_file_path(histfile);
    }

    let config = Config::builder()
        .completion_type(CompletionType::List)
        .build();

    let mut rl = Editor::with_config(config)?;
    rl.set_helper(Some(CommandCompleter { path: paths.clone() }));
    rl.save_history("history.txt")?;

    loop {
        check_background_jobs_status();
        let Some(line) = codecrafters_shell::print_dollar(&mut rl)? else {
            return Ok(());
        };

        let command = line.trim();
        if command.is_empty() {
            continue;
        }
        let mut input: ShellInput = str_reconstruct(command);
        save_history(command);
        rl.add_history_entry(command)?;
        if input.command == ShellCommand::Exit {
            return Ok(());
        }

        if let Err(e) = codecrafters_shell::match_input_cmd(&paths, &mut input) {
            redirect_to_stand_output(format!("{e}\n"), &input.standard_err_file)?;
        }
        io::stdout().flush()?;
    }
}

