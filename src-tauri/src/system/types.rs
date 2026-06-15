#[derive(Debug, Clone, serde::Serialize)]
pub struct SystemInfo {
    pub cpu_usage: f32,
    pub memory_used: u64,
    pub memory_total: u64,
    pub memory_usage: f32,
    pub disk_usage: u8,
    pub processes: Vec<ProcessInfo>,
    pub top_processes: Vec<String>,
    pub analysis: String,
    pub health_score: u8,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct ProcessInfo {
    pub name: String,
    pub pid: u32,
    pub cpu: f32,
    pub memory: u64,
    pub memory_formatted: String,
}
