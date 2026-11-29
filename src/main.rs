use std::fmt::{Display, Formatter};
#[allow(unused_imports)]
use std::io::{self, Write};

struct Command{
    first_argument: String
}

impl<'a> Display for Command{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: command not found", self.first_argument)
    }
}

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
