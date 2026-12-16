use serde_json::{json, Value};

use crate::clients::{self, CLIENTS};
use crate::settings::{self, Settings, CLIENT_KEYS};
use crate::{catalog, dock, log, providers, secrets, toolcache, verify, Family, Places};

const SYSTEM: &str = "You are the assistant inside FormMCP, the app that connects coding agents to the Form family of desktop apps. You act only through the tools you are given: each one runs one of FormMCP's own menu commands, exactly as if the person chose it. Run a command only when the person's words ask for what it does; say in one or two plain sentences what you did or why you did not. You cannot install apps, read files or reach the internet.";

pub fn snapshot() -> Result<Value, String> {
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
                "off_for": off_for, "profile_off_for": profile_off_for, "start": start, "hidden_tools": settings.hidden_tools.get(&a.id).map(Vec::len).unwrap_or(0),
                "suite": a.suite
            })
        })
        .collect();
    let clients: Vec<Value> = if cfg!(target_os = "android") { Vec::new() } else { CLIENTS.iter().map(|c| json!(clients::state(*c))).collect() };
    let formportal = places.portal_program.is_some() || places.portal_root.join("installed.json").is_file();
    Ok(json!({ "source": family.describe_source(), "apps": apps, "clients": clients, "formportal": formportal, "env_expose": std::env::var("FORMMCP_EXPOSE").is_ok(), "profiles": profiles_of(&settings) }))
}

pub fn profiles_of(settings: &Settings) -> Value {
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

pub fn tool_rows(id: &str) -> Value {
    let saved = Settings::saved();
    match toolcache::known(id) {
        Some(known) => {
            let rows: Vec<Value> = known.tools.iter().map(|t| json!({ "name": t.name, "description": t.description, "read_only": t.read_only, "on": !saved.tool_hidden(id, &t.name) })).collect();
            json!({ "app": id, "loaded": known.loaded, "server": known.server, "tools": rows })
        }
        None => json!({ "app": id, "loaded": null, "tools": [] }),
    }
}

pub fn safety_now() -> Value {
    let saved = Settings::saved();
    let checked: Vec<Value> = verify::baselines().into_iter().map(|(app, (version, files, at))| json!({ "app": app, "version": version, "files": files, "at": at })).collect();
    json!({ "redact": !saved.redact_off, "verify": !saved.verify_off, "hooks": { "before": saved.hooks.before, "after": saved.hooks.after }, "telemetry": saved.telemetry, "secrets": secrets::list(&saved), "checked": checked })
}

fn providers_now(saved: &Settings) -> Value {
    let mut rows = providers::rows(&saved.providers);
    rows["assistant"] = json!({ "enabled": saved.assistant.enabled });
    rows
}

fn text<'a>(args: &'a Value, key: &str) -> &'a str {
    args.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn flag(args: &Value, key: &str) -> bool {
    args.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn changed(change: impl FnOnce(&mut Settings) -> Result<(), String>) -> Result<Settings, String> {
    let mut saved = Settings::read()?;
    saved.providers.settle();
    change(&mut saved)?;
    saved.save()?;
    Ok(saved)
}

fn provider(saved: &Settings, id: &str) -> Result<providers::Provider, String> {
    saved.providers.get(id).cloned().ok_or_else(|| format!("there is no provider {id:?}"))
}

fn known_client(client: &str) -> Result<(), String> {
    if CLIENT_KEYS.contains(&client) { Ok(()) } else { Err(format!("there is no agent {client:?}")) }
}

pub fn call(cmd: &str, args: &Value) -> Result<Value, String> {
    match cmd {
        "providers" => {
            let mut saved = Settings::saved();
            saved.providers.settle();
            Ok(providers_now(&saved))
        }
        "provider_save" => {
            let given = args.get("provider").cloned().unwrap_or(Value::Null);
            let saved = changed(|s| s.providers.upsert(&given).map(|_| ()))?;
            Ok(providers_now(&saved))
        }
        "provider_use" => {
            let id = text(args, "id").to_string();
            let saved = changed(|s| {
                provider(s, &id)?;
                s.providers.active = id.clone();
                Ok(())
            })?;
            Ok(providers_now(&saved))
        }
        "provider_remove" => {
            let id = text(args, "id").to_string();
            let saved = changed(|s| {
                let found = provider(s, &id)?;
                s.providers.remove(&id)?;
                providers::key_remove(&found)
            })?;
            Ok(providers_now(&saved))
        }
        "provider_key" => {
            let mut saved = Settings::saved();
            saved.providers.settle();
            let found = provider(&saved, text(args, "id"))?;
            match args.get("value").and_then(Value::as_str) {
                Some(value) => providers::key_set(&found, value)?,
                None => providers::key_remove(&found)?,
            }
            Ok(providers_now(&saved))
        }
        "provider_models" => {
            let mut saved = Settings::saved();
            saved.providers.settle();
            let found = provider(&saved, text(args, "id"))?;
            Ok(json!({ "id": found.id, "models": providers::models(&found)? }))
        }
        "assistant_set" => {
            let on = flag(args, "on");
            let saved = changed(|s| {
                s.assistant.enabled = on;
                Ok(())
            })?;
            Ok(providers_now(&saved))
        }
        "assistant_send" => {
            let mut saved = Settings::saved();
            if !saved.assistant.enabled {
                return Err("the assistant is off; turn it on in Settings".into());
            }
            saved.providers.settle();
            let active = saved.providers.active().cloned().ok_or("no provider is chosen")?;
            let messages = args.get("messages").and_then(Value::as_array).cloned().unwrap_or_default();
            let tools = args.get("tools").and_then(Value::as_array).cloned().unwrap_or_default();
            let reply = providers::send(&active, flag(args, "anthropic"), SYSTEM, &messages, &tools)?;
            log::record("assistant", json!({ "provider": active.id, "ok": true, "tools": reply["tool_calls"].as_array().map(Vec::len).unwrap_or(0) }));
            Ok(reply)
        }
        "dock" => Ok(json!(dock::rows(&Settings::saved()))),
        "dock_start" => dock::start(text(args, "id")),
        "titlebar_set" => {
            let desktop = flag(args, "desktop");
            changed(|s| {
                s.desktop_titlebar = desktop;
                Ok(())
            })?;
            Ok(json!({ "desktop": desktop }))
        }
        "titlebar_get" => Ok(json!({ "desktop": Settings::saved().desktop_titlebar })),
        "snapshot" => snapshot(),
        "log_tail" => {
            let (events, next) = log::tail(args.get("from").and_then(Value::as_u64).unwrap_or(0));
            Ok(json!({ "events": events, "next": next }))
        }
        "tool_list" => Ok(tool_rows(text(args, "id"))),
        "set_tool" => {
            let (id, tool, on) = (text(args, "id"), text(args, "tool"), flag(args, "on"));
            let saved = changed(|s| {
                s.set_tool(id, tool, on);
                Ok(())
            })?;
            Ok(json!(!saved.tool_hidden(id, tool)))
        }
        "set_for" => {
            let (client, id, on) = (text(args, "client"), text(args, "id"), flag(args, "on"));
            known_client(client)?;
            let saved = changed(|s| {
                s.set_app_for(client, id, on);
                Ok(())
            })?;
            Ok(json!(!saved.is_off(client, id)))
        }
        "set_expose" => {
            let (id, on) = (text(args, "id"), flag(args, "on"));
            let saved = changed(|s| {
                s.set_exposed(id, on);
                Ok(())
            })?;
            Ok(json!(saved.expose))
        }
        "set_start" => {
            let (id, policy) = (text(args, "id"), text(args, "policy"));
            let saved = changed(|s| s.set_start(id, policy))?;
            Ok(json!(saved.start.get(id).cloned().unwrap_or_else(|| "demand".to_string())))
        }
        "http_token" => settings::token().map(Value::from),
        "http_rotate" => settings::rotate_token().map(Value::from),
        "safety" => Ok(safety_now()),
        other => Err(format!("formMCP has no window command {other:?} here")),
    }
}
