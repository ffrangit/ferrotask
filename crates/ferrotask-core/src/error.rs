use crate::Pid;
use thiserror::Error;

#[derive(Debug, PartialEq, Error)]
pub enum ProviderError {
    #[error("Proveedor del sistema no disponible: {reason}")]
    Unavailable { reason: String },
}

#[derive(Debug, PartialEq, Error)]
pub enum ControlError {
    #[error("Acceso denegado al proceso con PID {pid}")]
    AccessDenied { pid: Pid },
    #[error("No se encontró el proceso con PID {pid}")]
    NotFound { pid: Pid },
    #[error("No se pudo finalizar el proceso con PID {pid}: {reason}")]
    Failed { pid: Pid, reason: String },
}

#[cfg(test)]
mod tests {
    use super::{ControlError, Pid, ProviderError};

    #[test]
    fn unavailable_displays_reason() {
        let error = ProviderError::Unavailable {
            reason: "servicio detenido".into(),
        };
        assert_eq!(
            error.to_string(),
            "Proveedor del sistema no disponible: servicio detenido"
        );
    }

    #[test]
    fn access_denied_displays_pid() {
        let error = ControlError::AccessDenied { pid: Pid::from(12) };
        assert_eq!(error.to_string(), "Acceso denegado al proceso con PID 12");
    }

    #[test]
    fn not_found_displays_pid() {
        let error = ControlError::NotFound { pid: Pid::from(34) };
        assert_eq!(error.to_string(), "No se encontró el proceso con PID 34");
    }

    #[test]
    fn failed_displays_pid_and_reason() {
        let error = ControlError::Failed {
            pid: Pid::from(56),
            reason: "tiempo agotado".into(),
        };
        assert_eq!(
            error.to_string(),
            "No se pudo finalizar el proceso con PID 56: tiempo agotado"
        );
    }
}
