use crate::{executor::execute, models::ExitStatus, parser::parse, prompt::get_input};

mod executor;
mod models;
mod parser;
mod prompt;

fn main() {
    let mut last_status = ExitStatus(0);
    loop {
        let input = match get_input(&last_status) {
            Some(input) => input,
            None => break, // Ctrl+D exits cleanly
        };
        let pipeline = match parse(&input) {
            Ok(pipeline) => pipeline,
            Err(e) => {
                eprintln!("{e}");
                last_status = ExitStatus::FAILURE;
                continue;
            }
        };
        last_status = execute(&pipeline);
    }
}
