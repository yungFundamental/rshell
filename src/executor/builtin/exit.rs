use crate::models::{Command, ExitStatus};

pub fn run(cmd: &Command) -> ExitStatus {
    let code = cmd
        .arguments
        .first()
        .and_then(|s| s.parse::<i32>().ok())
        .unwrap_or(0);

    std::process::exit(code);
}
