# Changelog

## BXZ-LANG 1.4.2

### Core
- Reworked lexical analysis to report invalid characters, malformed numbers, unterminated strings and invalid escape endings with source locations.
- Added parser diagnostics with line and column information.
- Added duplicate-unit validation and empty-program validation.
- Added explicit runtime errors for undefined variables.
- Added a reusable compile/check pipeline.

### CLI and runtime
- Added `run`, `check`, and `repl` commands.
- Improved argument validation and exit codes.
- Added a local-only development HTTP server with `/` and `/health` endpoints.
- Removed automatic Windows registry modification and Explorer restart behavior.

### Quality
- Added unit tests for lexer, parser, and runtime validation.
- Added optimized release profile.
- Removed installer-related files from the release source package.
