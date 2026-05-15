use egui;
use egui::Ui;
use std::sync::Arc;
use crate::config::Config;

pub struct ChatView {
    messages: Arc<parking_lot::Mutex<Vec<ChatMessage>>>,
    input: Arc<parking_lot::Mutex<String>>,
    is_streaming: Arc<parking_lot::Mutex<bool>>,
    sessions: Arc<parking_lot::Mutex<Vec<ChatSession>>>,
    active_session: Arc<parking_lot::Mutex<usize>>,
    config: Arc<parking_lot::Mutex<Config>>,
}

#[derive(Debug, Clone)]
pub struct ChatMessage {
    pub id: String,
    pub role: MessageRole,
    pub content: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub is_plan: bool,
}

#[derive(Debug, Clone)]
pub struct ChatSession {
    pub id: String,
    pub name: String,
    pub messages: Vec<ChatMessage>,
    created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MessageRole {
    User,
    Assistant,
    System,
    Plan,
}

impl ChatView {
    pub fn new() -> Self {
        let session = ChatSession {
            id: uuid::Uuid::new_v4().to_string(),
            name: "New Session".to_string(),
            messages: vec![
                ChatMessage {
                    id: uuid::Uuid::new_v4().to_string(),
                    role: MessageRole::System,
                    content: "Welcome to Wren_Term AI Chat. I can help you with terminal tasks, plan and execute commands, and manage your system.".to_string(),
                    timestamp: chrono::Utc::now(),
                    is_plan: false,
                }
            ],
            created_at: chrono::Utc::now(),
        };

        Self {
            messages: Arc::new(parking_lot::Mutex::new(session.messages.clone())),
            input: Arc::new(parking_lot::Mutex::new(String::new())),
            is_streaming: Arc::new(parking_lot::Mutex::new(false)),
            sessions: Arc::new(parking_lot::Mutex::new(vec![session])),
            active_session: Arc::new(parking_lot::Mutex::new(0)),
            config: Arc::new(parking_lot::Mutex::new(Config::default())),
        }
    }

    pub fn render(&mut self, ui: &mut Ui, rect: egui::Rect) {
        let input = self.input.lock().clone();
        let streaming = *self.is_streaming.lock();
        let sessions = self.sessions.lock().clone();
        let active = *self.active_session.lock();

        // Session sidebar (narrow)
        ui.horizontal(|ui| {
            // Session sidebar
            ui.vertical(|ui| {
                ui.heading("Sessions");
                for (i, session) in sessions.iter().enumerate() {
                    if i == active {
                        ui.colored_label(ui.visuals().strong_text_color(), &session.name);
                    } else {
                        ui.label(&session.name);
                    }
                }
                ui.separator();
                if ui.button("New Session").clicked() {
                    self.new_session();
                }
            });

            // Chat area
            let chat_width = rect.width() - 150.0;
            if chat_width > 0.0 {
                // Messages list
                let messages = self.messages.lock().clone();
                let formatted = self.format_messages(&messages);

                let mut text = formatted;
                ui.add_sized(
                    [ui.available_width(), ui.available_height() - 50.0],
                    egui::TextEdit::multiline(&mut text)
                        .desired_rows(15)
                        .font(egui::TextStyle::Body)
                        .text_color(ui.visuals().text_color())
                        .frame(false),
                );

                // Input area
                let mut current = self.input.lock();
                ui.horizontal(|ui| {
                    *current = input;
                    ui.text_edit_singleline(&mut *current)
                        .on_hover_text("Ask the AI to do something...");
                    if ui.button("Send").clicked() {
                        self.send_message(current.to_string());
                    }
                    if streaming {
                        if ui.button("Stop").clicked() {
                            *self.is_streaming.lock() = false;
                        }
                    }
                });
            }
        });
    }

    fn format_messages(&self, messages: &[ChatMessage]) -> String {
        messages.iter().map(|msg| {
            let role = match msg.role {
                MessageRole::User => "👤",
                MessageRole::Assistant => "🤖",
                MessageRole::System => "⚙️",
                MessageRole::Plan => "📋",
            };
            if msg.is_plan {
                format!("{}\n{}\n", role, msg.content)
            } else {
                format!("{} {}\n", role, msg.content)
            }
        }).collect()
    }

    fn send_message(&self, text: String) {
        let text = text.trim().to_string();
        if text.is_empty() {
            return;
        }

        let messages = self.messages.clone();
        let input = self.input.clone();

        messages.lock().push(ChatMessage {
            id: uuid::Uuid::new_v4().to_string(),
            role: MessageRole::User,
            content: text.clone(),
            timestamp: chrono::Utc::now(),
            is_plan: false,
        });

        *self.is_streaming.lock() = true;

        tokio::spawn(async move {
            // Simulate streaming response
            let response = format!(
                "I'll help you with: {}\n\nBased on your request, I'll execute the following commands:\n1. Analyze the task\n2. Execute commands\n3. Report results",
                text
            );

            messages.lock().push(ChatMessage {
                id: uuid::Uuid::new_v4().to_string(),
                role: MessageRole::Assistant,
                content: response,
                timestamp: chrono::Utc::now(),
                is_plan: false,
            });
        });
    }

    pub fn new_session(&mut self) {
        let session = ChatSession {
            id: uuid::Uuid::new_v4().to_string(),
            name: format!("Session {}", self.sessions.lock().len() + 1),
            messages: vec![],
            created_at: chrono::Utc::now(),
        };
        self.sessions.lock().push(session);
        *self.active_session.lock() = self.sessions.lock().len() - 1;
        let messages = self.sessions.lock().last().unwrap().messages.clone();
        self.messages = Arc::new(parking_lot::Mutex::new(messages));
    }

    pub fn clear(&mut self) {
        self.messages.lock().clear();
        self.messages.lock().push(ChatMessage {
            id: uuid::Uuid::new_v4().to_string(),
            role: MessageRole::System,
            content: "Chat cleared".to_string(),
            timestamp: chrono::Utc::now(),
            is_plan: false,
        });
    }

    pub fn update_config(&mut self, config: &Config) {
        *self.config.lock() = config.clone();
    }
}
