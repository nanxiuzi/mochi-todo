mod capture;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::thread;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, State,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

struct CurrentShortcut(Mutex<String>);
struct RingExpanded(AtomicBool);
struct CollapsedWindowState(Mutex<(bool, f64, f64)>);

fn run_clipboard_ocr(app: AppHandle) {
    thread::spawn(move || {
        let res = capture::ocr_clipboard_image();
        if let Some(main_win) = app.get_webview_window("main") {
            let _ = main_win.show();
            let _ = main_win.set_focus();
            match res {
                Ok(text) => {
                    let _ = main_win.emit("captured-text", text);
                }
                Err(err) => {
                    let _ = main_win.emit("capture-error", err);
                }
            }
        }
    });
}

#[tauri::command]
fn ocr_clipboard(app: AppHandle) {
    run_clipboard_ocr(app);
}

#[tauri::command]
fn reset_window_size(app: AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.set_size(LogicalSize::new(300.0, 460.0));
    }
}

#[tauri::command]
fn set_collapsed_mode(
    app: AppHandle,
    state: State<'_, CollapsedWindowState>,
    collapsed: bool,
) {
    let mut guard = state.0.lock().unwrap();
    if guard.0 == collapsed {
        return;
    }
    guard.0 = collapsed;

    if let Some(w) = app.get_webview_window("main") {
        let scale = w.scale_factor().unwrap_or(1.0);
        let ball_size = 96.0;
        if collapsed {
            if let (Ok(pos), Ok(size)) = (w.outer_position(), w.outer_size()) {
                let cur_w = size.width as f64 / scale;
                let cur_h = size.height as f64 / scale;
                if cur_w >= 200.0 && cur_h >= 200.0 {
                    guard.1 = cur_w;
                    guard.2 = cur_h;
                }
                let shift_x = ((cur_w - ball_size) / 2.0 * scale) as i32;
                let _ = w.set_min_size(None::<LogicalSize<f64>>);
                let _ = w.set_resizable(false);
                let _ = w.set_size(LogicalSize::new(ball_size, ball_size));
                let _ = w.set_position(PhysicalPosition::new((pos.x + shift_x).max(0), pos.y));
            }
        } else {
            let saved_w = guard.1.max(260.0);
            let saved_h = guard.2.max(240.0);
            if let Ok(pos) = w.outer_position() {
                let shift_x = ((saved_w - ball_size) / 2.0 * scale) as i32;
                let _ = w.set_resizable(true);
                let _ = w.set_min_size(Some(LogicalSize::new(260.0, 240.0)));
                let _ = w.set_size(LogicalSize::new(saved_w, saved_h));
                let _ = w.set_position(PhysicalPosition::new((pos.x - shift_x).max(0), pos.y));
            }
        }
    }
}

#[tauri::command]
fn set_ring_mode(app: AppHandle, state: State<'_, RingExpanded>, active: bool) {
    let was = state.0.swap(active, Ordering::SeqCst);
    if was == active {
        return;
    }
    if let Some(w) = app.get_webview_window("main") {
        let scale = w.scale_factor().unwrap_or(1.0);
        let delta_logical = 120.0;
        let delta_px = (delta_logical * scale) as i32;
        if let (Ok(pos), Ok(size)) = (w.outer_position(), w.outer_size()) {
            let cur_w = size.width as f64 / scale;
            let cur_h = size.height as f64 / scale;
            if active {
                let _ = w.set_position(PhysicalPosition::new((pos.x - delta_px).max(0), pos.y));
                let _ = w.set_size(LogicalSize::new(cur_w + delta_logical, cur_h));
            } else {
                let _ = w.set_size(LogicalSize::new((cur_w - delta_logical).max(260.0), cur_h));
                let _ = w.set_position(PhysicalPosition::new(pos.x + delta_px, pos.y));
            }
        }
    }
}

#[tauri::command]
fn pick_export_dir() -> Result<Option<String>, String> {
    let output = std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-STA",
            "-Command",
            "Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.FolderBrowserDialog; $d.Description = '选择待办导出目录'; if ($d.ShowDialog() -eq 'OK') { [Console]::OutputEncoding = [System.Text.Encoding]::UTF8; Write-Output $d.SelectedPath }",
        ])
        .output()
        .map_err(|e| format!("打开目录选择失败: {e}"))?;
    let selected = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if selected.is_empty() {
        Ok(None)
    } else {
        Ok(Some(selected))
    }
}

#[tauri::command]
fn export_markdown(dir: String, filename: String, content: String) -> Result<String, String> {
    let base = if dir.trim().is_empty() {
        let profile = std::env::var("USERPROFILE").map_err(|_| "无法定位桌面路径".to_string())?;
        std::path::PathBuf::from(profile).join("Desktop")
    } else {
        std::path::PathBuf::from(dir.trim())
    };
    let path = base.join(&filename);
    std::fs::write(&path, content).map_err(|e| format!("写入失败: {e}"))?;
    Ok(path.to_string_lossy().to_string())
}

#[tauri::command]
fn get_hotkey(state: State<'_, CurrentShortcut>) -> String {
    state.0.lock().unwrap().clone()
}

#[tauri::command]
fn set_hotkey(
    app: AppHandle,
    state: State<'_, CurrentShortcut>,
    shortcut_str: String,
) -> Result<String, String> {
    let new_shortcut: Shortcut = shortcut_str
        .parse()
        .map_err(|_| "热键格式无效，请使用如 Alt+Shift+T 的组合".to_string())?;

    let mut current = state.0.lock().unwrap();
    if *current == shortcut_str {
        return Ok(shortcut_str);
    }

    let old_str = current.clone();
    if let Ok(old_shortcut) = old_str.parse::<Shortcut>() {
        let _ = app.global_shortcut().unregister(old_shortcut);
    }

    if app.global_shortcut().register(new_shortcut).is_err() {
        if let Ok(old_shortcut) = old_str.parse::<Shortcut>() {
            let _ = app.global_shortcut().register(old_shortcut);
        }
        return Err("热键已被其他软件占用，请换一个组合".to_string());
    }

    *current = shortcut_str.clone();
    Ok(shortcut_str)
}

fn dock_right(window: &tauri::WebviewWindow) {
    if let Ok(Some(monitor)) = window.current_monitor() {
        let screen = monitor.size();
        let scale = monitor.scale_factor();
        let win_w = (300.0 * scale) as i32;
        let x = (screen.width as i32 - win_w - (24.0 * scale) as i32).max(0);
        let y = (80.0 * scale) as i32;
        let _ = window.set_position(PhysicalPosition::new(x, y));
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(CurrentShortcut(Mutex::new("Alt+Shift+T".to_string())))
        .manage(RingExpanded(AtomicBool::new(false)))
        .manage(CollapsedWindowState(Mutex::new((false, 300.0, 460.0))))
        .invoke_handler(tauri::generate_handler![
            get_hotkey,
            set_hotkey,
            ocr_clipboard,
            reset_window_size,
            set_collapsed_mode,
            set_ring_mode,
            pick_export_dir,
            export_markdown
        ])
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(move |app, _shortcut, event| {
                    if event.state() != ShortcutState::Pressed {
                        return;
                    }
                    let app_handle = app.clone();
                    thread::spawn(move || {
                        let grabbed = capture::grab_selected_text()
                            .or_else(|| capture::ocr_clipboard_image().ok());
                        if let Some(window) = app_handle.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                            if let Some(text) = grabbed {
                                let _ = window.emit("captured-text", text);
                            } else {
                                let _ = window.emit("hotkey-trigger", ());
                            }
                        }
                    });
                })
                .build(),
        )
        .setup(move |app| {
            if let Some(window) = app.get_webview_window("main") {
                dock_right(&window);
            }

            if let Ok(shortcut) = "Alt+Shift+T".parse::<Shortcut>() {
                let _ = app.global_shortcut().register(shortcut);
            }

            let ocr_item = MenuItem::with_id(app, "ocr", "识别剪贴板图片", true, None::<&str>)?;
            let toggle_item = MenuItem::with_id(app, "toggle", "显示 / 隐藏便签", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&ocr_item, &toggle_item, &quit_item])?;

            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .tooltip("团子待办便签")
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "ocr" => run_clipboard_ocr(app.clone()),
                    "toggle" => {
                        if let Some(w) = app.get_webview_window("main") {
                            if w.is_visible().unwrap_or(false) {
                                let _ = w.hide();
                            } else {
                                let _ = w.show();
                                let _ = w.set_focus();
                            }
                        }
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        if let Some(w) = tray.app_handle().get_webview_window("main") {
                            let _ = w.show();
                            let _ = w.set_focus();
                        }
                    }
                })
                .build(app)?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running MochiTodo");
}
