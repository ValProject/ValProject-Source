            use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use crate::host::{self, Place};
use jaxe_abi::panel::{Band, Panel, Row, Span, Tone};

  #[derive(Debug, Clone, PartialEq)]
pub struct Tag {
    pub text: String,
    pub x: f32,
    pub y: f32,
}

   #[derive(Debug, Clone, PartialEq)]
pub struct Slid {
    pub number: u64,
    pub panel: Option<Panel>,
    pub off: f32,
}

   #[derive(Clone, Copy)]
pub struct Feed {
    pub status: fn() -> Option<Panel>,
    pub tag: fn() -> Option<Tag>,
    pub toast: fn(u64) -> Option<Slid>,
}

static FEED: OnceLock<Feed> = OnceLock::new();

 const STATUS_EVERY: Duration = Duration::from_secs(1);

 struct Shown {
    asked: Option<Instant>,
    status: Option<Panel>,
    tag: Option<String>,
         toast: u64,
}

static SHOWN: Mutex<Shown> = Mutex::new(Shown { asked: None, status: None, tag: None, toast: 0 });

 pub trait Sink {
    fn show(&mut self, place: Place, panel: Panel);
    fn hide(&mut self, place: Place);
         fn move_tag(&mut self, x: f32, y: f32);
         fn slide(&mut self, off: f32);
}

 struct HostSink;

impl Sink for HostSink {
    fn show(&mut self, place: Place, panel: Panel) {
        host::show(place, panel);
    }
    fn hide(&mut self, place: Place) {
        host::hide(place);
    }
    fn move_tag(&mut self, x: f32, y: f32) {
        host::move_tag(x, y);
    }
    fn slide(&mut self, off: f32) {
        host::slide(off);
    }
}

 fn sliding(sink: &mut dyn Sink, got: Option<Slid>, shown: &mut u64, place: Place) {
    match got {
        Some(slid) => {
            sink.slide(slid.off);
            if let Some(panel) = slid.panel {
                sink.show(place, panel);
            }
            *shown = slid.number;
        }
        None => {
            if *shown != 0 {
                sink.hide(place);
                *shown = 0;
            }
        }
    }
}

 pub fn set_feed(feed: Feed) {
    let _ = FEED.set(feed);
}

  pub fn tick() {
    if !super::window::active() {
        drive(&mut HostSink, false);
    }
}

 pub fn tick_into(sink: &mut dyn Sink) {
    drive(sink, true);
}

  pub(crate) fn reset(hide_host: bool) {
    let mut shown = SHOWN.lock().unwrap_or_else(|e| e.into_inner());
    if hide_host {
        if shown.status.is_some() {
            host::hide(Place::Status);
        }
        if shown.toast != 0 {
            host::hide(Place::Toast);
        }
        if shown.tag.is_some() {
            host::hide(Place::Tag);
        }
    }
    *shown = Shown { asked: None, status: None, tag: None, toast: 0 };
}

fn drive(sink: &mut dyn Sink, own: bool) {
    let Some(feed) = FEED.get() else { return };
    let mut shown = SHOWN.lock().unwrap_or_else(|e| e.into_inner());
    if super::window::active() != own {
        return;
    }
    let now = Instant::now();
    if shown.asked.is_none_or(|at| now.duration_since(at) >= STATUS_EVERY) {
        shown.asked = Some(now);
        let status = (feed.status)();
        if status != shown.status {
            match &status {
                Some(panel) => sink.show(Place::Status, panel.clone()),
                None => sink.hide(Place::Status),
            }
            shown.status = status;
        }
    }
    let toast = (feed.toast)(shown.toast);
    sliding(sink, toast, &mut shown.toast, Place::Toast);
    match (feed.tag)() {
        Some(tag) => {
            sink.move_tag(tag.x, tag.y);
            if shown.tag.as_deref() != Some(tag.text.as_str()) {
                sink.show(Place::Tag, tag_panel(&tag.text));
                shown.tag = Some(tag.text);
            }
        }
        None => {
            if shown.tag.take().is_some() {
                sink.hide(Place::Tag);
            }
        }
    }
}

 fn tag_panel(text: &str) -> Panel {
    Panel {
        columns: text.chars().count().min(usize::from(u16::MAX)) as u16,
        rows: vec![Row {
            band: Band::Plain,
            spans: vec![Span { column: 0, text: text.to_owned(), tone: Tone::Heading }],
        }],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tag_panel_is_one_row_as_wide_as_its_text() {
        let panel = tag_panel("Kite  12 m");
        assert_eq!(panel.columns, 10);
        assert_eq!(panel.rows.len(), 1);
        assert_eq!(panel.rows[0].spans[0].text, "Kite  12 m");
    }
}
