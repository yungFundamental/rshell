use crate::models::ExitStatus;

mod executor;
mod models;
mod parser;
mod prompt;

fn main() {
    let mut last_status = ExitStatus(0);
    loop {}
}
