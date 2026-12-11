mod reveal;
#[cfg(target_os = "linux")]
mod desktop_entry;
#[cfg(target_os = "linux")]
mod system_wayland;
mod ui_scale;

use std::borrow::Cow;
use std::sync::Mutex;

use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

use formmcp_core::clients::{self, Client, Launcher, CLIENTS};
use formmcp_core::settings::{self, Settings, CLIENT_KEYS};
use formmcp_core::{catalog, extensions, hooks, http, log, mcp, secrets, telemetry, toolcache, verify, Family, Places};
use serde_json::{json, Value};

#[derive(Default)]
struct Http(Mutex<Option<http::Server>>);

fn http_state_of(slot: &Http) -> Value {
    let port = Settings::load().port();
    let running = slot.0.lock().ok().and_then(|s| s.as_ref().map(|server| server.port));
    json!({ "running": running.is_some(), "port": running.unwrap_or(port), "address": http::address(running.unwrap_or(port)) })
}

fn snapshot_now() -> Result<Value, String> {
    let family = catalog::load(Family::bundled()?);
    let places = Places::from_env();
    let settings = Settings::load();
    let apps: Vec<Value> = family
        .apps
        .iter()
        .map(|a| {
            let reach = places.reach(a);
            let off_for: Vec<&str> = CLIENT_KEYS.iter().copied().filter(|c| settings.off.get(*c).is_some_and(|l| l.contains(&a.id))).collect();
            let profile_off_for: Vec<&str> = CLIENT_KEYS.iter().copied().filter(|c| settings.profile_hides_app(c, &a.id)).collect();
            let start = settings.start.get(&a.id).cloned().unwrap_or_else(|| "demand".to_string());
            json!({
                "id": a.id, "name": a.name, "kind": a.kind, "summary": a.summary, "mcp": a.mcp,
                "state": a.state, "version": a.version, "installed": reach.installed,
                "reach": reach.route.as_ref().map(|r| r.label()), "exposed": settings.expose.contains(&a.id),
                "off_for": off_for, "profile_off_for": profile_off_for, "start": start, "hidden_tools": settings.hidden_tools.get(&a.id).map(Vec::len).unwrap_or(0)
            })
        })
        .collect();
    let clients: Vec<Value> = CLIENTS.iter().map(|c| json!(clients::state(*c))).collect();
    let formportal = places.portal_program.is_some() || places.portal_root.join("installed.json").is_file();
    Ok(json!({ "source": family.describe_source(), "apps": apps, "clients": clients, "formportal": formportal, "env_expose": std::env::var("FORMMCP_EXPOSE").is_ok(), "profiles": profiles_of(&settings) }))
}

fn profiles_of(settings: &Settings) -> Value {
    let names: Vec<Value> = settings
        .profiles
        .iter()
        .map(|(name, p)| {
            let used_by: Vec<&String> = settings.use_profile.iter().filter(|(_, n)| *n == name).map(|(c, _)| c).collect();
            json!({ "name": name, "apps_off": p.apps_off.len(), "tools_off": p.hidden_tools.values().map(Vec::len).sum::<usize>(), "starts": p.start.len(), "used_by": used_by })
        })
        .collect();
    json!({ "list": names, "in_use": settings.use_profile })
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
    let mut found = tauri::async_runtime::spawn_blocking(snapshot_now).await.map_err(|e| e.to_string())??;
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

fn tool_rows(id: &str) -> Value {
    let saved = Settings::saved();
    match toolcache::known(id) {
        Some(known) => {
            let rows: Vec<Value> = known.tools.iter().map(|t| json!({ "name": t.name, "description": t.description, "read_only": t.read_only, "on": !saved.tool_hidden(id, &t.name) })).collect();
            json!({ "app": id, "loaded": known.loaded, "server": known.server, "tools": rows })
        }
        None => json!({ "app": id, "loaded": null, "tools": [] }),
    }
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

fn safety_now() -> Value {
    let saved = Settings::saved();
    let checked: Vec<Value> = verify::baselines().into_iter().map(|(app, (version, files, at))| json!({ "app": app, "version": version, "files": files, "at": at })).collect();
    json!({ "redact": !saved.redact_off, "verify": !saved.verify_off, "hooks": { "before": saved.hooks.before, "after": saved.hooks.after }, "telemetry": saved.telemetry, "secrets": secrets::list(&saved), "checked": checked })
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
    safety_after(move || secrets::set(&id, name.trim(), &value)).await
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
        hooks::split(&line)?;
        let mut saved = Settings::saved();
        match which.as_str() {
            "before" => saved.hooks.before = line,
            "after" => saved.hooks.after = line,
            other => return Err(format!("there is no {other:?} hook; before or after")),
        }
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
        .build()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn open_demo(app: tauri::AppHandle, id: String) -> Result<(), String> {
    demo_window(&app, &id)
}

const ZOOM_ITEMS: [(&str, &str); 3] = [("in", "Zoom In"), ("out", "Zoom Out"), ("reset", "Actual Size")];

fn demos_menu(app: &tauri::AppHandle) -> tauri::Result<()> {
    use tauri::Emitter;
    use tauri::menu::{Menu, MenuItem, MenuItemKind, PredefinedMenuItem, HELP_SUBMENU_ID};
    let menu = Menu::default(app)?;
    if let Some(MenuItemKind::Submenu(help)) = menu.get(HELP_SUBMENU_ID) {
        if !help.items()?.is_empty() {
            help.append(&PredefinedMenuItem::separator(app)?)?;
        }
        for (id, _, title) in DEMOS {
            help.append(&MenuItem::with_id(app, format!("demo-{id}"), title.replace("FormMCP demo: ", "Demo: "), true, None::<&str>)?)?;
        }
    }
    let view = menu.items()?.into_iter().find_map(|item| match item {
        MenuItemKind::Submenu(sub) if sub.text().is_ok_and(|t| t == "View") => Some(sub),
        _ => None,
    });
    if let Some(view) = view {
        if !view.items()?.is_empty() {
            view.append(&PredefinedMenuItem::separator(app)?)?;
        }
        for (id, title) in ZOOM_ITEMS {
            view.append(&MenuItem::with_id(app, format!("zoom-{id}"), title, true, None::<&str>)?)?;
        }
    }
    app.set_menu(menu)?;
    app.on_menu_event(|app, event| {
        let id = event.id().as_ref();
        if let Some(id) = id.strip_prefix("demo-") {
            let _ = demo_window(app, id);
        } else if let Some(which) = id.strip_prefix("zoom-") {
            let _ = app.emit_to("main", "formmcp:zoom", which);
        }
    });
    Ok(())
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
    if std::env::args().nth(1).as_deref() == Some("mcp") {
        let args: Vec<String> = std::env::args().collect();
        let client = args.iter().position(|a| a == "--client").and_then(|i| args.get(i + 1)).cloned();
        let code = match mcp::serve(client.as_deref()) {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("formmcp: {e}");
                1
            }
        };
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
            let window = WebviewWindowBuilder::new(&handle, "main", WebviewUrl::default())
                .title("FormMCP")
                .inner_size(900.0, 780.0)
                .min_inner_size(560.0, 560.0)
                .resizable(true)
                .center()
                .visible(reveal::BUILD_VISIBLE)
                .background_color(reveal::BACKGROUND)
                .build()?;
            reveal::conceal(&window);
            if cfg!(target_os = "macos") {
                demos_menu(&handle)?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![reveal::app_ready, snapshot, set_expose, set_for, tool_list, tool_load, set_tool, http_switch, http_token, http_rotate, connect, log_tail, set_start, profile_use, profile_save, profile_delete, profile_export, profile_import, safety, secret_set, secret_remove, safety_switch, hook_set, telemetry_set, verify_trust, extensions_list, extensions_stamp, extension_requests, extension_beat, extension_finish, extension_save, open_portal, settings_mark, settings_restore, open_demo, notices, ui_scale::ui_scale_get, ui_scale::ui_scale_set, desktop_entry_status, desktop_entry_set])
        .run(tauri::generate_context!())
        .expect("formMCP could not start its window");
}
