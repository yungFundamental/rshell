use crate::{executor::execute, models::ExitStatus, parser::parse, prompt::get_input};

mod executor;
mod models;
mod parser;
mod prompt;

fn main() {
    let mut last_status = ExitStatus(0);
    loop {
        let input = get_input(&last_status);
        let pipeline = parse(&input);
        last_status = execute(&pipeline);
    }
}
