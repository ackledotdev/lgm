use lgm::{
    commands, eprintln_full_help, eprintln_simple_help, println_full_help, println_version_string,
};
use std::{env, process};

fn main() {
    let args: Vec<String> = env::args().collect();
    let arg_len = args.len() - 1;

    if arg_len < 1 {
        println_full_help();
        process::exit(1);
    }

    match args.get(1).unwrap().as_str() {
        "-v" | "-V" | "--version" => {
            println_version_string();
        }
        "add" => {
            use commands::add::{HELP_INFO, exec};
            if arg_len < 2 {
                eprintln_simple_help(HELP_INFO);
                process::exit(1);
            }
            let nick_present: bool = arg_len > 2;
            exec(
                match nick_present {
                    true => Some(args.get(2).unwrap().as_str()),
                    false => None,
                },
                args.get(match nick_present {
                    true => 3,
                    false => 2,
                })
                .unwrap(),
            );
        }
        "init" => {
            use commands::init::{HELP_INFO, exec};
            if arg_len < 2 {
                eprintln_simple_help(HELP_INFO);
                process::exit(1);
            }
            exec(&args[2], args.get(3), args.get(4));
        }
        "ls" => {
            commands::ls::exec();
        }
        "-h" | "--help" | "help" => {
            println_full_help();
        }
        _ => {
            eprintln!("Unknown command '{}'", args[1]);
            eprintln_full_help();
            process::exit(1);
        }
    }
}
