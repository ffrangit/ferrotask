use crate::Pid;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq)]
pub struct ProcessInfo {
    pub pid: Pid,
    pub name: String,
    pub exe_path: Option<PathBuf>,
    pub cpu_percent: f32,
    pub memory_bytes: Option<u64>,
    pub user: Option<String>,
}
