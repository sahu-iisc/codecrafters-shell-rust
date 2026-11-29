#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    // TODO: Uncomment the code below to pass the first stage
    print!("$ ");
    io::stdout().flush().unwrap();
    let argument = std::env::args().take(2).next();

    print!("{{{0}}}: command not found", argument.unwrap());
    io::stdout().flush().unwrap();
}
