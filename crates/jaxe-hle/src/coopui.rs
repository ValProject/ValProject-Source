  pub use jaxe_abi::panel::Panel;

 pub const HAS_PLACES: bool = false;

pub fn set_present_hook(_hook: fn()) {}
pub fn show_status(_panel: Panel) {}
pub fn hide_status() {}
pub fn show_tag(_panel: Panel) {}
pub fn move_tag(_x: f32, _y: f32) {}
pub fn hide_tag() {}
pub fn show_toast(_panel: Panel) {}
pub fn hide_toast() {}
pub fn slide(_off: f32) {}
