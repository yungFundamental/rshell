use std::env;

use crate::models::{Command, ExitStatus};

pub fn run(cmd: &Command) -> ExitStatus {
    let home = env::var("HOME").unwrap_or_default();

    let path = match cmd.arguments.first() {
        Some(path) => path.as_str(),
        None => {
            if home.is_empty() {
                eprintln!("cd: HOME not set");
                return ExitStatus::FAILURE;
            }
            home.as_str()
        }
    };

    match env::set_current_dir(path) {
        Ok(_) => ExitStatus::SUCCESS,
        Err(e) => {
            eprintln!("cd: {}: {}", path, e);
            ExitStatus::FAILURE
        }
    }
}
