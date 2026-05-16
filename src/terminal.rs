//! Terminal emulation engine.
//!
//! Wraps PTY output into a ring buffer for efficient access.
//! Provides both raw bytes and cleaned text output for AI consumption.

use std::sync::{Arc, Mutex, mpsc};
use tracing;

/// Terminal state and events
#[derive(Debug, Clone)]
pub struct TerminalState {
    pub buffer: String,
    pub scroll_offset: usize,
    pub selection: Option<(usize, usize)>,
    pub cursor_visible: bool,
    pub cursor_pos: (usize, usize),
    pub title: String,
    pub cwd: String,
}

impl Default for TerminalState {
    fn default() -> Self {
        TerminalState {
            buffer: String::new(),
            scroll_offset: 0,
            selection: None,
            cursor_visible: true,
            cursor_pos: (0, 0),
            title: String::new(),
            cwd: std::env::current_dir()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string(),
        }
    }
}

/// Terminal output events
#[derive(Debug, Clone)]
pub enum TermEvent {
    Output(String),
    CursorMove(usize, usize),
    TitleChange(String),
    CwdChange(String),
    Selection((usize, usize)),
    ScrollChanged(usize),
}

/// Ring buffer for terminal output
pub struct TerminalBuffer {
    lines: Vec<String>,
    max_lines: usize,
}

impl TerminalBuffer {
    pub fn new(max_lines: usize) -> Self {
        TerminalBuffer {
            lines: Vec::with_capacity(max_lines),
            max_lines,
        }
    }

    /// Add a line to the buffer, evicting old lines if full
    pub fn push_line(&mut self, line: String) {
        self.lines.push(line);
        while self.lines.len() > self.max_lines {
            self.lines.remove(0);
        }
    }

    /// Get all lines as a single string (for AI consumption)
    pub fn as_text(&self) -> String {
        self.lines.join("\n")
    }

    /// Get visible lines
    pub fn get_visible(&self) -> Vec<String> {
        self.lines.clone()
    }
}

/// Main terminal emulation
pub struct Terminal {
    pub state: Mutex<TerminalState>,
    pub buffer: Arc<Mutex<TerminalBuffer>>,
    pub config: crate::config::Config,
    pub event_tx: Arc<Mutex<Option<mpsc::Sender<TermEvent>>>>,
    pub event_rx: Arc<Mutex<Option<mpsc::Receiver<TermEvent>>>>,
}

impl Terminal {
    pub fn new() -> Self {
        Terminal {
            state: Mutex::new(TerminalState::default()),
            buffer: Arc::new(Mutex::new(TerminalBuffer::new(500))),
            config: crate::config::Config::new(),
            event_tx: Arc::new(Mutex::new(None)),
            event_rx: Arc::new(Mutex::new(None)),
        }
    }

    pub fn init_events(&self) {
        let (tx, rx) = mpsc::channel::<TermEvent>();
        *self.event_tx.lock().unwrap() = Some(tx);
        *self.event_rx.lock().unwrap() = Some(rx);
    }

    pub fn write(&self, input: &str) {
        let mut state = self.state.lock().unwrap();
        state.buffer.push_str(input);
    }

    pub fn write_to_terminal(&self, output: &str) {
        let mut buf = self.buffer.lock().unwrap();
        for line in output.split('\n') {
            buf.push_line(line.to_string());
        }
        tracing::trace!("Terminal wrote {} lines", output.split('\n').count());
    }

    pub fn write_raw(&self, raw_bytes: &[u8]) {
        if let Ok(text) = std::str::from_utf8(raw_bytes) {
            self.write_to_terminal(text);
        }
    }

    pub fn scroll_up(&self) {
        let mut state = self.state.lock().unwrap();
        state.scroll_offset += 1;
    }

    pub fn scroll_down(&self) {
        let mut state = self.state.lock().unwrap();
        state.scroll_offset = state.scroll_offset.saturating_sub(1);
    }

    pub fn get_visible_lines(&self) -> String {
        let state = self.state.lock().unwrap();
        let start = state.scroll_offset * 80;
        if start >= state.buffer.len() {
            state.buffer.clone()
        } else {
            state.buffer[start..].to_string()
        }
    }

    pub fn get_lines(&self) -> Vec<String> {
        let buf = self.buffer.lock().unwrap();
        buf.get_visible()
    }

    /// Get all terminal output as text (for AI consumption)
    pub fn get_all_output(&self) -> String {
        let buf = self.buffer.lock().unwrap();
        buf.as_text()
    }

    pub fn clear(&self) {
        let mut state = self.state.lock().unwrap();
        state.buffer.clear();
        state.scroll_offset = 0;
        state.cursor_pos = (0, 0);
        let mut buf = self.buffer.lock().unwrap();
        buf.lines.clear();
    }

    pub fn get_event(&self) -> Option<TermEvent> {
        if let Some(rx) = self.event_rx.lock().unwrap().as_ref() {
            rx.try_recv().ok()
        } else {
            None
        }
    }
}
