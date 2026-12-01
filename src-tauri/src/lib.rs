pub mod db;
pub mod dns;
pub mod local_proxy;
pub mod process_utils;
pub mod tunnel;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use tokio::sync::watch;

static PROXY_SHUTDOWN: Mutex<Option<watch::Sender<bool>>> = Mutex::new(None);
static PROXY_RUNNING: AtomicBool = AtomicBool::new(false);

#[tauri::command]
async fn start_gateway(
    token: String,
    gateway_url: String,
    profile: String,
) -> Result<String, String> {
    let base_url = gateway_url.trim_end_matches('/').to_string();

    if !PROXY_RUNNING.load(Ordering::SeqCst) {
        let config = local_proxy::ProxyConfig {
            listen_port: 8047,
            target_url: base_url.clone(),
            bearer_token: token,
        };

        let shutdown_tx = local_proxy::start_proxy(config).await?;
        let shutdown_rx = shutdown_tx.subscribe();
        tunnel::start_connection_monitor(base_url.clone(), shutdown_rx);

        if let Ok(mut guard) = PROXY_SHUTDOWN.lock() {
            *guard = Some(shutdown_tx);
        }
        PROXY_RUNNING.store(true, Ordering::SeqCst);
    }

    let _ = db::save_client_config(&base_url, &profile);
    Ok(format!("Gateway active on 127.0.0.1:8047 for {}", profile))
}

#[tauri::command]
fn stop_proxy() -> Result<String, String> {
    if let Ok(mut guard) = PROXY_SHUTDOWN.lock() {
        if let Some(tx) = guard.take() {
            let _ = tx.send(true);
        }
    }
    PROXY_RUNNING.store(false, Ordering::SeqCst);
    let _ = db::clear_client_config();
    Ok("Local gateway stopped".to_string())
}

#[tauri::command]
fn get_proxy_status() -> bool {
    PROXY_RUNNING.load(Ordering::SeqCst)
}

#[tauri::command]
fn get_platform_info() -> String {
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    return "mac-intel".to_string();
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    return "mac-arm".to_string();
    #[cfg(target_os = "linux")]
    return "linux".to_string();
    #[cfg(target_os = "windows")]
    return "windows".to_string();
}

#[tauri::command]
async fn request_server(
    method: String,
    url: String,
    headers: std::collections::HashMap<String, String>,
    body: Option<String>,
) -> Result<String, String> {
    let client = reqwest::Client::new();
    let mut req = match method.to_uppercase().as_str() {
        "POST" => client.post(&url),
        _ => client.get(&url),
    };
    for (k, v) in headers {
        req = req.header(k, v);
    }
    if let Some(b) = body {
        req = req.body(b);
    }
    let res = req
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let status = res.status();
    let text = res.text().await.map_err(|e| e.to_string())?;
    if status.is_success() {
        Ok(text)
    } else {
        Err(format!("HTTP {} : {}", status.as_u16(), text))
    }
}

#[tauri::command]
fn save_token(token: String) -> Result<(), String> {
    if let Some(home) = dirs::home_dir() {
        let dir = home.join(".antigravity-client");
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join("saved_token.txt"), token.trim());
    }
    Ok(())
}

#[tauri::command]
fn get_saved_token() -> Result<String, String> {
    if let Some(home) = dirs::home_dir() {
        let path = home.join(".antigravity-client").join("saved_token.txt");
        if let Ok(content) = std::fs::read_to_string(path) {
            return Ok(content.trim().to_string());
        }
    }
    Ok(String::new())
}

#[tauri::command]
fn clear_saved_token() -> Result<(), String> {
    if let Some(home) = dirs::home_dir() {
        let path = home.join(".antigravity-client").join("saved_token.txt");
        if path.exists() {
            let _ = std::fs::remove_file(path);
        }
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            use tauri::menu::{Menu, MenuItem};
            use tauri::tray::TrayIconBuilder;

            if let Some(icon) = app.default_window_icon() {
                let show_i = MenuItem::with_id(app, "show", "Show", true, None::<&str>)?;
                let quit_i = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
                let menu = Menu::with_items(app, &[&show_i, &quit_i])?;

                let _tray = TrayIconBuilder::new()
                    .icon(icon.clone())
                    .menu(&menu)
                    .show_menu_on_left_click(false)
                    .on_menu_event(|app, event| match event.id.as_ref() {
                        "quit" => std::process::exit(0),
                        "show" => {
                            use tauri::Manager;
                            if let Some(window) = app.get_webview_window("main") {
                                let _ = window.show();
                                let _ = window.set_focus();
                            }
                        }
                        _ => {}
                    })
                    .build(app)?;
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            start_gateway,
            stop_proxy,
            get_proxy_status,
            get_platform_info,
            request_server,
            save_token,
            get_saved_token,
            clear_saved_token
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
