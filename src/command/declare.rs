use crate::ShellError::InvalidName;
use crate::{ShellError, ShellInput, redirect_to_stand_output};
use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::{self, Write as _};

thread_local! {
    pub static STORED_VARIABLES: RefCell<HashMap<VariableName, String>> =
        RefCell::new(HashMap::new());
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VariableName(pub String);

#[derive(Debug)]
struct DeclareCommand {
    variable_name: VariableName,
    variable_value: Option<String>,
    load_flag: bool,
}

pub fn load_variable(input: &ShellInput) -> Result<(), ShellError> {
    let declare_cmd = build_declare_cmd(&input.args)?;
    let mut output = String::new();
    if declare_cmd.load_flag {
        STORED_VARIABLES.with(|stored_variables| {
            let stored_variables = stored_variables.borrow();
            if let Some(value) = stored_variables.get(&declare_cmd.variable_name) {
                let _ = writeln!(
                    output,
                    "declare -- {}=\"{}\"",
                    declare_cmd.variable_name.0, value
                );
                Ok(())
            } else {
                Err(ShellError::DeclareNotFound(declare_cmd.variable_name.0))
            }
        })?;
    } else {
        STORED_VARIABLES.with(|stored_variables| {
            let mut stored_variables = stored_variables.borrow_mut();
            match declare_cmd.variable_value {
                Some(value) => {
                    stored_variables.insert(declare_cmd.variable_name, value);
                }
                None => {
                    stored_variables
                        .entry(declare_cmd.variable_name)
                        .or_default();
                }
            }
        });
    }

    if !output.is_empty() || input.standard_output_file.is_some() {
        redirect_to_stand_output(&output, &input.standard_output_file)?;
        if input.standard_output_file.is_none() {
            let _ = io::stdout().flush();
        }
    }

    Ok(())
}

fn build_declare_cmd(args: &[String]) -> Result<DeclareCommand, ShellError> {
    let mut iter = args.iter().filter(|arg| !arg.trim().is_empty());

    let mut variable_name = VariableName(String::new());
    let mut variable_value = None;
    let mut load_flag = false;

    if let Some(arg) = iter.next() {
        match arg.as_str() {
            "-p" => {
                load_flag = true;
                if let Some(name) = iter.next() {
                    variable_name = VariableName(name.to_string());
                }
            }
            _ => {
                if let Some((name, value)) = arg.split_once('=') {
                    if !name
                        .chars()
                        .next()
                        .is_some_and(|c| c == '_' || c.is_alphabetic()) || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                    {
                        return Err(InvalidName(name.to_string(), value.to_string()));
                    }
                    variable_name = VariableName(name.to_string());
                    variable_value = Some(value.to_string());
                }
            }
        }
    }

    Ok(DeclareCommand {
        variable_name,
        variable_value,
        load_flag,
    })
}

pub fn key_is_present_return_value(key: &str) -> Option<String> {
    STORED_VARIABLES.with(|stored_variables| {
        let stored_variables = stored_variables.borrow();
        stored_variables.get(&VariableName(key.to_string())).cloned()
    })
}
