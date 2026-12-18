use crate::ProcessInfo;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum GroupKey {
    Executable(String),
    Name(String),
}

impl From<&ProcessInfo> for GroupKey {
    fn from(process: &ProcessInfo) -> Self {
        match &process.exe_path {
            Some(path) => Self::Executable(path.to_string_lossy().to_lowercase()),
            None => Self::Name(process.name.to_lowercase()),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ProcessGroup {
    pub key: GroupKey,
    pub display_name: String,
    pub processes: Vec<ProcessInfo>,
    pub cpu_percent: f32,
    pub memory_bytes: Option<u64>,
}

impl ProcessGroup {
    #[must_use]
    pub fn process_count(&self) -> usize {
        self.processes.len()
    }
}

fn display_name(process: &ProcessInfo) -> String {
    let path = process.exe_path.as_ref().map(|path| path.to_string_lossy());
    let name = path
        .as_deref()
        .and_then(|path| path.rsplit(['/', '\\']).next())
        .unwrap_or(&process.name);
    let stem = match name.rsplit_once('.') {
        Some((stem, extension)) if extension.eq_ignore_ascii_case("exe") => stem,
        _ => name,
    };
    if stem.is_empty() {
        process.name.clone()
    } else {
        stem.to_owned()
    }
}

#[must_use]
pub fn group_processes(processes: &[ProcessInfo]) -> Vec<ProcessGroup> {
    let mut buckets: HashMap<GroupKey, Vec<ProcessInfo>> = HashMap::with_capacity(processes.len());
    for process in processes {
        buckets
            .entry(GroupKey::from(process))
            .or_default()
            .push(process.clone());
    }

    let mut groups = Vec::with_capacity(buckets.len());
    for (key, mut members) in buckets {
        members.sort_unstable_by_key(|process| process.pid);
        let Some(first) = members.first() else {
            continue;
        };
        let mut cpu = 0.0_f64;
        let mut memory_bytes = None;
        for process in &members {
            if process.cpu_percent.is_finite() {
                cpu += f64::from(process.cpu_percent);
            }
            if let Some(bytes) = process.memory_bytes {
                let total = memory_bytes.get_or_insert(0_u64);
                *total = total.saturating_add(bytes);
            }
        }
        #[expect(clippy::cast_possible_truncation)]
        let cpu_percent = cpu.clamp(0.0, 100.0) as f32;
        groups.push(ProcessGroup {
            key,
            display_name: display_name(first),
            processes: members,
            cpu_percent,
            memory_bytes,
        });
    }
    groups.sort_by_cached_key(|group| (group.display_name.to_lowercase(), group.key.clone()));
    groups
}

#[cfg(test)]
mod tests {
    use super::{GroupKey, ProcessGroup, group_processes};
    use crate::{Pid, ProcessInfo};

    fn process(pid: u32, name: &str, path: Option<&str>) -> ProcessInfo {
        ProcessInfo {
            pid: Pid::from(pid),
            name: name.into(),
            exe_path: path.map(Into::into),
            cpu_percent: 0.0,
            memory_bytes: None,
            user: None,
        }
    }

    fn only_group(processes: &[ProcessInfo]) -> ProcessGroup {
        let mut groups = group_processes(processes);
        assert_eq!(groups.len(), 1);
        groups.pop().unwrap()
    }

    #[test]
    fn empty_input_has_no_groups() {
        assert_eq!(group_processes(&[]), Vec::new());
    }

    #[test]
    fn executable_groups_different_names_and_sorts_members_by_pid() {
        let path = Some(r"C:\Tools\Editor.exe");
        let group = only_group(&[
            process(20, "worker", path),
            process(3, "main", path),
            process(9, "helper", path),
        ]);
        assert_eq!(
            group.key,
            GroupKey::Executable(r"c:\tools\editor.exe".into())
        );
        assert_eq!(group.display_name, "Editor");
        assert_eq!(group.process_count(), 3);
        let ids: Vec<_> = group.processes.iter().map(|p| p.pid.as_u32()).collect();
        assert_eq!(ids, [3, 9, 20]);
    }

    #[test]
    fn path_case_does_not_split_a_group() {
        let group = only_group(&[
            process(1, "app", Some(r"C:\Área\My.App.ExE")),
            process(2, "app", Some(r"c:\área\MY.APP.exe")),
        ]);
        assert_eq!(
            group.key,
            GroupKey::Executable(r"c:\área\my.app.exe".into())
        );
        assert_eq!(group.display_name, "My.App");
    }

    #[test]
    fn identical_names_at_different_paths_or_without_paths_stay_separate() {
        let groups = group_processes(&[
            process(1, "app.exe", Some(r"D:\App.exe")),
            process(2, "app.exe", None),
            process(3, "app.exe", Some(r"C:\APP.exe")),
        ]);
        let keys: Vec<_> = groups.into_iter().map(|group| group.key).collect();
        assert_eq!(
            keys,
            [
                GroupKey::Executable(r"c:\app.exe".into()),
                GroupKey::Executable(r"d:\app.exe".into()),
                GroupKey::Name("app.exe".into()),
            ]
        );
    }

    #[test]
    fn missing_path_groups_by_case_insensitive_name() {
        let group = only_group(&[
            process(1, "MyTool.EXE", None),
            process(2, "mytool.exe", None),
        ]);
        assert_eq!(group.key, GroupKey::Name("mytool.exe".into()));
        assert_eq!(group.display_name, "MyTool");
    }

    #[test]
    fn strips_only_the_final_exe_suffix_and_preserves_a_fallback() {
        for (name, path, expected) in [
            ("A.ExE.exe", None, "A.ExE"),
            ("A.exe.bak", None, "A.exe.bak"),
            (".exe", None, ".exe"),
            ("original.exe", Some(r"C:\.EXE"), "original.exe"),
            ("original", Some("C:/bin/file.dll"), "file.dll"),
        ] {
            assert_eq!(only_group(&[process(1, name, path)]).display_name, expected);
        }
    }

    fn usage_group(values: &[f32]) -> ProcessGroup {
        let processes: Vec<_> = (1..)
            .zip(values)
            .map(|(pid, &cpu_percent)| ProcessInfo {
                cpu_percent,
                ..process(pid, "app", None)
            })
            .collect();
        only_group(&processes)
    }

    #[test]
    fn sums_cpu_before_clamping() {
        for (values, expected) in [
            ([25.5, 12.0], 37.5),
            ([50.0, 70.0], 100.0),
            ([-10.0, 4.0], 0.0),
            ([120.0, -30.0], 90.0),
        ] {
            assert!((usage_group(&values).cpu_percent - expected).abs() < f32::EPSILON);
        }
    }

    #[test]
    fn ignores_non_finite_cpu_values() {
        let group = usage_group(&[f32::NAN, 12.5, f32::INFINITY, f32::NEG_INFINITY]);
        assert!((group.cpu_percent - 12.5).abs() < f32::EPSILON);
    }

    fn group_memory(values: &[Option<u64>]) -> Option<u64> {
        let processes: Vec<_> = (1..)
            .zip(values)
            .map(|(pid, &memory_bytes)| ProcessInfo {
                memory_bytes,
                ..process(pid, "app", None)
            })
            .collect();
        only_group(&processes).memory_bytes
    }

    #[test]
    fn memory_is_unavailable_when_no_process_reports_it() {
        assert_eq!(group_memory(&[None, None]), None);
    }

    #[test]
    fn sums_only_reported_memory() {
        assert_eq!(group_memory(&[Some(40), None, Some(2)]), Some(42));
    }

    #[test]
    fn preserves_a_single_measurement_including_zero() {
        assert_eq!(group_memory(&[Some(42)]), Some(42));
        assert_eq!(group_memory(&[None, Some(0), None]), Some(0));
    }

    #[test]
    fn sums_memory_with_saturation() {
        assert_eq!(group_memory(&[Some(u64::MAX), None]), Some(u64::MAX));
        assert_eq!(
            group_memory(&[Some(u64::MAX), None, Some(2)]),
            Some(u64::MAX)
        );
    }

    #[test]
    fn fixed_permutations_produce_identical_groups() {
        let a = process(1, "worker", Some(r"C:\Zebra.exe"));
        let b = process(2, "worker", Some(r"c:\ZEBRA.EXE"));
        let c = process(3, "alpha.exe", None);
        let d = process(4, "worker", Some(r"D:\zebra.exe"));
        let expected = group_processes(&[a.clone(), b.clone(), c.clone(), d.clone()]);
        let names: Vec<_> = expected
            .iter()
            .map(|group| group.display_name.as_str())
            .collect();
        assert_eq!(names, ["alpha", "Zebra", "zebra"]);
        for permutation in [
            [d.clone(), c.clone(), b.clone(), a.clone()],
            [b.clone(), d.clone(), a.clone(), c.clone()],
            [c, a, d, b],
        ] {
            assert_eq!(group_processes(&permutation), expected);
        }
    }
}
