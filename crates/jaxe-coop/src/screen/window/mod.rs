             mod font;
mod menu;
pub(crate) mod raster;
#[cfg(windows)]
mod win;

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::control::Overlay;

 pub(crate) const MENU_KEY_NAME: &str = "F6";
#[cfg(windows)]
const MENU_KEY: i32 = 0x75;

 static ACTIVE: AtomicBool = AtomicBool::new(false);

 static OPEN_ASKED: AtomicBool = AtomicBool::new(false);

 pub fn open_menu() {
    OPEN_ASKED.store(true, Ordering::Release);
}

 pub fn active() -> bool {
    ACTIVE.load(Ordering::Acquire)
}

  pub fn set(overlay: Overlay) {
    match overlay.resolved() {
        Overlay::Window | Overlay::Auto => {
            #[cfg(windows)]
            if win::start() {
                ACTIVE.store(true, Ordering::Release);
                super::feed::reset(true);
                tracing::info!("coop: panels in co-op's own windows");
            }
        }
        Overlay::Host => {
            if ACTIVE.swap(false, Ordering::AcqRel) {
                #[cfg(windows)]
                win::quit();
                super::feed::reset(false);
                tracing::info!("coop: panels in jaxe's overlay");
            }
        }
    }
}

  pub fn stop(wait: Duration) -> bool {
    ACTIVE.store(false, Ordering::Release);
    #[cfg(windows)]
    return win::stop(wait);
    #[cfg(not(windows))]
    {
        let _ = wait;
        true
    }
}

  pub fn cost() -> (u64, u64, u64, u64) {
    #[cfg(windows)]
    return win::cost();
    #[cfg(not(windows))]
    (0, 0, 0, 0)
}
