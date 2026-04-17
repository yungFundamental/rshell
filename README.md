# rshell

A Bash-like shell built from scratch in pure Rust — no external dependencies.

![demo](assets/demo/demo.gif)

---

## Features

- **Interactive REPL** — prompt updates on every command with user, working directory, and git branch
- **Pipelines** — chain commands with `|`; stdout/stdin wired automatically across processes
- **Quote handling** — single and double quotes with correct whitespace preservation
- **Colored prompt** — cyan user, blue path, magenta branch, green/red `❯` glyph reflecting last exit status
- **Git-aware** — current branch shown inline when inside a repository
- **Builtins** — `cd` (defaults to `$HOME`) and `exit` (optional exit code)
- **Zero dependencies** — stdlib only

## Architecture

```
stdin → prompt.rs → parser.rs → executor.rs → stdout
```

| Module | Responsibility |
|---|---|
| `prompt.rs` | Renders the prompt, reads a line of input |
| `parser.rs` | Splits on `\|`, tokenizes respecting quotes → `Pipeline` |
| `executor.rs` | Dispatches to builtins or spawns external processes; chains pipes |
| `executor/builtin/` | One file per builtin, registered in `get_builtin()` |
| `models.rs` | `Command`, `Pipeline`, `ExitStatus` |

## Getting Started

```bash
git clone https://github.com/yungFundamental/rshell
cd rshell
cargo run
```

Requires Rust nightly (uses Rust 2024 edition let-chain syntax).

## Adding a Builtin

1. Create `src/executor/builtin/<name>.rs` with `pub fn run(cmd: &Command) -> ExitStatus`.
2. Declare the module and add a match arm in `src/executor/builtin.rs`.

## Development

```bash
cargo build          # debug build
cargo build --release
cargo test
cargo clippy
cargo fmt
```
