//! Wren_Term — AI-First Terminal Emulator
//!
//! A Rust application that combines a real terminal emulator with AI chat
//! and an agent loop for intelligent command execution.

use color_eyre::Result;
use tracing;

mod ai;
mod agent;
mod app;
mod config;
mod terminal;
mod shell;
mod ui;

fn main() -> Result<()> {
    color_eyre::install()?;
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .init();

    tracing::info!("Wren_Term starting up...");

    let config = config::load_config()?;
    tracing::info!("Loaded config with {} providers", config.providers.len());

    let app = app::App::new(config);
    app.run()
}
