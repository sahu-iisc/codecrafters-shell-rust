use crate::redirect_to_stand_output;
use once_cell::sync::Lazy;
use std::cell::RefCell;
use std::fmt::{Display, Write as _};
use std::io;
use std::io::Write as _;

thread_local! {
    pub static HISTORY: Lazy<RefCell<Vec<History>>> = Lazy::new(|| {
        let data = Vec::new();
        RefCell::new(data)
    });
}

#[derive(Debug)]
struct History {
    commands: String,
}

impl Display for History {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.commands)
    }
}

pub fn save_history(input: &str) {
    HISTORY.with(|history| {
        history.borrow_mut().push(History { commands: input.to_string() });
    });
}

pub fn load_history(n: Option<&String>) {
    let mut output = String::new();
    let skip_number = n.map(|n| n.parse::<usize>().unwrap_or(0)).unwrap_or(0);
    let mut start_index = 0;

    HISTORY.with(|history| {
        let len = history.borrow().len();
        if skip_number > 0 {
            start_index = len - skip_number;
        }
        history.borrow().iter().skip(start_index).for_each(|history| {
            let _ = writeln!(output, "    {} {}", start_index + 1, history);
            start_index += 1;
        });
    });
    if !output.is_empty() {
        redirect_to_stand_output(&output, &None).expect("Something Went Wrong");
        let _ = io::stdout().flush();
    }
}