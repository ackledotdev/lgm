use crate::{CommandInfo, FnReturn, rm_repo};

pub const HELP_INFO: CommandInfo = CommandInfo {
    usage: "rm <nickname>",
    description: "Remove a tracked repository",
};

pub fn exec(nickname: &String) -> FnReturn {
    let mut ret: FnReturn = Ok(());

    match rm_repo(nickname) {
        Ok(p) => println!(
            "Successfully unregistered repository '{}' at {}",
            nickname,
            p.display()
        ),
        Err(err) => {
            eprintln!("{}", err);
            ret = Err(());
        }
    }

    ret
}
