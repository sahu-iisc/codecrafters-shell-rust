use std::fmt::{Display, Formatter};
#[allow(unused_imports)]
use std::io::{self, Write};

const BUILT_IN_COMMAND: [&str; 3] = ["echo", "exit", "type"];
fn main() {
    let mut buffer = String::new();
    let mut command = "";
    loop{
        print!("$ ");
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut buffer).unwrap();;
        // let argument: Vec<String> = std::env::args().collect();
        command = buffer.trim();
        if command == "exit"{
            break;
        }

        let arguments = command.split_once(' ');

        match arguments{
            Some(("type", state)) => {
                if BUILT_IN_COMMAND.contains(&state){
                    println!("{} is a shell builtin", state);
                } else{
                    println!("{}: not found", state);
                }
            }
            Some(("echo", state)) => {
                println!("{}", state);
            }
            _ => {
                println!("{}: command not found",command);
            }
        }

        io::stdout().flush().unwrap();
        buffer.clear();
    }
}
