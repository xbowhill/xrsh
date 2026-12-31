use std::env;
use std::fs;
use std::io;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        let bytes = io::stdin().read_line(&mut input).unwrap();

        if bytes == 0 {
            break;
        }

        let commands: Vec<&str> = input.split_whitespace().collect();

        if commands.len() == 0 {
            continue;

        }

        if commands[0] == "exit" {
            break;

        } else if commands[0] == "pwd" {
            let dir = env::current_dir().unwrap();
            println!("{}", dir.display());

        } else if commands[0] == "type" {
            if commands.len() < 2 {
                println!("type: missing argument");

            } else {
                check_type(commands[1]);

            }
        } else {
            println!("{}: command not found", commands[0]);

        }
    }
}

fn check_type(name: &str) {
    if name == "pwd" || name == "type" || name == "exit" {
        println!("{} is a shell builtin", name);
        return;

    }

    let path = env::var("PATH").unwrap_or(String::new());

    for folder in path.split(':') {
        let full_path = format!("{}/{}", folder, name);
        let info = fs::metadata(&full_path);

        if info.is_ok() {
            let info = info.unwrap();

            if info.is_file() && info.permissions().mode() & 0o111 != 0 {
                println!("{} is {}", name, full_path);
                return;

            }
            
        }
    }

    println!("{}: not found", name);
}