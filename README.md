# ⚡ BXZ-LANG

### A Modern Programming Language Engine by BoxZero

<p align="center">
  <img src="bxz.png" alt="BXZ-LANG Logo" width="190">
</p>

<h3 align="center">BUILD BEYOND LIMITS.</h3>

<p align="center">
  <strong>Engineered for Developers. Powered by Rust. Built by BoxZero.</strong>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/BOXZERO-Technology-9A6BFF?style=for-the-badge" alt="BoxZero">
  <img src="https://img.shields.io/badge/VERSION-1.4.2-9A6BFF?style=for-the-badge" alt="Version">
  <img src="https://img.shields.io/badge/BUILD-1425-39FF14?style=for-the-badge" alt="Build">
  <img src="https://img.shields.io/badge/CORE-RUST-orange?style=for-the-badge" alt="Rust">
  <img src="https://img.shields.io/badge/FILE-.BXZ-181717?style=for-the-badge" alt="BXZ">
</p>

<p align="center">
  <a href="https://github.com/BoxZero-Company/BXZ-lang/releases">Releases</a> •
  <a href="https://github.com/BoxZero-Company/BXZ-lang/issues">Issues</a> •
  <a href="https://boxzero.ir">Website</a>
</p>

---

# 01. INTRODUCTION

**BXZ-LANG** is a custom programming language developed by **BoxZero**, powered by Rust and designed to establish a dedicated programming environment for modern software development.

BXZ-LANG brings together a custom syntax, language processing components, runtime execution, command-line tools, and developer-oriented workflows.

The project is continuously developed with a focus on performance, reliability, extensibility, and a clean developer experience.

Our vision is simple:

> Build a programming language that grows beyond conventional limits.

---

# 02. RELEASE INFORMATION

| Component | Information |
|---|---|
| Product | BXZ-LANG |
| Developer | BoxZero |
| Version | 1.4.2 |
| Build Number | 1425 |
| Core Language | Rust |
| Source Extension | `.bxz` |
| Build Channel | Stable Release |
| Primary Platform | Windows |
| Architecture | Modular Language Engine |

**Release Identity:** `BXZ-LANG 1.4.2 Build 1425`

Version 1.4.2 is maintained as the current release identity. Build 1425 identifies this particular build without changing the product version.

---

# 03. CORE TECHNOLOGY

BXZ-LANG is built around a modular architecture.

### Language Engine

- **Lexer:** Source-code tokenization.
- **Parser:** Syntax analysis and program structure.
- **Runtime:** Program execution and variable handling.
- **CLI:** Command-line interface and execution commands.
- **REPL:** Interactive development environment.
- **Server:** Lightweight local development server.

### Technology Stack

| Technology | Purpose |
|---|---|
| Rust | Core implementation |
| Cargo | Build and dependency management |
| NASM | Experimental x86-64 assembly components |
| Windows API | Windows integration |
| Inno Setup | Windows installer packaging |

---

# 04. KEY FEATURES

### Custom Programming Language

A dedicated language with its own syntax, source files, and execution model.

### Rust-Powered Architecture

Built with Rust for a reliable and maintainable foundation.

### Dedicated File Format

BXZ-LANG uses `.bxz` as its native source-code extension.

### Command-Line Environment

Execute source files, inspect versions, and access development commands.

### Interactive REPL

Work with BXZ-LANG through an interactive terminal environment.

### Syntax Processing

Tokenization, parsing, and structured syntax validation.

### Runtime Execution

Execute supported language statements and manage runtime variables.

### Windows Integration

Windows application icon, source-file icon, file association, and installation support.

---

# 05. GETTING STARTED

## Installation

Download the appropriate release from the official GitHub Releases page.

**Official Downloads:**

https://github.com/BoxZero-Company/BXZ-lang/releases

For Windows, use the release installer when available.

## Verify Installation

Open a terminal and execute:

```bash
bxz --version
```

Display available commands:

```bash
bxz --help
```

## Execute Your First Program

Create a file named `hello.bxz`:

```text
unit Main
    emit << "Hello from BXZ-LANG!"
seal
```

Run the program:

```bash
bxz run hello.bxz
```

Validate source syntax:

```bash
bxz check hello.bxz
```

---

# 06. COMMAND LINE INTERFACE

| Command | Description |
|---|---|
| `bxz` | Start interactive mode |
| `bxz --version` | Display version |
| `bxz --help` | Display help |
| `bxz --about` | Display project information |
| `bxz run file.bxz` | Execute a source file |
| `bxz check file.bxz` | Validate a source file |
| `bxz --server` | Start local server |
| `bxz --server --port 8080` | Start server on a specified port |

---

# 07. PROJECT STRUCTURE

```text
BXZ-LANG/
│
├── src/
│   ├── main.rs
│   ├── cli.rs
│   ├── lexer.rs
│   ├── parser.rs
│   ├── runtime.rs
│   └── server.rs
│
├── assets/
│   ├── bxz.ico
│   ├── bxz.png
│   ├── bxz-file.ico
│   └── bxz-file.png
│
├── asm/
│   └── x86_64/
│
├── examples/
│   ├── hello.bxz
│   ├── boxzero.bxz
│   └── variables.bxz
│
├── tests/
│
├── tools/
│
├── installer/
│
├── Cargo.toml
├── Cargo.lock
├── build.rs
├── README.md
└── CHANGELOG.md
```

---

# 08. BUILD FROM SOURCE

### Requirements

- Rust stable
- Cargo
- Windows development environment (for Windows builds)

### Build Commands

```bash
cargo clean
cargo test
cargo build --release
```

The release executable is generated at:

```text
target/release/bxz.exe
```

### Build Identity

```text
BXZ-LANG
Version: 1.4.2
Build: 1425
```

---

# 09. DEVELOPMENT ROADMAP

The following areas represent potential future development directions:

- Advanced language syntax
- Functions and reusable modules
- Expanded standard library
- Advanced debugging environment
- Runtime performance optimization
- Improved error diagnostics
- Development tooling
- Extended platform support
- More powerful developer workflows

---

# 10. CONTRIBUTION

We welcome developers, contributors, and people interested in programming language development.

### Contribution Workflow

1. Fork the repository.
2. Create a development branch.
3. Implement your changes.
4. Test your implementation.
5. Submit a Pull Request.

Please include clear descriptions and relevant test cases.

---

# 11. COMMUNITY & SUPPORT

**Official Resources**

- Website: https://boxzero.ir
- GitHub Organization: https://github.com/BoxZero-Company
- Repository: https://github.com/BoxZero-Company/BXZ-lang
- Releases: https://github.com/BoxZero-Company/BXZ-lang/releases
- Issues: https://github.com/BoxZero-Company/BXZ-lang/issues

---

# 12. LICENSE

See the [LICENSE](License) file for licensing information.

---

<p align="center">
  <img src="bxz.png" alt="BXZ-LANG" width="110">
</p>

<h2 align="center">BXZ-LANG</h2>

<p align="center">
  <strong>Developed by BoxZero</strong>
  <br>
  Powered by Rust.
  <br>
  <em>Building Beyond Limits.</em>
</p>

<p align="center">
  <sub>BXZ-LANG 1.4.2 · Build 1425</sub>
</p>
