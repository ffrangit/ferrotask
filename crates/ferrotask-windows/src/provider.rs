use crate::cpu::normalize_cpu_percent;
use ferrotask_core::{Pid, ProcessInfo, ProviderError, SystemProvider, SystemSnapshot};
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
            .map(|(pid, process)| ProcessInfo {
                pid: Pid::from(pid.as_u32()),
                name: process.name().to_string_lossy().into_owned(),
                cpu_percent: normalize_cpu_percent(process.cpu_usage(), self.logical_cores),
                memory_bytes: process.memory(),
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

#[cfg(all(test, windows))]
mod tests {
    use super::{Pid, ProviderError, SysinfoProvider, SystemProvider};

    #[test]
    fn snapshot_includes_current_process_and_valid_metrics() -> Result<(), ProviderError> {
        let mut provider: Box<dyn SystemProvider> = Box::new(SysinfoProvider::new()?);
        let snapshot = provider.snapshot()?;
        let current_pid = Pid::from(std::process::id());

        assert_ne!(snapshot.processes.len(), 0);
        assert!(snapshot.memory_total > 0);
        assert!(snapshot.memory_used <= snapshot.memory_total);
        assert!(
            snapshot
                .processes
                .iter()
                .any(|process| process.pid == current_pid)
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
