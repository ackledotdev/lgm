use crate::{CommandInfo, FnReturn};

pub const HELP_INFO: CommandInfo = CommandInfo {
    usage: "init <shell> [alias] [cd-command]",
    description: "Initialize shell integration",
};

pub fn exec(shell: &String, alias: Option<&String>, cd_command: Option<&String>) -> FnReturn {
    let mut ret: FnReturn = Ok(());

    match shell.as_str() {
        "bash" => {
            let alias: &str = match alias {
                None => "",
                Some(a) => a.as_str(),
            };
            let cd_command: &str = match cd_command {
                None => "cd",
                Some(c) => c.as_str(),
            };
            println!(
                "{}",
                // Won't compile on Windows, skill issue
                include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/shellinit/lgm.bash"))
                    .replace("%LGMCD_ALIAS%", alias)
                    .replace("%CD_COMMAND%", cd_command)
            );
        }
        _ => {
            eprintln!(
                "Unsupported shell '{}'. Submit a feature request:\nhttps://github.com/ackledotdev/lgm/issues/new",
                shell
            );
            ret = Err(());
        }
    }

    ret
}
