use crate::cpu::normalize_cpu_percent;
use ferrotask_core::{Pid, ProcessInfo, ProviderError, SystemProvider, SystemSnapshot};
use std::path::Path;
use sysinfo::{
    MemoryRefreshKind, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind, Users,
};

pub struct SysinfoProvider {
    system: System,
    users: Option<Users>,
    logical_cores: usize,
}

impl SysinfoProvider {
    pub fn new() -> Result<Self, ProviderError> {
        let mut system = System::new().map_err(|error| ProviderError::Unavailable {
            reason: format!("No se pudo inicializar el sistema: {error}"),
        })?;
        let users = Users::new_with_refreshed_list().ok();
        refresh(&mut system);
        let logical_cores = system.cpus().len();
        Ok(Self {
            system,
            users,
            logical_cores,
        })
    }
}

fn memory_from_raw(raw: u64) -> Option<u64> {
    (raw != 0).then_some(raw)
}

fn refresh(system: &mut System) {
    system.refresh_cpu_usage();
    system.refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram());
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing()
            .without_tasks()
            .with_cpu()
            .with_memory()
            .with_exe(UpdateKind::OnlyIfNotSet)
            .with_user(UpdateKind::OnlyIfNotSet),
    );
}

impl SystemProvider for SysinfoProvider {
    fn snapshot(&mut self) -> Result<SystemSnapshot, ProviderError> {
        refresh(&mut self.system);
        let memory_total = self.system.total_memory();
        if memory_total == 0 {
            return Err(ProviderError::Unavailable {
                reason: "El sistema informó cero bytes de memoria total".into(),
            });
        }

        let processes = self
            .system
            .processes()
            .iter()
            .filter(|(pid, _)| pid.as_u32() != 0)
            .map(|(pid, process)| ProcessInfo {
                pid: Pid::from(pid.as_u32()),
                name: process.name().to_string_lossy().into_owned(),
                exe_path: process
                    .exe()
                    .filter(|path| !path.as_os_str().is_empty())
                    .map(Path::to_path_buf),
                cpu_percent: normalize_cpu_percent(process.cpu_usage(), self.logical_cores),
                memory_bytes: memory_from_raw(process.memory()),
                user: process
                    .user_id()
                    .and_then(|id| self.users.as_ref()?.get_user_by_id(id))
                    .map(|user| user.name().to_owned()),
            })
            .collect();

        Ok(SystemSnapshot {
            processes,
            cpu_percent: self.system.global_cpu_usage().clamp(0.0, 100.0),
            memory_used: self.system.used_memory(),
            memory_total,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::memory_from_raw;

    #[test]
    fn raw_memory_is_unavailable_only_for_zero() {
        assert_eq!(memory_from_raw(0), None);
        assert_eq!(memory_from_raw(1), Some(1));
        assert_eq!(memory_from_raw(u64::MAX), Some(u64::MAX));
    }

    #[cfg(windows)]
    #[test]
    fn snapshot_includes_current_process_and_valid_metrics() -> Result<(), super::ProviderError> {
        use super::{Pid, SysinfoProvider, SystemProvider};
        use ferrotask_core::{ProcessGroup, group_processes};

        let mut provider: Box<dyn SystemProvider> = Box::new(SysinfoProvider::new()?);
        let snapshot = provider.snapshot()?;
        let current_pid = Pid::from(std::process::id());

        assert_ne!(snapshot.processes.len(), 0);
        assert!(
            snapshot
                .processes
                .iter()
                .all(|process| process.pid.as_u32() != 0)
        );
        assert!(snapshot.memory_total > 0);
        assert!(snapshot.memory_used <= snapshot.memory_total);
        let current = snapshot
            .processes
            .iter()
            .find(|process| process.pid == current_pid)
            .expect("Falta el proceso de prueba");
        assert!(current.memory_bytes.is_some_and(|bytes| bytes > 0));
        let reported = current
            .exe_path
            .as_deref()
            .expect("Falta la ruta del ejecutable");
        let expected = std::env::current_exe().unwrap();
        assert_eq!(
            reported
                .file_name()
                .unwrap()
                .to_string_lossy()
                .to_lowercase(),
            expected
                .file_name()
                .unwrap()
                .to_string_lossy()
                .to_lowercase()
        );
        let groups = group_processes(&snapshot.processes);
        assert_eq!(
            groups
                .iter()
                .map(ProcessGroup::process_count)
                .sum::<usize>(),
            snapshot.processes.len()
        );
        assert!((0.0..=100.0).contains(&snapshot.cpu_percent));
        assert!(
            snapshot
                .processes
                .iter()
                .all(|process| (0.0..=100.0).contains(&process.cpu_percent))
        );
        Ok(())
    }
}
