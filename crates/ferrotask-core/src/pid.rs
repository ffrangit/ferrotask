use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Pid(u32);

impl Pid {
    #[must_use]
    pub fn as_u32(self) -> u32 {
        self.0
    }
}

impl From<u32> for Pid {
    fn from(value: u32) -> Self {
        Self(value)
    }
}

impl fmt::Display for Pid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use super::Pid;

    #[test]
    fn displays_numeric_id() {
        assert_eq!(Pid::from(42).to_string(), "42");
    }

    #[test]
    fn preserves_u32_value() {
        assert_eq!(Pid::from(u32::MAX).as_u32(), u32::MAX);
    }

    #[test]
    fn orders_numerically() {
        assert!(Pid::from(9) < Pid::from(10));
    }
}
