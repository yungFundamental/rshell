use crate::models::{Command, Pipeline};

pub fn parse(input: &str) -> Pipeline {
    let commands = input
        .split('|')
        .map(|cmd| {
            let mut parts = cmd.split_whitespace();
            let command = parts.next().unwrap_or("").to_string();
            let arguments = parts.map(|s| s.to_string()).collect();
            Command { command, arguments }
        })
        .collect();

    Pipeline { commands }
}
