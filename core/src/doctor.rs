use std::time::Duration;

use serde::Serialize;

use crate::child::AppServer;
use crate::family::Family;
use crate::reach::{Places, Route};
use crate::settings::Settings;
use crate::{secrets, verify};

pub const LIMIT: Duration = Duration::from_secs(20);
const NAMES_NOTHING: &str = "names no program to start";

#[derive(Debug, Clone, Serialize)]
pub struct Row {
    pub id: String,
    pub name: String,
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<usize>,
    pub names_no_program: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub ok: bool,
    pub says: String,
    pub formportal: Option<std::path::PathBuf>,
    pub names_no_program: Vec<String>,
    pub apps: Vec<Row>,
}

fn ask(id: &str, places: &Places, settings: &Settings, route: &Route) -> Result<usize, String> {
    let (program, args, dir) = route.command()?;
    if !settings.verify_off {
        verify::check(&places.portal_root, id)?;
    }
    let env = secrets::env_for(settings, id)?;
    let server = AppServer::start_within(&program, &args, dir.as_ref(), &env, LIMIT)?;
    Ok(server.tools.len())
}

pub fn run(family: &Family, places: &Places, settings: &Settings) -> Report {
    let mut rows = Vec::new();
    let mut unreachable = false;
    for app in family.with_mcp() {
        let reach = places.reach(app);
        if !reach.installed {
            continue;
        }
        let route = match reach.route {
            Some(route @ Route::Formportal { .. }) => route,
            Some(_) => continue,
            None => {
                unreachable |= app.id != crate::family::SELF_ID;
                continue;
            }
        };
        let found = ask(&app.id, places, settings, &route);
        let reason = found.as_ref().err().map(|e| crate::child::portal_reason(e).unwrap_or_else(|| e.clone()));
        rows.push(Row {
            id: app.id.clone(),
            name: app.name.clone(),
            ok: found.is_ok(),
            tools: found.ok(),
            names_no_program: reason.as_ref().is_some_and(|r| r.contains(NAMES_NOTHING)),
            reason,
        });
    }
    let nothing: Vec<String> = rows.iter().filter(|r| r.names_no_program).map(|r| r.name.clone()).collect();
    let failed = rows.iter().filter(|r| !r.ok).count();
    let says = if unreachable && places.portal_program.is_none() {
        "Form apps are installed, but no FormPortal program was found to start their servers. Install FormPortal, or set FORMPORTAL_BIN.".to_string()
    } else if rows.is_empty() {
        "FormPortal has no Form app with an MCP server installed here, so there was nothing to check.".to_string()
    } else if failed == 0 {
        format!("All {} installed apps with an MCP server answered.", rows.len())
    } else if nothing.is_empty() {
        format!("{failed} of {} installed apps with an MCP server did not answer. FormPortal's reason is beside each.", rows.len())
    } else {
        format!("{failed} of {} installed apps with an MCP server did not answer. These say they have a server but name no program to start, so an update of the app has to add it: {}.", rows.len(), nothing.join(", "))
    };
    Report { ok: failed == 0 && !(unreachable && places.portal_program.is_none()), says, formportal: places.portal_program.clone(), names_no_program: nothing, apps: rows }
}
