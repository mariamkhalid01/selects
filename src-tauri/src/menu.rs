//! The menu bar at the top of the screen and the menu bar item.

use crate::{shortcuts, windows, Lib};
use tauri::menu::{AboutMetadata, Menu, MenuBuilder, MenuItem, MenuItemBuilder, PredefinedMenuItem, SubmenuBuilder};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, Wry};

fn item(app: &AppHandle, id: &str, text: &str, keys: &str) -> tauri::Result<MenuItem<Wry>> {
    let b = MenuItemBuilder::with_id(id, text);
    if keys.is_empty() { b.build(app) } else { b.accelerator(keys).build(app) }
}

/// Global shortcuts are shown in menus as text only; registering them twice would fire twice.
fn capture_items(app: &AppHandle) -> tauri::Result<Vec<MenuItem<Wry>>> {
    [
        ("captureArea", "Capture Area"),
        ("captureWindow", "Capture Window"),
        ("captureScreen", "Capture Screen"),
        ("repeatArea", "Repeat Last Area"),
        ("copyText", "Copy Text from Screen"),
    ]
    .iter()
    .map(|(id, text)| {
        let keys = app.state::<Lib>().settings().shortcuts.get(*id).map(|k| symbols(k)).unwrap_or_default();
        item(app, id, &if keys.is_empty() { text.to_string() } else { format!("{text}   {keys}") }, "")
    })
    .collect()
}

fn symbols(keys: &str) -> String {
    let mut parts: Vec<&str> = keys.split('+').collect();
    let key = parts.pop().unwrap_or("");
    let order = [("Ctrl", "⌃"), ("Alt", "⌥"), ("Shift", "⇧"), ("Cmd", "⌘")];
    order.iter().filter(|(n, _)| parts.contains(n)).map(|(_, s)| *s).collect::<String>() + key
}

fn main_menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let about = AboutMetadata { name: Some("Selects".into()), copyright: Some("Free and open source under the MIT License".into()), ..Default::default() };
    let app_menu = SubmenuBuilder::new(app, "Selects")
        .item(&PredefinedMenuItem::about(app, None, Some(about))?)
        .item(&item(app, "updates", "Check for Updates on GitHub…", "")?)
        .separator()
        .item(&item(app, "settings", "Settings…", "Cmd+,")?)
        .separator().services().separator().hide().hide_others().show_all().separator().quit()
        .build()?;
    let mut file = SubmenuBuilder::new(app, "File");
    for i in capture_items(app)? { file = file.item(&i); }
    let file = file.separator()
        .item(&item(app, "newCollection", "New Collection…", "Cmd+N")?)
        .item(&item(app, "newSmart", "New Smart Collection…", "Alt+Cmd+N")?)
        .item(&item(app, "addFolder", "Add Folder…", "Shift+Cmd+O")?)
        .separator()
        .item(&item(app, "open", "Open in Default App", "Cmd+O")?)
        .item(&item(app, "reveal", "Show in Finder", "Cmd+Shift+R")?)
        .item(&item(app, "pin", "Pin to Screen", "Cmd+P")?)
        .separator()
        .item(&item(app, "trash", "Move to Trash", "Cmd+Backspace")?)
        .separator().close_window()
        .build()?;
    let edit = SubmenuBuilder::new(app, "Edit")
        .item(&item(app, "undo", "Undo", "Cmd+Z")?)
        .separator().cut()
        .item(&item(app, "copy", "Copy", "Cmd+C")?)
        .paste()
        .item(&item(app, "selectAll", "Select All", "Cmd+A")?)
        .separator()
        .item(&item(app, "find", "Find", "Cmd+F")?)
        .item(&item(app, "tag", "Add Tag…", "Cmd+T")?)
        .build()?;
    let view = SubmenuBuilder::new(app, "View")
        .item(&item(app, "grid", "as Grid", "Cmd+1")?)
        .item(&item(app, "list", "as List", "Cmd+2")?)
        .separator()
        .item(&item(app, "sweep", "Sweep Inbox", "Cmd+Shift+S")?)
        .separator()
        .item(&item(app, "sidebar", "Toggle Sidebar", "Alt+Cmd+S")?)
        .item(&item(app, "inspector", "Toggle Inspector", "Alt+Cmd+I")?)
        .separator().fullscreen()
        .build()?;
    let window = SubmenuBuilder::new(app, "Window").minimize().maximize().separator()
        .item(&item(app, "showMain", "Selects", "Cmd+0")?).build()?;
    MenuBuilder::new(app).items(&[&app_menu, &file, &edit, &view, &window]).build()
}

fn tray_menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let mut m = MenuBuilder::new(app);
    for i in capture_items(app)? { m = m.item(&i); }
    let stack = app.state::<Lib>().call("stack", serde_json::Value::Null).unwrap_or_default();
    let n = stack["items"].as_array().map(Vec::len).unwrap_or(0);
    let on = stack["active"].as_bool().unwrap_or(false);
    m = m.separator().item(&item(app, "toggleStack", if on { "Stop Paste Stack" } else { "Start Paste Stack" }, "")?);
    let next = MenuItemBuilder::with_id("pasteNext", if n > 0 { format!("Paste Next ({n})") } else { "Paste Next".into() }).enabled(n > 0).build(app)?;
    m.item(&next).separator()
        .item(&item(app, "showMain", "Open Selects", "")?)
        .item(&item(app, "settings", "Settings…", "")?)
        .separator()
        .item(&item(app, "quit", "Quit Selects", "")?)
        .build()
}

pub fn install(app: &AppHandle) -> tauri::Result<()> {
    app.set_menu(main_menu(app)?)?;
    app.on_menu_event(|app, e| handle(app, e.id().as_ref()));
    TrayIconBuilder::with_id("tray")
        .icon_templated(tauri::include_image!("icons/tray.png"))
        .tooltip("Selects")
        .menu(&tray_menu(app)?)
        .show_menu_on_left_click(true)
        .build(app)?;
    Ok(())
}

pub fn refresh(app: &AppHandle) {
    let app = app.clone();
    let _ = app.clone().run_on_main_thread(move || {
        if let Ok(m) = main_menu(&app) { let _ = app.set_menu(m); }
        if let (Some(t), Ok(m)) = (app.tray_by_id("tray"), tray_menu(&app)) { let _ = t.set_menu(Some(m)); }
    });
}

fn handle(app: &AppHandle, id: &str) {
    match id {
        "captureArea" | "captureWindow" | "captureScreen" | "repeatArea" | "copyText" | "toggleStack" | "pasteNext" => {
            let (app, id) = (app.clone(), id.to_string());
            std::thread::spawn(move || {
                // Let the menu finish closing, so it isn't in the picture.
                std::thread::sleep(std::time::Duration::from_millis(250));
                shortcuts::perform(&app, &id)
            });
        }
        "settings" => { let _ = windows::settings(app); }
        "showMain" => windows::show_main(app),
        "updates" => { let _ = crate::native::open_url(&format!("{}/releases/latest", crate::REPO)); }
        "quit" => app.exit(0),
        // Context menus carry their own handlers and ids; everything else belongs to the
        // window in front.
        other => { let _ = app.emit("menu", other); }
    }
}
