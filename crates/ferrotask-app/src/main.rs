#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod format;
mod sampling;
mod sort;
mod theme;
mod views;

use app::{App, Message};
use ferrotask_windows::{SysinfoProvider, WindowsAppearanceProvider};
use iced::futures::{Stream, StreamExt, stream};
use iced::{Font, Size, window};
use std::time::Duration;
use tracing_subscriber::EnvFilter;

fn main() -> anyhow::Result<()> {
    #[cfg(windows)]
    if std::env::var_os("WGPU_BACKEND").is_none() {
        std::process::Command::new(std::env::current_exe()?)
            .env("WGPU_BACKEND", "dx12")
            .args(std::env::args_os().skip(1))
            .spawn()?;
        return Ok(());
    }

    let filter = EnvFilter::builder()
        .with_default_directive(tracing::Level::INFO.into())
        .from_env_lossy();
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .try_init()
        .map_err(anyhow::Error::from_boxed)?;

    tracing::info!("Iniciando ferrotask");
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
    .subscription(|_| App::subscription())
    .run()?;
    Ok(())
}

fn samples() -> impl Stream<Item = Message> {
    stream::once(async {
        let result = SysinfoProvider::new()
            .and_then(|provider| sampling::start(Box::new(provider), Duration::from_secs(1)));
        match result {
            Ok((control, samples)) => stream::once(async move { Message::Connected(control) })
                .chain(samples.map(|sample| sample.map_or(Message::Unavailable, Message::Sample)))
                .boxed(),
            Err(error) => {
                tracing::warn!(%error, "No se pudo iniciar el proveedor");
                stream::once(async { Message::Unavailable }).boxed()
            }
        }
    })
    .flatten()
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
