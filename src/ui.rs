//! UI layer using egui
//!
//! Provides the main window with terminal viewport and AI sidebar.

use color_eyre::Result;
use tracing;

pub struct UI {
    pub window: egui::Context,
    pub sidebar_open: bool,
    pub sidebar_width: f32,
}

impl UI {
    pub fn new() -> Result<Self> {
        tracing::info!("Creating UI");
        let ctx = egui::Context::default();
        Ok(UI {
            window: ctx,
            sidebar_open: true,
            sidebar_width: 400.0,
        })
    }
    
    pub fn run(self) -> Result<()> {
        tracing::info!("Running UI loop");
        // TODO: Implement egui app loop with winit
        Ok(())
    }
}
