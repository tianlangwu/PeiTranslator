#[cfg(target_os = "macos")]
use std::fs;

use crate::config::get;
use crate::config::set;
use crate::StringWrapper;
use crate::APP;
#[cfg(target_os = "macos")]
use dirs::cache_dir;
#[cfg(target_os = "macos")]
use log::error;
use log::{info, warn};
use tauri::Manager;
use tauri::Monitor;
use tauri::Window;
use tauri::WindowBuilder;
#[cfg(any(target_os = "macos", target_os = "windows"))]
use window_shadows::set_shadow;

// Get daemon window instance
fn get_daemon_window() -> Window {
    let app_handle = APP.get().unwrap();
    match app_handle.get_window("daemon") {
        Some(v) => v,
        None => {
            warn!("Daemon window not found, create new daemon window!");
            WindowBuilder::new(
                app_handle,
                "daemon",
                tauri::WindowUrl::App("daemon.html".into()),
            )
            .title("Daemon")
            .additional_browser_args("--disable-web-security")
            .visible(false)
            .build()
            .unwrap()
        }
    }
}

// Scale between the mouse position and the monitor bounds.
// macOS gives the mouse position in logical points, but tauri gives each
// monitor's position and size in physical pixels (logical * that monitor's
// own scale). Windows and Linux give both in physical pixels.
fn mouse_scale(monitor: &Monitor) -> f64 {
    if cfg!(target_os = "macos") {
        monitor.scale_factor()
    } else {
        1.0
    }
}

// Get the mouse position (in physical pixels, like the monitor bounds)
// and the monitor where the mouse is currently located
fn get_mouse_position_and_monitor() -> (tauri::PhysicalPosition<i32>, Monitor) {
    use mouse_position::mouse_position::Mouse;

    let (x, y) = match Mouse::get_mouse_position() {
        Mouse::Position { x, y } => (x as f64, y as f64),
        Mouse::Error => {
            warn!("Mouse position not found, using (0, 0) as default");
            (0.0, 0.0)
        }
    };
    info!("Mouse position: {}, {}", x, y);
    let daemon_window = get_daemon_window();
    let monitors = daemon_window.available_monitors().unwrap();

    let to_physical = |m: &Monitor| {
        let scale = mouse_scale(m);
        tauri::PhysicalPosition::new((x * scale).round() as i32, (y * scale).round() as i32)
    };
    for m in monitors {
        // Compare in the mouse's own units
        let scale = mouse_scale(&m);
        let left = m.position().x as f64 / scale;
        let top = m.position().y as f64 / scale;
        let right = left + m.size().width as f64 / scale;
        let bottom = top + m.size().height as f64 / scale;

        if x >= left && x < right && y >= top && y < bottom {
            info!("Current Monitor: {:?}", m);
            return (to_physical(&m), m);
        }
    }
    warn!("Current Monitor not found, using primary monitor");
    let m = daemon_window.primary_monitor().unwrap().unwrap();
    (to_physical(&m), m)
}

// Creating a window on the mouse monitor
fn build_window(label: &str, title: &str) -> (Window, bool) {
    let (_, current_monitor) = get_mouse_position_and_monitor();
    let position = current_monitor.position();
    // The builder takes a logical position. On macOS logical points are the
    // screen's own coordinates, so convert; elsewhere keep the old behavior.
    #[cfg(target_os = "macos")]
    let position = position.to_logical::<f64>(current_monitor.scale_factor());

    let app_handle = APP.get().unwrap();
    match app_handle.get_window(label) {
        Some(v) => {
            info!("Window existence: {}", label);
            v.set_focus().unwrap();
            (v, true)
        }
        None => {
            info!("Window not existence, Creating new window: {}", label);
            let mut builder = tauri::WindowBuilder::new(
                app_handle,
                label,
                tauri::WindowUrl::App("index.html".into()),
            )
            .position(position.x.into(), position.y.into())
            .additional_browser_args("--disable-web-security")
            .focused(true)
            .title(title)
            .visible(false);

            #[cfg(target_os = "macos")]
            {
                builder = builder
                    .title_bar_style(tauri::TitleBarStyle::Overlay)
                    .hidden_title(true);
            }
            #[cfg(not(target_os = "macos"))]
            {
                builder = builder.transparent(true).decorations(false);
            }
            let window = builder.build().unwrap();

            if label != "screenshot" {
                #[cfg(not(target_os = "linux"))]
                set_shadow(&window, true).unwrap_or_default();
            }
            let _ = window.current_monitor();
            (window, false)
        }
    }
}

pub fn config_window() {
    let (window, _exists) = build_window("config", "Config");
    window
        .set_min_size(Some(tauri::LogicalSize::new(800, 400)))
        .unwrap();
    window.set_size(tauri::LogicalSize::new(800, 600)).unwrap();
    window.center().unwrap();
}

fn translate_window() -> Window {
    // Mouse physical position
    let (mut mouse_position, _) = get_mouse_position_and_monitor();
    let (window, exists) = build_window("translate", "Translate");
    if exists {
        return window;
    }
    window.set_skip_taskbar(true).unwrap();
    // Get Translate Window Size
    let width = match get("translate_window_width") {
        Some(v) => v.as_i64().unwrap(),
        None => {
            set("translate_window_width", 350);
            350
        }
    };
    let height = match get("translate_window_height") {
        Some(v) => v.as_i64().unwrap(),
        None => {
            set("translate_window_height", 420);
            420
        }
    };

    let monitor = window.current_monitor().unwrap().unwrap();
    let dpi = monitor.scale_factor();

    window
        .set_size(tauri::PhysicalSize::new(
            (width as f64) * dpi,
            (height as f64) * dpi,
        ))
        .unwrap();

    let position_type = match get("translate_window_position") {
        Some(v) => v.as_str().unwrap().to_string(),
        None => "mouse".to_string(),
    };

    match position_type.as_str() {
        "mouse" => {
            // Adjust window position
            let monitor_size = monitor.size();
            let monitor_size_width = monitor_size.width as f64;
            let monitor_size_height = monitor_size.height as f64;
            let monitor_position = monitor.position();
            let monitor_position_x = monitor_position.x as f64;
            let monitor_position_y = monitor_position.y as f64;

            if mouse_position.x as f64 + width as f64 * dpi
                > monitor_position_x + monitor_size_width
            {
                mouse_position.x -= (width as f64 * dpi) as i32;
                if (mouse_position.x as f64) < monitor_position_x {
                    mouse_position.x = monitor_position_x as i32;
                }
            }
            if mouse_position.y as f64 + height as f64 * dpi
                > monitor_position_y + monitor_size_height
            {
                mouse_position.y -= (height as f64 * dpi) as i32;
                if (mouse_position.y as f64) < monitor_position_y {
                    mouse_position.y = monitor_position_y as i32;
                }
            }

            window
                .set_position(tauri::PhysicalPosition::new(
                    mouse_position.x,
                    mouse_position.y,
                ))
                .unwrap();
        }
        _ => {
            let position_x = match get("translate_window_position_x") {
                Some(v) => v.as_i64().unwrap(),
                None => 0,
            };
            let position_y = match get("translate_window_position_y") {
                Some(v) => v.as_i64().unwrap(),
                None => 0,
            };
            window
                .set_position(tauri::PhysicalPosition::new(
                    (position_x as f64) * dpi,
                    (position_y as f64) * dpi,
                ))
                .unwrap();
        }
    }

    window
}

pub fn selection_translate() {
    use selection::get_text;
    // Get Selected Text
    let text = get_text();
    if !text.trim().is_empty() {
        let app_handle = APP.get().unwrap();
        // Write into State
        let state: tauri::State<StringWrapper> = app_handle.state();
        state.0.lock().unwrap().replace_range(.., &text);
    }

    let window = translate_window();
    window.emit("new_text", text).unwrap();
}

pub fn input_translate() {
    let app_handle = APP.get().unwrap();
    // Clear State
    let state: tauri::State<StringWrapper> = app_handle.state();
    state
        .0
        .lock()
        .unwrap()
        .replace_range(.., "[INPUT_TRANSLATE]");
    let window = translate_window();
    let position_type = match get("translate_window_position") {
        Some(v) => v.as_str().unwrap().to_string(),
        None => "mouse".to_string(),
    };
    if position_type == "mouse" {
        window.center().unwrap();
    }

    window.emit("new_text", "[INPUT_TRANSLATE]").unwrap();
}

pub fn text_translate(text: String) {
    let app_handle = APP.get().unwrap();
    // Clear State
    let state: tauri::State<StringWrapper> = app_handle.state();
    state.0.lock().unwrap().replace_range(.., &text);
    let window = translate_window();
    window.emit("new_text", text).unwrap();
}

pub fn image_translate() {
    let app_handle = APP.get().unwrap();
    let state: tauri::State<StringWrapper> = app_handle.state();
    state
        .0
        .lock()
        .unwrap()
        .replace_range(.., "[IMAGE_TRANSLATE]");
    let window = translate_window();
    window.emit("new_text", "[IMAGE_TRANSLATE]").unwrap();
}

pub fn recognize_window() {
    let (window, exists) = build_window("recognize", "Recognize");
    if exists {
        window.emit("new_image", "").unwrap();
        return;
    }
    let width = match get("recognize_window_width") {
        Some(v) => v.as_i64().unwrap(),
        None => {
            set("recognize_window_width", 800);
            800
        }
    };
    let height = match get("recognize_window_height") {
        Some(v) => v.as_i64().unwrap(),
        None => {
            set("recognize_window_height", 400);
            400
        }
    };
    let monitor = window.current_monitor().unwrap().unwrap();
    let dpi = monitor.scale_factor();
    window
        .set_size(tauri::PhysicalSize::new(
            (width as f64) * dpi,
            (height as f64) * dpi,
        ))
        .unwrap();
    window.center().unwrap();
    window.emit("new_image", "").unwrap();
}

#[cfg(not(target_os = "macos"))]
fn screenshot_window() -> Window {
    let (window, _exists) = build_window("screenshot", "Screenshot");

    window.set_skip_taskbar(true).unwrap();
    #[cfg(target_os = "macos")]
    {
        let monitor = window.current_monitor().unwrap().unwrap();
        let size = monitor.size();
        window.set_decorations(false).unwrap();
        window.set_size(*size).unwrap();
    }

    #[cfg(not(target_os = "macos"))]
    window.set_fullscreen(true).unwrap();

    window.set_always_on_top(true).unwrap();
    window
}

// Let the user select a screen area with the system screenshot tool.
// Returns false if the user cancels (Esc): then no window should open.
#[cfg(target_os = "macos")]
fn capture_screen_area() -> bool {
    let app_handle = APP.get().unwrap();
    let mut path = cache_dir().expect("Get Cache Dir Failed");
    path.push(&app_handle.config().tauri.bundle.identifier);
    if !path.exists() {
        fs::create_dir_all(&path).expect("Create Cache Dir Failed");
    }
    path.push("pot_screenshot_cut.png");
    // screencapture writes no file when canceled, so remove the last one:
    // otherwise the old screenshot would be recognized again
    let _ = fs::remove_file(&path);

    info!("Screenshot path: {}", path.display());
    match std::process::Command::new("/usr/sbin/screencapture")
        .arg("-i")
        .arg("-r")
        .arg(&path)
        .output()
    {
        Ok(_) => {
            let taken = fs::metadata(&path).map_or(false, |m| m.len() > 0);
            if !taken {
                info!("Screenshot canceled");
            }
            taken
        }
        Err(e) => {
            error!("Failed to run screencapture: {}", e);
            false
        }
    }
}

// Show the screenshot window and call `on_success` once the user has
// selected an area. If the user cancels, the window closes without a
// "success" event. Tauri does not remove a window's listeners when it
// closes, so remove it here: otherwise it would also fire for the next
// screenshot (e.g. a canceled OCR would open its window next time).
#[cfg(not(target_os = "macos"))]
fn capture_screen_area(on_success: fn()) {
    let window = screenshot_window();
    let window_ = window.clone();
    let handler = window.once("success", move |_| on_success());
    window.on_window_event(move |event| {
        if let tauri::WindowEvent::Destroyed = event {
            window_.unlisten(handler);
        }
    });
}

pub fn ocr_recognize() {
    #[cfg(target_os = "macos")]
    if capture_screen_area() {
        recognize_window();
    }
    #[cfg(not(target_os = "macos"))]
    capture_screen_area(recognize_window);
}

pub fn ocr_translate() {
    #[cfg(target_os = "macos")]
    if capture_screen_area() {
        image_translate();
    }
    #[cfg(not(target_os = "macos"))]
    capture_screen_area(image_translate);
}
