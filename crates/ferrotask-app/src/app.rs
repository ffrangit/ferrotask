use crate::{theme, views};
use ferrotask_core::{Appearance, AppearanceProvider, WatchGuard};
use iced::futures::channel::mpsc;
use iced::widget::{column, container};
use iced::{Element, Fill, Task, Theme};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Processes,
    Performance,
}

#[derive(Debug, Clone, Copy)]
pub enum Message {
    Select(Tab),
    Appearance(Appearance),
}

pub struct App {
    tab: Tab,
    theme: Theme,
    _watch: Option<WatchGuard>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            tab: Tab::default(),
            theme: theme::system(Appearance::default()).1,
            _watch: None,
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
        }
        Task::none()
    }

    pub fn theme(&self) -> Theme {
        self.theme.clone()
    }

    pub fn view(&self) -> Element<'_, Message> {
        let content = match self.tab {
            Tab::Processes => views::processes::view(),
            Tab::Performance => views::performance::view(),
        };
        container(column![views::tabs::view(self.tab), content].spacing(16))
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
