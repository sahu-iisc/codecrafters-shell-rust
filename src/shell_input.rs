use std::fmt::{Debug, Display, Formatter};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShellCommand {
    Type,
    Cat,
    Cd,
    Complete,
    Pwd,
    Echo,
    Executable(String),
    Exit,
    Jobs,
    History,
    Declare,
}

impl ShellCommand {
    pub fn parse(command: &str) -> Self {
        match command {
            "type" => ShellCommand::Type,
            "cat" => ShellCommand::Cat,
            "cd" => ShellCommand::Cd,
            "complete" => ShellCommand::Complete,
            "pwd" => ShellCommand::Pwd,
            "echo" => ShellCommand::Echo,
            "exit" => ShellCommand::Exit,
            "jobs" => ShellCommand::Jobs,
            "history" => ShellCommand::History,
            "declare" => ShellCommand::Declare,
            other => ShellCommand::Executable(other.to_string()),
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            ShellCommand::Type => "type",
            ShellCommand::Cat => "cat",
            ShellCommand::Cd => "cd",
            ShellCommand::Complete => "complete",
            ShellCommand::Pwd => "pwd",
            ShellCommand::Echo => "echo",
            ShellCommand::Exit => "exit",
            ShellCommand::Jobs => "jobs",
            ShellCommand::History => "history",
            ShellCommand::Declare => "declare",
            ShellCommand::Executable(name) => name.as_str(),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackgroundTask(pub bool);

impl Display for BackgroundTask {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        if self.0 {
            f.write_str("&")
        } else {
            Ok(())
        }
    }
}

impl Display for ShellCommand {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}


#[derive(Clone)]
pub struct ShellInput {
    pub command: ShellCommand,
    pub args: Vec<String>,
    /// `(path, append)`: `true` for `>>` / `1>>` (append), `false` for `>` / `1>` (overwrite)
    pub standard_output_file: Option<(PathBuf, bool)>,
    /// `(path, append)`: `true` for `2>>` (append), `false` for `2>` (overwrite)
    pub standard_err_file: Option<(PathBuf, bool)>,
    pub background: BackgroundTask,
}

impl Debug for ShellInput {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ShellInput")
            .field("command", &self.command)
            .field("args", &self.args)
            .field("standard_output_file", &self.standard_output_file)
            .field("standard_err_file", &self.standard_err_file)
            .field("background", &self.background)
            .finish()
    }
}

pub struct Builder {
    command: ShellCommand,
    pub args: Vec<String>,
    standard_output_file: Option<(PathBuf, bool)>,
    standard_err_file: Option<(PathBuf, bool)>,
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

    pub fn standard_output_file(&mut self, standard_output_file: Option<(PathBuf, bool)>) -> &mut Self {
        self.standard_output_file = standard_output_file;
        self
    }

    pub fn standard_err_file(&mut self, standard_err_file: Option<(PathBuf, bool)>) -> &mut Self {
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