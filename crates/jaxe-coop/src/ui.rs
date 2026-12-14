     use std::sync::Mutex;

 #[derive(Debug, Clone, PartialEq, Default)]
pub struct Check {
         pub name: String,
    pub ok: bool,
         pub detail: String,
}

 #[derive(Debug, Clone, PartialEq, Default)]
pub struct Status {
         pub role: &'static str,
    pub connected: bool,
         pub peer: String,
    pub rtt_ms: Option<u32>,
         pub loss_percent: f32,
         pub sharing: bool,
    pub crowd: u32,
         pub apart_m: Option<f32>,
    pub ticks_per_s: f32,
    pub checks: Vec<Check>,
}

 #[derive(Debug, Clone, PartialEq, Default)]
pub struct Tag {
    pub name: String,
         pub x: f32,
    pub y: f32,
    pub distance_m: f32,
}

static STATUS: Mutex<Option<Status>> = Mutex::new(None);
static TAG: Mutex<Option<Tag>> = Mutex::new(None);

 pub fn set_status(status: Option<Status>) {
    *STATUS.lock().unwrap_or_else(|e| e.into_inner()) = status;
}

 pub fn set_tag(tag: Option<Tag>) {
    *TAG.lock().unwrap_or_else(|e| e.into_inner()) = tag;
}

pub fn status() -> Option<Status> {
    STATUS.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

pub fn tag() -> Option<Tag> {
    TAG.lock().unwrap_or_else(|e| e.into_inner()).clone()
}
