# Rust Learning

A collection of small Rust programs and Cargo projects for learning the language. Each Cargo project is independent; this repository is not a Cargo workspace.

## Projects

| Directory | What it covers |
| --- | --- |
| `first_program/` | A minimal Rust program compiled directly with `rustc` |
| `hello_cargo/` | A basic Cargo application |
| `guessing_game/` | A number-guessing game using the `rand` crate |
| `struct_learn/` | Structs, methods, and rectangle area calculations |
| `enums/` | Enums and modeling IP address kinds |

## Prerequisites

- [Rust and Cargo](https://www.rust-lang.org/tools/install)

## Run a project

Run a Cargo project from the repository root with:

```sh
cargo run --manifest-path hello_cargo/Cargo.toml
```

Replace `hello_cargo` with `guessing_game`, `struct_learn`, or `enums` to run another Cargo project. Cargo downloads dependencies when needed.

Compile and run the standalone program with:

```sh
rustc first_program/main.rs -o /tmp/first_program
/tmp/first_program
```
