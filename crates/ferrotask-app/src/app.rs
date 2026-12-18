use crate::sort::{SortColumn, SortState, sort_groups};
use crate::{sampling::Control, theme, views};
use ferrotask_core::{
    Appearance, AppearanceProvider, GroupKey, ProcessGroup, SystemSnapshot, WatchGuard,
    group_processes,
};
use iced::futures::channel::mpsc;
use iced::widget::{column, container};
use iced::{Element, Fill, Subscription, Task, Theme, window};
use std::collections::HashSet;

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
    Toggle(GroupKey),
    Sort(SortColumn),
}

#[derive(Debug, PartialEq)]
pub struct Totals {
    pub cpu_percent: f32,
    pub memory_percent: f32,
    pub memory_used: u64,
    pub memory_total: u64,
}

impl From<&SystemSnapshot> for Totals {
    fn from(snapshot: &SystemSnapshot) -> Self {
        Self {
            cpu_percent: snapshot.cpu_percent,
            memory_percent: snapshot.memory_percent(),
            memory_used: snapshot.memory_used,
            memory_total: snapshot.memory_total,
        }
    }
}

pub struct App {
    tab: Tab,
    theme: Theme,
    _watch: Option<WatchGuard>,
    control: Option<Control>,
    minimized: bool,
    totals: Option<Totals>,
    groups: Vec<ProcessGroup>,
    expanded: HashSet<GroupKey>,
    sort: SortState,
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
            totals: None,
            groups: Vec::new(),
            expanded: HashSet::new(),
            sort: SortState::default(),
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
            Message::Sample(snapshot) => self.apply_sample(&snapshot),
            Message::Toggle(key) => {
                if !self.expanded.remove(&key) {
                    self.expanded.insert(key);
                }
            }
            Message::Sort(column) => {
                self.sort.select(column);
                sort_groups(&mut self.groups, self.sort);
            }
            Message::Unavailable => self.unavailable = true,
        }
        Task::none()
    }

    fn apply_sample(&mut self, snapshot: &SystemSnapshot) {
        self.totals = Some(Totals::from(snapshot));
        self.unavailable = false;
        self.groups = group_processes(&snapshot.processes);
        sort_groups(&mut self.groups, self.sort);
        tracing::debug!(
            processes = snapshot.processes.len(),
            groups = self.groups.len(),
            "Muestra actualizada"
        );
        if !self.expanded.is_empty() {
            let live: HashSet<_> = self.groups.iter().map(|group| &group.key).collect();
            self.expanded.retain(|key| live.contains(key));
        }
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
            Tab::Processes => views::processes::view(&self.groups, &self.expanded, self.sort),
            Tab::Performance => views::performance::view(),
        };
        container(
            column![
                views::tabs::view(self.tab),
                views::header::view(self.totals.as_ref(), self.unavailable),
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
        assert_eq!(app.totals, Some(Totals::from(&sample)));
        let _ = app.update(Message::Sample(sample));
        assert!(!app.unavailable);
    }

    fn sample(names: &[&str]) -> Message {
        let processes = (1..)
            .zip(names)
            .map(|(pid, name)| ferrotask_core::ProcessInfo {
                pid: pid.into(),
                name: (*name).into(),
                exe_path: None,
                cpu_percent: 1.0,
                memory_bytes: Some(4),
                user: None,
            })
            .collect();
        Message::Sample(SystemSnapshot {
            processes,
            cpu_percent: 10.0,
            memory_used: 12,
            memory_total: 24,
        })
    }

    #[test]
    fn toggles_and_prunes_only_missing_groups() {
        let mut app = App::default();
        let a = GroupKey::Name("a".into());
        let b = GroupKey::Name("b".into());
        let _ = app.update(sample(&["A", "B"]));
        assert!(app.expanded.is_empty());
        let _ = app.update(Message::Toggle(a.clone()));
        assert!(app.expanded.contains(&a));
        let _ = app.update(Message::Toggle(a.clone()));
        assert!(app.expanded.is_empty());
        let _ = app.update(Message::Toggle(a.clone()));
        let _ = app.update(Message::Toggle(b));
        let _ = app.update(sample(&["C", "a"]));
        assert_eq!(app.expanded, HashSet::from([a]));
    }

    #[test]
    fn changes_and_preserves_sort_across_samples() {
        use crate::sort::SortDirection;
        let mut app = App::default();
        assert_eq!(app.sort.column, SortColumn::Cpu);
        assert_eq!(app.sort.direction, SortDirection::Descending);
        let _ = app.update(sample(&["A", "B"]));
        let _ = app.update(Message::Sort(SortColumn::Name));
        assert_eq!(app.sort.direction, SortDirection::Ascending);
        let _ = app.update(Message::Sort(SortColumn::Name));
        assert_eq!(app.groups.first().unwrap().display_name, "B");
        let _ = app.update(sample(&["B", "C"]));
        assert_eq!(app.groups.first().unwrap().display_name, "C");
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
