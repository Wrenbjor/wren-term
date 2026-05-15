mod app;
mod terminal;
mod chat;
mod llm;
mod agent;
mod config;

use app::App;
use config::Config;
use tracing_subscriber;

fn main() -> eframe::Result {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1400.0, 900.0])
            .with_min_inner_size([800.0, 600.0]),
        ..Default::default()
    };

    let config = Config::load_or_default();
    let llm_client = llm::client::LlmClient::new(config.llm.clone());

    eframe::run_native(
        "Wren_Term",
        options,
        Box::new(move |cc| {
            let terminal = terminal::Terminal::new(cc.egui_ctx.clone());
            let chat_view = chat::ChatView::new();
            let agent = agent::Agent::new(llm_client.clone());

            Ok(Box::new(App::new(terminal, chat_view, agent, config)))
        }),
    )
}
