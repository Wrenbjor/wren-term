//! App module — the main application entry point.
//!
//! Creates the window, initializes the agent loop, and runs the event loop.

use std::sync::Arc;

use color_eyre::Result;
use tracing;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::WindowAttributes;

use crate::config::Config;
use crate::ui::WrenTermWindow;

pub struct App {
    config: Config,
    window_state: Option<WrenTermWindow>,
    winit_window: Option<Arc<winit::window::Window>>,
}

impl App {
    pub fn new(config: Config) -> Self {
        App {
            config,
            window_state: None,
            winit_window: None,
        }
    }

    pub fn run(mut self) -> Result<()> {
        let event_loop = EventLoop::new()?;
        event_loop.run_app(&mut self)?;
        Ok(())
    }

    fn update_ui(&mut self, ctx: &egui::Context) {
        if let Some(ref mut window) = self.window_state {
            window.update(ctx);
        }
    }
}

impl winit::application::ApplicationHandler<()> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        tracing::info!("Resumed — creating window");
        let window_attrs = WindowAttributes::default()
            .with_title("Wren_Term — AI Terminal")
            .with_inner_size(winit::dpi::LogicalSize::new(
                self.config.window_width,
                self.config.window_height,
            ));
        let winit_window = Arc::new(event_loop.create_window(window_attrs).unwrap());

        let egui_ctx = egui::Context::default();
        let egui_winit = egui_winit::State::new(
            egui_ctx.clone(),
            egui::ViewportId::ROOT,
            &winit_window,
            None,
            None,
            None,
        );

        self.window_state = Some(WrenTermWindow::new(&self.config, egui_winit));
        self.winit_window = Some(winit_window);
        event_loop.set_control_flow(ControlFlow::Poll);
    }

    fn window_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        // Pass events to egui_winit first (handles text input, focus, etc.)
        if let Some(ref winit_window) = self.winit_window {
            if let Some(ref mut window) = self.window_state {
                window.egui_winit.on_window_event(winit_window, &event);
            }
        }

        if let Some(ref mut window) = self.window_state {
            match &event {
                WindowEvent::KeyboardInput {
                    event: key_event,
                    ..
                } => {
                    if key_event.state == winit::event::ElementState::Pressed {
                        match &key_event.logical_key {
                            Key::Named(NamedKey::Tab) => {
                                window.input_focus = match window.input_focus {
                                    crate::ui::InputFocus::Chat => crate::ui::InputFocus::Terminal,
                                    crate::ui::InputFocus::Terminal => crate::ui::InputFocus::Chat,
                                };
                            }
                            Key::Character(s) if s.as_str() == "Enter" => {
                                match window.input_focus {
                                    crate::ui::InputFocus::Chat => {
                                        if !window.chat_input.is_empty() {
                                            window.chat_messages.push(crate::ui::ChatMessage {
                                                role: "user".to_string(),
                                                content: window.chat_input.clone(),
                                                timestamp: "now".to_string(),
                                            });
                                            window.agent_state.status = crate::agent::AgentStatus::Thinking;
                                            let input = window.chat_input.clone();
                                            window.chat_input.clear();
                                            if let Some(ref agent) = window.agent {
                                                agent.send_input(&input);
                                            }
                                        }
                                    }
                                    crate::ui::InputFocus::Terminal => {
                                        if let Some(ref shell) = window.shell {
                                            let mut shell = shell.lock().unwrap();
                                            shell.send_input("\n");
                                        }
                                    }
                                }
                            }
                            Key::Named(NamedKey::Escape) => {
                                window.show_settings = false;
                                window.show_plan = false;
                            }
                            _ => {}
                        }
                    }
                }
                WindowEvent::CloseRequested => {
                    tracing::info!("Close requested");
                    self.window_state.take();
                }
                WindowEvent::Resized(size) => {
                    tracing::info!("Resized: {}x{}", size.width, size.height);
                    if let Some(ref shell) = window.shell {
                        let mut shell = shell.lock().unwrap();
                        shell.resize(size.height as u16, size.width as u16);
                    }
                }
                _ => {}
            }
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(ref mut window) = self.window_state {
            window.render();
        }
    }
}