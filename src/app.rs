//! Application state and event handling
//!
//! Manages the main application loop, window events, and terminal/AI interaction.

use color_eyre::Result;
use tracing;

use crate::config::Config;
use crate::ui::UI;
use crate::ai::AI;
use crate::terminal::Terminal;
use crate::shell::Shell;

/// Main application state
pub struct App {
    pub config: Config,
    pub ui: UI,
    pub ai: AI,
    pub terminal: Terminal,
    pub shell: Shell,
}

impl App {
    pub fn new(mut config: Config) -> Result<Self> {
        tracing::info!("Creating application with config");
        
        let ai = AI::new(&config);
        
        Ok(App {
            ai,
            config,
            ui: UI::new()?,
            terminal: Terminal::new()?,
            shell: Shell::new()?,
        })
    }
    
    pub fn run(self) -> Result<()> {
        tracing::info!("Starting application loop");
        self.ui.run()
    }
}
