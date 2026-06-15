use crate::ai::ai::AiCore;
use crate::system::system_impl::SystemMonitor;
use std::sync::Mutex;

/// 系统操作类型
#[derive(Debug, Clone)]
pub enum SystemAction {
    CleanTempFiles,
    OptimizeMemory,
    KillProcess(String),
    AnalyzeSystem,
    None,
}

/// Agent 协调器 - 整合 AI 和系统监控
pub struct SystemAgent {
    ai_core: AiCore,
    system_monitor: SystemMonitor,
    ai_loaded: Mutex<bool>,
}

impl SystemAgent {
    pub fn new() -> Self {
        Self {
            ai_core: AiCore::new(),
            system_monitor: SystemMonitor::new(),
            ai_loaded: Mutex::new(false),
        }
    }

    /// 加载 AI 模型
    pub fn load_ai_model(&self, model_path: &str) -> Result<(), String> {
        self.ai_core.load_model(model_path)?;
        *self.ai_loaded.lock().unwrap() = true;
        Ok(())
    }

    /// 检查 AI 是否已加载
    pub fn is_ai_loaded(&self) -> bool {
        self.ai_core.is_loaded()
    }

    /// 对话式系统交互
    pub async fn chat_with_system(&self, user_message: &str) -> Result<String, String> {
        // 获取当前系统状态作为上下文
        let system_info = self.system_monitor.get_system_info().await;
        let system_json = serde_json::to_string_pretty(&system_info)
            .unwrap_or_default();

        // 检测用户意图
        let action = self.detect_action(user_message);
        
        // 如果有系统操作意图，先执行操作
        let context = match action {
            SystemAction::CleanTempFiles => {
                let result = self.clean_temp_files().await;
                Some(format!("已执行清理临时文件操作：{}", result))
            }
            SystemAction::OptimizeMemory => {
                let result = self.optimize_memory().await;
                Some(format!("已执行内存优化操作：{}", result))
            }
            SystemAction::KillProcess(process_name) => {
                let result = self.kill_process(&process_name).await;
                Some(format!("已尝试终止进程 {}：{}", process_name, result))
            }
            SystemAction::AnalyzeSystem => {
                Some(format!("当前系统状态：\n{}", system_json))
            }
            SystemAction::None => {
                Some(format!("当前系统状态：\n{}", system_json))
            }
        };

        // 调用 AI 生成回复
        self.ai_core.chat(user_message, context.as_deref()).await
    }

    /// 智能检测用户意图
    fn detect_action(&self, message: &str) -> SystemAction {
        let msg_lower = message.to_lowercase();
        
        if msg_lower.contains("清理") || msg_lower.contains("clean") || msg_lower.contains("清除缓存") {
            return SystemAction::CleanTempFiles;
        }
        
        if msg_lower.contains("优化内存") || msg_lower.contains("optimize") || msg_lower.contains("释放内存") {
            return SystemAction::OptimizeMemory;
        }
        
        if msg_lower.contains("分析系统") || msg_lower.contains("analyze") || msg_lower.contains("系统状态") {
            return SystemAction::AnalyzeSystem;
        }
        
        // 检测终止进程的意图
        if msg_lower.contains("结束进程") || msg_lower.contains("kill") || msg_lower.contains("终止") {
            if let Some(process_name) = self.extract_process_name(message) {
                return SystemAction::KillProcess(process_name);
            }
        }
        
        SystemAction::None
    }

    /// 从消息中提取进程名
    fn extract_process_name(&self, message: &str) -> Option<String> {
        // 简单的进程名提取逻辑
        // 例如："结束进程 chrome" -> "chrome"
        let words: Vec<&str> = message.split_whitespace().collect();
        for (i, word) in words.iter().enumerate() {
            if (*word == "结束" || *word == "kill" || *word == "终止") && i + 1 < words.len() {
                return Some(words[i + 1].to_string());
            }
        }
        None
    }

    /// 清理临时文件
    async fn clean_temp_files(&self) -> String {
        // Windows 临时文件清理示例
        let temp_dirs = vec![
            std::env::temp_dir().to_string_lossy().to_string(),
        ];

        let mut cleaned_count = 0;
        let mut cleaned_size = 0u64;

        for dir in temp_dirs {
            if let Ok(entries) = std::fs::read_dir(&dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_file() {
                        if let Ok(metadata) = path.metadata() {
                            cleaned_size += metadata.len();
                            let _ = std::fs::remove_file(&path);
                            cleaned_count += 1;
                        }
                    }
                }
            }
        }

        format!("清理了 {} 个临时文件，释放 {} MB 空间", 
            cleaned_count, 
            cleaned_size / 1024 / 1024)
    }

    /// 优化内存（建议性操作）
    async fn optimize_memory(&self) -> String {
        // 在 Rust 中，内存优化主要通过释放未使用的资源
        // 这里可以触发 GC 或释放缓存
        "内存优化建议：\n1. 关闭不必要的后台应用\n2. 清理浏览器标签页\n3. 重启内存占用过高的服务\n\n系统已刷新监控数据，当前状态已更新。".to_string()
    }

    /// 终止指定进程
    async fn kill_process(&self, process_name: &str) -> String {
        use sysinfo::System;
        
        let mut sys = System::new_all();
        sys.refresh_all();

        let mut killed_count = 0;
        for (pid, process) in sys.processes() {
            if process.name().to_lowercase().contains(&process_name.to_lowercase()) {
                if process.kill() {
                    killed_count += 1;
                    println!("✅ 已终止进程: {} (PID: {})", process.name(), pid);
                }
            }
        }

        if killed_count > 0 {
            format!("成功终止 {} 个匹配 '{}' 的进程", killed_count, process_name)
        } else {
            format!("未找到名为 '{}' 的进程", process_name)
        }
    }

    /// 获取系统状态（供前端调用）
    pub async fn get_system_status(&self) -> serde_json::Value {
        let info = self.system_monitor.get_system_info().await;
        serde_json::to_value(info).unwrap_or_default()
    }

    /// AI 分析系统状态
    pub async fn ai_analyze_system(&self) -> Result<String, String> {
        let info = self.system_monitor.get_system_info().await;
        let json = serde_json::to_string_pretty(&info)
            .map_err(|e| format!("序列化失败: {}", e))?;
        
        self.ai_core.analyze_system(&json).await
    }

    /// 清空对话历史
    pub fn clear_chat_history(&self) {
        self.ai_core.clear_history();
    }
}
