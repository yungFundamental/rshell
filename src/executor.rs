mod builtin;

use crate::models::{Command, ExitStatus, Pipeline};
use std::process::{Child, Command as SystemCommand, Stdio};

pub fn execute(pipeline: &Pipeline) -> ExitStatus {
    if pipeline.commands.is_empty() {
        return ExitStatus::SUCCESS;
    }

    if pipeline.commands.len() == 1 {
        return execute_single(&pipeline.commands[0]);
    }

    execute_pipeline(pipeline)
}

fn execute_single(cmd: &Command) -> ExitStatus {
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

fn spawn_command(cmd: &Command, stdin: Stdio, stdout: Stdio) -> Option<Child> {
    match SystemCommand::new(&cmd.command)
        .args(&cmd.arguments)
        .stdin(stdin)
        .stdout(stdout)
        .spawn()
    {
        Ok(child) => Some(child),
        Err(_) => {
            eprintln!("{}: command not found", cmd.command);
            None
        }
    }
}

fn wait_for_children(children: Vec<Child>) -> ExitStatus {
    let mut last_status = ExitStatus::SUCCESS;
    for mut child in children {
        last_status = match child.wait() {
            Ok(s) => ExitStatus(s.code().unwrap_or(1)),
            Err(_) => ExitStatus::FAILURE,
        };
    }
    last_status
}

fn execute_pipeline(pipeline: &Pipeline) -> ExitStatus {
    let mut children = Vec::new();
    let mut prev_stdout = None;

    for (i, cmd) in pipeline.commands.iter().enumerate() {
        let is_last = i == pipeline.commands.len() - 1;

        let stdin = prev_stdout.take().map_or(Stdio::inherit(), Stdio::from);
        let stdout = if is_last {
            Stdio::inherit()
        } else {
            Stdio::piped()
        };

        match spawn_command(cmd, stdin, stdout) {
            Some(mut child) => {
                if !is_last {
                    prev_stdout = child.stdout.take(); // TODO Does this alter the child?
                }
                children.push(child);
            }
            None => return ExitStatus::FAILURE,
        }
    }

    wait_for_children(children)
}
