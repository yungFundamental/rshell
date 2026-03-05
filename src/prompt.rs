use crate::models::ExitStatus;
use std::env;
use std::io::{self, Write};

pub fn get_input(last_status: &ExitStatus) -> String {
    let cwd = env::current_dir()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| "?".to_string());

    let user = env::var("USER").unwrap_or_else(|_| "?".to_string());

    if last_status.is_success() {
        print!("[{user}:{cwd}] > ");
    } else {
        print!("[{user}:{cwd}] \x1b[31m>\x1b[0m ");
    }

    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}
