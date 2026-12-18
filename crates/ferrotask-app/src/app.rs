use crate::{sampling::Control, theme, views};
use ferrotask_core::{Appearance, AppearanceProvider, SystemSnapshot, WatchGuard};
use iced::futures::channel::mpsc;
use iced::widget::{column, container};
use iced::{Element, Fill, Subscription, Task, Theme, window};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Processes,
    Performance,
}

#[derive(Debug, Clone)]
pub enum Message {
    Select(Tab),
    Appearance(Appearance),
    Connected(Control),
    Sample(SystemSnapshot),
    Unavailable,
    CheckWindow(window::Id),
    Minimized(Option<bool>),
}

pub struct App {
    tab: Tab,
    theme: Theme,
    _watch: Option<WatchGuard>,
    control: Option<Control>,
    minimized: bool,
    snapshot: Option<SystemSnapshot>,
    unavailable: bool,
}

impl Default for App {
    fn default() -> Self {
        Self {
            tab: Tab::default(),
            theme: theme::system(Appearance::default()).1,
            _watch: None,
            control: None,
            minimized: false,
            snapshot: None,
            unavailable: false,
        }
    }
}

impl App {
    pub fn new(provider: &dyn AppearanceProvider) -> (Self, Task<Message>) {
        let (sender, receiver) = mpsc::unbounded();
        let watch = provider
            .watch(Box::new(move |appearance| {
                let _ = sender.unbounded_send(appearance);
            }))
            .map_err(|error| tracing::warn!(%error, "No se pudo observar el tema"))
            .ok();
        let appearance = provider.current().unwrap_or_else(|error| {
            tracing::warn!(%error, "Se usará el tema predeterminado");
            Appearance::default()
        });
        let app = Self {
            theme: theme::system(appearance).1,
            _watch: watch,
            ..Self::default()
        };
        (app, Task::run(receiver, Message::Appearance))
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Select(tab) => self.tab = tab,
            Message::Appearance(appearance) => self.theme = theme::system(appearance).1,
            Message::Connected(control) => {
                if self.minimized {
                    control.pause(true);
                }
                self.control = Some(control);
            }
            Message::CheckWindow(id) => return window::is_minimized(id).map(Message::Minimized),
            Message::Minimized(Some(minimized)) if minimized != self.minimized => {
                self.minimized = minimized;
                if let Some(control) = &self.control {
                    control.pause(minimized);
                }
            }
            Message::Minimized(_) => (),
            Message::Sample(snapshot) => {
                self.snapshot = Some(snapshot);
                self.unavailable = false;
            }
            Message::Unavailable => self.unavailable = true,
        }
        Task::none()
    }

    pub fn subscription() -> Subscription<Message> {
        Subscription::batch([
            Subscription::run(crate::samples),
            window::events().filter_map(|(id, event)| match event {
                window::Event::Opened { .. }
                | window::Event::Resized(_)
                | window::Event::Focused
                | window::Event::Unfocused => Some(Message::CheckWindow(id)),
                _ => None,
            }),
        ])
    }

    pub fn theme(&self) -> Theme {
        self.theme.clone()
    }

    pub fn view(&self) -> Element<'_, Message> {
        let content = match self.tab {
            Tab::Processes => views::processes::view(self.snapshot.as_ref()),
            Tab::Performance => views::performance::view(),
        };
        container(
            column![
                views::tabs::view(self.tab),
                views::header::view(self.snapshot.as_ref(), self.unavailable),
                content
            ]
            .spacing(16),
        )
        .padding([16, 24])
        .width(Fill)
        .height(Fill)
        .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ferrotask_core::ColorScheme;

    #[test]
    fn keeps_last_good_data_until_recovery() {
        let mut app = App::default();
        let sample = SystemSnapshot {
            processes: Vec::new(),
            cpu_percent: 20.0,
            memory_used: 2,
            memory_total: 4,
        };
        let _ = app.update(Message::Sample(sample.clone()));
        let _ = app.update(Message::Unavailable);
        assert!(app.unavailable);
        assert_eq!(app.snapshot.as_ref(), Some(&sample));
        let _ = app.update(Message::Sample(sample));
        assert!(!app.unavailable);
    }

    #[test]
    fn applies_live_appearance_and_switches_tabs() {
        let mut app = App::default();
        let appearance = Appearance {
            scheme: ColorScheme::Light,
            ..Appearance::default()
        };
        let _ = app.update(Message::Appearance(appearance));
        assert_eq!(app.theme().palette(), theme::system(appearance).0);
        let _ = app.update(Message::Select(Tab::Performance));
        assert_eq!(app.tab, Tab::Performance);
    }
}
