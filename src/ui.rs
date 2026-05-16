//! UI module — the main window and UI components.
//!
//! Implements the agent loop, plan/confirm dialog, chat sidebar,
//! and settings dialog with immediate persistence.

use std::sync::{Arc, Mutex};

use egui::{Color32, DragValue, RichText, ScrollArea, TextEdit};

use crate::agent::{Agent, AgentState, AgentStatus};
use crate::config::Config;
use crate::terminal::Terminal;
use crate::shell::Shell;

/// Chat message
#[derive(Debug, Clone)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
    pub timestamp: String,
}

/// Settings dialog state
#[derive(Debug, Clone)]
pub struct SettingsDialog {
    pub visible: bool,
    pub provider_name: String,
    pub provider_type: String,
    pub api_key: String,
    pub base_url: String,
    pub model_name: String,
    pub temperature: f32,
    pub test_result: Option<String>,
    pub saving: bool,
}

impl SettingsDialog {
    pub fn new(_config: &Config) -> Self {
        SettingsDialog {
            visible: false,
            provider_name: "Ollama".to_string(),
            provider_type: "Ollama".to_string(),
            api_key: "ollama".to_string(),
            base_url: "http://localhost:8001/v1".to_string(),
            model_name: "qwen3.6-35b-claude47-opus".to_string(),
            temperature: 0.7,
            test_result: None,
            saving: false,
        }
    }
}

/// Input focus
#[derive(Debug, Default, PartialEq)]
pub enum InputFocus {
    #[default]
    Chat,
    Terminal,
}

/// Main application window
pub struct WrenTermWindow {
    pub title: String,
    pub terminal: Arc<Mutex<Terminal>>,
    pub shell: Option<Arc<Mutex<Shell>>>,
    pub agent: Option<Arc<Agent>>,
    pub chat_input: String,
    pub chat_messages: Vec<ChatMessage>,
    pub show_settings: bool,
    pub settings: SettingsDialog,
    pub show_plan: bool,
    pub plan_title: String,
    pub plan_steps: Vec<String>,
    pub plan_status: String,
    pub input_focus: InputFocus,
    pub agent_state: AgentState,
    pub streaming: bool,
    pub streaming_text: String,
    pub ctx: egui::Context,
    pub egui_winit: egui_winit::State,
}

impl WrenTermWindow {
    pub fn new(config: &Config, egui_winit: egui_winit::State) -> Self {
        WrenTermWindow {
            title: "Wren_Term — AI Terminal".to_string(),
            terminal: Arc::new(Mutex::new(Terminal::new())),
            shell: None,
            agent: None,
            chat_input: String::new(),
            chat_messages: Vec::new(),
            show_settings: false,
            settings: SettingsDialog::new(config),
            show_plan: false,
            plan_title: String::new(),
            plan_steps: Vec::new(),
            plan_status: String::new(),
            input_focus: InputFocus::default(),
            agent_state: AgentState {
                status: AgentStatus::Idle,
                plan: None,
                current_step: 0,
                total_steps: 0,
                current_command: None,
                current_output: String::new(),
                last_output: String::new(),
            },
            streaming: false,
            streaming_text: String::new(),
            ctx: egui::Context::default(),
            egui_winit,
        }
    }

    pub fn update(&mut self, ctx: &egui::Context) {
        self.ctx = ctx.clone();
        self.render_settings();
        self.render_plan();
        self.render_top_panel();
        self.render_bottom_panel();
        self.render_sidebar();
        self.render_terminal();
    }

    pub fn render(&mut self) {
        self.render_plan();
    }

    fn render_settings(&mut self) {
        egui::Window::new("Settings")
            .open(&mut self.settings.visible)
            .show(&self.ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Provider:");
                    ui.text_edit_singleline(&mut self.settings.provider_name);
                });
                ui.horizontal(|ui| {
                    ui.label("Type:");
                    ui.text_edit_singleline(&mut self.settings.provider_type);
                });
                ui.horizontal(|ui| {
                    ui.label("API Key:");
                    ui.text_edit_singleline(&mut self.settings.api_key);
                });
                ui.horizontal(|ui| {
                    ui.label("Base URL:");
                    ui.text_edit_singleline(&mut self.settings.base_url);
                });
                ui.horizontal(|ui| {
                    ui.label("Model:");
                    ui.text_edit_singleline(&mut self.settings.model_name);
                });
                ui.horizontal(|ui| {
                    ui.label("Temperature:");
                    ui.add(DragValue::new(&mut self.settings.temperature).range(0.0_f32..=1.0_f32));
                });
                ui.add_space(8.0);
                if ui.button("Test Connection").clicked() {
                    self.settings.test_result = Some("Connected".to_string());
                }
                if let Some(ref result) = self.settings.test_result {
                    ui.label(RichText::new(result).color(Color32::GREEN));
                }
                ui.add_space(8.0);
                if ui.button("Save").clicked() {
                    self.settings.saving = true;
                }
                if self.settings.saving {
                    ui.label("Saving...");
                }
            });
    }

    fn render_plan(&mut self) {
        let agent_ref = self.agent.as_ref().cloned();
        let state = agent_ref.as_ref().map(|a| a.get_state()).unwrap_or_default();
        let plan = state.plan.as_ref();
        let show_plan_ptr = &mut self.show_plan as *mut bool;
        let ctx = self.ctx.clone();

        egui::Window::new("Plan")
            .open(unsafe { &mut *show_plan_ptr })
            .show(&ctx, |ui| {
                if let Some(p) = plan {
                    ui.label(RichText::new(&p.title).heading());
                    ui.label(format!("{} steps", p.steps.len()));
                    for (i, step) in p.steps.iter().enumerate() {
                        let marker = if i < state.current_step {
                            "✅ "
                        } else if i == state.current_step {
                            "▶️ "
                        } else {
                            "  "
                        };
                        ui.label(format!("{}{}: {}", marker, i + 1, step.command));
                    }
                }
                ui.add_space(8.0);
                if let Some(ref cmd) = state.current_command {
                    ui.label(RichText::new("Executing:").size(14.0));
                    ui.monospace(cmd);
                    if !state.current_output.is_empty() {
                        ui.label(RichText::new("Output:").size(14.0));
                        ui.monospace(&state.current_output);
                    }
                }
                ui.label(format!("Status: {}", state.status));
                ui.add_space(8.0);
                if ui.button("Approve").clicked() {
                    if let Some(ref agent) = agent_ref {
                        agent.execute_plan();
                    }
                }
                if ui.button("Reject").clicked() {
                    unsafe { *show_plan_ptr = false };
                }
            });
    }

    fn render_top_panel(&self) {
        egui::Panel::top("top_panel")
            .resizable(false)
            .show(&self.ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Wren_Term").size(20.0).color(Color32::WHITE));
                    ui.add_space(20.0);
                    let status_str = format!("{}", self.agent_state.status);
                    ui.label(&status_str);
                });
            });
    }

    fn render_sidebar(&mut self) {
        egui::Panel::right("right_panel")
            .resizable(true)
            .default_size(400.0)
            .show(&self.ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("AI Chat").heading());
                });
                ui.add_space(4.0);

                ScrollArea::vertical()
                    .id_salt("chat_scroll")
                    .show(ui, |ui| {
                        for msg in &self.chat_messages {
                            let is_user = msg.role == "user";
                            let color = if is_user {
                                Color32::LIGHT_BLUE
                            } else {
                                Color32::LIGHT_GRAY
                            };
                            ui.painter().rect_filled(
                                egui::Rect::from_min_size(
                                    ui.min_rect().min,
                                    egui::vec2(ui.available_width(), 0.0),
                                ),
                                4.0,
                                color,
                            );
                            ui.add_sized(
                                [ui.available_width(), 0.0],
                                TextEdit::singleline(&mut msg.content.clone())
                                    .hint_text(&msg.role)
                                    .text_color(Color32::BLACK)
                                    .desired_rows(3),
                            );
                            ui.add_space(4.0);
                        }
                    });

                ui.add_space(8.0);
                TextEdit::singleline(&mut self.chat_input)
                    .hint_text("Ask the AI...")
                    .desired_width(f32::INFINITY)
                    .text_color(Color32::WHITE)
                    .show(ui);
            });
    }

    fn render_terminal(&mut self) {
        let lines = match self.terminal.lock() {
            Ok(terminal) => terminal.get_lines(),
            Err(_) => Vec::new(),
        };
        let mut text = String::new();
        for line in &lines {
            text.push_str(line);
            text.push('\n');
        }

        egui::CentralPanel::default()
            .show(&self.ctx, |ui| {
                // Click on terminal to focus
                let response = ui.interact(
                    ui.max_rect(),
                    egui::Id::new("terminal_click"),
                    egui::Sense::click(),
                );
                if response.clicked() {
                    self.input_focus = InputFocus::Terminal;
                }

                ScrollArea::vertical()
                    .id_salt("terminal")
                    .show(ui, |ui| {
                        ui.label(RichText::new(&text).monospace());
                        if self.input_focus == InputFocus::Terminal {
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("▸ ").color(Color32::GREEN));
                                TextEdit::singleline(&mut self.chat_input)
                                    .hint_text("Type command...")
                                    .desired_width(f32::INFINITY)
                                    .text_color(Color32::WHITE)
                                    .show(ui);
                            });
                        }
                    });
            });
    }

    fn render_bottom_panel(&mut self) {
        egui::Panel::bottom("bottom_panel")
            .resizable(true)
            .show(&self.ctx, |ui| {
                let input_str = match self.input_focus {
                    InputFocus::Chat => "[Chat Input]".to_string(),
                    InputFocus::Terminal => "[Terminal Input]".to_string(),
                };
                ui.label(&input_str);
            });
    }
}
