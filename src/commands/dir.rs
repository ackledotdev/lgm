use std::path::PathBuf;

use crate::{CommandInfo, FnReturn, RepoMap};

pub const HELP_INFO: CommandInfo = CommandInfo {
    usage: "dir <nickname> [-q|--quiet]",
    description: "Locate a repository by nickname",
};

pub fn exec(nickname: &String, quiet: bool) -> FnReturn {
    let mut ret: FnReturn = Ok(());

    let repos: RepoMap = crate::list_repos();
    let repo: Option<&PathBuf> = repos.get(nickname);

    match repo {
        Some(r) => {
            println!("{}", r.display());
        }
        None => {
            ret = Err(());
            if !quiet {
                eprintln!("No repository found with nickname '{}'", nickname);
            }
        }
    }

    ret
}
