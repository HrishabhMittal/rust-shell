use is_executable::IsExecutable;
use std::{env, os::unix::process::CommandExt};
pub fn parse_cmdline(str: &str) -> Vec<&str> {
    str.trim().split(' ').collect()
}
pub fn echo(cmd: Vec<&str>) {
    for i in 1..cmd.len() {
        print!("{} ", cmd[i]);
    }
    println!();
}
pub fn r#type(cmd: Vec<&str>) {
    for i in 1..cmd.len() {
        match cmd[i] {
            "cd" | "pwd" | "exit" | "type" | "echo" => println!("{} is a shell builtin", cmd[i]),
            _ => match executable_path(cmd[i]) {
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
pub fn exec(path: &str, argv: Vec<&str>) -> anyhow::Result<()> {
    let mut child = std::process::Command::new(path)
        .arg0(&argv[0])
        .args(&argv[1..])
        .spawn()?;
    child.wait()?;
    Ok(())
}
pub fn pwd(_cmd: Vec<&str>) {
    let path = env::current_dir().unwrap();
    println!("{}", path.display());
}
pub fn cd(cmd: Vec<&str>) {
    if cmd.len()!=2 {
        eprintln!("cd: too many arguments");
        return;
    }
    match env::set_current_dir(cmd[1]) {
        Ok(_) => {},
        Err(_) => eprintln!("cd: {}: No such file or directory",cmd[1])
    };
}
