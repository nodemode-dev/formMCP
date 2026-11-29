use std::path::{Path, PathBuf};

pub const FILE_NAME: &str = "THIRD-PARTY-NOTICES.txt";

pub fn places(resource_dir: Option<&Path>) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = resource_dir.map(|d| d.join(FILE_NAME)).into_iter().collect();
    if cfg!(debug_assertions) {
        if let Some(repo) = Path::new(env!("CARGO_MANIFEST_DIR")).parent() {
            out.push(repo.join(FILE_NAME));
        }
    }
    if let Some(dir) = std::env::current_exe().ok().as_deref().and_then(Path::parent) {
        out.push(dir.join(FILE_NAME));
    }
    out
}

pub fn text(resource_dir: Option<&Path>) -> Result<String, String> {
    for path in places(resource_dir) {
        if let Ok(text) = std::fs::read_to_string(&path) {
            return Ok(text);
        }
    }
    Err(format!("{FILE_NAME} was not found beside formMCP; the same texts are at https://github.com/nodemode-dev/formMCP"))
}
