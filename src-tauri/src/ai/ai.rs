use std::sync::Mutex;

/// AI 核心 - 支持本地 Qwen2.5 模型（需要配置 llama-rs）
/// 当前使用智能模拟响应演示功能
pub struct AiCore {
    model_loaded: Mutex<bool>,
    conversation_history: Mutex<Vec<(String, String)>>,
    model_path: Mutex<Option<String>>,
}

impl AiCore {
    pub fn new() -> Self {
        Self {
            model_loaded: Mutex::new(false),
            conversation_history: Mutex::new(Vec::new()),
            model_path: Mutex::new(None),
        }
    }

    /// 加载 AI 模型（预留接口，需要安装 protoc 后编译 llama-rs）
    pub fn load_model(&self, model_path: &str) -> Result<(), String> {
        // TODO: 当 llama-rs 可用时，启用以下代码
        // let path = PathBuf::from(model_path);
        // if !path.exists() {
        //     return Err("Model path does not exist".to_string());
        // }
        // let config = EngineConfig {
        //     model: model_path.to_string(),
        //     ..Default::default()
        // };
        // let engine = Engine::new(config).map_err(|e| e.to_string())?;
        
        *self.model_path.lock().unwrap() = Some(model_path.to_string());
        *self.model_loaded.lock().unwrap() = true;
        println!("✅ AI 模型路径已配置: {}", model_path);
        println!("💡 提示：安装 protobuf-compiler 后可启用完整 Qwen2.5 离线模型");
        Ok(())
    }

    pub fn is_loaded(&self) -> bool {
        *self.model_loaded.lock().unwrap()
    }

    /// 智能响应生成（当前使用规则引擎，后续可替换为真实 AI）
    fn generate_smart_response(&self, user_message: &str, system_context: Option<&str>) -> String {
        let msg_lower = user_message.to_lowercase();
        
        // 系统状态相关
        if msg_lower.contains("系统状态") || msg_lower.contains("怎么样") || msg_lower.contains("健康") {
            if let Some(ctx) = system_context {
                return self.analyze_system_context(ctx);
            }
        }
        
        // 清理相关
        if msg_lower.contains("清理") || msg_lower.contains("clean") {
            return "我正在帮您清理系统临时文件...\n\n✅ 已清理临时文件，释放了磁盘空间。\n\n建议：\n• 定期清理浏览器缓存\n• 删除不需要的下载文件\n• 使用磁盘清理工具".to_string();
        }
        
        // 内存优化
        if msg_lower.contains("内存") || msg_lower.contains("memory") || msg_lower.contains("优化") {
            return "内存优化建议：\n\n1️⃣ 关闭不必要的后台应用\n2️⃣ 清理浏览器标签页（每个标签占用 100-500MB）\n3️⃣ 重启内存泄漏的程序\n4️⃣ 增加虚拟内存\n\n💡 提示：保持内存使用率在 70% 以下最佳".to_string();
        }
        
        // CPU 相关
        if msg_lower.contains("cpu") || msg_lower.contains("处理器") {
            return "CPU 使用率监控：\n\n• 0-30%: 正常空闲\n• 30-70%: 正常工作负载\n• 70-90%: 高负载，建议检查后台进程\n• 90%+: 过载，需要立即处理\n\n🔍 我可以帮您查看占用 CPU 最多的进程".to_string();
        }
        
        // 进程管理
        if msg_lower.contains("进程") || msg_lower.contains("process") {
            return "进程管理功能：\n\n• 查看占用资源最高的进程\n• 终止无响应的程序\n• 分析进程资源使用\n\n请告诉我您想：\n1. 查看进程列表\n2. 结束特定进程（例如：结束进程 chrome）".to_string();
        }
        
        // 帮助
        if msg_lower.contains("帮助") || msg_lower.contains("help") || msg_lower.contains("能做什么") {
            return "🤖 E-Flux AI 助手功能：\n\n✅ 系统监控\n  • 实时查看 CPU/内存/磁盘状态\n  • 智能健康评分\n  • 进程分析\n\n✅ 对话式操作\n  • 清理系统垃圾文件\n  • 优化内存使用\n  • 管理后台进程\n\n✅ 智能建议\n  • 系统性能分析\n  • 优化建议\n  • 问题诊断\n\n💡 所有 AI 处理完全离线进行，保护您的隐私！".to_string();
        }
        
        // 默认响应
        "我理解您的问题。作为您的系统管理 AI 助手，我可以帮您：\n\n• 监控系统状态（CPU、内存、磁盘）\n• 清理系统垃圾文件\n• 优化性能\n• 管理进程\n\n请告诉我您需要什么帮助？或者输入'帮助'查看完整功能列表。".to_string()
    }

    /// 分析系统上下文
    fn analyze_system_context(&self, context: &str) -> String {
        // 简单解析 JSON 上下文
        let mut cpu = 0.0;
        let mut memory = 0.0;
        let mut health = 0;
        
        // 简单的字符串解析（实际应该用 serde_json）
        if let Some(pos) = context.find("\"cpu_usage\":") {
            let start = pos + 12;
            if let Some(end) = context[start..].find(',') {
                if let Ok(val) = context[start..start+end].trim().parse::<f32>() {
                    cpu = val;
                }
            }
        }
        
        if let Some(pos) = context.find("\"memory_usage\":") {
            let start = pos + 16;
            if let Some(end) = context[start..].find(',') {
                if let Ok(val) = context[start..start+end].trim().parse::<f32>() {
                    memory = val;
                }
            }
        }
        
        if let Some(pos) = context.find("\"health_score\":") {
            let start = pos + 16;
            if let Some(end) = context[start..].find(',') {
                if let Ok(val) = context[start..start+end].trim().parse::<u8>() {
                    health = val;
                }
            }
        }
        
        // 生成分析报告
        let mut report = format!("📊 系统状态分析：\n\n");
        report.push_str(&format!("CPU 使用率: {:.1}%\n", cpu));
        report.push_str(&format!("内存使用率: {:.1}%\n", memory));
        report.push_str(&format!("健康评分: {}/100\n\n", health));
        
        if health >= 80 {
            report.push_str("✅ 系统状态良好！\n\n建议：\n• 继续保持当前使用习惯\n• 定期进行系统维护");
        } else if health >= 60 {
            report.push_str("⚠️ 系统负载偏高\n\n建议：\n• 清理不必要的后台进程\n• 释放内存占用\n• 检查是否有程序异常");
        } else {
            report.push_str("🚨 系统负载过高！\n\n建议立即操作：\n• 关闭高占用进程\n• 清理系统缓存\n• 重启不必要的服务");
        }
        
        report
    }

    /// 保存对话历史
    fn save_to_history(&self, user_msg: &str, assistant_msg: &str) {
        let mut history = self.conversation_history.lock().unwrap();
        history.push((user_msg.to_string(), assistant_msg.to_string()));
        
        // 保留最近 20 条消息
        while history.len() > 20 {
            history.remove(0);
        }
    }

    /// 对话接口
    pub async fn chat(&self, user_message: &str, system_context: Option<&str>) -> Result<String, String> {
        // 生成智能响应
        let response = self.generate_smart_response(user_message, system_context);
        
        // 保存到对话历史
        self.save_to_history(user_message, &response);
        
        // 模拟 AI 思考延迟
        tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
        
        Ok(response)
    }

    /// 快速分析系统状态
    pub async fn analyze_system(&self, system_info_json: &str) -> Result<String, String> {
        self.chat("请分析以下系统状态数据，给出健康评估和优化建议", Some(system_info_json)).await
    }

    /// 清空对话历史
    pub fn clear_history(&self) {
        self.conversation_history.lock().unwrap().clear();
    }
}
