mod catalog;
mod github;
mod seo;

use anyhow::{Context, Result, bail};
use std::path::PathBuf;

fn repo_root() -> Result<PathBuf> {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .parent()
        .and_then(|p| p.parent())
        .map(PathBuf::from)
        .context("Failed to locate workspace root")
}

fn main() -> Result<()> {
    let root = repo_root()?;
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("all");

    match cmd {
        "sync" => {
            github::sync_upstream(&root)?;
            catalog::sync_catalog(&root)?;
            Ok(())
        }
        "prerender" => seo::prerender_dist(&root),
        "all" => {
            github::sync_upstream(&root)?;
            catalog::sync_catalog(&root)?;
            seo::prerender_dist(&root)?;
            Ok(())
        }
        other => bail!("Unknown xtask command '{other}'. Expected: sync | prerender | all"),
    }
}
