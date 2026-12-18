use ferrotask_core::{Appearance, AppearanceProvider, ColorScheme, ProviderError, Rgb, WatchGuard};
use std::sync::{Arc, Mutex};
use windows::Foundation::TypedEventHandler;
use windows::UI::Color;
use windows::UI::ViewManagement::{UIColorType, UISettings};
use windows::core::IInspectable;

#[derive(Default)]
pub struct WindowsAppearanceProvider;

impl WindowsAppearanceProvider {
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

fn scheme_from_background(Rgb { r, g, b }: Rgb) -> ColorScheme {
    let luminance = 2126 * u32::from(r) + 7152 * u32::from(g) + 722 * u32::from(b);
    if luminance < 255 * 5000 {
        ColorScheme::Dark
    } else {
        ColorScheme::Light
    }
}

fn rgb(color: Color) -> Rgb {
    Rgb {
        r: color.R,
        g: color.G,
        b: color.B,
    }
}

fn read_appearance(settings: &UISettings) -> windows::core::Result<Appearance> {
    let background = settings.GetColorValue(UIColorType::Background)?;
    let accent = settings.GetColorValue(UIColorType::Accent)?;
    Ok(Appearance {
        scheme: scheme_from_background(rgb(background)),
        accent: rgb(accent),
    })
}

fn unavailable(action: &str) -> impl FnOnce(windows::core::Error) -> ProviderError {
    move |error| ProviderError::Unavailable {
        reason: format!("No se pudo {action}: {error}"),
    }
}

fn settings() -> Result<UISettings, ProviderError> {
    UISettings::new().map_err(unavailable("inicializar UISettings"))
}

struct Observer {
    last: Mutex<Appearance>,
    on_change: Box<dyn Fn(Appearance) + Send + Sync>,
}

impl Observer {
    fn notify_if_changed(&self, appearance: Appearance) {
        let Ok(mut last) = self.last.lock() else {
            return;
        };
        if *last == appearance {
            return;
        }
        *last = appearance;
        drop(last);
        (self.on_change)(appearance);
    }
}

struct Subscription {
    settings: UISettings,
    token: i64,
    _observer: Arc<Observer>,
}

impl Drop for Subscription {
    fn drop(&mut self) {
        let _ = self.settings.RemoveColorValuesChanged(self.token);
    }
}

impl AppearanceProvider for WindowsAppearanceProvider {
    fn current(&self) -> Result<Appearance, ProviderError> {
        read_appearance(&settings()?).map_err(unavailable("leer los colores de Windows"))
    }

    fn watch(
        &self,
        on_change: Box<dyn Fn(Appearance) + Send + Sync + 'static>,
    ) -> Result<WatchGuard, ProviderError> {
        let settings = settings()?;
        let observer = Arc::new(Observer {
            last: Mutex::new(
                read_appearance(&settings).map_err(unavailable("leer los colores de Windows"))?,
            ),
            on_change,
        });
        let weak = Arc::downgrade(&observer);
        let handler = TypedEventHandler::<UISettings, IInspectable>::new(move |sender, _| {
            if let Some(observer) = weak.upgrade() {
                observer.notify_if_changed(read_appearance(sender.ok()?)?);
            }
            Ok(())
        });
        let token = settings
            .ColorValuesChanged(&handler)
            .map_err(unavailable("observar los cambios de color de Windows"))?;
        Ok(WatchGuard::new(Subscription {
            settings,
            token,
            _observer: observer,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::{Appearance, Color, ColorScheme, Observer, Rgb, rgb, scheme_from_background};
    use std::sync::{Mutex, mpsc};

    #[test]
    fn classifies_backgrounds_at_half_brightness() {
        for (level, expected) in [
            (0, ColorScheme::Dark),
            (127, ColorScheme::Dark),
            (128, ColorScheme::Light),
            (255, ColorScheme::Light),
        ] {
            let gray = Rgb {
                r: level,
                g: level,
                b: level,
            };
            assert_eq!(scheme_from_background(gray), expected);
        }
    }

    #[test]
    fn converts_windows_color_without_alpha() {
        let color = Color {
            A: 40,
            R: 10,
            G: 20,
            B: 30,
        };
        assert_eq!(
            rgb(color),
            Rgb {
                r: 10,
                g: 20,
                b: 30
            }
        );
    }

    #[test]
    fn reports_only_changes_to_scheme_or_accent() {
        let (sender, receiver) = mpsc::channel();
        let initial = Appearance::default();
        let light = Appearance {
            scheme: ColorScheme::Light,
            ..initial
        };
        let tinted = Appearance {
            accent: Rgb {
                r: 10,
                g: 20,
                b: 30,
            },
            ..light
        };
        let observer = Observer {
            last: Mutex::new(initial),
            on_change: Box::new(move |appearance| sender.send(appearance).unwrap()),
        };
        for value in [initial, light, light, tinted, tinted, initial] {
            observer.notify_if_changed(value);
        }
        assert_eq!(
            receiver.try_iter().collect::<Vec<_>>(),
            [light, tinted, initial]
        );
    }

    #[cfg(windows)]
    #[test]
    fn reads_and_releases_windows_appearance_when_available() {
        use super::{AppearanceProvider, ProviderError, WindowsAppearanceProvider};

        let provider = WindowsAppearanceProvider::new();
        if let Err(ProviderError::Unavailable { reason }) = provider.current() {
            assert_ne!(reason.trim(), "");
        }
        match provider.watch(Box::new(|_| {})) {
            Ok(guard) => drop(guard),
            Err(ProviderError::Unavailable { reason }) => assert_ne!(reason.trim(), ""),
        }
    }
}
