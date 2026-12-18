use ferrotask_core::ProcessGroup;
use std::cmp::Ordering;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortColumn {
    Name,
    Cpu,
    Memory,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDirection {
    Ascending,
    Descending,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SortState {
    pub column: SortColumn,
    pub direction: SortDirection,
}

impl Default for SortState {
    fn default() -> Self {
        Self {
            column: SortColumn::Cpu,
            direction: SortDirection::Descending,
        }
    }
}

impl SortState {
    pub fn select(&mut self, column: SortColumn) {
        self.direction = if column == self.column {
            match self.direction {
                SortDirection::Ascending => SortDirection::Descending,
                SortDirection::Descending => SortDirection::Ascending,
            }
        } else if column == SortColumn::Name {
            SortDirection::Ascending
        } else {
            SortDirection::Descending
        };
        self.column = column;
    }

    fn orient(self, order: Ordering) -> Ordering {
        match self.direction {
            SortDirection::Ascending => order,
            SortDirection::Descending => order.reverse(),
        }
    }

    fn compare(self, a: &ProcessGroup, b: &ProcessGroup) -> Ordering {
        let by_name = || {
            a.display_name
                .to_lowercase()
                .cmp(&b.display_name.to_lowercase())
        };
        let primary = match self.column {
            SortColumn::Name => return self.orient(by_name()).then_with(|| a.key.cmp(&b.key)),
            SortColumn::Cpu => cpu(a.cpu_percent).total_cmp(&cpu(b.cpu_percent)),
            SortColumn::Memory => a.memory_bytes.cmp(&b.memory_bytes),
        };
        self.orient(primary)
            .then_with(by_name)
            .then_with(|| a.key.cmp(&b.key))
    }
}

fn cpu(value: f32) -> f32 {
    if value.is_finite() && value != 0.0 {
        value
    } else {
        0.0
    }
}

pub fn sort_groups(groups: &mut [ProcessGroup], state: SortState) {
    groups.sort_unstable_by(|a, b| state.compare(a, b));
    for group in groups {
        group.processes.sort_unstable_by(|a, b| {
            let primary = match state.column {
                SortColumn::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                SortColumn::Cpu => cpu(a.cpu_percent).total_cmp(&cpu(b.cpu_percent)),
                SortColumn::Memory => a.memory_bytes.cmp(&b.memory_bytes),
            };
            state.orient(primary).then_with(|| a.pid.cmp(&b.pid))
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ferrotask_core::{GroupKey, ProcessInfo, group_processes};

    fn process(id: u32, name: &str, usage: f32, memory_bytes: Option<u64>) -> ProcessInfo {
        ProcessInfo {
            pid: id.into(),
            name: name.into(),
            exe_path: None,
            cpu_percent: usage,
            memory_bytes,
            user: None,
        }
    }

    #[test]
    fn all_columns_sort_groups_and_children_in_both_directions() {
        let mut data = [
            process(1, "bravo", 3.0, Some(1)),
            process(2, "Alpha", 2.0, Some(3)),
            process(3, "Charlie", 1.0, Some(2)),
        ];
        let mut groups = group_processes(&data);
        for item in &mut data {
            item.exe_path = Some("shared.exe".into());
        }
        let mut shared = group_processes(&data);
        for (column, ascending) in [
            (SortColumn::Name, [2, 1, 3]),
            (SortColumn::Cpu, [3, 2, 1]),
            (SortColumn::Memory, [1, 3, 2]),
        ] {
            let mut descending = ascending;
            descending.reverse();
            for (direction, expected) in [
                (SortDirection::Ascending, ascending),
                (SortDirection::Descending, descending),
            ] {
                let state = SortState { column, direction };
                for set in [&mut groups, &mut shared] {
                    sort_groups(set, state);
                    let ids: Vec<_> = set
                        .iter()
                        .flat_map(|g| &g.processes)
                        .map(|p| p.pid.as_u32())
                        .collect();
                    assert_eq!(ids, expected);
                }
            }
        }
    }

    fn sorted_memory_ids(groups: &mut [ProcessGroup], direction: SortDirection) -> Vec<u32> {
        sort_groups(
            groups,
            SortState {
                column: SortColumn::Memory,
                direction,
            },
        );
        groups
            .iter()
            .flat_map(|group| &group.processes)
            .map(|p| p.pid.as_u32())
            .collect()
    }

    #[test]
    fn unavailable_memory_sorts_below_zero_for_groups_and_children() {
        let mut data = [
            process(1, "alpha", 0.0, Some(0)),
            process(2, "delta", 0.0, None),
            process(3, "charlie", 0.0, Some(1)),
        ];
        let mut groups = group_processes(&data);
        for item in &mut data {
            item.exe_path = Some("shared.exe".into());
        }
        let mut shared = group_processes(&data);
        for set in [&mut groups, &mut shared] {
            assert_eq!(sorted_memory_ids(set, SortDirection::Ascending), [2, 1, 3]);
            assert_eq!(sorted_memory_ids(set, SortDirection::Descending), [3, 1, 2]);
        }
    }

    #[test]
    fn equal_memory_preserves_name_key_and_pid_tiebreakers_in_both_directions() {
        for memory in [None, Some(0)] {
            let mut first = process(4, "app", 0.0, memory);
            first.exe_path = Some("A/App.exe".into());
            let mut second = process(3, "app", 0.0, memory);
            second.exe_path = Some("B/APP.exe".into());
            let mut groups = group_processes(&[
                first,
                second,
                process(2, "beta", 0.0, memory),
                process(1, "Beta", 0.0, memory),
            ]);
            for direction in [SortDirection::Ascending, SortDirection::Descending] {
                groups.reverse();
                for group in &mut groups {
                    group.processes.reverse();
                }
                assert_eq!(sorted_memory_ids(&mut groups, direction), [4, 3, 1, 2]);
            }
        }
    }

    #[test]
    fn non_finite_values_and_signed_zero_tie_by_name_key_and_pid() {
        let mut data = [
            process(5, "same.exe", f32::NAN, Some(1)),
            process(3, "same.exe", f32::INFINITY, Some(1)),
            process(4, "same.exe", f32::NEG_INFINITY, Some(1)),
            process(2, "same.exe", -0.0, Some(1)),
            process(1, "same.exe", 0.0, Some(1)),
        ];
        for item in &mut data {
            item.exe_path = Some("B/App.exe".into());
        }
        let mut other = process(6, "app", 0.0, Some(1));
        other.exe_path = Some("A/APP.exe".into());
        let mut groups = group_processes(&data);
        let group = groups.first_mut().unwrap();
        group.processes.reverse();
        group.cpu_percent = f32::NAN;
        groups.extend(group_processes(&[
            other,
            process(7, "beta", 0.0, Some(1)),
            process(8, "active", 4.0, Some(1)),
        ]));
        let state = SortState::default();
        sort_groups(&mut groups, state);
        let keys: Vec<_> = groups.iter().map(|group| group.key.clone()).collect();
        assert_eq!(
            keys,
            [
                GroupKey::Name("active".into()),
                GroupKey::Executable("a/app.exe".into()),
                GroupKey::Executable("b/app.exe".into()),
                GroupKey::Name("beta".into())
            ]
        );
        let ids: Vec<_> = groups
            .iter()
            .flat_map(|g| &g.processes)
            .map(|p| p.pid.as_u32())
            .collect();
        assert_eq!(ids, [8, 6, 1, 2, 3, 4, 5, 7]);
        for (i, a) in groups.iter().enumerate() {
            for (j, b) in groups.iter().enumerate() {
                assert_eq!(state.compare(a, b), i.cmp(&j));
            }
        }
    }
}
