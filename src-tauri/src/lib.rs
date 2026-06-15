// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
mod system;
mod ai;
mod agent;

use agent::agent_core::SystemAgent;
use tauri::State;

/// 获取系统状态
#[tauri::command]
async fn get_system_status(state: State<'_, SystemAgent>) -> Result<serde_json::Value, String> {
    Ok(state.get_system_status().await)
}

/// AI 对话式系统交互
#[tauri::command]
async fn ai_chat(state: State<'_, SystemAgent>, message: String) -> Result<String, String> {
    state.chat_with_system(&message).await
}

/// 加载 AI 模型
#[tauri::command]
fn load_ai_model(state: State<'_, SystemAgent>, model_path: String) -> Result<String, String> {
    state.load_ai_model(&model_path)?;
    Ok("AI 模型加载成功".to_string())
}

/// 检查 AI 状态
#[tauri::command]
fn is_ai_loaded(state: State<'_, SystemAgent>) -> bool {
    state.is_ai_loaded()
}

/// AI 分析系统状态
#[tauri::command]
async fn ai_analyze(state: State<'_, SystemAgent>) -> Result<String, String> {
    state.ai_analyze_system().await
}

/// 清空对话历史
#[tauri::command]
fn clear_chat_history(state: State<'_, SystemAgent>) {
    state.clear_chat_history();
}

/// 清理临时文件
#[tauri::command]
async fn clean_temp_files(state: State<'_, SystemAgent>) -> Result<String, String> {
    // 通过 AI 对话执行清理
    state.chat_with_system("清理系统临时文件").await
}

/// 优化内存
#[tauri::command]
async fn optimize_memory(state: State<'_, SystemAgent>) -> Result<String, String> {
    // 通过 AI 对话执行优化
    state.chat_with_system("优化系统内存").await
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
       .manage(SystemAgent::new())
       .invoke_handler(tauri::generate_handler![
           get_system_status,
           ai_chat,
           load_ai_model,
           is_ai_loaded,
           ai_analyze,
           clear_chat_history,
           clean_temp_files,
           optimize_memory
       ])
       .run(tauri::generate_context!())
       .expect("error while running tauri application");
}
