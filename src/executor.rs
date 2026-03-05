mod builtin;

use crate::models::{ExitStatus, Pipeline};
use std::process::Command as SystemCommand;

pub fn execute(pipeline: &Pipeline) -> ExitStatus {
    let cmd = match pipeline.commands.first() {
        Some(cmd) => cmd,
        None => return ExitStatus::SUCCESS,
    };

    if let Some(builtin) = builtin::get_builtin(&cmd.command) {
        return builtin(cmd);
    }

    match SystemCommand::new(&cmd.command)
        .args(&cmd.arguments)
        .status()
    {
        Ok(s) => ExitStatus(s.code().unwrap_or(1)),
        Err(_) => {
            eprintln!("{}: command not found", cmd.command);
            ExitStatus::FAILURE
        }
    }
}
