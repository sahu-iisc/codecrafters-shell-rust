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
    loop{
        print!("$ ");
        io::stdout().flush().unwrap();
        let mut buffer = String::new();
        io::stdin().read_line(&mut buffer).unwrap();;
        // let argument: Vec<String> = std::env::args().collect();

        println!("{}: command not found",buffer.trim());
        io::stdout().flush().unwrap();
    }
}
