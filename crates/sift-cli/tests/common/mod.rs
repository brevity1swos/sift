//! Helpers shared by the sift-cli integration tests.

use assert_cmd::Command;
use std::path::PathBuf;

/// A command for the `sift-hook` binary, which lives in another workspace crate.
///
/// Cargo only sets `CARGO_BIN_EXE_<name>` for binaries of the crate under test,
/// and assert_cmd's fallback guess at the target directory breaks under the
/// build-dir layout Cargo uses from Rust 1.100. Instead, walk up from this test
/// executable to the first directory holding the binary, which is the profile
/// directory (e.g. `target/debug`) under both the old and new layouts.
///
/// The binary must already be built: `cargo test --workspace` builds it, while
/// `cargo test -p sift-cli` alone does not.
pub fn sift_hook() -> Command {
    Command::new(workspace_bin("sift-hook"))
}

fn workspace_bin(name: &str) -> PathBuf {
    let file = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    let exe = std::env::current_exe().expect("current test executable path");
    exe.ancestors()
        .skip(1)
        .map(|dir| dir.join(&file))
        .find(|p| p.is_file())
        .unwrap_or_else(|| {
            panic!(
                "`{file}` not found above {}; build it first (`cargo test --workspace`)",
                exe.display()
            )
        })
}
