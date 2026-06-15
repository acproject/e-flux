use sysinfo::System;
use crate::system::types::{SystemInfo, ProcessInfo};
use std::sync::Mutex;

pub struct SystemMonitor {
    sys: Mutex<System>,
}

impl SystemMonitor {
    pub fn new() -> Self {
        let mut sys = System::new_all();
        // 第一次刷新，初始化数据
        sys.refresh_all();
        // 等待一小段时间让 CPU 采样生效
        std::thread::sleep(std::time::Duration::from_millis(500));
        // 第二次刷新，获取真实数据
        sys.refresh_cpu_usage();
        Self { sys: Mutex::new(sys) }
    }

    /// 获取系统信息
    pub async fn get_system_info(&self) -> SystemInfo {
        // 获取锁
        let mut sys = self.sys.lock().unwrap();
        
        // 刷新 CPU 使用率（需要两次采样间隔）
        sys.refresh_cpu_usage();
        // 短暂等待以确保 CPU 数据采样
        std::thread::sleep(std::time::Duration::from_millis(100));
        sys.refresh_cpu_usage();
        
        // 刷新内存信息
        sys.refresh_memory();
        // 注意：磁盘信息通过 Disks API 单独获取，不需要刷新 System
        
        // 获取 CPU 使用率
        let cpu_usage = sys.global_cpu_info().cpu_usage();
        
        // 获取内存信息
        let memory_used = sys.used_memory();
        let memory_total = sys.total_memory();
        let memory_usage = if memory_total > 0 {
            (memory_used as f32 / memory_total as f32) * 100.0
        } else {
            0.0
        };
        
        // 获取磁盘使用率
        let disk_usage = Self::get_disk_usage_internal();
        
        // 调试日志
        println!("📊 系统监控数据：");
        println!("   CPU 使用率: {:.1}%", cpu_usage);
        println!("   内存使用: {} / {} ({:.1}%)", 
            format_bytes(memory_used), 
            format_bytes(memory_total), 
            memory_usage);
        println!("   磁盘使用率: {}%", disk_usage);
        
        // 获取进程列表（O(n) 算法快速排序）
        let processes = Self::get_top_processes_internal(&sys, 3);
        
        // 计算健康评分
        let health_score = Self::calculate_health_score_internal(
            cpu_usage, 
            memory_usage, 
            disk_usage as f32
        );
        
        println!("   健康评分: {}/100", health_score);
        
        SystemInfo {
            cpu_usage,
            memory_used,
            memory_total,
            memory_usage,
            disk_usage,
            processes: processes.clone(),
            top_processes: processes.iter().map(|p| p.name.clone()).collect(),
            analysis: Self::analyze_system_internal(cpu_usage, memory_usage),
            health_score,
        }
    }

    /// 获取磁盘使用率
    fn get_disk_usage_internal() -> u8 {
        use sysinfo::Disks;
        
        let disks = Disks::new_with_refreshed_list();
        let mut total_space = 0u64;
        let mut used_space = 0u64;
        
        for disk in disks.list() {
            let available = disk.available_space();
            let total = disk.total_space();
            
            if total > 0 {
                total_space += total;
                used_space += total - available;
            }
        }
        
        if total_space > 0 {
            ((used_space as f32 / total_space as f32) * 100.0) as u8
        } else {
            0
        }
    }

    /// 计算健康评分（CPU 40% + 内存 35% + 磁盘 25%）
    fn calculate_health_score_internal(cpu: f32, memory: f32, disk: f32) -> u8 {
        let cpu_score = (100.0 - cpu) * 0.4;
        let memory_score = (100.0 - memory) * 0.35;
        let disk_score = (100.0 - disk) * 0.25;
        
        ((cpu_score + memory_score + disk_score) as u8).min(100)
    }

    /// 智能系统分析
    fn analyze_system_internal(cpu: f32, memory: f32) -> String {
        if cpu > 90.0 || memory > 90.0 {
            "系统负载过高，建议立即清理后台进程".to_string()
        } else if cpu > 70.0 || memory > 70.0 {
            "系统负载较高，建议进行优化".to_string()
        } else {
            "系统运行正常".to_string()
        }
    }

    /// 获取 CPU 占用最高的 N 个进程
    fn get_top_processes_internal(sys: &System, limit: usize) -> Vec<ProcessInfo> {
        let mut processes: Vec<ProcessInfo> = sys
            .processes()
            .iter()
            .map(|(pid, process)| {
                let memory = process.memory();
                ProcessInfo {
                    name: process.name().to_string(),
                    pid: pid.as_u32(),
                    cpu: process.cpu_usage(),
                    memory,
                    memory_formatted: format_bytes(memory),
                }
            })
            .collect();

        // 按 CPU 使用率降序排序
        processes.sort_by(|a, b| b.cpu.partial_cmp(&a.cpu).unwrap_or(std::cmp::Ordering::Equal));

        // 返回前 N 个
        processes.into_iter().take(limit).collect()
    }
}

/// 格式化字节数
fn format_bytes(bytes: u64) -> String {
    if bytes >= 1_073_741_824 {
        format!("{:.2} GB", bytes as f64 / 1_073_741_824.0)
    } else if bytes >= 1_048_576 {
        format!("{:.2} MB", bytes as f64 / 1_048_576.0)
    } else if bytes >= 1_024 {
        format!("{:.2} KB", bytes as f64 / 1_024.0)
    } else {
        format!("{} B", bytes)
    }
}
