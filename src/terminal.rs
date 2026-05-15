use egui;
use egui::Ui;
use std::sync::Arc;

// Terminal state shared with agent
pub struct Terminal {
    ctx: egui::Context,
    output: Arc<parking_lot::Mutex<Vec<String>>>,
    input: Arc<parking_lot::Mutex<String>>,
    scrollback: Arc<parking_lot::Mutex<String>>,
    active_tab: usize,
    is_running: Arc<parking_lot::Mutex<bool>>,
    tabs: Arc<parking_lot::Mutex<Vec<TabState>>>,
}

#[derive(Clone)]
struct TabState {
    name: String,
    output: Vec<String>,
}

impl Terminal {
    pub fn new(ctx: egui::Context) -> Self {
        Self {
            ctx,
            output: Arc::new(parking_lot::Mutex::new(Vec::new())),
            input: Arc::new(parking_lot::Mutex::new(String::new())),
            scrollback: Arc::new(parking_lot::Mutex::new(
                "Welcome to Wren_Term — AI-first terminal\nType a command and press Enter, or use the Chat to interact with AI\n"
                    .to_string(),
            )),
            tabs: Arc::new(parking_lot::Mutex::new(vec![TabState {
                name: "main".to_string(),
                output: vec![
                    "Welcome to Wren_Term — AI-first terminal".to_string(),
                    "Type a command and press Enter, or use the Chat to interact with AI".to_string(),
                    "".to_string(),
                ],
            }])),
            active_tab: 0,
            is_running: Arc::new(parking_lot::Mutex::new(true)),
        }
    }

    pub fn render(&mut self, ui: &mut Ui) {
        let scrollback = self.scrollback.lock().clone();
        let tabs = self.tabs.lock().clone();
        let active_tab = self.active_tab;
        let input = self.input.lock().clone();
        let output = self.output.lock().clone();

        self.active_tab = active_tab;
        self.scrollback.lock().clear();
        self.scrollback.lock().push_str(&scrollback);
        self.input.lock().clear();
        self.input.lock().push_str(&input);
        self.output.lock().clear();
        self.output.lock().extend(output);

        ui.vertical(|ui| {
            // Tab bar
            ui.horizontal(|ui| {
                ui.add_space(8.0);
                for (i, tab) in tabs.iter().enumerate() {
                    if i == active_tab {
                        ui.colored_label(ui.visuals().strong_text_color(), &format!("▸ {}", tab.name));
                    } else {
                        if ui.button(&tab.name).clicked() {
                            self.active_tab = i;
                        }
                    }
                    ui.add_space(8.0);
                }
            });

            ui.separator();

            // Terminal output
            let desired_height = ui.text_style_height(&egui::TextStyle::Monospace) * 20.0;
            let mut sb = self.scrollback.lock().clone();
            ui.add_sized(
                [ui.available_width(), desired_height.min(ui.available_height())],
                egui::TextEdit::multiline(&mut sb)
                    .desired_rows(20)
                    .font(egui::TextStyle::Monospace)
                    .text_color(ui.visuals().text_color())
                    .frame(true),
            );
            self.scrollback.lock().clear();
            self.scrollback.lock().push_str(&sb);

            // Input line
            let mut current = self.input.lock();
            ui.horizontal(|ui| {
                ui.label("┃");
                ui.text_edit_singleline(&mut *current)
                    .on_hover_text("type a command...");
                if ui.button("Send").clicked() {
                    self.handle_input(&current);
                }
                if ui.button("Clear").clicked() {
                    self.scrollback.lock().clear();
                    self.scrollback.lock().push_str("Terminal cleared\n");
                }
            });
        });
    }

    fn handle_input(&self, text: &str) {
        let mut output = self.output.lock();
        let mut scrollback = self.scrollback.lock();
        let cmd = text.trim().to_string();
        output.push(format!("> {}", cmd));
        scrollback.push_str(&format!("> {}\n", cmd));

        // Execute command in background
        let output = self.output.clone();
        let scrollback = self.scrollback.clone();

        tokio::spawn(async move {
            let result = Self::execute_command(&cmd).await;
            output.lock().push(result);
            scrollback.lock().push_str("Command completed.\n");
        });
    }

    async fn execute_command(cmd: &str) -> String {
        if cmd.is_empty() {
            return String::new();
        }
        match cmd {
            "clear" => "Terminal cleared".to_string(),
            "status" => "Wren_Term is running — AI-first terminal emulator".to_string(),
            "help" => "Commands: help, clear, status, date, echo <text>".to_string(),
            "date" => chrono::Utc::now().to_rfc3339(),
            cmd if cmd.starts_with("echo ") => cmd[5..].to_string(),
            _ => format!("Executing: {}\nCommand completed.", cmd),
        }
    }

    pub fn reset(&self) {
        let mut scrollback = self.scrollback.lock();
        *scrollback = "Terminal session reset\n".to_string();
    }

    pub fn new_tab(&mut self) {
        let len;
        {
            let tabs = self.tabs.lock();
            len = tabs.len();
        }
        let mut tabs = self.tabs.lock();
        tabs.push(TabState {
            name: format!("tab{}", len),
            output: vec!["New tab".to_string()],
        });
    }

    pub fn split_horizontal(&self) {
        // TODO: implement split
    }

    pub fn split_vertical(&self) {
        // TODO: implement split
    }
}
