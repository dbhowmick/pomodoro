use crate::{
    infrastructure::assets::{Assets, resolve_assets_dir},
    services::audio::AudioEngine,
    ui::screens::focus_screen::FocusScreen,
};

use gpui::{App, AppContext, Bounds, WindowBounds, WindowDecorations, WindowOptions, px, size};
use gpui_platform::application;
use tracing::error;

const WINDOW_WIDTH: f32 = 390.0;
const WINDOW_HEIGHT: f32 = 800.0;

pub fn run() {
    let assets_dir = resolve_assets_dir();

    application()
        .with_assets(Assets::new(assets_dir.clone()))
        .run(move |cx: &mut App| {
            cx.on_window_closed(|cx, _window_id| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();

            let bounds = Bounds::centered(None, size(px(WINDOW_WIDTH), px(WINDOW_HEIGHT)), cx);
            let audio = AudioEngine::new(assets_dir.join("sounds"));

            let opened = cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_decorations: Some(WindowDecorations::Client),
                    is_resizable: false,
                    ..Default::default()
                },
                |_window, cx| cx.new(|_cx| FocusScreen::new(audio)),
            );

            cx.activate(true);

            cx.spawn(async move |cx| {
                if let Err(err) = opened.await {
                    error!("Could not open the main window: {err}");
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();
        });
}
