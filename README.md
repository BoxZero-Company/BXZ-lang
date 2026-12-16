# BXZ-LANG 1.4.2

**BXZ-LANG** is a programming language developed by **BoxZero** and implemented in Rust.

<p align="center">
  <img src="bxz.png" alt="BXZ-LANG logo" width="160">
</p>

## Release highlights

- Lexer with source-positioned diagnostics.
- Parser with syntax validation and duplicate-unit detection.
- Runtime with scoped variables per unit and undefined-variable errors.
- CLI commands for running and checking `.bxz` programs.
- Interactive REPL.
- Local development HTTP server.
- Automated unit tests.

## Requirements

- Rust toolchain (stable)
- Cargo

## Build

```bash
cargo test
cargo build
cargo build --release
```

The executable is produced by Cargo in `target/debug` or `target/release`.

## CLI

```bash
bxz --version
bxz --help
bxz run examples/hello.bxz
bxz check examples/hello.bxz
bxz examples/hello.bxz
bxz repl
bxz --server --port 8080
```

The development server binds to `127.0.0.1` only. It is not intended to be exposed directly to the public internet.

## Language quick start

```bxz
unit hello
  emit << "Hello from BXZ-LANG 1.4.2!"
seal
```

Variables:

```bxz
unit profile
  hold name := "BoxZero"
  hold version := "1.4.2"
  emit << name
  emit << version
seal
```

### Syntax reference

- `unit NAME` starts a program unit.
- `hold NAME := VALUE` assigns a string, number, or existing variable to a variable.
- `emit << VALUE` writes a value to standard output.
- `seal` closes the current unit.
- `#` starts a line comment.
- Strings support `\\n`, `\\r`, `\\t`, `\\"`, and `\\\\`.

Each statement must occupy its own line. Variable names are case-sensitive. Each unit has its own variable scope.

## Project structure

```text
src/
  cli.rs       Command-line interface and REPL
  lexer.rs     Tokenizer and lexical diagnostics
  parser.rs    Syntax parser and AST
  runtime.rs   Program validation and execution
  server.rs    Local development server
docs/          Language and CLI documentation
examples/      Example BXZ programs
tests/         Smoke-test source files
assets/        Application and source-file artwork
```

## Security notes

- The executable does not modify the Windows registry at startup.
- The development server listens on localhost.
- Do not use the development server as a production web server.

## License

See `License`.
