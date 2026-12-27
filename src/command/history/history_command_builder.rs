use std::path::PathBuf;

#[derive(Debug)]
pub(crate) struct HistoryCommandArgs {
    pub(crate) read_file: Option<PathBuf>,
    pub(crate) write_file: Option<PathBuf>,
    pub(crate) append_file: Option<PathBuf>,
    pub(crate) limit: Option<usize>,
}

//check crate for builder pattern
pub fn parse_history_args(args: &[String]) -> HistoryCommandArgs {
    let mut iter = args
        .iter()
        .filter(|arg| !arg.trim().is_empty());

    let mut read_file = None;
    let mut write_file = None;
    let mut append_file = None;
    let mut limit = None;
    if let Some(arg) = iter.next() {
        match arg.as_str() {
            "-r" => {
                if let Some(path) = iter.next() {
                    read_file = Some(PathBuf::from(path));
                }
            }
            "-w" => {
                if let Some(path) = iter.next() {
                    write_file = Some(PathBuf::from(path));
                }
            }
            "-a" => {
                if let Some(path) = iter.next() {
                    append_file = Some(PathBuf::from(path));
                }
            }
            arg if arg.parse::<usize>().is_ok() => {
                limit = Some(arg.parse::<usize>().unwrap());
            }
            _ => {}
        }
    }

    HistoryCommandArgs { read_file, write_file, append_file, limit }
}