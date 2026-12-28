use std::collections::{HashSet, VecDeque};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use crate::watch::{Watch, CANCELLED};
use crate::CORE_VERSION;

const PROTOCOL: &str = "2025-06-18";
const STDERR_TAIL: usize = 20;
const STOP_GRACE: Duration = Duration::from_millis(1500);
pub const STOP_CHECK: Duration = Duration::from_millis(100);
const PAGES_MAX: usize = 1000;

pub fn start_timeout() -> Duration {
    Duration::from_secs(std::env::var("FORMMCP_START_TIMEOUT").ok().and_then(|v| v.parse().ok()).unwrap_or(120))
}

pub fn call_timeout() -> Duration {
    Duration::from_secs(std::env::var("FORMMCP_CALL_TIMEOUT").ok().and_then(|v| v.parse().ok()).unwrap_or(900))
}

fn lossy_lines(from: impl Read) -> impl Iterator<Item = String> {
    let mut reader = BufReader::new(from);
    std::iter::from_fn(move || {
        let mut raw = Vec::new();
        match reader.read_until(b'\n', &mut raw) {
            Ok(0) | Err(_) => None,
            Ok(_) => Some(String::from_utf8_lossy(&raw).trim_end_matches(['\r', '\n']).to_string()),
        }
    })
}

pub fn portal_reason(text: &str) -> Option<String> {
    let mark = "formportal app-mcp: ";
    text.lines().rev().find_map(|line| {
        let at = line.to_ascii_lowercase().find(mark)?;
        Some(line[at + mark.len()..].trim().to_string()).filter(|r| !r.is_empty())
    })
}

pub struct AppServer {
    process: Child,
    stdin: Option<ChildStdin>,
    lines: Receiver<Value>,
    stderr: Arc<Mutex<VecDeque<String>>>,
    next_id: u64,
    pub server: Value,
    pub capabilities: Value,
    pub instructions: Option<String>,
    pub tools: Vec<Value>,
    pub tools_cut: bool,
    pub tools_changed: bool,
}

impl AppServer {
    pub fn start(program: &PathBuf, args: &[String], dir: Option<&PathBuf>, env: &[(String, String)]) -> Result<AppServer, String> {
        AppServer::start_within(program, args, dir, env, start_timeout())
    }

    pub fn start_within(program: &PathBuf, args: &[String], dir: Option<&PathBuf>, env: &[(String, String)], limit: Duration) -> Result<AppServer, String> {
        let mut command = Command::new(program);
        command.args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        command.envs(env.iter().map(|(k, v)| (k.as_str(), v.as_str())));
        if let Some(dir) = dir {
            command.current_dir(dir);
        }
        let mut process = command.spawn().map_err(|e| format!("could not start {} ({e})", program.display()))?;
        let stdin = process.stdin.take().ok_or("no stdin for the app's server")?;
        let stdout = process.stdout.take().ok_or("no stdout from the app's server")?;
        let stderr = process.stderr.take().ok_or("no stderr from the app's server")?;
        let (send, lines) = mpsc::channel();
        thread::spawn(move || {
            for line in lossy_lines(stdout) {
                if let Ok(value) = serde_json::from_str::<Value>(line.trim()) {
                    if send.send(value).is_err() {
                        break;
                    }
                }
            }
        });
        let tail = Arc::new(Mutex::new(VecDeque::with_capacity(STDERR_TAIL)));
        let keep = Arc::clone(&tail);
        thread::spawn(move || {
            for line in lossy_lines(stderr) {
                if let Ok(mut t) = keep.lock() {
                    if t.len() == STDERR_TAIL {
                        t.pop_front();
                    }
                    t.push_back(line);
                }
            }
        });
        let mut app = AppServer { process, stdin: Some(stdin), lines, stderr: tail, next_id: 1, server: Value::Null, capabilities: Value::Null, instructions: None, tools: Vec::new(), tools_cut: false, tools_changed: false };
        let init = app.request(
            "initialize",
            json!({ "protocolVersion": PROTOCOL, "capabilities": {}, "clientInfo": { "name": "formmcp", "title": "formMCP", "version": CORE_VERSION } }),
            limit,
            &Watch::default(),
        )?;
        app.server = init.get("serverInfo").cloned().unwrap_or(Value::Null);
        app.capabilities = init.get("capabilities").cloned().unwrap_or(Value::Null);
        app.instructions = init.get("instructions").and_then(Value::as_str).map(str::to_string);
        app.notify("notifications/initialized", json!({}))?;
        app.load_tools(&Watch::default())?;
        Ok(app)
    }

    pub fn list_all(&mut self, method: &str, key: &str, watch: &Watch) -> Result<(Vec<Value>, bool), String> {
        let quiet = watch.with(None);
        let mut found = Vec::new();
        let mut cursor: Option<String> = None;
        let mut seen = HashSet::new();
        for _ in 0..PAGES_MAX {
            let params = match &cursor {
                Some(c) => json!({ "cursor": c }),
                None => json!({}),
            };
            let page = self.request(method, params, call_timeout(), &quiet)?;
            found.extend(page.get(key).and_then(Value::as_array).cloned().unwrap_or_default());
            cursor = page.get("nextCursor").and_then(Value::as_str).map(str::to_string);
            let Some(next) = &cursor else { return Ok((found, false)) };
            if !seen.insert(next.clone()) {
                break;
            }
        }
        Ok((found, true))
    }

    pub fn offers(&self, capability: &str) -> bool {
        self.capabilities.get(capability).is_some_and(|c| !c.is_null())
    }

    pub fn load_tools(&mut self, watch: &Watch) -> Result<(), String> {
        (self.tools, self.tools_cut) = self.list_all("tools/list", "tools", watch)?;
        self.tools_changed = false;
        Ok(())
    }

    pub fn alive(&mut self) -> bool {
        matches!(self.process.try_wait(), Ok(None))
    }

    fn stderr_tail(&self) -> String {
        self.stderr.lock().map(|t| t.iter().cloned().collect::<Vec<_>>().join("\n")).unwrap_or_default()
    }

    fn write(&mut self, message: &Value) -> Result<(), String> {
        let Some(stdin) = self.stdin.as_mut() else { return Err("the app's server is closing".into()) };
        writeln!(stdin, "{message}").and_then(|_| stdin.flush()).map_err(|e| format!("the app's server stopped reading ({e}){}", self.detail()))
    }

    fn detail(&self) -> String {
        let tail = self.stderr_tail();
        if tail.trim().is_empty() { String::new() } else { format!("; its last output:\n{tail}") }
    }

    pub fn notify(&mut self, method: &str, params: Value) -> Result<(), String> {
        self.write(&json!({ "jsonrpc": "2.0", "method": method, "params": params }))
    }

    pub fn request(&mut self, method: &str, mut params: Value, timeout: Duration, watch: &Watch) -> Result<Value, String> {
        if watch.stopped() {
            return Err(CANCELLED.into());
        }
        let id = self.next_id;
        self.next_id += 1;
        if watch.telling() {
            params["_meta"] = json!({ "progressToken": id });
        }
        self.write(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }))?;
        let deadline = Instant::now().checked_add(timeout);
        loop {
            if watch.stopped() {
                let _ = self.notify("notifications/cancelled", json!({ "requestId": id, "reason": CANCELLED }));
                return Err(CANCELLED.into());
            }
            let left = deadline.map_or(Duration::MAX, |d| d.saturating_duration_since(Instant::now()));
            let message = match self.lines.recv_timeout(left.min(STOP_CHECK)) {
                Ok(m) => m,
                Err(RecvTimeoutError::Timeout) if left > STOP_CHECK => continue,
                Err(RecvTimeoutError::Timeout) => return Err(format!("the app did not answer {method} within {} s{}", timeout.as_secs(), self.detail())),
                Err(RecvTimeoutError::Disconnected) => {
                    for _ in 0..20 {
                        if !self.stderr_tail().trim().is_empty() {
                            break;
                        }
                        thread::sleep(Duration::from_millis(25));
                    }
                    return Err(format!("the app's server exited while answering {method}{}", self.detail()));
                }
            };
            if let Some(asked) = message.get("method").and_then(Value::as_str) {
                if asked == "notifications/tools/list_changed" {
                    self.tools_changed = true;
                }
                if asked == "notifications/progress" {
                    watch.progress(id, &message);
                }
                if let Some(their_id) = message.get("id").cloned() {
                    let refusal = json!({ "jsonrpc": "2.0", "id": their_id, "error": { "code": -32601, "message": format!("formMCP does not answer {asked}") } });
                    self.write(&refusal)?;
                }
                continue;
            }
            if message.get("id").and_then(Value::as_u64) != Some(id) {
                continue;
            }
            if let Some(error) = message.get("error") {
                let text = error.get("message").and_then(Value::as_str).unwrap_or("error");
                return Err(format!("the app answered {method} with an error: {text}"));
            }
            return Ok(message.get("result").cloned().unwrap_or(Value::Null));
        }
    }
}

impl Drop for AppServer {
    fn drop(&mut self) {
        drop(self.stdin.take());
        let deadline = Instant::now() + STOP_GRACE;
        while self.alive() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(20));
        }
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}
