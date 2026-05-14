use codecrafters_shell::{create_command_pool, find_path_executables, parse_args};
use itertools::Itertools;
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn main() {
    let command_pool = create_command_pool();
    let executable_binaries: Vec<(OsString, PathBuf)> = find_path_executables();
    let mut cwd = std::env::current_dir().unwrap();

    loop {
        print!("$ ");
        let mut buf = String::new();
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut buf).unwrap();

        match buf.len() {
            0 => {
                continue;
            }
            _ => {}
        }

        buf.chars().next_back().inspect(|x| {
            if *x == '\n' {
                buf.pop();
            }
        });

        let (com, args) = match buf.split_once(" ") {
            Some(res) => res,
            None => (buf.as_str(), ""),
        };

        let args = parse_args(args);

        match com {
            "exit" => break,
            "echo" => {
                println!("{}", args.iter().format(" "));
            }
            "type" => {
                let command = match args.get(0) {
                    Some(command) => command,
                    None => {
                        println!("No argument for type provided");
                        break;
                    }
                }
                .as_str();
                if command_pool.contains(command) {
                    println!("{command} is a shell builtin");
                } else {
                    let mut found = false;

                    for (name, path) in &executable_binaries {
                        if command == name {
                            println!("{command} is {}", path.display());
                            found = true;
                            break;
                        }
                    }

                    if !found {
                        println!("{command}: not found")
                    }
                }
            }
            "pwd" => {
                println!("{}", cwd.display());
            }
            "cd" => {
                let requested_dir = match args.get(0) {
                    Some(requested_dir) => requested_dir,
                    None => {
                        println!("No request directory provided");
                        break;
                    }
                };
                let mut new_cwd = PathBuf::from(&cwd);

                if requested_dir.starts_with("/") {
                    new_cwd = PathBuf::from(requested_dir);
                } else if requested_dir == "~" {
                    new_cwd = PathBuf::from(std::env::var("HOME").unwrap_or_default());
                } else {
                    new_cwd = new_cwd.join(requested_dir).canonicalize().unwrap();
                }

                if new_cwd.is_dir() {
                    cwd = new_cwd;
                } else {
                    println!("cd: {}: No such file or directory", new_cwd.display());
                }
            }

            command => {
                let mut found = false;

                for (name, _) in &executable_binaries {
                    if command == name {
                        found = true;
                        break;
                    }
                }

                if found {
                    Command::new(command)
                        .current_dir(&cwd)
                        .args(args)
                        .stdout(Stdio::inherit())
                        .status()
                        .expect("Failed to execute");
                } else {
                    println!("{command}: command not found");
                }
            }
        }
    }
}
