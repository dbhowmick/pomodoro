mod app;
mod config;
mod domain;
mod infrastructure;
mod services;
mod ui;

fn main() {
    // Start logger
    tracing_subscriber::fmt::init();

    app::run();
}
