//! Linux tray via StatusNotifierItem (ksni). Unlike libappindicator, which only
//! shows a menu, this receives the left click (Activate), so the panel opens
//! on click just like on Windows.

use crate::{AppState, show_window, spawn_refresh, toggle_window};
use ksni::{Handle, TrayMethods, menu::StandardItem};
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

struct UsageTray {
    app: AppHandle,
    icon: Vec<ksni::Icon>,
    tooltip: String,
}

impl ksni::Tray for UsageTray {
    fn id(&self) -> String {
        "dev.walker.aiusage".into()
    }

    fn title(&self) -> String {
        "AI Usage Monitor".into()
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        self.icon.clone()
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        ksni::ToolTip { title: self.tooltip.clone(), ..Default::default() }
    }

    fn activate(&mut self, x: i32, y: i32) {
        let app = self.app.clone();
        *app.state::<AppState>().tray_anchor.lock().unwrap() = Some((x, y));
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || toggle_window(&handle));
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        vec![
            StandardItem {
                label: "Open / Abrir".into(),
                activate: Box::new(|t: &mut Self| {
                    let app = t.app.clone();
                    let _ = t.app.run_on_main_thread(move || show_window(&app));
                }),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "Refresh / Atualizar".into(),
                activate: Box::new(|t: &mut Self| spawn_refresh(&t.app)),
                ..Default::default()
            }
            .into(),
            ksni::MenuItem::Separator,
            StandardItem {
                label: "Quit / Sair".into(),
                activate: Box::new(|t: &mut Self| t.app.exit(0)),
                ..Default::default()
            }
            .into(),
        ]
    }
}

struct TrayHandle(Mutex<Option<Handle<UsageTray>>>);

/// SNI wants ARGB32 in network byte order; Tauri gives RGBA.
fn icon_from_app(app: &AppHandle) -> Vec<ksni::Icon> {
    let Some(img) = app.default_window_icon() else { return Vec::new() };
    let data = img.rgba().chunks_exact(4).flat_map(|p| [p[3], p[0], p[1], p[2]]).collect();
    vec![ksni::Icon { width: img.width() as i32, height: img.height() as i32, data }]
}

pub fn spawn(app: &AppHandle) {
    app.manage(TrayHandle(Mutex::new(None)));
    let tray = UsageTray { app: app.clone(), icon: icon_from_app(app), tooltip: "AI Usage Monitor".into() };
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        match tray.spawn().await {
            Ok(handle) => *app.state::<TrayHandle>().0.lock().unwrap() = Some(handle),
            Err(e) => eprintln!("tray: {e}"),
        }
    });
}

pub fn set_tooltip(app: &AppHandle, text: String) {
    let Some(handle) = app.try_state::<TrayHandle>().and_then(|h| h.0.lock().unwrap().clone()) else { return };
    tauri::async_runtime::spawn(async move {
        handle.update(|t| t.tooltip = text).await;
    });
}
