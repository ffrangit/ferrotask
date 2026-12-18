use crate::ProviderError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorScheme {
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Appearance {
    pub scheme: ColorScheme,
    pub accent: Rgb,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            scheme: ColorScheme::Dark,
            accent: Rgb {
                r: 0,
                g: 120,
                b: 212,
            },
        }
    }
}

pub trait AppearanceProvider: Send {
    fn current(&self) -> Result<Appearance, ProviderError>;

    fn watch(
        &self,
        on_change: Box<dyn Fn(Appearance) + Send + Sync + 'static>,
    ) -> Result<WatchGuard, ProviderError>;
}

#[must_use]
pub struct WatchGuard {
    _subscription: Box<dyn Send>,
}

impl WatchGuard {
    pub fn new(subscription: impl Send + 'static) -> Self {
        Self {
            _subscription: Box::new(subscription),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Appearance, AppearanceProvider, ColorScheme, ProviderError, Rgb, WatchGuard};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct Cleanup(Arc<AtomicUsize>);

    impl Drop for Cleanup {
        fn drop(&mut self) {
            self.0.fetch_add(1, Ordering::Relaxed);
        }
    }

    struct FixedProvider {
        appearance: Appearance,
        cleanups: Arc<AtomicUsize>,
    }

    impl AppearanceProvider for FixedProvider {
        fn current(&self) -> Result<Appearance, ProviderError> {
            Ok(self.appearance)
        }

        fn watch(
            &self,
            _on_change: Box<dyn Fn(Appearance) + Send + Sync + 'static>,
        ) -> Result<WatchGuard, ProviderError> {
            Ok(WatchGuard::new(Cleanup(Arc::clone(&self.cleanups))))
        }
    }

    #[test]
    fn default_is_dark_with_windows_blue() {
        let appearance = Appearance::default();
        assert_eq!(appearance.scheme, ColorScheme::Dark);
        assert_eq!(
            appearance.accent,
            Rgb {
                r: 0,
                g: 120,
                b: 212
            }
        );
    }

    #[test]
    fn boxed_provider_returns_fixed_appearance_and_guard_owns_cleanup() -> Result<(), ProviderError>
    {
        let cleanups = Arc::new(AtomicUsize::new(0));
        let appearance = Appearance {
            scheme: ColorScheme::Light,
            accent: Rgb { r: 1, g: 2, b: 3 },
        };
        let provider: Box<dyn AppearanceProvider> = Box::new(FixedProvider {
            appearance,
            cleanups: Arc::clone(&cleanups),
        });
        assert_eq!(provider.current(), Ok(appearance));
        let guard = provider.watch(Box::new(|_| {}))?;
        drop(provider);
        assert_eq!(cleanups.load(Ordering::Relaxed), 0);
        drop(guard);
        assert_eq!(cleanups.load(Ordering::Relaxed), 1);
        Ok(())
    }
}
