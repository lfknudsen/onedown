extern crate html2md;

use std::{env, io::stdin, process::exit, vec};

const VERSION: &str = "0.0.1";

const HELP: &str = "onedown [OPTIONS] [<path>...]

Options:
-v, --version                       Print the current version to the terminal and exit.
-h, --help                          Print this help message to the terminal and exit.        
";

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() == 0 {
        println!("{HELP}");
        exit(0);
    }

    let mut files: Vec<String> = vec![];
    let mut next = 0;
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
                other => {
                    eprintln!("Unrecongised argument '{other}'");
                    exit(1);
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
                            eprintln!("Unrecognised argument '{other}' in '{}'", args[next]);
                            exit(1);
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
