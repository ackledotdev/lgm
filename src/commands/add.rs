use std::path::{absolute, PathBuf};

use crate::{add_repo, CommandInfo, FnReturn};

pub const HELP_INFO: CommandInfo = CommandInfo {
    usage: "add [nickname] <path>",
    description: "Track a new repository",
};

pub fn exec(nickname: Option<&str>, relative_path: &String) -> FnReturn {
    let mut ret: FnReturn = Ok(());

    let path: PathBuf =
        absolute(relative_path).expect("Failed to get absolute path: Path must be invalid");
    let nickname = nickname.unwrap_or(
        &path
            .file_name()
            .expect("Failed to get dirname from path")
            .to_str()
            .expect("Failed to convert dirname to string"),
    );

    // Chosen arbitrarily
    if nickname.len() > 32 {
        eprintln!("Nickname is too long. Please use a nickname of 32 characters or fewer.");
        ret = Err(());
        return ret;
    }

    match add_repo(nickname, &path) {
        Ok(_) => println!(
            "Successfully added repository '{}' at '{}'",
            nickname,
            path.display()
        ),
        Err(err) => {
            eprintln!("{}", err);
            ret = Err(());
        }
    }

    ret
}
