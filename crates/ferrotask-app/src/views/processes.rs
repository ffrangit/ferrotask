use crate::app::Message;
use crate::format;
use crate::sort::{SortColumn, SortDirection, SortState};
use ferrotask_core::{GroupKey, ProcessGroup, ProcessInfo};
use iced::widget::{Column, button, column, container, row, scrollable, text};
use iced::{Center, Element, Fill, Left, Right, Theme, padding};
use std::collections::HashSet;

const CPU_WIDTH: u32 = 144;
const MEMORY_WIDTH: u32 = 164;

pub fn view<'a>(
    groups: &'a [ProcessGroup],
    expanded: &HashSet<GroupKey>,
    sort: SortState,
) -> Element<'a, Message> {
    let mut rows = Column::with_capacity(groups.len()).width(Fill);
    for (index, group) in groups.iter().enumerate() {
        let open = expanded.contains(&group.key);
        rows = rows.push(group_row(group, open, index.is_multiple_of(2)));
        if open {
            rows = rows.extend(group.processes.iter().map(child_row));
        }
    }
    column![headings(sort), scrollable(rows).height(Fill)]
        .spacing(4)
        .into()
}

fn headings(sort: SortState) -> Element<'static, Message> {
    let heading = |label: &str, column, width| {
        let selected = sort.column == column;
        let indicator = match (selected, sort.direction) {
            (false, _) => "",
            (true, SortDirection::Ascending) => "  ^",
            (true, SortDirection::Descending) => "  v",
        };
        let align = if column == SortColumn::Name {
            Left
        } else {
            Right
        };
        button(
            text(format!("{label}{indicator}"))
                .size(14)
                .width(Fill)
                .align_x(align),
        )
        .width(width)
        .padding([9, 12])
        .on_press(Message::Sort(column))
        .style(move |theme, status| {
            if selected {
                button::secondary(theme, status)
            } else {
                button::subtle(theme, status)
            }
        })
    };
    row![
        heading("Nombre", SortColumn::Name, Fill),
        heading("CPU", SortColumn::Cpu, CPU_WIDTH.into()),
        heading("Memoria", SortColumn::Memory, MEMORY_WIDTH.into()),
    ]
    .padding(padding::right(16))
    .into()
}

fn group_row(group: &ProcessGroup, open: bool, stripe: bool) -> Element<'_, Message> {
    let count = group.process_count();
    let label = if count > 1 {
        format!("{} ({count})", group.display_name)
    } else {
        group.display_name.clone()
    };
    let title = row![
        text(if open { "v" } else { ">" }).size(13).width(24),
        text(label).size(15).wrapping(text::Wrapping::None),
    ]
    .align_y(Center);

    button(cells(title.into(), group.cpu_percent, group.memory_bytes))
        .on_press(Message::Toggle(group.key.clone()))
        .padding(padding::right(16))
        .width(Fill)
        .style(move |theme: &Theme, status| {
            if open && status == button::Status::Active {
                let pair = theme.extended_palette().primary.weak;
                button::Style {
                    text_color: pair.text,
                    ..button::Style::default().with_background(pair.color)
                }
            } else if stripe {
                button::subtle(theme, status)
            } else {
                button::background(theme, status)
            }
        })
        .into()
}

fn child_row(process: &ProcessInfo) -> Element<'_, Message> {
    let title = row![
        text(&process.name).size(14).wrapping(text::Wrapping::None),
        text(format!("PID {}", process.pid))
            .size(13)
            .style(text::secondary)
    ]
    .spacing(14)
    .align_y(Center)
    .padding(padding::left(48));
    container(cells(
        title.into(),
        process.cpu_percent,
        process.memory_bytes,
    ))
    .width(Fill)
    .padding(padding::right(16))
    .into()
}

fn cells(title: Element<'_, Message>, cpu: f32, memory: Option<u64>) -> Element<'_, Message> {
    let metric = |value: String, width: u32| {
        container(text(value).size(14))
            .width(width)
            .align_x(Right)
            .padding(padding::right(12))
    };
    row![
        container(title)
            .width(Fill)
            .clip(true)
            .padding(padding::left(12)),
        metric(format::percent(cpu), CPU_WIDTH),
        metric(format::memory(memory), MEMORY_WIDTH),
    ]
    .height(36)
    .align_y(Center)
    .into()
}
