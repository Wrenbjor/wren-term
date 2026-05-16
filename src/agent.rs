//! Agent loop — the headline feature.
//!
//! Runs as a background thread. The loop:
//! 1. Polls terminal output from shell PTY
//! 2. Calls LLM for plan generation
//! 3. Shows plan dialog for user approval
//! 4. Executes commands via PTY, capturing output
//! 5. Streams results back to chat

use std::sync::{Arc, Mutex};
use std::thread;
use tracing;

use super::ai::{AI, LlmClient, Message, MessageRole, AIPlan, AICommand};
use super::terminal::Terminal;
use super::shell::Shell;

/// Agent state — shared with UI for display
#[derive(Debug, Clone, Default)]
pub struct AgentState {
    pub status: AgentStatus,
    pub plan: Option<AIPlan>,
    pub current_step: usize,
    pub total_steps: usize,
    pub current_command: Option<String>,
    pub current_output: String,
    pub last_output: String,
}

/// Agent status with execution tracking
#[derive(Debug, Clone, PartialEq, Default)]
pub enum AgentStatus {
    #[default]
    Idle,
    Thinking,
    Planning,
    Running,
    ExecutingCommand { index: usize, total: usize },
    Done,
    Error(String),
}

impl std::fmt::Display for AgentStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AgentStatus::Idle => write!(f, "Idle"),
            AgentStatus::Thinking => write!(f, "Thinking..."),
            AgentStatus::Planning => write!(f, "Planning..."),
            AgentStatus::Running => write!(f, "Running"),
            AgentStatus::ExecutingCommand { index, total } => {
                write!(f, "Executing {}/{}", index + 1, total)
            }
            AgentStatus::Done => write!(f, "Done"),
            AgentStatus::Error(e) => write!(f, "Error: {}", e),
        }
    }
}

/// Agent loop that runs in background
pub struct Agent {
    pub state: Arc<Mutex<AgentState>>,
    pub ai: AI,
    pub terminal: Arc<Mutex<Terminal>>,
    pub shell: Arc<Mutex<Shell>>,
    pub running: std::sync::atomic::AtomicBool,
    pub chat_history: Arc<Mutex<Vec<Message>>>,
    pub input_tx: Arc<Mutex<Option<crossbeam_channel::Sender<String>>>>,
    pub input_rx: Arc<Mutex<Option<crossbeam_channel::Receiver<String>>>>,
}

impl Agent {
    pub fn new(ai: AI, terminal: Arc<Mutex<Terminal>>, shell: Arc<Mutex<Shell>>) -> Self {
        let (input_tx, input_rx) = crossbeam_channel::unbounded();
        Agent {
            state: Arc::new(Mutex::new(AgentState {
                status: AgentStatus::Idle,
                plan: None,
                current_step: 0,
                total_steps: 0,
                current_command: None,
                current_output: String::new(),
                last_output: String::new(),
            })),
            ai,
            terminal,
            shell,
            running: std::sync::atomic::AtomicBool::new(false),
            chat_history: Arc::new(Mutex::new(Vec::new())),
            input_tx: Arc::new(Mutex::new(Some(input_tx))),
            input_rx: Arc::new(Mutex::new(Some(input_rx))),
        }
    }

    /// Start the agent loop thread
    pub fn start(&self) {
        if self.running.load(std::sync::atomic::Ordering::Relaxed) {
            return;
        }
        self.running.store(true, std::sync::atomic::Ordering::Relaxed);
        let agent = self.clone();
        thread::spawn(move || {
            agent.loop_thread();
        });
    }

    /// Stop the agent loop thread
    pub fn stop(&self) {
        self.running.store(false, std::sync::atomic::Ordering::Relaxed);
    }

    /// Run the agent loop in a thread
    fn loop_thread(&self) {
        tracing::info!("Agent loop started");
        while self.running.load(std::sync::atomic::Ordering::Relaxed) {
            // Check for chat input (AI commands to execute)
            if let Some(input) = self.poll_input() {
                self.process_chat_input(input);
            }

            // Poll terminal output from shell
            self.poll_terminal();

            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        tracing::info!("Agent loop stopped");
    }

    /// Poll for new input from chat
    fn poll_input(&self) -> Option<String> {
        if let Some(rx) = self.input_rx.lock().unwrap().as_ref() {
            match rx.try_recv() {
                Ok(input) => Some(input),
                Err(crossbeam_channel::TryRecvError::Empty) => None,
                Err(_) => None,
            }
        } else {
            None
        }
    }

    /// Send input to the agent
    pub fn send_input(&self, input: &str) {
        if let Some(tx) = self.input_tx.lock().unwrap().as_ref() {
            let _ = tx.send(input.to_string());
        }
    }

    /// Process chat input: call LLM, get plan, show in UI
    fn process_chat_input(&self, input: String) {
        let mut state = self.state.lock().unwrap();
        state.status = AgentStatus::Planning;

        // Build messages with terminal context
        let terminal_output = self.poll_terminal_output();
        let messages = self.build_messages_with_terminal(&input, &terminal_output);

        // Call LLM
        let provider = self.ai.get_default_provider();
        let client = LlmClient::new(provider);

        match client.chat(&messages) {
            Ok(response) => {
                let plan = self.parse_plan_response(&response);
                state.plan = Some(plan.clone());
                state.total_steps = plan.steps.len();
                state.current_step = 0;
                state.status = AgentStatus::Planning;
                tracing::info!(
                    "Agent plan: {} steps, input: {}",
                    plan.steps.len(),
                    input
                );
            }
            Err(e) => {
                state.status = AgentStatus::Error(e.to_string());
            }
        }
    }

    /// Build messages including terminal context for LLM
    fn build_messages_with_terminal(&self, input: &str, terminal_output: &str) -> Vec<Message> {
        let mut messages = Vec::new();
        messages.push(Message {
            role: MessageRole::System,
            content: format!(
                "You are Wren_Term, an AI assistant with direct access to a terminal emulator.\n\n\
                 Current terminal output (last 2000 chars):\n{}\n\n\
                 User question: {}",
                &terminal_output[..terminal_output.len().min(2000)],
                input
            ),
        });
        messages.push(Message {
            role: MessageRole::User,
            content: input.to_string(),
        });
        messages
    }

    /// Parse LLM response into a plan with commands
    fn parse_plan_response(&self, response: &str) -> AIPlan {
        let lines: Vec<&str> = response.lines().collect();
        let title = lines.first().map(|l| l.trim().to_string()).unwrap_or_default();
        let steps: Vec<AICommand> = lines
            .iter()
            .skip(1)
            .filter(|l| l.trim().starts_with('-') || l.trim().starts_with('*'))
            .map(|l| {
                let cmd = l
                    .trim()
                    .trim_start_matches(|c| c == '-' || c == '*')
                    .trim();
                AICommand {
                    command: cmd.to_string(),
                    description: cmd.to_string(),
                    confirmed: false,
                }
            })
            .collect();

        AIPlan {
            title,
            steps,
            status: super::ai::PlanStatus::Pending,
        }
    }

    /// Read terminal output from the shell's output buffer
    fn poll_terminal_output(&self) -> String {
        if let Ok(shell) = self.shell.lock() {
            shell.snapshot_output().join("\n")
        } else {
            String::new()
        }
    }

    /// Poll terminal output and update state
    fn poll_terminal(&self) {
        let mut state = self.state.lock().unwrap();
        state.last_output = self.poll_terminal_output();
    }

    /// Execute a plan: run commands from plan, capture output
    pub fn execute_plan(&self) {
        let plan = {
            let state = self.state.lock().unwrap();
            state.plan.as_ref().cloned()
        };
        if let Some(plan) = plan {
            let mut state = self.state.lock().unwrap();
            state.status = AgentStatus::Running;

            // Execute each command in the plan
            for (i, step) in plan.steps.iter().enumerate() {
                let mut state = self.state.lock().unwrap();
                state.status = AgentStatus::ExecutingCommand {
                    index: i,
                    total: plan.steps.len(),
                };
                state.current_step = i;
                state.current_command = Some(step.command.clone());

                // Release lock before executing
                drop(state);

                // Execute command
                let output = self.execute_command(&step.command);
                tracing::info!("Command output:\n{}", output);

                // Update state with output
                let mut state = self.state.lock().unwrap();
                state.current_output = output;
            }

            // Final state update
            let mut state = self.state.lock().unwrap();
            state.status = AgentStatus::Done;
            state.current_command = None;
            state.current_step = state.total_steps;
        }
    }

    /// Execute a single command via PTY and capture output
    fn execute_command(&self, command: &str) -> String {
        tracing::info!("Executing: {}", command);
        let mut output = String::new();

        // Send command to shell
        if let Ok(shell) = self.shell.lock() {
            let _ = shell.send_input(&format!("{}\n", command));
        }

        // Wait for output (poll for a bit)
        let mut last_output = String::new();
        for _ in 0..50 {
            std::thread::sleep(std::time::Duration::from_millis(100));
            if let Ok(shell) = self.shell.lock() {
                let new_output = shell.snapshot_output();
                if !new_output.is_empty() {
                    last_output = new_output.join("\n");
                    output = last_output.clone();
                }
            }
        }

        tracing::info!("Command '{}' output: {}", command, output);
        output
    }

    /// Get the current agent state
    pub fn get_state(&self) -> AgentState {
        self.state.lock().unwrap().clone()
    }
}

impl Clone for Agent {
    fn clone(&self) -> Self {
        Agent {
            state: self.state.clone(),
            ai: self.ai.clone(),
            terminal: self.terminal.clone(),
            shell: self.shell.clone(),
            running: std::sync::atomic::AtomicBool::new(
                self.running.load(std::sync::atomic::Ordering::Relaxed),
            ),
            chat_history: self.chat_history.clone(),
            input_tx: self.input_tx.clone(),
            input_rx: self.input_rx.clone(),
        }
    }
}
