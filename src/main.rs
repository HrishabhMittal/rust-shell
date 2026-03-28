use std::io::{self, Write};
mod cmdline;
fn main() {
    loop {
        let mut buf = String::new();
        print!("$ ");
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut buf).unwrap();
        let cmd = cmdline::parse_cmdline(&buf);
        if cmd.len() == 0 {
            continue;
        }
        match cmd[0].as_str() {
            "exit" => break,
            "echo" => cmdline::echo(cmd),
            "type" => cmdline::r#type(cmd),
            "pwd" => cmdline::pwd(cmd),
            "cd" => cmdline::cd(cmd),
            _ => {
                if let Some(path) = cmdline::executable_path(&cmd[0]) {
                    match cmdline::exec(&path, cmd) {
                        Ok(_) => {}
                        Err(e) => eprintln!("{}", e),
                    };
                } else {
                    println!("{}: command not found", cmd[0]);
                }
            }
        };
    }
}
