// #![warn(rust_2018_idioms)]
// #![warn(missing_debug_implementations)]
// #![warn(missing_docs)]

#[cfg(feature = "jobs")]
use codecrafters_shell::check_background_jobs_status;
#[cfg(feature = "history")]
use codecrafters_shell::history_command::{save_history, save_history_file_path};
#[cfg(feature = "history")]
use codecrafters_shell::load_hist_file_data;
use codecrafters_shell::shell_input::shell_command::ShellCommand;
use codecrafters_shell::{ShellInput, load_path_variables, read_line, redirect_to_stand_output, str_reconstruct};
use std::error::Error;
use std::io::{self, Write};

fn main() -> Result<(), Box<dyn Error>> {
    let paths = load_path_variables();
    #[cfg(feature = "history")]
    if let Some(hist_file_path) = load_hist_file_data() {
        save_history_file_path(hist_file_path);
    }
    let mut rl = read_line()?;
    loop {
        #[cfg(feature = "jobs")]
        check_background_jobs_status();
        let Some(line) = codecrafters_shell::print_dollar(&mut rl)? else {
            return Ok(());
        };

        match line.trim() {
            command if !command.is_empty() => {
                let mut input: ShellInput = str_reconstruct(command);
                #[cfg(feature = "history")]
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
            _ => { continue }
        }
    }
    Ok(())
}



