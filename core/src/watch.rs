use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde_json::Value;

pub const CANCELLED: &str = "the agent cancelled this call";

pub type Tell = Arc<dyn Fn(&Value) + Send + Sync>;

#[derive(Clone, Default)]
pub struct Watch {
    stop: Arc<AtomicBool>,
    tell: Option<Tell>,
}

impl Watch {
    pub fn stopped(&self) -> bool {
        self.stop.load(Ordering::SeqCst)
    }

    pub fn telling(&self) -> bool {
        self.tell.is_some()
    }

    pub fn with(&self, tell: Option<Tell>) -> Watch {
        Watch { stop: Arc::clone(&self.stop), tell }
    }

    pub fn progress(&self, id: u64, message: &Value) {
        let (Some(tell), Some(params)) = (&self.tell, message.get("params")) else { return };
        // A late notice of an earlier call must not be told as progress of this one.
        if params.get("progressToken").and_then(Value::as_u64) == Some(id) && params.get("progress").is_some_and(Value::is_number) {
            tell(params);
        }
    }
}

type Key = (String, String);

#[derive(Clone, Default)]
pub struct Calls(Arc<Mutex<HashMap<Key, Watch>>>);

impl Calls {
    fn open(&self) -> MutexGuard<'_, HashMap<Key, Watch>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn arrived(&self, session: &str, message: &Value) -> Watch {
        let watch = Watch::default();
        let key = |id: &Value| (session.to_string(), id.to_string());
        match (message.get("method").and_then(Value::as_str), message.get("id")) {
            (Some("notifications/cancelled"), _) => {
                if let Some(running) = message.pointer("/params/requestId").and_then(|id| self.open().get(&key(id)).cloned()) {
                    running.stop.store(true, Ordering::SeqCst);
                }
            }
            (Some(method), Some(id)) if method != "initialize" => {
                self.open().insert(key(id), watch.clone());
            }
            _ => {}
        }
        watch
    }

    pub fn left(&self, session: &str) {
        for (_, watch) in self.open().iter().filter(|((asker, _), _)| asker == session) {
            watch.stop.store(true, Ordering::SeqCst);
        }
    }

    pub fn answered(&self, session: &str, message: &Value, watch: &Watch) {
        let Some(id) = message.get("id") else { return };
        let key = (session.to_string(), id.to_string());
        let mut open = self.open();
        if open.get(&key).is_some_and(|kept| Arc::ptr_eq(&kept.stop, &watch.stop)) {
            open.remove(&key);
        }
    }
}
