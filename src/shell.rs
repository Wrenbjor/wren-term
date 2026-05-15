//! Shell spawning and management
//!
//! Spawns shells (bash, zsh, fish, pwsh) and manages their I/O.

use color_eyre::Result;
use tracing;

pub struct Shell {
    pub pid: Option<u32>,
    pub shell_path: String,
}

impl Shell {
    pub fn new() -> Result<Self> {
        tracing::info!("Creating shell");
        Ok(Shell {
            pid: None,
            shell_path: which::which("sh")?.to_string_lossy().to_string(),
        })
    }
}
