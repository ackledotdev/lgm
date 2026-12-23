use lgm_git::{
    FnReturn, commands, eprintln_full_help, eprintln_simple_help, println_full_help,
    println_version_string,
};
use std::env;

fn main() {
    let mut ret: FnReturn = Ok(());

    let args: Vec<String> = env::args().collect();
    let arg_len = args.len() - 1;

    if arg_len < 1 {
        println_full_help();
        std::process::exit(0);
    }

    match args.get(1).unwrap().as_str() {
        "-v" | "-V" | "--version" => {
            println_version_string();
        }
        "add" => {
            use commands::add::{HELP_INFO, exec};
            if arg_len < 2 {
                eprintln_simple_help(HELP_INFO);
                ret = Err(());
            } else {
                let nick_present: bool = arg_len > 2;
                ret = exec(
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
        }
        "dir" => {
            use commands::dir::{HELP_INFO, exec};
            if arg_len < 2 {
                eprintln_simple_help(HELP_INFO);
                ret = Err(());
            } else {
                let quiet: bool = match args.get(3) {
                    Some(arg) => arg == "-q" || arg == "--quiet",
                    None => false,
                };
                ret = exec(args.get(2).unwrap(), quiet);
            }
        }
        "init" => {
            use commands::init::{HELP_INFO, exec};
            if arg_len < 2 {
                eprintln_simple_help(HELP_INFO);
                ret = Err(());
            } else {
                ret = exec(&args[2], args.get(3), args.get(4));
            }
        }
        "ls" => {
            ret = commands::ls::exec();
        }
        "rm" => {
            use commands::rm::{HELP_INFO, exec};
            if arg_len < 2 {
                eprintln_simple_help(HELP_INFO);
                ret = Err(());
            } else {
                ret = exec(args.get(2).unwrap());
            }
        }
        "-h" | "--help" | "help" => {
            println_full_help();
        }
        _ => {
            eprintln!("Unknown command '{}'", args[1]);
            eprintln_full_help();
            ret = Err(());
        }
    }

    std::process::exit(match ret {
        Ok(_) => 0,
        Err(_) => 1,
    })
}
