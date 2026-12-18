use crate::ProcessInfo;

#[derive(Debug, Clone, PartialEq)]
pub struct SystemSnapshot {
    pub processes: Vec<ProcessInfo>,
    pub cpu_percent: f32,
    pub memory_used: u64,
    pub memory_total: u64,
}

impl SystemSnapshot {
    #[must_use]
    pub fn memory_percent(&self) -> f32 {
        if self.memory_total == 0 {
            return 0.0;
        }

        #[expect(clippy::cast_precision_loss)]
        let ratio = self.memory_used as f32 / self.memory_total as f32;
        ratio * 100.0
    }
}

#[cfg(test)]
mod tests {
    use super::SystemSnapshot;

    fn snapshot(memory_used: u64, memory_total: u64) -> SystemSnapshot {
        SystemSnapshot {
            processes: Vec::new(),
            cpu_percent: 0.0,
            memory_used,
            memory_total,
        }
    }

    #[test]
    fn calculates_memory_percentage() {
        assert!((snapshot(3, 8).memory_percent() - 37.5).abs() < f32::EPSILON);
    }

    #[test]
    fn returns_zero_when_total_is_zero() {
        assert!(snapshot(1, 0).memory_percent().abs() < f32::EPSILON);
    }

    #[test]
    fn returns_one_hundred_when_full() {
        assert!((snapshot(u64::MAX, u64::MAX).memory_percent() - 100.0).abs() < f32::EPSILON);
    }
}
