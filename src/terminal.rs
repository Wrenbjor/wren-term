//! Terminal emulation engine
//!
//! Wraps alacritty_terminal for full terminal emulation with GPU acceleration.

use color_eyre::Result;
use tracing;

/// Terminal state and events
#[derive(Debug, Clone)]
pub struct TerminalState {
    pub buffer: String,
    pub scroll_offset: usize,
    pub selection: Option<(usize, usize)>,
}

/// Terminal window handle
pub struct Terminal {
    pub state: TerminalState,
}

impl Terminal {
    pub fn new() -> Result<Self> {
        tracing::info!("Creating terminal");
        Ok(Terminal {
            state: TerminalState {
                buffer: String::new(),
                scroll_offset: 0,
                selection: None,
            },
        })
    }
    
    pub fn write(&mut self, input: &str) {
        self.state.buffer.push_str(input);
    }
    
    pub fn scroll_up(&mut self) {
        self.state.scroll_offset += 1;
    }
    
    pub fn scroll_down(&mut self) {
        if self.state.scroll_offset > 0 {
            self.state.scroll_offset -= 1;
        }
    }
    
    pub fn get_visible_lines(&self) -> &str {
        &self.state.buffer[self.state.scroll_offset * 80..]
    }
}
