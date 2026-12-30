use std::fmt::{Display, Formatter};

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub enum ShellCommand {
    #[cfg(feature = "type")]
    Type,
    #[cfg(feature = "cat")]
    Cat,
    #[cfg(feature = "cd")]
    Cd,
    #[cfg(feature = "complete")]
    Complete,
    #[cfg(feature = "pwd")]
    Pwd,
    #[cfg(feature = "echo")]
    Echo,
    Executable(String),
    Exit,
    #[cfg(feature = "jobs")]
    Jobs,
    #[cfg(feature = "history")]
    History,
    #[cfg(feature = "declare")]
    Declare,
}

impl ShellCommand {
    pub fn parse(command: &str) -> Self {
        match command {
            #[cfg(feature = "type")]
            "type" => ShellCommand::Type,
            #[cfg(feature = "cat")]
            "cat" => ShellCommand::Cat,
            #[cfg(feature = "cd")]
            "cd" => ShellCommand::Cd,
            #[cfg(feature = "complete")]
            "complete" => ShellCommand::Complete,
            #[cfg(feature = "pwd")]
            "pwd" => ShellCommand::Pwd,
            #[cfg(feature = "echo")]
            "echo" => ShellCommand::Echo,
            "exit" => ShellCommand::Exit,
            #[cfg(feature = "jobs")]
            "jobs" => ShellCommand::Jobs,
            #[cfg(feature = "history")]
            "history" => ShellCommand::History,
            #[cfg(feature = "declare")]
            "declare" => ShellCommand::Declare,
            other => ShellCommand::Executable(other.to_string()),
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            #[cfg(feature = "type")]
            ShellCommand::Type => "type",
            #[cfg(feature = "cat")]
            ShellCommand::Cat => "cat",
            #[cfg(feature = "cd")]
            ShellCommand::Cd => "cd",
            #[cfg(feature = "complete")]
            ShellCommand::Complete => "complete",
            #[cfg(feature = "pwd")]
            ShellCommand::Pwd => "pwd",
            #[cfg(feature = "echo")]
            ShellCommand::Echo => "echo",
            ShellCommand::Exit => "exit",
            #[cfg(feature = "jobs")]
            ShellCommand::Jobs => "jobs",
            #[cfg(feature = "history")]
            ShellCommand::History => "history",
            #[cfg(feature = "declare")]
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