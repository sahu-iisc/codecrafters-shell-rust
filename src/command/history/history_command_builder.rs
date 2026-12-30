use std::path::PathBuf;

#[derive(Debug, Clone, Default, PartialEq, PartialOrd)]
pub(crate) struct HistoryCommandArgs {
    pub(crate) file_and_operation: Option<(Operation, PathBuf)>,
    pub(crate) limit: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Default)]
pub(crate) enum Operation {
    #[default]
    None,
    Read,
    Write,
    Append,
}

//check crate for builder pattern
pub fn parse_history_args(args: &[String]) -> HistoryCommandArgs {
    let mut iter = args
        .iter()
        .filter(|arg| !arg.trim().is_empty());

    let mut history_commands_args = HistoryCommandArgs::default();

    if let Some(arg) = iter.next() {
        match arg.as_str() {
            "-r"  => {
                if let Some(path) = iter.next() {
                    history_commands_args.file_and_operation = Some((Operation::Read, PathBuf::from(path)));
                }
            }
            "-w" => {
                if let Some(path) = iter.next() {
                    history_commands_args.file_and_operation = Some((Operation::Write, PathBuf::from(path)));
                }
            }
            "-a" => {
                if let Some(path) = iter.next() {
                    history_commands_args.file_and_operation = Some((Operation::Append, PathBuf::from(path)));
                }
            }
            arg if arg.parse::<usize>().is_ok() => {
                history_commands_args.limit = Some(arg.parse::<usize>().unwrap());
            }
            _ => {}
        }
    }

    history_commands_args
}