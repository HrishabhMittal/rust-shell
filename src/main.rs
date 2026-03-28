use std::io::{self, Write};

fn parse_cmdline(str: &str) -> Vec<&str> {
    str.trim().split(' ').collect()
}

fn main() {
    loop {
        let mut buf = String::new();
        print!("$ ");
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut buf).unwrap();
        let cmd = parse_cmdline(&buf);
        if cmd.len()==0 {
            continue;
        }
        match cmd[0] {
            "exit" => break,
            "echo" => {
                for i in 1..cmd.len() {
                    print!("{} ",cmd[i]);
                }
                println!();
            },
            _ => println!("\"{}\": command not found", cmd[0]),
        };
    }
}
