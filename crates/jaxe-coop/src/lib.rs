               pub mod blips;
pub mod clock;
pub mod config;
pub mod control;
pub mod crowd;
pub mod debug;
pub mod elect;
pub mod events;
pub mod natives;
pub mod net;
pub mod owner;
pub mod pool;
pub mod proto;
pub mod puppet;
pub mod reckon;
pub mod reliable;
pub mod report;
pub mod session;
pub mod smooth;
pub mod speech;
pub mod stats;
pub mod table;
pub mod timing;
pub mod ui;
pub mod ctl;
pub mod entry;
pub mod host;
pub mod screen;

#[cfg(windows)]
mod game;
mod trace;

use std::sync::OnceLock;

static CONFIG: OnceLock<Option<config::Config>> = OnceLock::new();
static MODE: OnceLock<control::Start> = OnceLock::new();

  fn mode() -> control::Start {
    *MODE.get_or_init(|| {
        let settings = control::init(dir().map(|d| d.join(control::FILE)));
        settings.start_with(std::env::var("JAXE_COOP").ok().as_deref())
    })
}

 pub fn on() -> bool {
    mode() != control::Start::Off
}

 pub(crate) fn standby() -> bool {
    mode() == control::Start::Standby
}

 pub fn start() {
    CONFIG.get_or_init(|| {
        if !on() {
            return None;
        }
        let settings = control::settings();
        let get = |name: &str| std::env::var(name).ok().filter(|v| !v.trim().is_empty()).or_else(|| settings.var(name));
        let config = match config::Config::from(&get) {
            Err(_) if standby() => config::Config::from(&|name: &str| if name == "JAXE_COOP_ROLE" { Some("host".into()) } else { get(name) }),
            other => other,
        };
        match config {
            Ok(config) => {
                tracing::info!(?config, "coop: on");
                control::seed(&config);
                Some(config)
            }
            Err(why) => {
                tracing::error!("coop: off, its settings cannot be used: {why}");
                control::fail(format!("co-op is off: its settings cannot be used: {why}"));
                println!("coop           off: {why}");
                None
            }
        }
    });
}

 pub(crate) fn dir() -> Option<std::path::PathBuf> {
    std::env::var_os("JAXE_COOP_DIR").map(std::path::PathBuf::from).or_else(|| {
        let exe = std::env::current_exe().ok()?;
        Some(exe.parent()?.parent()?.join("coop"))
    })
}

  fn table() -> Result<(table::Table, String), String> {
    if let Some(path) = dir().map(|d| d.join("addresses.tsv"))
        && let Ok(text) = std::fs::read_to_string(&path) {
            let table = table::Table::parse(&text).map_err(|e| format!("{}: {e}", path.display()))?;
            return Ok((table, path.display().to_string()));
        }
    Ok((table::Table::parse(table::BUILT_IN)?, "built in".to_owned()))
}

  pub fn title_mapped(base: usize, hash: &str) {
    let Some(Some(config)) = CONFIG.get() else { return };
    let (table, from) = match table() {
        Ok(found) => found,
        Err(why) => {
            tracing::error!("coop: off, its address table cannot be used: {why}");
            control::fail(format!("co-op is off: address table: {why}"));
            println!("coop           off: address table: {why}");
            return;
        }
    };
    tracing::info!(table = from, build = table.build, natives = table.natives.len(), "coop: address table");
    #[cfg(windows)]
    {
        match unsafe { game::install(base, hash, config.clone(), &table) } {
            Ok(summary) => {
                control::set_loaded(true);
                tracing::info!("coop: ready: {summary}");
                println!("coop           on: {summary}");
            }
            Err(why) => {
                control::fail(format!("co-op is off: {why}"));
                tracing::error!("coop: off: {why}");
                println!("coop           off: {why}");
            }
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (base, hash, config, table);
    }
}
