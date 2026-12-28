mod browser_menu;
mod reveal;
#[cfg(target_os = "linux")]
mod desktop_entry;
#[cfg(target_os = "linux")]
mod system_wayland;
mod ui_scale;

use std::borrow::Cow;
use std::sync::Mutex;

use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

use formmcp_core::clients::{self, Client, Launcher};
use formmcp_core::settings::{self, Settings, CLIENT_KEYS};
use formmcp_core::window::{self, profiles_of, safety_now, tool_rows};
use formmcp_core::{extensions, hooks, http, log, mcp, secrets, telemetry, verify, Family, Places};
use serde_json::{json, Value};

#[derive(Default)]
struct Http(Mutex<Option<http::Server>>);

fn http_state_of(slot: &Http) -> Value {
    let port = Settings::load().port();
    let running = slot.0.lock().ok().and_then(|s| s.as_ref().map(|server| server.port));
    json!({ "running": running.is_some(), "port": running.unwrap_or(port), "address": http::address(running.unwrap_or(port)) })
}

#[tauri::command]
async fn engine(cmd: String, args: Option<Value>) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || window::call(&cmd, &args.unwrap_or(Value::Null))).await.map_err(|e| e.to_string())?
}

#[tauri::command]
fn set_start(id: String, policy: String) -> Result<String, String> {
    let mut saved = Settings::saved();
    saved.set_start(&id, &policy)?;
    saved.save()?;
    Ok(saved.start.get(&id).cloned().unwrap_or_else(|| "demand".to_string()))
}

#[tauri::command]
fn profile_use(client: String, name: Option<String>) -> Result<Value, String> {
    if !CLIENT_KEYS.contains(&client.as_str()) {
        return Err(format!("there is no agent {client:?}"));
    }
    let mut saved = Settings::saved();
    saved.set_profile_for(&client, name.as_deref())?;
    saved.save()?;
    Ok(profiles_of(&saved))
}

#[tauri::command]
fn profile_save(name: String, from: String) -> Result<Value, String> {
    let name = name.trim().to_string();
    if !settings::profile_name_ok(&name) {
        return Err("a profile name has 1 to 40 letters, digits, spaces, hyphens or underscores".into());
    }
    if !CLIENT_KEYS.contains(&from.as_str()) {
        return Err(format!("there is no agent {from:?}"));
    }
    let mut saved = Settings::saved();
    let profile = saved.profile_from(&from);
    saved.profiles.insert(name, profile);
    saved.save()?;
    Ok(profiles_of(&saved))
}

#[tauri::command]
fn profile_delete(name: String) -> Result<Value, String> {
    let mut saved = Settings::saved();
    saved.delete_profile(&name)?;
    saved.save()?;
    Ok(profiles_of(&saved))
}

#[tauri::command]
fn profile_export(name: String) -> Result<String, String> {
    let saved = Settings::saved();
    let profile = saved.profiles.get(&name).ok_or_else(|| format!("there is no profile {name:?}"))?;
    settings::export_profile(&name, profile, None).map(|p| p.display().to_string())
}

#[tauri::command]
fn profile_import(text: String) -> Result<Value, String> {
    let family = Family::bundled()?;
    let (name, profile, dropped) = settings::read_profile(&text, &|id| family.get(id).map(|a| a.id.clone()))?;
    let mut saved = Settings::saved();
    let replaced = saved.profiles.insert(name.clone(), profile).is_some();
    saved.save()?;
    Ok(json!({ "name": name, "replaced": replaced, "dropped": dropped, "profiles": profiles_of(&saved) }))
}

#[tauri::command]
async fn snapshot(slot: tauri::State<'_, Http>) -> Result<Value, String> {
    let http = http_state_of(&slot);
    let mut found = tauri::async_runtime::spawn_blocking(window::snapshot).await.map_err(|e| e.to_string())??;
    found["http"] = http;
    Ok(found)
}

#[tauri::command]
fn set_for(client: String, id: String, on: bool) -> Result<bool, String> {
    if !CLIENT_KEYS.contains(&client.as_str()) {
        return Err(format!("there is no agent {client:?}"));
    }
    let mut saved = Settings::saved();
    saved.set_app_for(&client, &id, on);
    saved.save()?;
    Ok(!saved.is_off(&client, &id))
}

#[tauri::command]
fn tool_list(id: String) -> Value {
    tool_rows(&id)
}

#[tauri::command]
async fn tool_load(id: String) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut gateway = mcp::Gateway::new(Family::bundled()?, Places::from_env());
        gateway.start_app(&id)?;
        Ok(tool_rows(&id))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn set_tool(id: String, tool: String, on: bool) -> Result<bool, String> {
    let mut saved = Settings::saved();
    saved.set_tool(&id, &tool, on);
    saved.save()?;
    Ok(!saved.tool_hidden(&id, &tool))
}

#[tauri::command]
fn http_switch(on: bool, slot: tauri::State<'_, Http>) -> Result<Value, String> {
    {
        let mut held = slot.0.lock().map_err(|_| "the HTTP server is busy".to_string())?;
        if on && held.is_none() {
            *held = Some(http::start(Settings::load().port())?);
        } else if !on {
            if let Some(server) = held.take() {
                server.stop();
            }
        }
    }
    Ok(http_state_of(&slot))
}

#[tauri::command]
fn http_token() -> Result<String, String> {
    settings::token()
}

#[tauri::command]
fn http_rotate() -> Result<String, String> {
    settings::rotate_token()
}

#[tauri::command]
fn set_expose(id: String, on: bool) -> Result<Vec<String>, String> {
    let mut saved = Settings::saved();
    saved.set_exposed(&id, on);
    saved.save()?;
    Ok(saved.expose)
}

#[tauri::command]
async fn connect(client: String, on: bool) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let which = Client::parse(&client).ok_or_else(|| format!("there is no client {client:?}"))?;
        let launcher = Launcher::current_for(on)?;
        match clients::connect(&[which], &launcher, on).into_iter().next() {
            Some(Ok(state)) => Ok(json!(state)),
            Some(Err((_, e))) => Err(e),
            None => Err("nothing was changed".to_string()),
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

async fn safety_after(change: impl FnOnce() -> Result<(), String> + Send + 'static) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || change().map(|()| safety_now())).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn safety() -> Result<Value, String> {
    safety_after(|| Ok(())).await
}

#[tauri::command]
async fn secret_set(app: String, name: String, value: String) -> Result<Value, String> {
    let family = Family::bundled()?;
    let id = family.get(&app).map(|a| a.id.clone()).ok_or_else(|| format!("there is no Form app {app:?}"))?;
    safety_after(move || secrets::set(&id, name.trim(), &value).map(|_| ())).await
}

#[tauri::command]
async fn secret_remove(app: String, name: String) -> Result<Value, String> {
    safety_after(move || secrets::remove(&app, &name)).await
}

#[tauri::command]
async fn safety_switch(redact: Option<bool>, verify: Option<bool>) -> Result<Value, String> {
    safety_after(move || {
        let mut saved = Settings::saved();
        if let Some(on) = redact {
            saved.redact_off = !on;
        }
        if let Some(on) = verify {
            saved.verify_off = !on;
        }
        saved.save().map(|_| ())
    })
    .await
}

#[tauri::command]
async fn hook_set(which: String, line: String) -> Result<Value, String> {
    safety_after(move || {
        let line = line.trim().to_string();
        let mut saved = Settings::saved();
        let kept = match which.as_str() {
            "before" => &mut saved.hooks.before,
            "after" => &mut saved.hooks.after,
            other => return Err(format!("there is no {other:?} hook; before or after")),
        };
        if *kept != line {
            hooks::startable(&line)?;
        }
        *kept = line;
        saved.save().map(|_| ())
    })
    .await
}

#[tauri::command]
async fn telemetry_set(address: Option<String>) -> Result<Value, String> {
    safety_after(move || {
        let mut saved = Settings::saved();
        saved.telemetry = match address.map(|a| a.trim().trim_end_matches('/').to_string()).filter(|a| !a.is_empty()) {
            Some(a) => match telemetry::endpoint_problem(&a) {
                Some(problem) => return Err(problem),
                None => Some(a),
            },
            None => None,
        };
        saved.save().map(|_| ())
    })
    .await
}

#[tauri::command]
async fn verify_trust(app: String) -> Result<Value, String> {
    safety_after(move || verify::trust(&Places::from_env().portal_root, &app).map(|_| ())).await
}

#[tauri::command]
async fn extensions_list() -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(|| extensions::listing(extensions::PROTOCOL_BASE)).await.map_err(|e| e.to_string())
}

#[tauri::command]
fn extensions_stamp() -> Value {
    extensions::stamp_value()
}

#[tauri::command]
fn extension_requests() -> Vec<Value> {
    extensions::take()
}

#[tauri::command]
fn extension_beat() {
    extensions::beat()
}

#[tauri::command]
fn extension_finish(rid: String, outcome: Value) -> Result<(), String> {
    extensions::finish(&rid, &outcome)
}

#[tauri::command]
fn extension_save(name: String, data: String) -> Result<String, String> {
    extensions::save_download(&name, &data).map(|p| p.display().to_string())
}

#[tauri::command]
fn open_portal() -> Result<(), String> {
    extensions::open_portal()
}

#[tauri::command]
fn settings_mark() -> Result<String, String> {
    extensions::settings_mark()
}

#[tauri::command]
fn settings_restore(text: String) -> Result<(), String> {
    extensions::settings_restore(&text)
}

fn formext_file(request: &tauri::http::Request<Vec<u8>>) -> tauri::http::Response<Cow<'static, [u8]>> {
    let served = extensions::answer(&request.uri().to_string(), true);
    let head = *request.method() == tauri::http::Method::HEAD;
    let readable = head || *request.method() == tauri::http::Method::GET;
    let body = served.file.as_ref().filter(|_| readable).and_then(|p| std::fs::read(p).ok());
    let (status, headers) = match &body {
        Some(_) => (200, served.headers),
        None => (404, extensions::headers_for("text/plain", "")),
    };
    let mut reply = tauri::http::Response::builder().status(status);
    for (k, v) in headers {
        reply = reply.header(k, v);
    }
    let bytes = if status == 200 && !head { body.unwrap_or_default() } else { Vec::new() };
    reply.body(Cow::Owned(bytes)).unwrap_or_else(|_| {
        let mut empty = tauri::http::Response::new(Cow::Borrowed(&[][..]));
        *empty.status_mut() = tauri::http::StatusCode::NOT_FOUND;
        empty
    })
}

const DEMOS: [(&str, &str, &str); 3] = [
    ("window", "demo/index.html", "FormMCP demo: the window and the Lab"),
    ("connect", "demos/connect/index.html", "FormMCP demo: connecting agents"),
    ("safety", "demos/safety/index.html", "FormMCP demo: safety and activity"),
];

const DEMO_RIGHT_CLICK: &str = r#"document.addEventListener("contextmenu", (e) => { if (!e.target.closest?.("textarea, input:not([type=button], [type=checkbox], [type=color], [type=file], [type=image], [type=radio], [type=range], [type=reset], [type=submit])")) e.preventDefault(); });"#;

fn demo_window(app: &tauri::AppHandle, id: &str) -> Result<(), String> {
    let (id, page, title) = DEMOS.iter().copied().find(|(d, _, _)| *d == id).ok_or_else(|| format!("there is no demo {id:?}; the demos are window, connect and safety"))?;
    let label = format!("demo-{id}");
    if let Some(open) = app.get_webview_window(&label) {
        return open.set_focus().map_err(|e| e.to_string());
    }
    WebviewWindowBuilder::new(app, label, WebviewUrl::App(page.into()))
        .title(title)
        .inner_size(1100.0, 820.0)
        .min_inner_size(560.0, 560.0)
        .resizable(true)
        .center()
        .background_color(reveal::BACKGROUND)
        .initialization_script(DEMO_RIGHT_CLICK)
        .build()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn open_demo(app: tauri::AppHandle, id: String) -> Result<(), String> {
    demo_window(&app, &id)
}

#[derive(serde::Deserialize)]
struct MenuEntry {
    #[serde(default)]
    id: String,
    #[serde(default)]
    label: String,
    #[serde(default)]
    accelerator: Option<String>,
    #[serde(default = "yes")]
    enabled: bool,
    #[serde(default)]
    separator: bool,
}

#[derive(serde::Deserialize)]
struct MenuGroup {
    label: String,
    items: Vec<MenuEntry>,
}

fn yes() -> bool {
    true
}

fn native_menu(app: &tauri::AppHandle, groups: &[MenuGroup]) -> tauri::Result<()> {
    use tauri::menu::{AboutMetadata, Menu, MenuItem, PredefinedMenuItem, Submenu};
    let menu = Menu::new(app)?;
    let own = Submenu::new(app, "FormMCP", true)?;
    own.append(&PredefinedMenuItem::about(app, Some("About FormMCP"), Some(AboutMetadata::default()))?)?;
    own.append(&PredefinedMenuItem::separator(app)?)?;
    own.append(&PredefinedMenuItem::services(app, None)?)?;
    own.append(&PredefinedMenuItem::separator(app)?)?;
    own.append(&PredefinedMenuItem::hide(app, None)?)?;
    own.append(&PredefinedMenuItem::hide_others(app, None)?)?;
    own.append(&PredefinedMenuItem::show_all(app, None)?)?;
    own.append(&PredefinedMenuItem::separator(app)?)?;
    own.append(&PredefinedMenuItem::quit(app, None)?)?;
    menu.append(&own)?;
    for group in groups {
        let sub = Submenu::new(app, &group.label, true)?;
        for entry in &group.items {
            if entry.separator {
                sub.append(&PredefinedMenuItem::separator(app)?)?;
                continue;
            }
            match entry.id.as_str() {
                "edit.undo" => sub.append(&PredefinedMenuItem::undo(app, None)?)?,
                "edit.redo" => sub.append(&PredefinedMenuItem::redo(app, None)?)?,
                "edit.cut" => sub.append(&PredefinedMenuItem::cut(app, None)?)?,
                "edit.copy" => sub.append(&PredefinedMenuItem::copy(app, None)?)?,
                "edit.paste" => sub.append(&PredefinedMenuItem::paste(app, None)?)?,
                "edit.select-all" => sub.append(&PredefinedMenuItem::select_all(app, None)?)?,
                "window.minimize" => sub.append(&PredefinedMenuItem::minimize(app, None)?)?,
                "window.close" => sub.append(&PredefinedMenuItem::close_window(app, None)?)?,
                "window.fullscreen" => sub.append(&PredefinedMenuItem::fullscreen(app, None)?)?,
                id => sub.append(&MenuItem::with_id(app, format!("cmd:{id}"), &entry.label, entry.enabled, entry.accelerator.as_deref())?)?,
            }
        }
        menu.append(&sub)?;
    }
    app.set_menu(menu)?;
    Ok(())
}

#[tauri::command]
fn menu_set(app: tauri::AppHandle, groups: Vec<MenuGroup>) -> Result<(), String> {
    if !cfg!(target_os = "macos") {
        return Ok(());
    }
    native_menu(&app, &groups).map_err(|e| e.to_string())
}

#[tauri::command]
async fn titlebar_set(app: tauri::AppHandle, desktop: bool) -> Result<Value, String> {
    if !cfg!(target_os = "linux") {
        return Err("the desktop's titlebar is a Linux setting".into());
    }
    let saved = tauri::async_runtime::spawn_blocking(move || window::call("titlebar_set", &json!({ "desktop": desktop }))).await.map_err(|e| e.to_string())??;
    if let Some(main) = app.get_webview_window("main") {
        main.set_decorations(desktop).map_err(|e| e.to_string())?;
    }
    Ok(saved)
}

fn own_titlebar() -> bool {
    cfg!(windows) || (cfg!(target_os = "linux") && !Settings::saved().desktop_titlebar)
}

#[tauri::command]
async fn notices(app: tauri::AppHandle) -> Result<String, String> {
    formmcp_core::notices::text(app.path().resource_dir().ok().as_deref())
}

#[cfg(target_os = "linux")]
const DESKTOP: desktop_entry::Spec = desktop_entry::Spec {
    id: "ai.nodemode.formmcp",
    name: "FormMCP",
    comment: "One MCP connection from Claude Code, Codex, Cursor, Antigravity and Grok to every FormAI app",
    categories: "Development;Utility;",
};

#[cfg(target_os = "linux")]
#[tauri::command]
fn desktop_entry_status(app: tauri::AppHandle, state: tauri::State<'_, desktop_entry::DesktopEntry>) -> Value {
    json!(desktop_entry::status(&app, &state, &DESKTOP))
}

#[cfg(target_os = "linux")]
#[tauri::command]
fn desktop_entry_set(app: tauri::AppHandle, state: tauri::State<'_, desktop_entry::DesktopEntry>, on: bool) -> Result<Value, String> {
    desktop_entry::set_enabled(&app, &DESKTOP, on)?;
    Ok(json!(desktop_entry::status(&app, &state, &DESKTOP)))
}

#[cfg(not(target_os = "linux"))]
#[tauri::command]
fn desktop_entry_status() -> Value {
    json!({ "outcome": "none", "appimage": false, "enabled": false, "path": "" })
}

#[cfg(not(target_os = "linux"))]
#[tauri::command]
fn desktop_entry_set(on: bool) -> Value {
    let _ = on;
    desktop_entry_status()
}

#[tauri::command]
fn log_tail(from: u64) -> Value {
    let (events, next) = log::tail(from);
    json!({ "events": events, "next": next })
}

pub fn run() {
    if let Some(code) = mcp::run_from(&std::env::args().skip(1).collect::<Vec<String>>()) {
        std::process::exit(code);
    }
    #[cfg(target_os = "linux")]
    system_wayland::use_system_wayland();
    reveal::mark_launch();
    tauri::Builder::default()
        .manage(Http::default())
        .on_page_load(|webview, _| {
            if webview.label() != "splash" {
                ui_scale::apply(webview);
            }
        })
        .register_asynchronous_uri_scheme_protocol("formext", |_ctx, request, responder| {
            std::thread::spawn(move || responder.respond(formext_file(&request)));
        })
        .setup(|app| {
            let handle = app.handle().clone();
            #[cfg(target_os = "linux")]
            {
                app.manage(desktop_entry::DesktopEntry::default());
                desktop_entry::sync(&handle, &DESKTOP);
            }
            reveal::round_splash(&handle);
            let os = if cfg!(target_os = "macos") { "macos" } else if cfg!(windows) { "windows" } else { "linux" };
            let own = own_titlebar();
            let window = WebviewWindowBuilder::new(&handle, "main", WebviewUrl::default())
                .title("FormMCP")
                .inner_size(900.0, 780.0)
                .min_inner_size(560.0, 560.0)
                .resizable(true)
                .decorations(!own)
                .center()
                .visible(reveal::BUILD_VISIBLE)
                .background_color(reveal::BACKGROUND)
                .initialization_script(&format!("window.__FORMMCP_CHROME__={};", json!({ "os": os, "own": own })))
                .initialization_script_for_all_frames(browser_menu::FRAMES)
                .build()?;
            reveal::conceal(&window);
            handle.on_menu_event(|app, event| {
                use tauri::Emitter;
                if let Some(id) = event.id().as_ref().strip_prefix("cmd:") {
                    let _ = app.emit_to("main", "formmcp:command", id);
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![reveal::app_ready, snapshot, set_expose, set_for, tool_list, tool_load, set_tool, http_switch, http_token, http_rotate, connect, log_tail, set_start, profile_use, profile_save, profile_delete, profile_export, profile_import, safety, secret_set, secret_remove, safety_switch, hook_set, telemetry_set, verify_trust, extensions_list, extensions_stamp, extension_requests, extension_beat, extension_finish, extension_save, open_portal, settings_mark, settings_restore, open_demo, notices, ui_scale::ui_scale_get, ui_scale::ui_scale_set, desktop_entry_status, desktop_entry_set, engine, menu_set, titlebar_set])
        .run(tauri::generate_context!())
        .expect("formMCP could not start its window");
}
