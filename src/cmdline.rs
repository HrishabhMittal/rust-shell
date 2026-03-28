use is_executable::IsExecutable;
use std::{
    env::{self, var},
    os::unix::process::CommandExt,
};
#[derive(Debug, PartialEq)]
enum CmdState {
    OutsideStr,
    InsideSingleQuotes,
    InsideDoubleQuotes,
}

pub fn parse_cmdline(input: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current_arg = String::new();
    let mut state = CmdState::OutsideStr;
    let mut chars = input.trim().chars().peekable();
    
    let mut in_word = false;

    while let Some(c) = chars.next() {
        match state {
            CmdState::OutsideStr => match c {
                ' ' | '\t' => {
                    if in_word {
                        args.push(current_arg.clone());
                        current_arg.clear();
                        in_word = false;
                    }
                }
                '\'' => {
                    state = CmdState::InsideSingleQuotes;
                    in_word = true;
                }
                '"' => {
                    state = CmdState::InsideDoubleQuotes;
                    in_word = true;
                }
                '\\' => {
                    if let Some(next_c) = chars.next() {
                        current_arg.push(next_c);
                        in_word = true;
                    }
                }
                _ => {
                    current_arg.push(c);
                    in_word = true;
                }
            },
            
            CmdState::InsideSingleQuotes => match c {
                '\'' => {
                    state = CmdState::OutsideStr;
                }
                _ => {
                    current_arg.push(c);
                }
            },
            
            CmdState::InsideDoubleQuotes => match c {
                '"' => {
                    state = CmdState::OutsideStr;
                }
                '\\' => {
                    if let Some(&next_c) = chars.peek() {
                        if next_c == '"' || next_c == '\\' || next_c == '$' {
                            current_arg.push(next_c);
                            chars.next();
                        } else {
                            current_arg.push('\\');
                        }
                    } else {
                        current_arg.push('\\');
                    }
                }
                _ => {
                    current_arg.push(c);
                }
            },
        }
    }
    if in_word {
        args.push(current_arg);
    }
    args
}
pub fn echo(cmd: Vec<String>) {
    for i in 1..cmd.len() {
        print!("{} ", cmd[i]);
    }
    println!();
}
pub fn r#type(cmd: Vec<String>) {
    for i in 1..cmd.len() {
        match cmd[i].as_str() {
            "cd" | "pwd" | "exit" | "type" | "echo" => println!("{} is a shell builtin", cmd[i]),
            _ => match executable_path(&cmd[i]) {
                Some(path) => println!("{} is {}", cmd[i], path),
                None => eprintln!("{}: not found", cmd[i]),
            },
        }
    }
}
pub fn executable_path(arg: &str) -> Option<String> {
    let Some(paths) = std::env::var_os("PATH") else {
        eprintln!("The environment variable `PATH` is not defined");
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
pub fn exec(path: &str, argv: Vec<String>) -> anyhow::Result<()> {
    let mut child = std::process::Command::new(path)
        .arg0(&argv[0])
        .args(&argv[1..])
        .spawn()?;
    child.wait()?;
    Ok(())
}
pub fn pwd(_cmd: Vec<String>) {
    let path = env::current_dir().unwrap();
    println!("{}", path.display());
}
pub fn cd(cmd: Vec<String>) {
    if cmd.len() > 2 {
        eprintln!("cd: too many arguments");
        return;
    }
    let home = var("HOME").unwrap_or_else(|_| "/".to_string());
    let path = if cmd.len() == 1 {
        home
    } else if cmd[1]=="~" || cmd[1].starts_with("~/") {
        cmd[1].replacen("~", &home, 1)
    } else {
        cmd[1].to_string()
    };
    match env::set_current_dir(&path) {
        Ok(_) => {}
        Err(_) => eprintln!("cd: {}: No such file or directory", &path),
    };
}
