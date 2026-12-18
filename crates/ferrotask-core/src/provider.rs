use crate::{ControlError, Pid, ProviderError, SystemSnapshot};

pub trait SystemProvider: Send {
    fn snapshot(&mut self) -> Result<SystemSnapshot, ProviderError>;
}

pub trait ProcessController: Send {
    fn terminate(&self, pid: Pid) -> Result<(), ControlError>;
}

#[cfg(test)]
mod tests {
    use super::{
        ControlError, Pid, ProcessController, ProviderError, SystemProvider, SystemSnapshot,
    };
    use crate::ProcessInfo;

    struct FixedProvider(SystemSnapshot);

    impl SystemProvider for FixedProvider {
        fn snapshot(&mut self) -> Result<SystemSnapshot, ProviderError> {
            Ok(self.0.clone())
        }
    }

    struct UnavailableProvider;

    impl SystemProvider for UnavailableProvider {
        fn snapshot(&mut self) -> Result<SystemSnapshot, ProviderError> {
            Err(ProviderError::Unavailable {
                reason: "sin conexión".into(),
            })
        }
    }

    struct FakeController;

    impl ProcessController for FakeController {
        fn terminate(&self, pid: Pid) -> Result<(), ControlError> {
            match pid.as_u32() {
                1 => Err(ControlError::AccessDenied { pid }),
                2 => Err(ControlError::NotFound { pid }),
                3 => Err(ControlError::Failed {
                    pid,
                    reason: "tiempo agotado".into(),
                }),
                _ => Ok(()),
            }
        }
    }

    #[test]
    fn provider_returns_fixed_snapshot() {
        let snapshot = SystemSnapshot {
            processes: vec![ProcessInfo {
                pid: Pid::from(42),
                name: "editor.exe".into(),
                exe_path: Some(r"C:\Tools\editor.exe".into()),
                cpu_percent: 5.0,
                memory_bytes: Some(1024),
                user: Some("Ana".into()),
            }],
            cpu_percent: 25.0,
            memory_used: 2048,
            memory_total: 8192,
        };
        let mut provider: Box<dyn SystemProvider> = Box::new(FixedProvider(snapshot.clone()));
        assert_eq!(provider.snapshot(), Ok(snapshot));
    }

    #[test]
    fn provider_reports_unavailability() {
        let mut provider: Box<dyn SystemProvider> = Box::new(UnavailableProvider);
        assert_eq!(
            provider.snapshot(),
            Err(ProviderError::Unavailable {
                reason: "sin conexión".into(),
            })
        );
    }

    #[test]
    fn controller_reports_errors_by_pid() {
        let controller: Box<dyn ProcessController> = Box::new(FakeController);
        assert_eq!(
            controller.terminate(Pid::from(1)),
            Err(ControlError::AccessDenied { pid: Pid::from(1) })
        );
        assert_eq!(
            controller.terminate(Pid::from(2)),
            Err(ControlError::NotFound { pid: Pid::from(2) })
        );
        assert_eq!(
            controller.terminate(Pid::from(3)),
            Err(ControlError::Failed {
                pid: Pid::from(3),
                reason: "tiempo agotado".into(),
            })
        );
        assert_eq!(controller.terminate(Pid::from(4)), Ok(()));
    }
}
