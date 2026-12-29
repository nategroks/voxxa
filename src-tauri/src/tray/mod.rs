use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    App, AppHandle, Emitter, Manager,
};

/// Create the system tray icon and menu.
///
/// Tray items are emergency-grade operator controls: anything the worship
/// operator might need to do mid-service without unminimizing the main window.
/// Blank is the panic button: it bypasses the conductor and hits the active
/// presenter directly. The big button and STOP are plain items: the page decides
/// what each does now. Turn off voxxa ends the session.
pub fn create_tray(app: &App) -> Result<(), Box<dyn std::error::Error>> {
    let listen = MenuItem::with_id(app, "listen", "Let voxxa change slides", true, None::<&str>)?;
    let stop = MenuItem::with_id(app, "stop", "STOP", true, None::<&str>)?;
    let off = MenuItem::with_id(app, "off", "Turn off voxxa", true, None::<&str>)?;
    let blank = MenuItem::with_id(app, "blank", "Blank output", true, None::<&str>)?;
    let stage = MenuItem::with_id(
        app,
        "stage",
        "Show / hide Stage Display",
        true,
        None::<&str>,
    )?;
    // The two separators (`s1`, `s2`): short names keep the item list on one line.
    let s1 = PredefinedMenuItem::separator(app)?;
    let show = MenuItem::with_id(app, "show", "Show voxxa window", true, None::<&str>)?;
    let s2 = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", "Quit voxxa", true, None::<&str>)?;

    let menu = Menu::with_items(
        app,
        &[&listen, &stop, &off, &blank, &stage, &s1, &show, &s2, &quit],
    )?;

    // The icon that tauri.conf.json names is there already. One made here would be a second, without a picture.
    let tray = app.tray_by_id("main").ok_or("no tray icon")?;
    tray.set_menu(Some(menu))?;
    tray.set_tooltip(Some("voxxa"))?;
    tray.on_menu_event(move |app, event| match event.id.as_ref() {
        // STOP leaves the window as it is, so the slides app keeps the keyboard.
        "stop" => _ = app.emit("tray-stop", ()),
        // Turn off voxxa ends the session through the page, without asking.
        "off" => _ = app.emit("tray-turn-off", ()),
        "blank" => {
            tray_blank(app);
        }
        "stage" => {
            tray_toggle_stage(app);
        }
        // The big button shows the window as "Show voxxa window" does, then the page takes the pill's path.
        id @ ("listen" | "show") => {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.unminimize();
                let _ = window.set_focus();
                let _ = (id == "listen").then(|| window.emit("tray-listen", ()));
            }
        }
        "quit" => {
            app.exit(0);
        }
        _ => {}
    });

    Ok(())
}

/// Blank the active presenter. Tray menu callbacks are sync; we hop into the
/// Tauri async runtime to do the actual work.
fn tray_blank(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(e) = crate::commands::blank_output(&app, 2).await {
            log::warn!("[TRAY] blank failed: {e}");
        }
    });
}

fn tray_toggle_stage(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("stage") {
        let _ = crate::commands::show_stage(&win, !win.is_visible().unwrap_or(false));
    }
}
