use is_executable::IsExecutable;
use std::{env::args, io::{self, Write}, os::unix::process::CommandExt};

fn parse_cmdline(str: &str) -> Vec<&str> {
    str.trim().split(' ').collect()
}
fn echo(cmd: Vec<&str>) {
    for i in 1..cmd.len() {
        print!("{} ", cmd[i]);
    }
    println!();
}
fn r#type(cmd: Vec<&str>) {
    for i in 1..cmd.len() {
        match cmd[i] {
            "exit" | "type" | "echo" => println!("{} is a shell builtin", cmd[i]),
            _ => match executable_path(cmd[i]) {
                Some(path) => println!("{} is {}", cmd[i], path),
                None => println!("{}: not found", cmd[i]),
            },
        }
    }
}
fn executable_path(arg: &str) -> Option<String> {
    let Some(paths) = std::env::var_os("PATH") else {
        println!("The environment variable `PATH` is not defined");
        return None;
    };
    for dir_path in std::env::split_paths(&paths) {
        let Ok(dir) = std::fs::read_dir(dir_path) else {
            continue;
        };
        for dir_entry in dir {
            let dir_entry = dir_entry.unwrap();
            let path = dir_entry.path();
            if dir_entry.file_name() == arg && path.is_executable() {
                return Some(path.to_string_lossy().to_string());
            }
        }
    }
    return None;
}
fn exec(path: &str,argv: Vec<&str>) -> anyhow::Result<()> {
    let mut child = std::process::Command::new(path).arg0(&argv[0]).args(&argv[1..]).spawn()?;
    child.wait()?;
    Ok(())
}
fn main() {
    loop {
        let mut buf = String::new();
        print!("$ ");
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut buf).unwrap();
        let cmd = parse_cmdline(&buf);
        if cmd.len() == 0 {
            continue;
        }
        match cmd[0] {
            "exit" => break,
            "echo" => echo(cmd),
            "type" => r#type(cmd),
            _ => {
                if let Some(path) = executable_path(cmd[0]) {
                    match exec(&path,cmd) {
                        Ok(_) => {},
                        Err(e) => eprintln!("{}",e)
                    };
                } else {
                    println!("{}: command not found", cmd[0]);
                }
            }
        };
    }
}
