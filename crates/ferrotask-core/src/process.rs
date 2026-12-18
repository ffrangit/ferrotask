use crate::Pid;

#[derive(Debug, Clone, PartialEq)]
pub struct ProcessInfo {
    pub pid: Pid,
    pub name: String,
    pub cpu_percent: f32,
    pub memory_bytes: u64,
    pub user: Option<String>,
}
