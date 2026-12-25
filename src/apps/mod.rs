//! Every app lives in its own folder here and is switched on in `client.toml`.
//! This file is the only place that connects them to the rest of the program.

pub mod cams;

use crate::auth::Role;
use crate::config::Config;
use crate::db::Writer;
use crate::error::Result;
use crate::{alerts, App};
use axum::Router;

/// What the apps keep in memory while the program runs.
pub struct Running {
    pub cams: cams::Engine,
}

impl Running {
    pub fn new(_: &Config) -> std::result::Result<Self, String> {
        Ok(Self {
            cams: cams::Engine::default(),
        })
    }
}

pub fn create_tables(w: &Writer) -> Result<()> {
    cams::create_tables(w)?;
    Ok(())
}

pub fn routes(config: &Config) -> Router<App> {
    let mut router = Router::new();
    if config.apps.cams {
        router = router.merge(cams::routes());
    }
    if config.apps.use_alerts() {
        router = router.merge(alerts::routes());
    }
    router
}

/// Menu entries of the enabled apps: address, label and the role that sees it.
/// The first one a person may see is their start page.
pub fn menu(config: &Config) -> Vec<(&'static str, &'static str, Role)> {
    let mut menu = Vec::new();
    if config.apps.cams {
        menu.extend(cams::MENU);
    }
    if config.apps.use_alerts() {
        menu.push(alerts::MENU);
    }
    menu
}

pub fn start_jobs(app: &App) {
    if app.config.apps.cams {
        if let Err(e) = cams::after_restart(app) { eprintln!("cameras: {}", e.message); }
        tokio::spawn(cams::run_cameras(app.clone()));
    }
}

/// Runs once, when the program is stopped.
pub fn finish(app: &App) -> Result<()> {
    cams::save_now(app);
    Ok(())
}

/// Ends what would otherwise go on for as long as somebody looks at it.
pub fn stop(app: &App) {
    cams::stop(app);
}

/// Runs every hour.
pub fn tidy(app: &App) -> Result<()> {
    cams::forget_old(app)?;
    Ok(())
}

