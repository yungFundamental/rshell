use crate::models::ExitStatus;
use std::io::{self, Write};

pub fn get_input(last_status: &ExitStatus) -> String {
    if last_status.is_success() {
        print!("> ");
    } else {
        print!("\x1b[31m>\x1b[0m ");
    }
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}
