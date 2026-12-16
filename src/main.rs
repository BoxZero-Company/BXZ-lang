mod cli;
mod lexer;
mod parser;
mod runtime;
mod server;
fn main() {
    // No registry edits, installer launchers, or Explorer restarts at startup.
    std::process::exit(cli::run());
}
