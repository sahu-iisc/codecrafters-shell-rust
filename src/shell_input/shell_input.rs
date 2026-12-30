use crate::{FileAppendOrNot, ShellCommand};
use std::fmt::{Debug, Display, Formatter};

#[derive(Clone, PartialEq, PartialOrd)]
pub struct ShellInput {
    pub command: ShellCommand,
    pub args: Vec<String>,
    /// `(path, append)`: `true` for `>>` / `1>>` (append), `false` for `>` / `1>` (overwrite)
    pub standard_output_file: Option<FileAppendOrNot>,
    /// `(path, append)`: `true` for `2>>` (append), `false` for `2>` (overwrite)
    pub standard_err_file: Option<FileAppendOrNot>,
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

#[derive(Debug, Clone, PartialEq, PartialOrd)]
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
