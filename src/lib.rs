pub mod commands;

use git2::Repository;
use serde_derive::{Deserialize, Serialize};
use std::collections::HashMap;
use std::env;
use std::path::PathBuf;

pub const PKG_NAME: &'static str = "lgm";
pub const PKG_VER: &'static str = env!("CARGO_PKG_VERSION");

pub fn build_version_string() -> String {
    format!("{} v{}", PKG_NAME, env!("CARGO_PKG_VERSION"))
}

pub fn println_version_string() {
    println!("{}", build_version_string());
}

pub type FnReturn = Result<(), ()>;

pub struct CommandInfo {
    pub usage: &'static str,
    pub description: &'static str,
}

pub fn build_simple_help(info: CommandInfo) -> String {
    format!("{} {}\n\n{}", PKG_NAME, info.usage, info.description)
}

pub fn eprintln_simple_help(info: CommandInfo) {
    eprintln!("{}", build_simple_help(info));
}

pub fn build_cmd_help_line(info: CommandInfo) -> String {
    format!("  {} - {}", info.usage, info.description)
}

pub fn eprintln_cmd_help_line(info: CommandInfo) {
    eprintln!("  {} - {}", info.usage, info.description);
}

pub fn println_cmd_help_line(info: CommandInfo) {
    println!("  {} - {}", info.usage, info.description);
}

pub fn build_full_help() -> String {
    let mut full_help: String = String::with_capacity(2048);
    full_help.push_str(&build_version_string());
    full_help.push_str(&format!("\n\nUsage: {} <command> [options]\n\n", PKG_NAME));
    full_help.push_str(&format!("Commands:\n"));
    full_help.push_str(&build_cmd_help_line(commands::add::HELP_INFO));
    full_help.push('\n');
    full_help.push_str(&build_cmd_help_line(commands::dir::HELP_INFO));
    full_help.push('\n');
    full_help.push_str(&build_cmd_help_line(commands::init::HELP_INFO));
    full_help.push('\n');
    full_help.push_str(&build_cmd_help_line(commands::ls::HELP_INFO));
    full_help
}

pub fn eprintln_full_help() {
    eprintln!("{}", build_full_help());
}

pub fn println_full_help() {
    println!("{}", build_full_help());
}

pub type RepoMap = HashMap<String, PathBuf>;

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    repos: RepoMap,
    config_version: u8,
}

impl std::default::Default for Config {
    fn default() -> Self {
        Self {
            repos: HashMap::new(),
            config_version: 1,
        }
    }
}

/**
    fn get_config_dir() -> PathBuf {
        confy::get_configuration_file_path(PKG_NAME, None).expect("Failed to get config dir, uh oh")
    }
*/

fn load_config() -> Config {
    confy::load(PKG_NAME, None).expect("Failed to load config, have fun figuring it out yourself")
}

fn write_config(conf: &Config) -> Result<(), confy::ConfyError> {
    confy::store(PKG_NAME, None, conf)
}

pub fn list_repos() -> RepoMap {
    let conf: Config = load_config();
    conf.repos
}

pub enum RepoValidationError {
    NotFound,
    NoGit,
}
impl std::fmt::Display for RepoValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RepoValidationError::NotFound => write!(f, "Repository not found"),
            RepoValidationError::NoGit => write!(f, "Directory is not a git repository"),
        }
    }
}
impl std::fmt::Debug for RepoValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RepoValidationError::NotFound => write!(f, "NOT_FOUND"),
            RepoValidationError::NoGit => write!(f, "NO_GIT"),
        }
    }
}

pub fn validate_repo(path: &PathBuf) -> Result<Repository, RepoValidationError> {
    let repo = Repository::open(path);
    match repo {
        Ok(_) => Ok(repo.unwrap()),
        Err(err) => match err.code() {
            git2::ErrorCode::NotFound => Err(RepoValidationError::NotFound),
            _ => Err(RepoValidationError::NoGit),
        },
    }
}

pub fn add_repo(nickname: &str, path: &PathBuf) -> Result<(), String> {
    let mut conf: Config = load_config();

    // Validate the repo
    let validation = validate_repo(path);
    if validation.is_err() {
        return Err(format!(
            "Failed to validate repository: {}",
            validation.err().unwrap()
        ));
    }

    // Check if the nickname is taken
    if conf
        .repos
        .iter()
        .any(|(repo_nickname, _)| repo_nickname == nickname)
    {
        return Err(format!("Nickname '{}' is already in use.", nickname));
    }

    // Add the new repos
    conf.repos.insert(nickname.to_string(), PathBuf::from(path));
    // Write the updated config
    write_config(&conf).map_err(|e| format!("Failed to write config: {}", e))
}

fn rm_repo(nickname: &str) -> Result<PathBuf, String> {
    let mut conf: Config = load_config();

    let repo: Option<PathBuf> = conf.repos.get(nickname).cloned();

    // Check if the nickname exists
    if repo.is_none() {
        return Err(format!("No repository found with nickname '{}'.", nickname));
    }

    // Remove the repo
    conf.repos.remove(nickname);
    // Write the updated config
    match write_config(&conf).map_err(|e| format!("Failed to write config: {}", e)) {
        Ok(()) => Ok(repo.unwrap().to_path_buf()),
        Err(e) => Err(e),
    }
}
