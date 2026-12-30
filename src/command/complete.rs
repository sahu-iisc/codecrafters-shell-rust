use crate::{ShellError, ShellInput};
use once_cell::unsync::Lazy;
use std::cell::RefCell;
use std::collections::HashMap;


thread_local! {
    pub static CONFIG: Lazy<RefCell<HashMap<String, String>>> = Lazy::new(|| {
        let map = HashMap::new();
        RefCell::new(map)
    });
}

pub fn run_complete(input: &ShellInput) -> Result<(), ShellError> {
    let flag = input.args.first().unwrap().as_str();
    match flag {
        "-p" => {
            let key = input.args.get(2).unwrap_or(&"".to_string()).clone();
            match CONFIG.with(|config| config.borrow().contains_key(&key)) {
                true => {
                    let path = CONFIG.with(|config| config.borrow().get(&key).unwrap().clone());
                    let output = format!("complete -C '{}' {}", path, key);
                    println!("{}", output);
                }
                false => {
                    return Err(ShellError::MissingCompleteArgument(key));
                }
            }
        }
        "-C" => {
            let value = input.args.get(2).unwrap_or(&"".to_string()).clone();
            let key = input.args.get(4).unwrap_or(&"".to_string()).clone();
            CONFIG.with(|config| config.borrow_mut().insert(key, value));
        }
        "-r" => {
            let key = input.args.get(2).unwrap_or(&"".to_string()).clone();
            CONFIG.with(|config| config.borrow_mut().remove(&key));
        }
        _ => {}
    }
    Ok(())
}