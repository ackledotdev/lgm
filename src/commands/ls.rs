use colored::Colorize;
use std::path::PathBuf;

use crate::{list_repos, validate_repo, CommandInfo, FnReturn, RepoMap, RepoValidationError};

pub const HELP_INFO: CommandInfo = CommandInfo {
    usage: "ls",
    description: "Show all tracked repositories",
};

pub fn exec() -> FnReturn {
    let repos: RepoMap = list_repos();

    if repos.is_empty() {
        println!("{}", "No repositories found.".yellow());
        return Ok(());
    }

    repos
        .iter()
        .for_each(|(nickname, path): (&String, &PathBuf)| {
            let validation = validate_repo(path);
            println!(
                "[ {} ] {} -> {}{}",
                // Indicator
                match validation {
                    Ok(_) => "█".green(),
                    Err(RepoValidationError::NotFound | RepoValidationError::NoGit) => "█".red(),
                },
                nickname,
                path.display(),
                // Error if present
                match validation {
                    Ok(_) => String::new(),
                    Err(e) => format!(" {:?}", e),
                }
            );
        });

    Ok(())
}
