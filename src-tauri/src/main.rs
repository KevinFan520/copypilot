#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use arboard::Clipboard;
use regex::Regex;
use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::Duration;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::Emitter;
use tauri::Manager;

static CLIPBOARD_MONITORING: AtomicBool = AtomicBool::new(true);

#[derive(Clone, Serialize)]
struct UrlDetectedEvent {
    url: String,
}

#[derive(Clone, Serialize)]
struct SettingsEvent {
    auto_hide_seconds: u64,
}

struct AppState {
    last_content: Mutex<String>,
    auto_hide_seconds: Mutex<u64>,
}

fn is_url(text: &str) -> Option<String> {
    let patterns = [
        r#"https?://[^\s<>"']+"#,
        r#"www\.[^\s<>"']+\.[a-z]{2,}[^\s<>"']*"#,
        r#"[a-zA-Z0-9.-]+\.[a-z]{2,}/[^\s<>"']*"#,
    ];

    for pattern in &patterns {
        if let Ok(re) = Regex::new(pattern) {
            if let Some(mat) = re.find(text) {
                let matched = mat.as_str().to_string();
                // Clean up trailing punctuation that's likely not part of URL
                let cleaned =
                    matched.trim_end_matches(|c| matches!(c, '.' | ',' | ';' | ':' | '!' | '?'));
                if pattern.contains("www") && !cleaned.starts_with("http") {
                    return Some(format!("https://{}", cleaned));
                }
                return Some(cleaned.to_string());
            }
        }
    }
    None
}

#[tauri::command]
fn open_url(app: tauri::AppHandle, url: String) {
    println!(
        "[{}] 打开链接: {}",
        chrono::Local::now().format("%H:%M:%S"),
        url
    );
    if !url.is_empty() {
        let _ = open::that(&url);
    }
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
}

#[tauri::command]
fn get_settings(app: tauri::AppHandle) -> Result<SettingsEvent, String> {
    let state = app.state::<AppState>();
    let seconds = state.auto_hide_seconds.lock().unwrap();
    Ok(SettingsEvent {
        auto_hide_seconds: *seconds,
    })
}

#[tauri::command]
fn update_settings(app: tauri::AppHandle, seconds: u64) -> Result<(), String> {
    let state = app.state::<AppState>();
    let mut auto_hide = state.auto_hide_seconds.lock().unwrap();
    *auto_hide = seconds;
    Ok(())
}

#[tauri::command]
fn toggle_monitoring() -> Result<bool, String> {
    let current = CLIPBOARD_MONITORING.load(Ordering::SeqCst);
    CLIPBOARD_MONITORING.store(!current, Ordering::SeqCst);
    let new_state = !current;
    if new_state {
        println!("[{}] 监听已恢复", chrono::Local::now().format("%H:%M:%S"));
    } else {
        println!("[{}] 监听已暂停", chrono::Local::now().format("%H:%M:%S"));
    }
    Ok(new_state)
}

#[cfg(target_os = "windows")]
fn remove_window_border(app: &tauri::App) {
    use windows::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND,
    };

    if let Some(window) = app.get_webview_window("main") {
        let hwnd = window.hwnd().unwrap();
        unsafe {
            // Disable rounded corners
            let corner_pref = DWMWCP_DONOTROUND;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                &corner_pref as *const _ as *const _,
                std::mem::size_of_val(&corner_pref) as u32,
            );

            // DWMWA_COLOR_NONE (0xFFFFFFFE) completely suppresses the window border drawing
            let border_color: u32 = 0xFFFFFFFE;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_BORDER_COLOR,
                &border_color as *const _ as *const _,
                std::mem::size_of::<u32>() as u32,
            );
        }
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            #[cfg(target_os = "windows")]
            remove_window_border(app);

            // Position window to top center of the screen
            if let Some(window) = app.get_webview_window("main") {
                if let Ok(Some(monitor)) = window.current_monitor() {
                    let monitor_size = monitor.size();
                    let window_size = window.outer_size().unwrap_or(tauri::PhysicalSize::new(400, 100));
                    let x = (monitor_size.width as i32 - window_size.width as i32) / 2;
                    let _ = window.set_position(tauri::PhysicalPosition::new(x, 0));
                }
            }
            
            app.manage(AppState {
                last_content: Mutex::new(String::new()),
                auto_hide_seconds: Mutex::new(3),
            });

            println!(
                "[{}] CopyPilot 启动",
                chrono::Local::now().format("%H:%M:%S")
            );

            // Start clipboard monitoring thread
            let app_handle = app.handle().clone();
            thread::spawn(move || {
                let mut clipboard = match Clipboard::new() {
                    Ok(c) => c,
                    Err(e) => {
                        eprintln!("Failed to open clipboard: {}", e);
                        return;
                    }
                };

                // 初始化：记录启动时的剪切板内容，不触发检测
                let initial_content = clipboard.get_text().ok().map(|s| s.trim().to_string());
                let state = app_handle.state::<AppState>();
                if let Some(ref content) = initial_content {
                    let mut last = state.last_content.lock().unwrap();
                    *last = content.clone();
                }
                drop(state);

                println!(
                    "[{}] 剪切板监听已启动{}",
                    chrono::Local::now().format("%H:%M:%S"),
                    if initial_content
                        .as_ref()
                        .map(|s| !s.is_empty())
                        .unwrap_or(false)
                    {
                        " (已记录当前剪切板内容)"
                    } else {
                        ""
                    }
                );

                loop {
                    if CLIPBOARD_MONITORING.load(Ordering::SeqCst) {
                        if let Ok(content) = clipboard.get_text() {
                            let content = content.trim().to_string();
                            let state = app_handle.state::<AppState>();
                            let last = state.last_content.lock().unwrap();

                            if content != *last && !content.is_empty() {
                                println!(
                                    "[{}] 检测到剪切板内容: {}",
                                    chrono::Local::now().format("%H:%M:%S"),
                                    if content.len() > 50 {
                                        &content[..50]
                                    } else {
                                        &content
                                    }
                                );
                                if let Some(url) = is_url(&content) {
                                    println!(
                                        "[{}] ✓ 识别到链接: {}",
                                        chrono::Local::now().format("%H:%M:%S"),
                                        url
                                    );

                                    std::thread::sleep(std::time::Duration::from_millis(500));
                                    if let Some(window) = app_handle.get_webview_window("main") {
                                        let _ = window.show();
                                        println!("[{}] 窗口已显示", chrono::Local::now().format("%H:%M:%S"));
                                    }
                                    drop(last);
                                    let mut last = state.last_content.lock().unwrap();
                                    *last = content.clone();
                                    drop(last);
                                    drop(state);

                                    let _ =
                                        app_handle.emit("url-detected", UrlDetectedEvent { url });
                                    continue;
                                } else {
                                    println!(
                                        "[{}] ✗ 非链接内容，已忽略",
                                        chrono::Local::now().format("%H:%M:%S")
                                    );
                                }
                            }
                        }
                    }
                    thread::sleep(Duration::from_millis(500));
                }
            });

            // Create tray menu
            let toggle_item = MenuItem::with_id(app, "toggle", "暂停监听", true, None::<&str>)?;
            let settings_item = MenuItem::with_id(app, "settings", "设置", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;

            let menu = Menu::with_items(
                app,
                &[
                    &toggle_item,
                    &settings_item,
                    &PredefinedMenuItem::separator(app)?,
                    &quit_item,
                ],
            )?;

            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .on_menu_event(move |app, event| match event.id().as_ref() {
                    "toggle" => {
                        let is_monitoring = CLIPBOARD_MONITORING.load(Ordering::SeqCst);
                        CLIPBOARD_MONITORING.store(!is_monitoring, Ordering::SeqCst);
                        if !is_monitoring {
                            println!("[{}] 监听已恢复", chrono::Local::now().format("%H:%M:%S"));
                        } else {
                            println!("[{}] 监听已暂停", chrono::Local::now().format("%H:%M:%S"));
                        }
                        let _ = app.tray_by_id("main").map(|tray| {
                            let _ = tray.set_menu(Some(menu.clone()));
                        });
                    }
                    "settings" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                            let _ = app.emit("show-settings", ());
                        }
                    }
                    "quit" => {
                        std::process::exit(0);
                    }
                    _ => {}
                })
                .build(app)?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            open_url,
            get_settings,
            update_settings,
            toggle_monitoring
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
