//! Wren_Term — AI-first terminal emulator
//! 
//! A modern cross-platform terminal emulator with an integrated AI sidebar
//! that has direct, bidirectional communication with the terminal.

use std::env;
use color_eyre::Result;
use tracing;

mod ai;
mod app;
mod config;
mod shell;
mod terminal;
mod ui;

fn main() -> Result<()> {
    // Initialize error reporting
    color_eyre::install()?;
    
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| "wren_term=info,alacritty_terminal=warn".into()))
        .init();
    
    tracing::info!("Wren_Term starting v{}", env!("CARGO_PKG_VERSION"));
    
    // Load configuration
    let config = config::load_config()?;
    tracing::info!("Config loaded: {} providers configured", config.providers.len());
    
    // Initialize the app
    let app = app::App::new(config)?;
    app.run()?;
    
    Ok(())
}
