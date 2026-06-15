// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
mod system;
mod ai;
mod agent;

use agent::agent_core::SystemAgent;
use tauri::State;
use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Emitter, Manager, WindowEvent};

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

/// 切换悬浮球显示/隐藏
#[tauri::command]
fn toggle_ball(app: tauri::AppHandle) -> Result<bool, String> {
    let ball = app.get_webview_window("ball")
        .ok_or("悬浮球窗口不存在")?;
    if ball.is_visible().map_err(|e| e.to_string())? {
        ball.hide().map_err(|e| e.to_string())?;
        Ok(false)
    } else {
        ball.show().map_err(|e| e.to_string())?;
        Ok(true)
    }
}

/// 显示主窗口（供悬浮球调用）
#[tauri::command]
fn show_main_window(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(main_win) = app.get_webview_window("main") {
        main_win.show().map_err(|e| e.to_string())?;
        main_win.set_focus().map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn create_tray(app: &tauri::AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let toggle_ball_item = MenuItemBuilder::with_id("toggle_ball", "显示/隐藏悬浮球")
        .build(app)?;
    let show_main_item = MenuItemBuilder::with_id("show_main", "显示主窗口")
        .build(app)?;
    let quit_item = MenuItemBuilder::with_id("quit", "退出")
        .build(app)?;

    let menu = MenuBuilder::new(app)
        .item(&toggle_ball_item)
        .item(&show_main_item)
        .separator()
        .item(&quit_item)
        .build()?;

    // 菜单点击事件处理
    let app_for_menu = app.clone();
    app_for_menu.on_menu_event(move |app, event| {
        if event.id().as_ref() == "toggle_ball" {
            if let Some(ball) = app.get_webview_window("ball") {
                if let Ok(visible) = ball.is_visible() {
                    if visible {
                        let _ = ball.hide();
                    } else {
                        let _ = ball.show();
                    }
                }
            }
        } else if event.id().as_ref() == "show_main" {
            if let Some(main_win) = app.get_webview_window("main") {
                let _ = main_win.show();
                let _ = main_win.set_focus();
            }
        } else if event.id().as_ref() == "quit" {
            let _ = app.emit("exit", ());
            std::process::exit(0);
        }
    });

    let _tray = TrayIconBuilder::new()
        .tooltip("E-Flux 智能系统Agent")
        .icon(app.default_window_icon().unwrap().clone())
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                if let Some(main_win) = app.get_webview_window("main") {
                    let _ = main_win.show();
                    let _ = main_win.set_focus();
                }
            }
        })
        .build(app)?;

    Ok(())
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
            optimize_memory,
            toggle_ball,
            show_main_window,
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            create_tray(&handle)?;

            // 主窗口关闭时最小化到托盘而非退出
            if let Some(main_win) = app.get_webview_window("main") {
                main_win.on_window_event(move |event: &WindowEvent| {
                    if let WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        if let Some(win) = handle.get_webview_window("main") {
                            let _ = win.hide();
                        }
                    }
                });
            }

            // 设置悬浮球 WebView 背景为全透明
            if let Some(ball_win) = app.get_webview_window("ball") {
                let _ = ball_win.set_background_color(Some((0, 0, 0, 0).into()));
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
