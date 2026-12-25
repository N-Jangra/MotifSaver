//! What the daemon and the `motifsaver` command share.

pub mod journal;
pub mod rules;

use anyhow::{Context, Result};
use std::path::PathBuf;

/// A file in `$XDG_RUNTIME_DIR`, which only the current user can open.
pub fn runtime_file(name: &str) -> Result<PathBuf> {
    let dir = std::env::var_os("XDG_RUNTIME_DIR").context("XDG_RUNTIME_DIR is not set")?;
    Ok(PathBuf::from(dir).join(name))
}

/// The socket the daemon listens on.
pub fn socket_path() -> Result<PathBuf> {
    runtime_file("motifsaver.sock")
}

/// Whether the GNOME extension that can hold the screen is loaded and ready.
pub fn password_ready() -> bool {
    std::process::Command::new("gdbus")
        .args(["call", "--session", "--timeout", "2", "--dest", "org.gnome.Shell"])
        .args(["--object-path", "/org/motifsaver/Lock", "--method", "org.motifsaver.Lock.Ready"])
        .output()
        .is_ok_and(|out| out.status.success() && out.stdout.starts_with(b"(true"))
}
