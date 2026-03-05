mod cd;
mod exit;

use crate::models::{Command, ExitStatus};

type BuiltinFn = fn(&Command) -> ExitStatus;

pub fn get_builtin(name: &str) -> Option<BuiltinFn> {
    match name {
        "cd" => Some(cd::run),
        "exit" => Some(exit::run),
        _ => None,
    }
}
