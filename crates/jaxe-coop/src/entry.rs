              use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use jaxe_abi::page::{PageAct, PageView};

use crate::host::{self, Host};

  #[derive(Clone, Copy)]
pub struct Coop {
    pub abi: u64,
         pub init: fn(Host, Option<String>),
         pub title_mapped: fn(usize, &str),
         pub present: fn(),
         pub page_view: fn() -> PageView,
    pub page_act: fn(&str, PageAct),
         pub status_into: unsafe fn(*mut u8, usize) -> usize,
    pub command_into: unsafe fn(*const u8, usize, *mut u8, usize) -> usize,
         pub shutdown: fn() -> String,
}

 pub const COOP: Coop = Coop {
    abi: host::ABI,
    init,
    title_mapped: title_mapped_and_resume,
    present: crate::screen::feed::tick,
    page_view: crate::screen::menu::OTHER_PAGE.view,
    page_act: crate::screen::menu::OTHER_PAGE.act,
    status_into: crate::ctl::status_into,
    command_into: crate::ctl::command_into,
    shutdown,
};

static RESUMED: AtomicBool = AtomicBool::new(false);
static RELOADING: AtomicBool = AtomicBool::new(false);
 static RESUME_OUT: Mutex<String> = Mutex::new(String::new());
static RESUME_IN: Mutex<Option<String>> = Mutex::new(None);

fn init(host: Host, resume: Option<String>) {
    host::set(host);
    RESUMED.store(resume.is_some(), Ordering::Relaxed);
    if resume.is_some() {
        tracing::info!(resume, "coop: loaded again (live reload)");
    }
    *RESUME_IN.lock().unwrap_or_else(|e| e.into_inner()) = resume;
    crate::start();
    crate::screen::install();
}

fn title_mapped_and_resume(base: usize, hash: &str) {
    crate::title_mapped(base, hash);
    let resume = RESUME_IN.lock().unwrap_or_else(|e| e.into_inner()).take().unwrap_or_default();
    if !resume.is_empty() {
        match crate::control::command_literal(&resume) {
            Ok(said) => tracing::info!("coop: started again as before the reload: {said}"),
            Err(why) => tracing::warn!("coop: could not start again as before the reload ({resume}): {why}"),
        }
    }
}

fn shutdown() -> String {
    RELOADING.store(true, Ordering::Release);
    #[cfg(windows)]
    crate::game::shutdown();
    if !crate::screen::window::stop(std::time::Duration::from_secs(2)) {
        tracing::warn!("coop: co-op's overlay windows still up at the reload");
    }
    if !crate::screen::menu::wait_threads(std::time::Duration::from_secs(5)) {
        tracing::warn!("coop: a menu command still runs at the reload");
    }
    tracing::info!("coop: shut down for a reload");
    std::mem::take(&mut *RESUME_OUT.lock().unwrap_or_else(|e| e.into_inner()))
}

 pub fn resumed() -> bool {
    RESUMED.load(Ordering::Relaxed)
}

 pub fn reloading() -> bool {
    RELOADING.load(Ordering::Acquire)
}

 pub(crate) fn begin_reload(resume: String) {
    *RESUME_OUT.lock().unwrap_or_else(|e| e.into_inner()) = resume;
    RELOADING.store(true, Ordering::Release);
}
