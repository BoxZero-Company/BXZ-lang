# BXZ-LANG 1.4.2 release contents

This source release contains the Rust language implementation, documentation, examples, assets, and tests.

## Build and verification

Run on a machine with the stable Rust toolchain:

```sh
cargo test
cargo build --release
```

Expected executable: `target/release/bxz` (`bxz.exe` on Windows).

The current authoring environment did not have `rustc` or `cargo` installed, so a native compile/test run could not be performed here. The included test suite is ready to run with the commands above.

## Explicit exclusions

This release source package does not contain `BXZ Install`, setup scripts, installer artwork, or an installer executable.
