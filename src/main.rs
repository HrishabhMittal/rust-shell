#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    loop {
        let mut buf = String::new();
        print!("$ ");
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut buf).unwrap();
        match buf.trim() {
            "exit" => break,
            _ => println!("{}: command not found", buf.trim())
        };
    }
}
