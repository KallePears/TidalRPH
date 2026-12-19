#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod presence;
mod startup;

use std::sync::Mutex;
use std::thread;
use std::time::Duration;

use presence::Song;
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, State, WindowEvent};

fn show(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

#[tauri::command]
fn song(state: State<Mutex<Option<Song>>>) -> Option<Song> {
    state.lock().unwrap().clone()
}

#[tauri::command]
fn get_startup() -> bool {
    startup::enabled()
}

#[tauri::command]
fn set_startup(on: bool) -> Result<bool, String> {
    startup::set(on).map_err(|e| e.to_string())?;
    Ok(startup::enabled())
}

fn main() {
    let hidden = std::env::args().any(|a| a == "--hidden");
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show(app)))
        .manage(Mutex::new(None::<Song>))
        .invoke_handler(tauri::generate_handler![song, get_startup, set_startup])
        .setup(move |app| {
            let handle = app.handle().clone();
            thread::spawn(move || {
                while presence::run(&handle).is_err() {
                    thread::sleep(Duration::from_secs(10));
                }
            });
            let open = MenuItem::with_id(app, "open", "Open", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &quit])?;
            TrayIconBuilder::with_id("tray")
                .icon(Image::new(include_bytes!("icon.rgba"), 32, 32))
                .tooltip("TidalRPH")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, e| match e.id().as_ref() {
                    "open" => show(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, e| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = e
                    {
                        show(tray.app_handle());
                    }
                })
                .build(app)?;
            if !hidden {
                show(app.handle());
            }
            Ok(())
        })
        .on_window_event(|w, e| {
            if let WindowEvent::CloseRequested { api, .. } = e {
                api.prevent_close();
                let _ = w.hide();
            }
        })
        .run(tauri::generate_context!())
        .expect("failed to start TidalRPH");
}
