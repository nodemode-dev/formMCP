use std::collections::{HashMap, HashSet};
use std::io::{self, BufRead, Write};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use crate::catalog;
use crate::child::{call_timeout, AppServer, STOP_CHECK};
use crate::family::{App, Family};
use crate::reach::{Places, Route};
use crate::settings::{client_key, client_label, Settings};
use crate::suggest::suggest;
use crate::watch::{Calls, Tell, Watch, CANCELLED};
use crate::{extensions, hooks, log, redact, secrets, telemetry, toolcache, verify};
use crate::CORE_VERSION;

const EXPOSED_SEPARATOR: &str = "__";

pub struct Gateway {
    pub family: Family,
    pub places: Places,
    pub settings: Settings,
    pub client: String,
    pub transport: &'static str,
    forced_client: bool,
    pool: Arc<Mutex<Pool>>,
    catalog_read: bool,
    list_changed: bool,
    settings_problem: Option<String>,
    watch: Watch,
    send: Option<Tell>,
}

type Shared = Arc<Mutex<AppServer>>;
type Started = Result<(String, AppServer), (String, bool)>;

#[derive(Default)]
struct Pool {
    running: HashMap<String, (String, Shared)>,
    pending: HashMap<String, Receiver<Started>>,
    failed: HashMap<String, (Instant, String)>,
    last_used: HashMap<String, Instant>,
    starting: HashMap<String, Arc<Mutex<()>>>,
    users: HashMap<String, HashSet<String>>,
}

impl Pool {
    fn collect(&mut self) {
        let ids: Vec<String> = self.pending.keys().cloned().collect();
        for id in ids {
            let done = match self.pending.get(&id).map(Receiver::try_recv) {
                Some(Ok(done)) => Some(done),
                Some(Err(mpsc::TryRecvError::Disconnected)) => None,
                _ => continue,
            };
            self.pending.remove(&id);
            match done {
                Some(Ok((via, server))) => {
                    self.last_used.insert(id.clone(), Instant::now());
                    self.running.insert(id, (via, Arc::new(Mutex::new(server))));
                }
                Some(Err((error, true))) => {
                    self.failed.insert(id, (Instant::now(), error));
                }
                _ => {}
            }
        }
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        self.collect();
        // Side by side: an agent waits about two seconds in all for formMCP to end, however many apps are open.
        thread::scope(|scope| {
            for (_, server) in self.running.drain() {
                scope.spawn(move || drop(server));
            }
        });
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Gateway {
    pub fn new(family: Family, places: Places) -> Gateway {
        let (settings, settings_problem) = match Settings::try_load() {
            Ok(settings) => (settings, None),
            Err(problem) => {
                log::record("settings", json!({ "error": problem }));
                (Settings::load(), Some(problem))
            }
        };
        Gateway { family, places, settings, client: "other".into(), transport: "stdio", forced_client: false, pool: Arc::default(), catalog_read: false, list_changed: false, settings_problem, watch: Watch::default(), send: None }
    }

    pub fn session(&self) -> Gateway {
        Gateway { family: self.family.clone(), places: self.places.clone(), settings: self.settings.clone(), client: self.client.clone(), transport: self.transport, forced_client: self.forced_client, pool: Arc::clone(&self.pool), catalog_read: self.catalog_read, list_changed: false, settings_problem: self.settings_problem.clone(), watch: Watch::default(), send: self.send.clone() }
    }

    pub fn absorb(&mut self, used: Gateway) {
        if used.catalog_read && !self.catalog_read {
            self.catalog_read = true;
            self.family = used.family;
        }
        self.settings = used.settings;
        self.settings_problem = used.settings_problem;
    }

    pub fn force_client(&mut self, name: &str) {
        self.client = client_key(name).to_string();
        self.forced_client = true;
    }

    pub fn set_session_client(&mut self, asked: Option<&str>) {
        self.forced_client = asked.is_some();
        self.client = asked.map(client_key).unwrap_or("other").to_string();
    }

    pub fn reload_settings(&mut self) {
        let fresh = match Settings::try_load() {
            Ok(fresh) => fresh,
            Err(problem) => {
                if self.settings_problem.as_ref() != Some(&problem) {
                    log::record("settings", json!({ "error": problem }));
                }
                self.settings_problem = Some(problem);
                return;
            }
        };
        self.settings_problem = None;
        self.settings = fresh;
    }

    pub fn start_app(&mut self, id: &str) -> Result<usize, String> {
        self.ensure_catalog();
        let app = self.family.get(id).cloned().ok_or_else(|| format!("there is no Form app {id:?}"))?;
        let (_, server) = self.server(&app)?;
        let count = lock(&server).tools.len();
        Ok(count)
    }

    pub fn is_off(&self, id: &str) -> bool {
        self.settings.is_off(&self.client, id)
    }

    pub fn ensure_catalog(&mut self) {
        if !self.catalog_read {
            self.catalog_read = true;
            self.family = catalog::load(self.family.clone());
        }
    }

    pub fn take_list_changed(&mut self) -> bool {
        std::mem::replace(&mut self.list_changed, false)
    }

    fn exposed_tools(&mut self) -> Vec<Value> {
        self.ensure_catalog();
        let watch = self.watch.clone();
        let mut out = Vec::new();
        for id in self.settings.expose.clone() {
            let Some(app) = self.family.get(&id).cloned() else { continue };
            if self.is_off(&app.id) {
                continue;
            }
            let started = self.server(&app).map(|(_, s)| {
                let mut s = lock(&s);
                if s.tools_changed {
                    let _ = s.load_tools(&watch);
                }
                s.tools.clone()
            });
            match started {
                Ok(tools) => {
                    for tool in tools {
                        let Some(name) = tool.get("name").and_then(Value::as_str) else { continue };
                        if self.settings.hides_tool(&self.client, &app.id, name) {
                            continue;
                        }
                        let mut renamed = tool.clone();
                        renamed["name"] = Value::String(format!("{}{EXPOSED_SEPARATOR}{name}", app.id));
                        let said = tool.get("description").and_then(Value::as_str).unwrap_or_default();
                        renamed["description"] = Value::String(format!("[{}] {said}", app.name));
                        out.push(renamed);
                    }
                }
                Err(e) => eprintln!("formmcp: {} is set to always show its tools, but it could not be started: {e}", app.name),
            }
        }
        out
    }

    fn app(&self, args: &Value) -> Result<App, String> {
        let name = args.get("app").and_then(Value::as_str).unwrap_or_default();
        if name.trim().is_empty() {
            return Err("app is required: an id from family_apps, for example formvis".into());
        }
        let app = self.family.get(name).cloned().ok_or_else(|| format!("there is no Form app {name:?}; family_apps lists them"))?;
        if self.is_off(&app.id) {
            if let Some((profile, _)) = self.settings.profile_of(&self.client).filter(|_| self.settings.profile_hides_app(&self.client, &app.id)) {
                return Err(format!("{} is turned off for {} by the profile {profile:?} in formMCP; the person can change that in formMCP's window", app.name, client_label(&self.client)));
            }
            return Err(format!("{} is turned off for {} in formMCP; the person can turn it on in formMCP's window", app.name, client_label(&self.client)));
        }
        Ok(app)
    }

    fn server(&mut self, app: &App) -> Result<(String, Shared), String> {
        if let Some(problem) = &self.settings_problem {
            return Err(format!("formMCP does not use {} while its settings cannot be read: {problem}", app.name));
        }
        // Always the app's gate before the pool lock, never the other way round.
        let gate = Arc::clone(lock(&self.pool).starting.entry(app.id.clone()).or_default());
        let _starting = lock(&gate);
        let early = {
            let mut pool = lock(&self.pool);
            let stale = pool.running.get(&app.id).is_some_and(|(_, s)| s.try_lock().is_ok_and(|mut s| !s.alive()));
            if stale {
                pool.running.remove(&app.id);
                pool.users.remove(&app.id);
            }
            if let Some(found) = pool.running.get(&app.id).cloned() {
                pool.last_used.insert(app.id.clone(), Instant::now());
                pool.users.entry(app.id.clone()).or_default().insert(self.client.clone());
                return Ok(found);
            }
            if let Some((at, error)) = pool.failed.get(&app.id) {
                let left = START_RETRY.saturating_sub(at.elapsed());
                if !left.is_zero() {
                    return Err(format!("{error} (formMCP will try to start {} again in {} s)", app.name, left.as_secs_f64().ceil() as u64));
                }
            }
            pool.pending.remove(&app.id)
        };
        let coming = match early {
            Some(coming) => coming,
            None => {
                self.places.refresh();
                self.start_aside(app)
            }
        };
        let started = loop {
            match coming.recv_timeout(STOP_CHECK) {
                Ok(result) => break result,
                Err(RecvTimeoutError::Timeout) if !self.watch.stopped() => {}
                Err(RecvTimeoutError::Timeout) => {
                    let mut pool = lock(&self.pool);
                    pool.users.entry(app.id.clone()).or_default().insert(self.client.clone());
                    pool.pending.insert(app.id.clone(), coming);
                    return Err(CANCELLED.into());
                }
                Err(RecvTimeoutError::Disconnected) => break Err((format!("{} did not start", app.name), false)),
            }
        };
        let mut pool = lock(&self.pool);
        match started {
            Ok((via, server)) => {
                pool.failed.remove(&app.id);
                let found = pool.running.entry(app.id.clone()).or_insert_with(|| (via, Arc::new(Mutex::new(server)))).clone();
                pool.last_used.insert(app.id.clone(), Instant::now());
                pool.users.entry(app.id.clone()).or_default().insert(self.client.clone());
                Ok(found)
            }
            Err((error, launched)) => {
                if launched {
                    pool.failed.insert(app.id.clone(), (Instant::now(), error.clone()));
                }
                Err(error)
            }
        }
    }

    fn start_aside(&self, app: &App) -> Receiver<Started> {
        let (send, receive) = mpsc::channel();
        let (app, places, settings) = (app.clone(), self.places.clone(), self.settings.clone());
        let policy = self.settings.start_of(&self.client, &app.id).to_string();
        thread::spawn(move || {
            let _ = send.send(start_app_server(&app, &places, &policy, &settings));
        });
        receive
    }

    fn running_labels(&self) -> HashMap<String, String> {
        let mut pool = lock(&self.pool);
        pool.collect();
        pool.running.iter().map(|(k, (v, _))| (k.clone(), v.clone())).collect()
    }

    pub fn start_early(&mut self) {
        let wanted = |m: &std::collections::BTreeMap<String, String>| m.values().any(|p| p == "session");
        if self.settings_problem.is_some() || !wanted(&self.settings.start) && !self.settings.profile_of(&self.client).is_some_and(|(_, p)| wanted(&p.start)) {
            return;
        }
        self.ensure_catalog();
        self.places.refresh();
        for app in self.family.apps.clone() {
            if !app.mcp || self.is_off(&app.id) {
                continue;
            }
            if self.settings.start_of(&self.client, &app.id) != "session" || self.places.reach(&app).route.is_none() {
                continue;
            }
            let (send, receive) = mpsc::channel();
            let places = self.places.clone();
            let settings = self.settings.clone();
            {
                // Looked up and entered under one lock, or two agents connecting together start the app twice.
                let mut pool = lock(&self.pool);
                pool.users.entry(app.id.clone()).or_default().insert(self.client.clone());
                if pool.running.contains_key(&app.id) || pool.pending.contains_key(&app.id) || pool.starting.get(&app.id).is_some_and(|g| g.try_lock().is_err()) {
                    continue;
                }
                pool.pending.insert(app.id.clone(), receive);
            }
            thread::spawn(move || {
                let _ = send.send(start_app_server(&app, &places, "session", &settings));
            });
        }
    }

    pub fn sweep_idle(&mut self) {
        let limit = idle_limit();
        let stale: Vec<(String, Arc<Mutex<()>>)> = {
            let mut pool = lock(&self.pool);
            pool.collect();
            let ids: Vec<String> = pool.running.keys().filter(|id| self.idle(&pool, id, limit)).cloned().collect();
            ids.into_iter().map(|id| (id.clone(), Arc::clone(pool.starting.entry(id).or_default()))).collect()
        };
        for (id, gate) in stale {
            // Held until the app has stopped, or a call arriving now starts a second one beside it.
            let Ok(_starting) = gate.try_lock() else { continue };
            let stopped = {
                let mut pool = lock(&self.pool);
                if !self.idle(&pool, &id, limit) {
                    continue;
                }
                pool.last_used.remove(&id);
                pool.users.remove(&id);
                pool.running.remove(&id)
            };
            log::record("app-stop", json!({ "app": id, "reason": "idle", "minutes": limit.as_secs() / 60 }));
            self.list_changed |= self.settings.expose.iter().any(|e| e == &id);
            // Stopping an app can take seconds: never while the pool lock is held.
            drop(stopped);
        }
    }

    fn idle(&self, pool: &Pool, id: &str, limit: Duration) -> bool {
        pool.users.get(id).is_none_or(|users| users.iter().all(|client| self.settings.start_of(client, id) == "demand"))
            && pool.last_used.get(id).is_some_and(|t| t.elapsed() >= limit)
            && pool.running.get(id).is_some_and(|(_, s)| s.try_lock().is_ok())
    }

    pub fn running_apps(&self) -> Vec<String> {
        let mut pool = lock(&self.pool);
        pool.collect();
        let mut ids: Vec<String> = pool.running.keys().cloned().collect();
        ids.sort();
        ids
    }
}

pub fn idle_limit() -> Duration {
    let minutes = std::env::var("FORMMCP_IDLE_MINUTES").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(10);
    Duration::from_secs(minutes.saturating_mul(60))
}

const START_RETRY: Duration = Duration::from_secs(60);

fn start_app_server(app: &App, places: &Places, policy: &str, settings: &Settings) -> Result<(String, AppServer), (String, bool)> {
    if !app.mcp {
        return Err((format!("{} has no MCP server yet, so there are no tools to reach", app.name), false));
    }
    if app.id == crate::family::SELF_ID {
        return Err((format!("{} is this server: its tools are already in this connection", app.name), false));
    }
    let reach = places.reach(app);
    let Some(route) = reach.route else {
        let how = if reach.installed {
            "it is installed, but no FormPortal program was found to start it (set FORMPORTAL_BIN)"
        } else {
            "it is not installed: FormPortal installs it, or set FORMMCP_DEV_ROOTS to a folder holding its checkout"
        };
        return Err((format!("{} cannot be reached: {how}", app.name), false));
    };
    let (program, args, dir) = route.command().map_err(|e| (format!("{} was not started: {e}", app.name), false))?;
    let started = Instant::now();
    let wall = std::time::SystemTime::now();
    let span = |ok: bool, error: Option<&str>| {
        telemetry::export(settings.telemetry.as_deref(), telemetry::Span { name: format!("app start {}", app.id), start: wall, ms: started.elapsed().as_millis() as u64, ok, error, attributes: vec![("formmcp.app", app.id.clone()), ("formmcp.via", route.label().to_string()), ("formmcp.policy", policy.to_string())] });
    };
    let failed = |stage: &str, e: String| {
        let short: String = e.lines().next().unwrap_or_default().chars().take(300).collect();
        log::record("app-start", json!({ "app": app.id, "via": route.label(), "ok": false, "error": short, "stage": stage, "ms": started.elapsed().as_millis() as u64, "policy": policy }));
        span(false, Some(stage));
        e
    };
    let checked = match (&route, settings.verify_off) {
        (Route::Formportal { .. }, false) => Some(verify::check(&places.portal_root, &app.id).map_err(|e| (failed("verify", format!("{} was not started: {e}", app.name)), false))?),
        _ => None,
    };
    let env = secrets::env_for(settings, &app.id).map_err(|e| (failed("secrets", format!("{} was not started: {e}", app.name)), false))?;
    let server = AppServer::start(&program, &args, dir.as_ref(), &env).map_err(|e| {
        let said = matches!(route, Route::Formportal { .. }).then(|| crate::child::portal_reason(&e)).flatten();
        let text = match said {
            Some(why) => format!("{} did not start. FormPortal says: {why}", app.name),
            None => format!("{} did not start through {}: {e}", app.name, route.label()),
        };
        (failed("start", text), true)
    })?;
    log::record("app-start", json!({ "app": app.id, "via": route.label(), "ok": true, "tools": server.tools.len(), "ms": started.elapsed().as_millis() as u64, "policy": policy, "verified": checked.as_ref().map(|c| c.outcome), "files": checked.as_ref().map(|c| c.files), "verify_ms": checked.as_ref().map(|c| c.ms), "secrets": env.len() }));
    span(true, None);
    toolcache::remember(&app.id, &server.server, &server.tools);
    Ok((route.label().to_string(), server))
}

const PROTOCOL: &str = "2025-06-18";
const SUPPORTED: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

pub fn supported(version: &str) -> bool {
    SUPPORTED.contains(&version.trim())
}

const INSTRUCTIONS: &str = "formMCP is the one connection to the Form family of desktop apps (image, video, audio, layout, vector, notes and more, by nodemode.ai). Call suggest_app with the person's task to get the app that fits and the next step, or family_apps for the whole list (whether each app has an MCP server and whether this computer can reach it). For a reachable app, app_tools starts it and lists its own tools, and call_app runs one of them; load one app at a time, only when the task needs it. An app's own resources and prompts, when it offers them, come through app_resources and read_app_resource, app_prompts and get_app_prompt. The person may have turned some apps or tools off for this agent in formMCP's window: they are left out of the lists and refused with the reason. formMCP never installs anything: when an app is missing, tell the person which one fits and that FormPortal installs and updates the Form apps. formMCP does not handle skills: the Form apps' released skills are viewed and downloaded in formskills.";

fn tools() -> Value {
    json!([
        { "name": "family_apps", "title": "The Form family",
          "description": "Every Form app: id, name, what kind of work it does, one line on what it is for, whether it has an MCP server agents can use, its release state (live, public or prelaunch), whether FormPortal installed it on this computer, and reach: how formMCP can start its server here (dev for a local checkout, formportal for an install, null when it cannot). Use it to pick the app that fits a task. Short on purpose: no app's tools are listed here.",
          "inputSchema": { "type": "object", "properties": {
              "mcp_only": { "type": "boolean", "description": "Only the apps that have an MCP server." } } },
          "annotations": { "readOnlyHint": true, "openWorldHint": false } },
        { "name": "suggest_app", "title": "Which Form app fits a task",
          "description": "Given the person's task in their own words, returns up to five Form apps that fit, best first, each with whether it has an MCP server, whether it is installed and reachable here, and the next step: call app_tools, install it with FormPortal, install FormPortal first, or why an agent cannot drive it yet. It never installs anything.",
          "inputSchema": { "type": "object", "properties": {
              "task": { "type": "string", "description": "What the person wants done, for example 'cut the silences out of this interview video'." },
              "limit": { "type": "integer", "minimum": 1, "maximum": 5, "description": "How many apps at most (3 when left out)." } }, "required": ["task"] },
          "annotations": { "readOnlyHint": true, "openWorldHint": false } },
        { "name": "app_tools", "title": "One app's tools",
          "description": "Starts one Form app's own MCP server (or reuses it once started) and returns its tools with their input schemas, its name and version, and its instructions. Call it for the one app the task needs, after family_apps shows it is reachable. Fails with the reason when the app has no MCP server or cannot be reached.",
          "inputSchema": { "type": "object", "properties": {
              "app": { "type": "string", "description": "An id from family_apps, for example formvis." },
              "refresh": { "type": "boolean", "description": "Ask the app for its tools again." } }, "required": ["app"] },
          "annotations": { "readOnlyHint": true, "openWorldHint": false } },
        { "name": "call_app", "title": "Run one of an app's tools",
          "description": "Runs a tool from app_tools in that Form app and returns the app's own result unchanged. What it changes is what the app's tool changes: read that tool's description and annotations first, and confirm with the person before anything that changes their files.",
          "inputSchema": { "type": "object", "properties": {
              "app": { "type": "string", "description": "An id from family_apps." },
              "tool": { "type": "string", "description": "A tool name from app_tools." },
              "arguments": { "type": "object", "description": "The tool's arguments, as its input schema in app_tools describes." } }, "required": ["app", "tool"] },
          "annotations": { "readOnlyHint": false, "destructiveHint": true, "openWorldHint": true } },
        { "name": "app_resources", "title": "One app's resources",
          "description": "Starts one Form app's MCP server (or reuses it) and lists the resources it offers (documents, project state, references, each with a uri) and its resource templates. Empty, with a note, when the app offers none.",
          "inputSchema": { "type": "object", "properties": {
              "app": { "type": "string", "description": "An id from family_apps." } }, "required": ["app"] },
          "annotations": { "readOnlyHint": true, "openWorldHint": false } },
        { "name": "read_app_resource", "title": "Read one app resource",
          "description": "Reads one resource by the uri app_resources gave (or one filled in from its templates) and returns its contents as the app sent them.",
          "inputSchema": { "type": "object", "properties": {
              "app": { "type": "string", "description": "An id from family_apps." },
              "uri": { "type": "string", "description": "The resource's uri." } }, "required": ["app", "uri"] },
          "annotations": { "readOnlyHint": true, "openWorldHint": false } },
        { "name": "app_prompts", "title": "One app's prompts",
          "description": "Lists the prompt templates one Form app offers, with their arguments. Empty, with a note, when the app offers none.",
          "inputSchema": { "type": "object", "properties": {
              "app": { "type": "string", "description": "An id from family_apps." } }, "required": ["app"] },
          "annotations": { "readOnlyHint": true, "openWorldHint": false } },
        { "name": "get_app_prompt", "title": "Fill one app prompt",
          "description": "Fills one prompt from app_prompts with its arguments and returns the app's messages, ready to follow.",
          "inputSchema": { "type": "object", "properties": {
              "app": { "type": "string", "description": "An id from family_apps." },
              "name": { "type": "string", "description": "A prompt name from app_prompts." },
              "arguments": { "type": "object", "description": "The prompt's arguments as strings.", "additionalProperties": { "type": "string" } } }, "required": ["app", "name"] },
          "annotations": { "readOnlyHint": true, "openWorldHint": false } },
        { "name": "extensions_list", "title": "formMCP's extensions",
          "description": "The extensions installed in formMCP itself (by FormPortal, or run from a folder by form.ext): id, name, version, source (catalogue, sideload, development), state (ready or refused, with the reason), the permissions each asks for, and the commands each adds. These extend formMCP's window, not the other Form apps.",
          "inputSchema": { "type": "object", "properties": {} },
          "annotations": { "readOnlyHint": true, "openWorldHint": false } },
        { "name": "extension_command", "title": "Run an extension's command",
          "description": "Runs one command an extension adds to formMCP, in formMCP's window, which must be open. The first time an extension version runs, the window asks the person to allow what it asks for; a refusal fails the call. What it changes is what the extension's command does to formMCP's settings: say so and get the person's go-ahead first.",
          "inputSchema": { "type": "object", "properties": {
              "id": { "type": "string", "description": "An extension id from extensions_list." },
              "command": { "type": "string", "description": "A command id from that extension's commands." },
              "args": { "type": "object", "description": "Arguments for the command, when it takes any." } }, "required": ["id", "command"] },
          "annotations": { "readOnlyHint": false, "destructiveHint": false, "openWorldHint": false } },
        { "name": "demo_open", "title": "Open a formMCP demo",
          "description": "Opens one of formMCP's built-in demos in its own window, beside formMCP's window, which must be open: window (every Form app, the per-agent switches and the Lab), connect (the config written for Claude Code, Codex and Cursor, HTTP and what each agent sees) or safety (a recorded session replayed against the Safety settings, hooks, tracing and the file check). A demo is a sandboxed copy in a prepared state; it never changes formMCP's settings, the agents' files, the keychain or any app.",
          "inputSchema": { "type": "object", "properties": {
              "id": { "type": "string", "enum": ["window", "connect", "safety"], "description": "Which demo to open." } }, "required": ["id"] },
          "annotations": { "readOnlyHint": true, "openWorldHint": false } }
    ])
}

fn suggest_app(gateway: &mut Gateway, args: &Value) -> Result<Value, String> {
    let task = args.get("task").and_then(Value::as_str).unwrap_or_default().trim().to_string();
    if task.is_empty() {
        return Err("task is required: what the person wants done, in their words".into());
    }
    let limit = args.get("limit").and_then(Value::as_u64).filter(|n| *n > 0).unwrap_or(3).min(5) as usize;
    gateway.places.refresh();
    let running = gateway.running_labels();
    let label = |id: &str| running.get(id).cloned();
    let mut on = gateway.family.clone();
    on.apps.retain(|a| !gateway.is_off(&a.id));
    let picks = suggest(&on, &gateway.places, &label, &task, limit);
    let note = if !picks.is_empty() {
        "Best first. formMCP never installs: FormPortal installs and updates the Form apps."
    } else if !suggest(&gateway.family, &gateway.places, &label, &task, 1).is_empty() {
        "Every app that fits the task is turned off for this agent in formMCP; the person can turn one on in formMCP's window."
    } else {
        "No app matched the words of the task; call family_apps and choose by kind and summary."
    };
    Ok(json!({ "task": task, "apps": picks, "note": note }))
}

fn family_apps(gateway: &mut Gateway, args: &Value) -> Value {
    let mcp_only = args.get("mcp_only").and_then(Value::as_bool).unwrap_or(false);
    gateway.places.refresh();
    let running = gateway.running_labels();
    let Gateway { family, places, settings, client, .. } = gateway;
    let off = family.apps.iter().filter(|a| settings.is_off(client, &a.id)).count();
    let apps: Vec<Value> = family
        .apps
        .iter()
        .filter(|a| !mcp_only || a.mcp)
        .filter(|a| !settings.is_off(client, &a.id))
        .map(|a| {
            let reach = places.reach(a);
            let via = running.get(&a.id).cloned().or_else(|| reach.route.as_ref().map(|r| r.label().to_string()));
            let mut row = json!({ "id": a.id, "name": a.name, "kind": a.kind, "summary": a.summary, "mcp": a.mcp, "state": a.state, "installed": reach.installed, "reach": via });
            if let Some(android) = a.suite.on_android() {
                row["android"] = json!(android);
            }
            row
        })
        .collect();
    json!({
        "count": apps.len(),
        "apps": apps,
        "source": family.describe_source(),
        "turned_off": off,
        "install": "formMCP never installs. FormPortal (id formai) installs, updates and removes the Form apps."
    })
}

fn app_tools(gateway: &mut Gateway, args: &Value) -> Result<Value, String> {
    let app = gateway.app(args)?;
    let refresh = args.get("refresh").and_then(Value::as_bool).unwrap_or(false);
    let (settings, client) = (gateway.settings.clone(), gateway.client.clone());
    let (via, server) = gateway.server(&app)?;
    let mut server = lock(&server);
    if refresh || server.tools_changed {
        server.load_tools(&gateway.watch)?;
        toolcache::remember(&app.id, &server.server, &server.tools);
    }
    let named = |t: &Value| t.get("name").and_then(Value::as_str).unwrap_or_default().to_string();
    let shown: Vec<Value> = server.tools.iter().filter(|t| !settings.hides_tool(&client, &app.id, &named(t))).cloned().collect();
    let hidden: Vec<String> = server.tools.iter().map(named).filter(|n| settings.hides_tool(&client, &app.id, n)).collect();
    let answer = json!({
        "app": app.id,
        "via": via,
        "server": server.server,
        "instructions": server.instructions,
        "count": shown.len(),
        "tools": shown,
        "hidden": hidden,
        "offers": { "resources": server.offers("resources"), "prompts": server.offers("prompts") }
    });
    Ok(marked(answer, server.tools_cut, &app))
}

fn marked(mut answer: Value, cut: bool, app: &App) -> Value {
    if cut {
        answer["truncated"] = json!(true);
        answer["note"] = json!(format!("this list is not complete: {} kept sending more pages, or the same page again, so formMCP stopped asking", app.name));
    }
    answer
}

fn app_resources(gateway: &mut Gateway, args: &Value) -> Result<Value, String> {
    let app = gateway.app(args)?;
    let (via, server) = gateway.server(&app)?;
    let mut server = lock(&server);
    if !server.offers("resources") {
        return Ok(json!({ "app": app.id, "via": via, "count": 0, "resources": [], "templates": [], "note": format!("{} offers no resources", app.name) }));
    }
    let (resources, cut) = server.list_all("resources/list", "resources", &gateway.watch)?;
    let (templates, templates_cut) = server.list_all("resources/templates/list", "resourceTemplates", &gateway.watch).unwrap_or_default();
    Ok(marked(json!({ "app": app.id, "via": via, "count": resources.len(), "resources": resources, "templates": templates }), cut || templates_cut, &app))
}

fn read_app_resource(gateway: &mut Gateway, args: &Value) -> Result<Value, String> {
    let app = gateway.app(args)?;
    let uri = args.get("uri").and_then(Value::as_str).unwrap_or_default().to_string();
    if uri.trim().is_empty() {
        return Err("uri is required: one from app_resources".into());
    }
    let name = app.name.clone();
    let read = hooked(gateway, &app, "read_app_resource", ("uri", &uri), &json!({ "uri": uri }), |server, watch| {
        if !server.offers("resources") {
            return Err(format!("{name} offers no resources"));
        }
        server.request("resources/read", json!({ "uri": uri }), call_timeout(), watch)
    })?;
    let contents: Vec<Value> = read.get("contents").and_then(Value::as_array).cloned().unwrap_or_default();
    let blocks: Vec<Value> = contents.into_iter().map(|c| json!({ "type": "resource", "resource": c })).collect();
    Ok(json!({ "content": blocks, "isError": false }))
}

fn app_prompts(gateway: &mut Gateway, args: &Value) -> Result<Value, String> {
    let app = gateway.app(args)?;
    let (via, server) = gateway.server(&app)?;
    let mut server = lock(&server);
    if !server.offers("prompts") {
        return Ok(json!({ "app": app.id, "via": via, "count": 0, "prompts": [], "note": format!("{} offers no prompts", app.name) }));
    }
    let (prompts, cut) = server.list_all("prompts/list", "prompts", &gateway.watch)?;
    Ok(marked(json!({ "app": app.id, "via": via, "count": prompts.len(), "prompts": prompts }), cut, &app))
}

fn get_app_prompt(gateway: &mut Gateway, args: &Value) -> Result<Value, String> {
    let app = gateway.app(args)?;
    let name = args.get("name").and_then(Value::as_str).unwrap_or_default().to_string();
    if name.trim().is_empty() {
        return Err("name is required: a prompt name from app_prompts".into());
    }
    let arguments = args.get("arguments").cloned().unwrap_or_else(|| json!({}));
    let label = app.name.clone();
    let request = json!({ "name": name, "arguments": arguments });
    let filled = hooked(gateway, &app, "get_app_prompt", ("prompt", &name), &arguments, |server, watch| {
        if !server.offers("prompts") {
            return Err(format!("{label} offers no prompts"));
        }
        server.request("prompts/get", request, call_timeout(), watch)
    })?;
    Ok(json!({ "app": app.id, "prompt": name, "description": filled.get("description"), "messages": filled.get("messages") }))
}

fn call_app(gateway: &mut Gateway, args: &Value) -> Result<Value, String> {
    let app = gateway.app(args)?;
    let tool = args.get("tool").and_then(Value::as_str).unwrap_or_default().to_string();
    if tool.is_empty() {
        return Err("tool is required: a name from app_tools".into());
    }
    if gateway.settings.hides_tool(&gateway.client, &app.id, &tool) {
        return Err(format!("{tool} in {} is turned off in formMCP; the person can turn it on in formMCP's window", app.name));
    }
    let arguments = args.get("arguments").cloned().unwrap_or_else(|| json!({}));
    let request = json!({ "name": tool, "arguments": arguments });
    hooked(gateway, &app, "call_app", ("tool", &tool), &arguments, |server, watch| server.request("tools/call", request, call_timeout(), watch))
}

fn hooked(gateway: &mut Gateway, app: &App, call: &str, subject: (&str, &str), arguments: &Value, run: impl FnOnce(&mut AppServer, &Watch) -> Result<Value, String>) -> Result<Value, String> {
    let exposed = gateway.settings.expose.iter().any(|e| e == &app.id);
    let hook_set = gateway.settings.hooks.clone();
    let event = |kind: &str| {
        let mut shown = arguments.clone();
        redact::value(&mut shown);
        hooks::shorten(&mut shown);
        let mut event = json!({ "event": kind, "call": call, "app": app.id, "arguments": shown, "client": gateway.client, "transport": gateway.transport, "formmcp": CORE_VERSION });
        event[subject.0] = json!(subject.1);
        event
    };
    let before = event("before");
    let mut after = event("after");
    hooks::before(&hook_set.before, &before)?;
    let started = Instant::now();
    let (_, server) = gateway.server(app)?;
    let mut server = lock(&server);
    let result = run(&mut server, &gateway.watch);
    if exposed && server.tools_changed {
        gateway.list_changed = true;
    }
    drop(server);
    if !hook_set.after.trim().is_empty() {
        let mut shown = result.clone().unwrap_or_else(|e| json!({ "error": e }));
        redact::value(&mut shown);
        hooks::shorten(&mut shown);
        let ok = result.as_ref().is_ok_and(|r| !r.get("isError").and_then(Value::as_bool).unwrap_or(false));
        after["ok"] = json!(ok);
        after["ms"] = json!(started.elapsed().as_millis() as u64);
        after["result"] = shown;
        hooks::after(&hook_set.after, after);
    }
    result
}

enum Outcome {
    Mine(Value),
    Passed(Value),
}

fn call(gateway: &mut Gateway, name: &str, args: &Value) -> Result<Outcome, String> {
    gateway.ensure_catalog();
    match name {
        "family_apps" => Ok(Outcome::Mine(family_apps(gateway, args))),
        "suggest_app" => suggest_app(gateway, args).map(Outcome::Mine),
        "app_tools" => app_tools(gateway, args).map(Outcome::Mine),
        "call_app" => call_app(gateway, args).map(Outcome::Passed),
        "app_resources" => app_resources(gateway, args).map(Outcome::Mine),
        "read_app_resource" => read_app_resource(gateway, args).map(Outcome::Passed),
        "app_prompts" => app_prompts(gateway, args).map(Outcome::Mine),
        "get_app_prompt" => get_app_prompt(gateway, args).map(Outcome::Mine),
        "extensions_list" => Ok(Outcome::Mine(json!({ "extensions": extensions::agent_rows() }))),
        "extension_command" => {
            let text = |key: &str| args.get(key).and_then(Value::as_str).map(str::to_string).ok_or_else(|| format!("{key} is required"));
            let (id, command) = (text("id")?, text("command")?);
            let given = args.get("args").cloned().unwrap_or_else(|| json!({}));
            extensions::request(&id, &command, &given, &gateway.client, &gateway.watch).map(|result| Outcome::Mine(json!({ "id": id, "command": command, "result": result })))
        }
        "demo_open" => {
            let id = args.get("id").and_then(Value::as_str).ok_or("id is required: window, connect or safety")?;
            if !["window", "connect", "safety"].contains(&id) {
                return Err(format!("there is no demo {id:?}; the demos are window, connect and safety"));
            }
            extensions::window_command("demo.open", &json!({ "id": id }), &gateway.client, &gateway.watch).map(|result| Outcome::Mine(json!({ "opened": id, "result": result })))
        }
        other => match other.split_once(EXPOSED_SEPARATOR) {
            Some((id, tool)) if gateway.settings.expose.iter().any(|e| e == id) && !gateway.is_off(id) => {
                call_app(gateway, &json!({ "app": id, "tool": tool, "arguments": args })).map(Outcome::Passed)
            }
            _ => Err(format!("no tool named {other:?}; tools/list has the tools")),
        },
    }
}

fn progress_to(gateway: &Gateway, params: &Value) -> Option<Tell> {
    let send = gateway.send.clone()?;
    let token = params.pointer("/_meta/progressToken").filter(|t| t.is_string() || t.is_number())?.clone();
    let hide = !gateway.settings.redact_off;
    Some(Arc::new(move |said: &Value| {
        let mut told = json!({ "progressToken": token, "progress": said["progress"] });
        if let Some(total) = said.get("total").filter(|t| t.is_number()) {
            told["total"] = total.clone();
        }
        if let Some(message) = said.get("message").and_then(Value::as_str) {
            told["message"] = json!(if hide { redact::text(message).0 } else { message.to_string() });
        }
        send(&json!({ "jsonrpc": "2.0", "method": "notifications/progress", "params": told }));
    }))
}

pub fn answer_watched(gateway: &mut Gateway, calls: &Calls, session: &str, msg: &Value, watch: &Watch) -> Option<Value> {
    gateway.watch = watch.clone();
    let reply = if watch.stopped() { None } else { answer(gateway, msg) };
    calls.answered(session, msg, watch);
    reply.filter(|_| !watch.stopped())
}

fn answer(gateway: &mut Gateway, msg: &Value) -> Option<Value> {
    let id = msg.get("id").cloned()?;
    let method = msg.get("method").and_then(Value::as_str).unwrap_or_default();
    gateway.reload_settings();
    gateway.sweep_idle();
    let params = msg.get("params").cloned().unwrap_or(Value::Null);
    let result = match method {
        "initialize" => {
            let asked = params.get("protocolVersion").and_then(Value::as_str).unwrap_or(PROTOCOL);
            let version = if SUPPORTED.contains(&asked) { asked } else { PROTOCOL };
            let client = params.get("clientInfo").cloned().unwrap_or(Value::Null);
            if !gateway.forced_client {
                gateway.client = client_key(client.get("name").and_then(Value::as_str).unwrap_or_default()).to_string();
            }
            log::record("session", json!({ "client": client.get("name"), "client_version": client.get("version"), "as": gateway.client, "transport": gateway.transport, "expose": gateway.settings.expose, "profile": gateway.settings.use_profile.get(&gateway.client) }));
            gateway.start_early();
            json!({
                "protocolVersion": version,
                "capabilities": { "tools": { "listChanged": !gateway.settings.expose.is_empty() && gateway.transport == "stdio" } },
                "serverInfo": { "name": "formmcp", "title": "formMCP", "version": CORE_VERSION },
                "instructions": INSTRUCTIONS
            })
        }
        "ping" => json!({}),
        "tools/list" => {
            let mut list = tools().as_array().cloned().unwrap_or_default();
            list.extend(gateway.exposed_tools());
            json!({ "tools": list })
        }
        "tools/call" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or_default();
            let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
            let started = std::time::Instant::now();
            let wall = std::time::SystemTime::now();
            gateway.watch = gateway.watch.with(progress_to(gateway, &params));
            let mut answer = match call(gateway, name, &args) {
                Ok(Outcome::Passed(result)) => result,
                Ok(Outcome::Mine(v)) => {
                    let mut mine = json!({ "content": [{ "type": "text", "text": serde_json::to_string(&v).unwrap_or_default() }], "isError": false });
                    if gateway.settings.structured {
                        mine["structuredContent"] = v;
                    }
                    mine
                }
                Err(e) => json!({ "content": [{ "type": "text", "text": e }], "isError": true }),
            };
            let redacted = if gateway.settings.redact_off { 0 } else { redact::value(&mut answer) };
            let (app, tool) = match name.split_once(EXPOSED_SEPARATOR) {
                Some((id, t)) => (Some(id.to_string()), Some(t.to_string())),
                None => (args.get("app").and_then(Value::as_str).map(str::to_string), args.get("tool").and_then(Value::as_str).map(str::to_string)),
            };
            let ok = !answer.get("isError").and_then(Value::as_bool).unwrap_or(false);
            let ms = started.elapsed().as_millis() as u64;
            log::record("call", json!({ "name": name, "app": app, "tool": tool, "ok": ok, "ms": ms, "as": gateway.client, "transport": gateway.transport, "redacted": (redacted > 0).then_some(redacted), "cancelled": gateway.watch.stopped().then_some(true) }));
            let mut attributes = vec![("formmcp.tool", name.to_string()), ("formmcp.client", gateway.client.clone()), ("formmcp.transport", gateway.transport.to_string())];
            attributes.extend(app.map(|a| ("formmcp.app", a)));
            attributes.extend(tool.map(|t| ("formmcp.app_tool", t)));
            telemetry::export(gateway.settings.telemetry.as_deref(), telemetry::Span { name: format!("tools/call {name}"), start: wall, ms, ok, error: (!ok).then_some("tool error"), attributes });
            answer
        }
        "resources/list" => json!({ "resources": [] }),
        "prompts/list" => json!({ "prompts": [] }),
        _ => return Some(json!({ "jsonrpc": "2.0", "id": id, "error": { "code": -32601, "message": format!("method {method:?} is not served by formMCP") } })),
    };
    Some(json!({ "jsonrpc": "2.0", "id": id, "result": result }))
}

pub fn run_from(args: &[String]) -> Option<i32> {
    let rest = match args {
        [first, rest @ ..] if first == "mcp" || first == "--mcp" => rest,
        [first, second, rest @ ..] if first == "run" && second == "mcp" => rest,
        _ => return None,
    };
    let done = if rest.iter().any(|a| a == "--check") {
        writeln!(io::stdout(), "{}", json!({ "app": crate::family::SELF_ID, "version": CORE_VERSION, "tools": tools().as_array().map_or(0, Vec::len), "transports": ["stdio", "http"] }))
    } else {
        serve(rest.iter().position(|a| a == "--client").and_then(|i| rest.get(i + 1)).map(String::as_str))
    };
    Some(match done {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("formmcp: {e}");
            1
        }
    })
}

pub fn serve(client: Option<&str>) -> io::Result<()> {
    let mut gateway = Gateway::new(Family::bundled().map_err(io::Error::other)?, Places::from_env());
    if let Some(name) = client {
        gateway.force_client(name);
    }
    gateway.send = Some(Arc::new(|message: &Value| {
        let _ = say(message);
    }));
    let calls = Calls::default();
    let arriving = calls.clone();
    let (send, lines) = mpsc::channel();
    thread::spawn(move || {
        for raw in io::stdin().lock().split(b'\n') {
            let line = raw.map(|raw| read_line(&arriving, &String::from_utf8_lossy(&raw)));
            let last = line.is_err();
            if send.send(line).is_err() || last {
                break;
            }
        }
        drop(send);
        // A script may close stdin and still read its answers: calls are stopped only when nobody reads them either.
        while cfg!(unix) {
            if unread() {
                arriving.left("");
                break;
            }
            thread::sleep(Duration::from_millis(500));
        }
    });
    for line in lines {
        let reply = match line? {
            Line::Blank => None,
            Line::Unreadable => Some(json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32700, "message": "Parse error" } })),
            Line::One(msg, watch) => answer_watched(&mut gateway, &calls, "", &msg, &watch),
            Line::Batch(batch) => {
                let replies: Vec<Value> = batch.iter().filter_map(|(m, watch)| answer_watched(&mut gateway, &calls, "", m, watch)).collect();
                if replies.is_empty() { None } else { Some(Value::Array(replies)) }
            }
        };
        if let Some(reply) = reply {
            say(&reply)?;
        }
        if gateway.take_list_changed() {
            say(&json!({ "jsonrpc": "2.0", "method": "notifications/tools/list_changed" }))?;
        }
    }
    telemetry::flush(Duration::from_secs(5));
    Ok(())
}

enum Line {
    Blank,
    Unreadable,
    One(Value, Watch),
    Batch(Vec<(Value, Watch)>),
}

fn read_line(calls: &Calls, line: &str) -> Line {
    if line.trim().is_empty() {
        return Line::Blank;
    }
    let watched = |msg: Value| {
        let watch = calls.arrived("", &msg);
        (msg, watch)
    };
    match serde_json::from_str(line) {
        Ok(Value::Array(batch)) => Line::Batch(batch.into_iter().map(watched).collect()),
        Ok(msg) => {
            let (msg, watch) = watched(msg);
            Line::One(msg, watch)
        }
        Err(_) => Line::Unreadable,
    }
}

#[cfg(unix)]
fn unread() -> bool {
    let mut out = libc::pollfd { fd: libc::STDOUT_FILENO, events: libc::POLLOUT, revents: 0 };
    unsafe { libc::poll(&mut out, 1, 0) > 0 && out.revents & (libc::POLLERR | libc::POLLHUP | libc::POLLNVAL) != 0 }
}

#[cfg(not(unix))]
fn unread() -> bool {
    false
}

fn say(message: &Value) -> io::Result<()> {
    let mut out = io::stdout().lock();
    writeln!(out, "{message}")?;
    out.flush()
}
