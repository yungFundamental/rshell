use crate::models::ExitStatus;
use std::env;
use std::io::{self, Write};

fn shorten_path(path: &str) -> String {
    if let Ok(home) = env::var("HOME") {
        if let Some(rest) = path.strip_prefix(&home) {
            return format!("~{rest}");
        }
    }
    path.to_string()
}

pub fn get_input(last_status: &ExitStatus) -> Option<String> {
    let cwd = env::current_dir()
        .map(|p| shorten_path(&p.display().to_string()))
        .unwrap_or_else(|_| "?".to_string());

    let user = env::var("USER").unwrap_or_else(|_| "?".to_string());

    // cyan user, dim separator, blue path
    let header = format!("\x1b[36;1m{user}\x1b[0m \x1b[2min\x1b[0m \x1b[34;1m{cwd}\x1b[0m");
    let glyph = if last_status.is_success() {
        "\x1b[32;1m❯\x1b[0m"
    } else {
        "\x1b[31;1m❯\x1b[0m"
    };

    print!("\n{header}\n{glyph} ");

    io::stdout().flush().unwrap();

    let mut input = String::new();
    match io::stdin().read_line(&mut input) {
        Ok(0) => None,
        Ok(_) => Some(input.trim().to_string()),
        Err(_) => None,
    }
}
