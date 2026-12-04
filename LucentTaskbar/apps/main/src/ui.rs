//! UI modules for Lucent Taskbar
//! Handles rendering of all taskbar widgets and components

use tauri::{Html, Manager, WebviewUrl};

/// Build the taskbar window with all widgets configured
pub fn build_taskbar_window(app: &mut tauri::AppHandle) -> tauri::Window {
    let url = WebviewUrl::local_path(
        "src-tauri/renderer.html",
    );

    app
        .create_webview(
            app.generate_context(),
            "Taskbar",
            url,
            tauri::BuilderExt::with_title("Lucent Taskbar"),
            tauri::BuilderExt::window_properties(tauri::WindowProperties {
                width: 1400,
                height: 85,
                min_inner_size: tauri::Size { width: 1000, height: 64 },
                max_inner_size: tauri::Size { width: 5000, height: 200 },
                resizable: true,
                decorations: true, // Show system tray buttons (X button)
                ..Default::default()
            }),
        )
        .expect("Failed to create window")
}

/// Get the current month as a number (1-12)
pub fn get_current_month() -> u32 {
    use chrono::Local;
    let now = Local::now();
    now.month().try_into().unwrap_or(0)
}

/// Main entry point for the taskbar application
pub fn main(app: &mut tauri::AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    // Build the taskbar window
    let _window = build_taskbar_window(app)?;

    Ok(())
}

/// Execute shell command and return output
fn execute_command(bin: &str, args: &[String]) -> std::result::Result<String, Box<dyn std::error::Error>> {
    let output = std::process::Command::new(bin)
        .args(args)
        .output()?;

    String::from_utf8_lossy(&output.stdout).to_string()
}
