use std::fmt::{Display, Formatter};

#[derive(Debug, Clone, PartialEq, PartialOrd)]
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

impl Display for ShellCommand {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}