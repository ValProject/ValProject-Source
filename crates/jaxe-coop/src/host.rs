          use std::sync::OnceLock;

use jaxe_abi::panel::Panel;
use jaxe_abi::regs::Before;

  pub const ABI: u64 = 1 << 32 | 3;

 #[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
         Status,
         Tag,
         Toast,
}

#[derive(Clone, Copy)]
pub struct Host {
                   pub hook_entry: unsafe fn(entry: usize, prologue: &[u8], before: Before) -> Result<(), String>,
         pub unhook: fn(entry: usize) -> bool,
    pub title_tls_index: fn() -> Option<u32>,
                   pub has_places: bool,
    pub show: fn(Place, Panel),
    pub hide: fn(Place),
         pub move_tag: fn(f32, f32),
         pub slide: fn(f32),
         pub log: fn(u8, &str),
         pub log_level: fn() -> u8,
         pub alloc: unsafe fn(std::alloc::Layout) -> *mut u8,
    pub dealloc: unsafe fn(*mut u8, std::alloc::Layout),
    pub realloc: unsafe fn(*mut u8, std::alloc::Layout, usize) -> *mut u8,
                   pub reload: fn(path: &str, by: &str) -> bool,
              pub loaded: fn() -> String,
         pub live: bool,
}

static HOST: OnceLock<Host> = OnceLock::new();

 pub fn set(host: Host) {
    let _ = HOST.set(host);
}

pub fn get() -> Option<&'static Host> {
    HOST.get()
}

  pub fn has_places() -> bool {
    get().is_some_and(|h| h.has_places)
}

 pub fn live() -> bool {
    get().is_some_and(|h| h.live)
}

  pub unsafe fn hook_entry(entry: usize, prologue: &[u8], before: Before) -> Result<(), String> {
    match get() {
        Some(h) => unsafe { (h.hook_entry)(entry, prologue, before) },
        None => Err("no host to hook with".into()),
    }
}

pub fn unhook(entry: usize) -> bool {
    get().is_some_and(|h| (h.unhook)(entry))
}

pub fn title_tls_index() -> Option<u32> {
    (get()?.title_tls_index)()
}

pub fn show(place: Place, panel: Panel) {
    if let Some(h) = get() {
        (h.show)(place, panel);
    }
}

pub fn hide(place: Place) {
    if let Some(h) = get() {
        (h.hide)(place);
    }
}

pub fn move_tag(x: f32, y: f32) {
    if let Some(h) = get() {
        (h.move_tag)(x, y);
    }
}

pub fn slide(off: f32) {
    if let Some(h) = get() {
        (h.slide)(off);
    }
}

  pub fn reload(path: &str, by: &str) -> bool {
    get().is_some_and(|h| (h.reload)(path, by))
}

 pub fn loaded() -> String {
    get().map_or_else(|| "no host".to_owned(), |h| (h.loaded)())
}
