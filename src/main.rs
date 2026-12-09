extern crate html2md;

use std::{env, process::exit, vec};

const VERSION: &str = "0.0.1";

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    println!("{args:?}");
    if args.len() == 0 {
        println!("Usage:\n./onedown <path> [<path>...]");
        exit(1);
    }

    let mut files: Vec<String> = vec!();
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
                },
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

    let md = html2md::rewrite_html("<h1>Header!!</h1>\n<p>Body text...!</p>", false);
    println!("{md}");
}
