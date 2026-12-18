use std::{borrow::Cow, env, fs, path::PathBuf};

use gpui::AssetSource;
use tracing::{info, warn};

pub fn resolve_assets_dir() -> PathBuf {
    let mut candidates: Vec<PathBuf> = Vec::new();

    if let Some(dir) = env::var_os("FOCUS_ASSETS") {
        candidates.push(PathBuf::from(dir));
    };

    if let Ok(exe) = env::current_exe()
        && let Some(dir) = exe.parent()
    {
        candidates.push(dir.join("assets"));
    };

    let project_assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    candidates.push(project_assets.clone());

    for candidate in &candidates {
        if candidate.is_dir() {
            info!("using assets from {}", candidate.display());
            return candidate.clone();
        }
    }

    warn!("No assets folder found looked in {candidates:?}");
    project_assets
}

pub struct Assets {
    base: PathBuf,
}

impl Assets {
    pub fn new(base: PathBuf) -> Self {
        Self { base }
    }
}

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        let full_path = self.base.join(path);
        match fs::read(&full_path) {
            Ok(bytes) => Ok(Some(Cow::Owned(bytes))),
            Err(error) => {
                warn!("Could not load asset {}: {error}", full_path.display());
                Ok(None)
            }
        }
    }
    fn list(&self, _path: &str) -> gpui::Result<Vec<gpui::SharedString>> {
        Ok(Vec::new())
    }
}
