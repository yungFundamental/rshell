use crate::models::{Command, Pipeline};

#[derive(Debug, PartialEq)]
pub enum ParseError {
    UnclosedQuote(char),
    EmptyCommand(usize), // index of the offending pipeline segment
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::UnclosedQuote(c) => write!(f, "unclosed quote: {c}"),
            ParseError::EmptyCommand(i) => write!(f, "empty command at position {i}"),
        }
    }
}

pub fn parse(input: &str) -> Result<Pipeline, ParseError> {
    let commands = input
        .split('|')
        .enumerate()
        .map(|(i, cmd)| {
            let parts = parse_args(cmd)?;
            let mut iter = parts.into_iter();
            let command = iter.next().ok_or(ParseError::EmptyCommand(i))?;
            let arguments = iter.collect();
            Ok(Command { command, arguments })
        })
        .collect::<Result<Vec<_>, _>>()?;

    if commands.is_empty() {
        return Err(ParseError::EmptyCommand(0));
    }

    Ok(Pipeline { commands })
}

fn parse_args(input: &str) -> Result<Vec<String>, ParseError> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut quote_char = ' ';

    for ch in input.chars() {
        match ch {
            '"' | '\'' if !in_quotes => {
                in_quotes = true;
                quote_char = ch;
            }
            c if in_quotes && c == quote_char => {
                in_quotes = false;
            }
            ' ' | '\t' if !in_quotes => {
                if !current.is_empty() {
                    args.push(current.clone());
                    current.clear();
                }
            }
            _ => current.push(ch),
        }
    }

    if in_quotes {
        return Err(ParseError::UnclosedQuote(quote_char));
    }

    if !current.is_empty() {
        args.push(current);
    }

    Ok(args)
}
