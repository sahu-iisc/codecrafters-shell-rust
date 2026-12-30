use crate::shell_input::shell_input::{BackgroundTask, ShellInput};
use crate::{FileAppendOrNot, ShellCommand};

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub struct Builder {
    command: ShellCommand,
    pub args: Vec<String>,
    standard_output_file: Option<FileAppendOrNot>,
    standard_err_file: Option<FileAppendOrNot>,
    pub(crate) background: BackgroundTask,
}

impl Builder {
    pub fn new(command: impl AsRef<str>) -> Self {
        Builder {
            command: ShellCommand::parse(command.as_ref()),
            args: Vec::new(),
            standard_output_file: None,
            standard_err_file: None,
            background: BackgroundTask(false),
        }
    }

    pub fn standard_output_file(&mut self, standard_output_file: Option<FileAppendOrNot>) -> &mut Self {
        self.standard_output_file = standard_output_file;
        self
    }

    pub fn standard_err_file(&mut self, standard_err_file: Option<FileAppendOrNot>) -> &mut Self {
        self.standard_err_file = standard_err_file;
        self
    }

    pub fn build(&self) -> ShellInput {
        ShellInput {
            command: self.command.clone(),
            args: self.args.clone(),
            standard_output_file: self.standard_output_file.clone(),
            standard_err_file: self.standard_err_file.clone(),
            background: self.background.clone(),
        }
    }
}