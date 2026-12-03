// #![warn(rust_2018_idioms)]
// #![warn(missing_debug_implementations)]
// #![warn(missing_docs)]

use crate::cat::run_cat;
use crate::cd::run_cd;
use crate::executable::run_executable;
use crate::pwd::run_pwd;
use crate::type_cmd::run_type;
use codecrafters_shell::{ShellError, ShellInput, redirect_to_stand_output, str_reconstruct};
use std::env;
use std::io::{self, Write};
use std::path::PathBuf;

mod pwd;
mod cd;
mod echo;

mod cat;

mod type_cmd;

mod executable;

const EXIT: &str = "exit";


fn main() -> Result<(), ShellError> {
    let paths: Vec<PathBuf> = env::var_os("PATH")
        .map(|paths| env::split_paths(&paths).collect())
        .unwrap_or_default();

    let mut buffer = String::new();

    loop {
        if print_dollar(&mut buffer)? == 0 {
            return Ok(());
        }

        let command = buffer.trim();
        if command == EXIT {
            return Ok(());
        }

        let input: ShellInput = str_reconstruct(command);

        if let Err(e) = match_input_cmd(&paths, &input) {
            redirect_to_stand_output(format!("{e}\n"), &input.standard_err_file)?;
        }
        io::stdout().flush()?;
        buffer.clear();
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
        _ => {
            run_executable(paths, &input)?;
        }
    }
    Ok(())
}

fn print_dollar(buffer: &mut String) -> Result<usize, ShellError> {
    print!("$ ");
    io::stdout().flush()?;
    Ok(io::stdin().read_line(buffer)?)
}
