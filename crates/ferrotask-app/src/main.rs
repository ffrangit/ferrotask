#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod theme;
mod views;

use app::App;
use ferrotask_windows::WindowsAppearanceProvider;
use iced::{Font, Size, window};
use tracing_subscriber::EnvFilter;

fn main() -> anyhow::Result<()> {
    let filter = EnvFilter::builder()
        .with_default_directive(tracing::Level::INFO.into())
        .from_env_lossy();
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .try_init()
        .map_err(anyhow::Error::from_boxed)?;

    iced::application(
        || App::new(&WindowsAppearanceProvider::new()),
        App::update,
        App::view,
    )
    .title("ferrotask")
    .window(window::Settings {
        size: Size::new(1000.0, 700.0),
        min_size: Some(Size::new(800.0, 500.0)),
        ..window::Settings::default()
    })
    .default_font(default_font())
    .theme(App::theme)
    .run()?;
    Ok(())
}

fn default_font() -> Font {
    if let Ok(mut fonts) = iced::advanced::graphics::text::font_system().write() {
        for family in ["Segoe UI Variable", "Segoe UI Variable Text"] {
            if fonts
                .raw()
                .db()
                .faces()
                .any(|face| face.families.iter().any(|(name, _)| name == family))
            {
                return Font::with_name(family);
            }
        }
    }
    Font::DEFAULT
}
