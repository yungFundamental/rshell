# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## About

`rshell` is a Bash-like shell implemented in pure Rust (no external dependencies).

## Commands

```bash
cargo build            # Debug build
cargo build --release  # Release build
cargo run              # Run the shell
cargo test             # Run tests
cargo clippy           # Lint
cargo fmt              # Format code
```

## Architecture

The shell follows a classic **read → parse → execute** loop in `main.rs`:

```
stdin → prompt.rs (get_input) → parser.rs (parse) → executor.rs (execute) → stdout
```

**Pipeline**: `main.rs` owns the REPL loop and tracks exit status between iterations. On each iteration it calls `get_input()`, `parse()`, then routes to either `execute_single()` or `execute_pipeline()` based on whether the `Pipeline` contains one or multiple `Command`s.

**Parsing** (`parser.rs`): Splits input on `|` to produce segments, then tokenizes each segment respecting single/double quotes. Returns `Result<Pipeline, ParseError>`.

**Execution** (`executor.rs`): For single commands, checks `builtin::get_builtin()` first; if not found, spawns an external process. For pipelines, chains child processes via `Stdio::piped()` stdout → stdin, waits for all, and returns the last exit status.

**Builtins** (`executor/builtin/`): Each builtin is a `fn(&Command) -> ExitStatus`. Currently: `cd` (defaults to `$HOME`) and `exit` (accepts optional exit code). New builtins are registered in `get_builtin()` in `builtin.rs`.

**Models** (`models.rs`): `Command { command: String, arguments: Vec<String> }`, `Pipeline { commands: Vec<Command> }`, and `ExitStatus(i32)` with constants `SUCCESS=0` / `FAILURE=1`.

**Prompt** (`prompt.rs`): Displays `[user:cwd] > ` — turns red if the last command failed. Returns `None` on EOF to signal the loop to exit.

## Adding a Builtin

1. Create `src/executor/builtin/<name>.rs` with a `pub fn run(cmd: &Command) -> ExitStatus` function.
2. Declare it as a module in `builtin.rs` and add a match arm to `get_builtin()`.
