extern crate html2md;

use std::{env, io::stdin, process::exit, vec};

const VERSION: &str = "0.0.1";

const HELP: &str = "onedown [OPTIONS] [<path>...]

Options:
-v, --version                       Print the current version to the terminal and exit.
-h, --help                          Print this help message to the terminal and exit.        
";

fn argument_error(mut args: Vec<String>, next: usize, specific: Option<char>) {
    let msg: String = specific.map_or_else(
        || format!("Unrecognised argument '{}':", args[next]),
        |c| format!("Unrecognised argument '{c}' in '{}':", args[next]),
    );
    eprintln!("{msg}");
    let mut length_until = 0;
    for arg in &args[..next] {
        length_until += arg.len() + 1;
    }
    let underneath = format!(
        "{}{}",
        " ".repeat(length_until),
        "^".repeat(args[next].len())
    );
    args[0] = format!("\x1b[93m{}\x1b[0m", args[0]);
    args[next] = format!("\x1b[91m{}\x1b[0m", args[next]);
    let joined = &args.join(" ");
    eprintln!("{joined}\n\x1b[91m{underneath}\x1b[0m");
    exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() == 0 {
        println!("{HELP}");
        exit(0);
    }

    let mut files: Vec<String> = vec![];
    let mut next = 1;
    let mut flags_done = false;
    while args.len() > next {
        if !flags_done && args[next] == "--" {
            flags_done = true;
        } else if !flags_done && args[next].starts_with("--") {
            match args[next].as_str() {
                "--version" => {
                    println!("{VERSION}");
                    exit(0);
                }
                "--help" => {
                    println!("{HELP}");
                    exit(0);
                }
                _ => {
                    argument_error(args.clone(), next, None);
                }
            }
        } else if !flags_done && args[next].starts_with("-") {
            let arg: Vec<char> = args[next].chars().collect();
            if arg.len() >= 2 && arg[0] == '-' && arg[1] != '-' {
                for i in 1..arg.len() {
                    match arg[i] {
                        'v' => {
                            println!("{VERSION}");
                            exit(0);
                        }
                        'h' => {
                            println!("{HELP}");
                            exit(0);
                        }
                        other => {
                            argument_error(args.clone(), next, Some(other));
                        }
                    }
                }
            }
        } else {
            files.push(args[next].clone())
        }
        next += 1;
    }

    if files.len() == 0 {
        let input = std::io::read_to_string(stdin());
        let exit_code = match input {
            Err(error_message) => {
                eprintln!("{error_message}");
                1
            }
            Ok(string) => {
                let md = html2md::rewrite_html(&string, false);
                println!("{md}");
                0
            }
        };
        exit(exit_code);
    }

    for filename in files {
        let res = std::fs::read_to_string(filename).map(|contents| {
            let md = html2md::rewrite_html(&String::from(contents), false);
            println!("{md}");
        });
        let exit_code = match res {
            Err(error_message) => {
                eprintln!("{error_message}");
                1
            }
            Ok(_) => 0,
        };
        exit(exit_code);
    }
}
