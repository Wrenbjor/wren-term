use crate::terminal::Terminal;
use crate::chat::ChatView;
use crate::agent::Agent;
use crate::config::Config;
use egui;

pub struct App {
    terminal: Terminal,
    chat_view: ChatView,
    agent: Agent,
    config: Config,
    show_sidebar: bool,
    sidebar_width: f32,
    terminal_split_ratio: f32,
}

impl App {
    pub fn new(terminal: Terminal, chat_view: ChatView, agent: Agent, config: Config) -> Self {
        Self {
            terminal,
            chat_view,
            agent,
            config,
            show_sidebar: true,
            sidebar_width: 400.0,
            terminal_split_ratio: 0.65,
        }
    }

    fn show_menu(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("New Session").clicked() {
                        self.chat_view.new_session();
                        self.terminal.reset();
                    }
                    if ui.button("Settings").clicked() {
                        self.show_sidebar = true;
                    }
                    if ui.button("Quit").clicked() {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
                ui.menu_button("View", |ui| {
                    if ui.toggle_value(&mut self.show_sidebar, "Show Sidebar").clicked() {
                        self.chat_view.update_config(&self.config);
                    }
                });
                ui.menu_button("Terminal", |ui| {
                    if ui.button("New Tab").clicked() {
                        self.terminal.new_tab();
                    }
                    if ui.button("Split Horizontal").clicked() {
                        self.terminal.split_horizontal();
                    }
                    if ui.button("Split Vertical").clicked() {
                        self.terminal.split_vertical();
                    }
                });
                ui.menu_button("Chat", |ui| {
                    if ui.button("New Chat").clicked() {
                        self.chat_view.new_session();
                    }
                    if ui.button("Clear Chat").clicked() {
                        self.chat_view.clear();
                    }
                });
                ui.add_space(10.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.toggle_value(&mut self.show_sidebar, "Chat").clicked() {}
                });
            });
        });
    }

    fn show_main(&mut self, ctx: &egui::Context) {
        let show_sidebar = self.show_sidebar;
        let ratio = self.terminal_split_ratio;

        egui::CentralPanel::default().show(ctx, |ui| {
            let terminal_width = if show_sidebar {
                ui.available_width() * ratio
            } else {
                ui.available_width()
            };

            let terminal_panel = egui::SidePanel::left("terminal_panel")
                .default_width(terminal_width)
                .show(ctx, |ui| {
                    self.terminal.render(ui);
                });

            // Sidebar
            if show_sidebar {
                let sidebar_rect = egui::Rect::from_min_size(
                    terminal_panel.response.rect.right_top(),
                    egui::vec2(ui.available_width(), ui.available_height()),
                );

                self.chat_view.render(ui, sidebar_rect);
            }
        });
    }

    fn show_agent_approval(&mut self, ctx: &egui::Context) {
        if self.agent.is_waiting_for_approval() {
            egui::Window::new("Agent Plan")
                .collapsible(false)
                .resizable(true)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.heading("Agent Plan");
                    ui.separator();
                    for step in self.agent.get_pending_steps() {
                        ui.label(&format!(
                            "  {} {} - {}",
                            step.index, step.command, step.description
                        ));
                    }
                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui.button("Approve & Execute").clicked() {
                            self.agent.approve();
                        }
                        if ui.button("Reject").clicked() {
                            self.agent.reject();
                        }
                        if ui.button("Edit Plan").clicked() {
                            self.agent.edit_plan();
                        }
                    });
                });
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.show_menu(ctx);
        self.show_main(ctx);
        self.show_agent_approval(ctx);
        ctx.request_repaint();
    }
}
