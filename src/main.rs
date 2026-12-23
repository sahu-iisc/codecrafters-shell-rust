// #![warn(rust_2018_idioms)]
// #![warn(missing_debug_implementations)]
// #![warn(missing_docs)]

use crate::cat::run_cat;
use crate::cd::run_cd;
use crate::command_completer::CommandCompleter;
use crate::executable::run_executable;
use crate::pwd::run_pwd;
use crate::type_cmd::run_type;
use codecrafters_shell::{ShellError, ShellInput, redirect_to_stand_output, str_reconstruct};
use rustyline::error::ReadlineError;
use rustyline::history::DefaultHistory;
use rustyline::{CompletionType, Config, Editor};
use std::env;
use std::error::Error;
use std::io::{self, Write};
use std::path::PathBuf;
use crate::complete::run_complete;

mod pwd;
mod cd;
mod echo;

mod cat;

mod type_cmd;

mod executable;

mod command_completer;

mod complete;

const EXIT: &str = "exit";


fn main() -> Result<(), Box<dyn Error>> {
    let paths: Vec<PathBuf> = env::var_os("PATH")
        .map(|paths| env::split_paths(&paths).collect())
        .unwrap_or_default();

    let config = Config::builder()
        .completion_type(CompletionType::List)
        .build();

    let mut rl = Editor::with_config(config)?;
    rl.set_helper(Some(CommandCompleter { path: paths.clone() }));

    loop {
        let Some(line) = print_dollar(&mut rl)? else {
            return Ok(());
        };

        let command = line.trim();
        if command == EXIT {
            return Ok(());
        }

        let input: ShellInput = str_reconstruct(command);

        if let Err(e) = match_input_cmd(&paths, &input) {
            redirect_to_stand_output(format!("{e}\n"), &input.standard_err_file)?;
        }
        io::stdout().flush()?;
    }
}

fn match_input_cmd(paths: &[PathBuf], input: &ShellInput) -> Result<(), ShellError> {
    match input.command.as_str() {
        "type" => {
            run_type(paths, input.args.first().unwrap_or(&input.command));
            if input.standard_err_file.is_some() {
                redirect_to_stand_output("", &input.standard_err_file)?;
            }
        }
        "echo" => {
            let mut output = input.args.concat();
            output.push('\n');
            redirect_to_stand_output(output, &input.standard_output_file)?;
            if input.standard_err_file.is_some() {
                redirect_to_stand_output("", &input.standard_err_file)?;
            }
        }
        "pwd" => {
            run_pwd()?;
            if input.standard_err_file.is_some() {
                redirect_to_stand_output("", &input.standard_err_file)?;
            }
        }
        "cd" => {
            run_cd(input.args.first().map(String::as_str))?;
            if input.standard_err_file.is_some() {
                redirect_to_stand_output("", &input.standard_err_file)?;
            }
        }
        "cat" => {
            run_cat(&input)?;
            if input.standard_err_file.is_some() {
                redirect_to_stand_output("", &input.standard_err_file)?;
            }
        }
        "complete" => {
            run_complete(&input)?;
            if input.standard_err_file.is_some() {
                redirect_to_stand_output("", &input.standard_err_file)?;
            }
        }
        _ => {
            run_executable(paths, &input)?;
        }
    }
    Ok(())
}

fn print_dollar(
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
