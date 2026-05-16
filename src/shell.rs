//! Shell spawning and management via PTY
//!
//! Uses portable-pty for PTY support with shell switching.

use std::io::{BufRead, BufReader, Write};
use std::sync::{Arc, Mutex};
use std::thread;
use tracing;

/// Shell types supported
#[derive(Debug, Clone, PartialEq)]
pub enum ShellType {
    Bash,
    Zsh,
    Fish,
    Custom(String),
}

impl ShellType {
    pub fn path(&self) -> String {
        match self {
            ShellType::Bash => "/usr/bin/bash".to_string(),
            ShellType::Zsh => "/usr/bin/zsh".to_string(),
            ShellType::Fish => "/usr/bin/fish".to_string(),
            ShellType::Custom(path) => path.clone(),
        }
    }
}

impl std::fmt::Display for ShellType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ShellType::Bash => write!(f, "Bash"),
            ShellType::Zsh => write!(f, "Zsh"),
            ShellType::Fish => write!(f, "Fish"),
            ShellType::Custom(path) => write!(f, "{}", path),
        }
    }
}

/// Shell state
pub struct Shell {
    shell_type: ShellType,
    cwd: String,
    pty_handle: Arc<Mutex<Option<Box<dyn portable_pty::MasterPty + Send>>>>,
    child_handle: Arc<Mutex<Option<Box<dyn portable_pty::Child + Send + Sync>>>>,
    input_tx: Arc<Mutex<Option<crossbeam_channel::Sender<Vec<u8>>>>>,
    output: Arc<Mutex<Vec<String>>>,
    is_running: Arc<Mutex<bool>>,
    kill_handle: Arc<Mutex<Option<Box<dyn portable_pty::ChildKiller + Send + Sync>>>>,
}

impl Shell {
    pub fn new(shell_type: Option<ShellType>) -> color_eyre::Result<Self> {
        let shell_type = shell_type.unwrap_or(ShellType::Bash);
        let cwd = std::env::current_dir()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();

        Self::spawn_shell(&shell_type, &cwd)
    }

    fn spawn_shell(shell_type: &ShellType, cwd: &str) -> color_eyre::Result<Self> {
        let (input_tx, input_rx) = crossbeam_channel::unbounded::<Vec<u8>>();
        let output: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let is_running: Arc<Mutex<bool>> = Arc::new(Mutex::new(true));

        let pty_system = portable_pty::native_pty_system();
        let pair = pty_system
            .openpty(portable_pty::PtySize {
                rows: 24,
                cols: 80,
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(|e| eyre::eyre!(e))?;

        let shell_path = shell_type.path();
        let mut cmd = portable_pty::CommandBuilder::new(&shell_path);
        cmd.arg("-i");
        cmd.arg("-c");
        cmd.arg("exec $SHELL");
        cmd.env("TERM", "xterm-256color");
        cmd.env("SHELL", &shell_path);
        cmd.env("LANG", "en_US.UTF-8");
        cmd.env("PWD", cwd);
        for (key, value) in std::env::vars() {
            cmd.env(key, value);
        }

        let child = pair.slave.spawn_command(cmd).map_err(|e| eyre::eyre!(e))?;
        let master = pair.master;
        let kill_handle = child.clone_killer();

        let pty_handle = Arc::new(Mutex::new(Some(master)));
        let child_handle = Arc::new(Mutex::new(Some(child)));

        tracing::info!("Shell PTY spawned: {}", shell_type.path());

        // Writer thread: sends input to PTY
        let pty_writer = pty_handle.clone();
        let _writer_thread = thread::spawn(move || {
            while let Ok(data) = input_rx.recv() {
                if let Some(ref master) = *pty_writer.lock().unwrap() {
                    let mut writer = master.take_writer().ok();
                    if let Some(ref mut w) = writer {
                        let _ = w.write_all(&data);
                    }
                }
            }
        });

        // Reader thread: reads PTY output
        let output_clone = output.clone();
        let is_running_clone = is_running.clone();
        let pty_reader = pty_handle.clone();
        let _reader_thread = thread::spawn(move || {
            while let Some(ref master) = *pty_reader.lock().unwrap() {
                let reader = master.try_clone_reader().ok();
                if let Some(reader) = reader {
                    let reader = BufReader::new(reader);
                    for line in reader.lines() {
                        match line {
                            Ok(line) => {
                                output_clone.lock().map(|mut out| out.push(line)).ok();
                            }
                            Err(e) => {
                                tracing::error!("PTY read error: {}", e);
                                break;
                            }
                        }
                    }
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            is_running_clone.lock().map(|mut r| *r = false).ok();
        });

        Ok(Shell {
            shell_type: shell_type.clone(),
            cwd: cwd.to_string(),
            pty_handle,
            child_handle,
            input_tx: Arc::new(Mutex::new(Some(input_tx))),
            output,
            is_running,
            kill_handle: Arc::new(Mutex::new(Some(kill_handle))),
        })
    }

    /// Send keystrokes directly to the PTY
    pub fn send_input(&self, input: &str) -> color_eyre::Result<()> {
        if let Some(ref tx) = *self.input_tx.lock().unwrap() {
            tx.send(input.as_bytes().to_vec())?;
        }
        Ok(())
    }

    pub fn get_output(&self) -> Vec<String> {
        if let Ok(mut out) = self.output.lock() {
            out.drain(..).collect()
        } else {
            vec![]
        }
    }

    pub fn snapshot_output(&self) -> Vec<String> {
        if let Ok(out) = self.output.lock() {
            out.clone()
        } else {
            vec![]
        }
    }

    pub fn is_running(&self) -> bool {
        *self.is_running.lock().unwrap()
    }

    /// Kill the PTY and child process
    pub fn kill(&self) {
        if let Some(ref mut child) = *self.child_handle.lock().unwrap() {
            let _ = child.kill();
        }
        if let Some(ref mut killer) = *self.kill_handle.lock().unwrap() {
            let _ = killer.kill();
        }
        *self.is_running.lock().unwrap() = false;
    }

    /// Resize the PTY
    pub fn resize(&self, rows: u16, cols: u16) {
        if let Some(ref master) = *self.pty_handle.lock().unwrap() {
            let _ = master.resize(portable_pty::PtySize {
                rows,
                cols,
                pixel_width: 0,
                pixel_height: 0,
            });
        }
    }

    /// Switch to a different shell (kill + respawn)
    pub fn switch_shell(&mut self, shell_type: ShellType) -> color_eyre::Result<()> {
        self.kill();
        let shell = Self::spawn_shell(&shell_type, &self.cwd)?;
        *self = shell;
        tracing::info!("Switched to shell: {}", shell_type);
        Ok(())
    }

    pub fn set_shell_type(&mut self, shell_type: ShellType) {
        self.shell_type = shell_type;
    }

    pub fn set_cwd(&mut self, cwd: String) {
        self.cwd = cwd;
    }

    pub fn get_shell_type(&self) -> ShellType {
        self.shell_type.clone()
    }

    pub fn get_cwd(&self) -> String {
        self.cwd.clone()
    }
}

impl Drop for Shell {
    fn drop(&mut self) {
        self.kill();
    }
}
