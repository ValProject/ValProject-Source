            use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;
use jaxe_tracy::Zone;

  static PLACE_US: [AtomicU64; 26] = [const { AtomicU64::new(0) }; 26];

thread_local! {
         static PROF_ACTIVE: Cell<Option<(usize, Instant)>> = const { Cell::new(None) };
}

pub(crate) fn place_idx(place: Place) -> usize {
    match place {
        Place::Lock => 0,
        Place::Plan => 1,
        Place::Blocked => 2,
        Place::Sweep => 3,
        Place::Begin => 4,
        Place::AskOnce => 5,
        Place::Steps => 6,
        Place::Preludes => 7,
        Place::Flush => 8,
        Place::Snapshots => 9,
        Place::PiecesSend => 10,
        Place::TextureSend => 11,
        Place::SmallSend => 12,
        Place::CardBefore => 13,
        Place::Execute => 14,
        Place::After => 15,
        Place::Sync => 16,
        Place::Queue => 17,
        Place::Join => 18,
        Place::Most => 19,
        Place::Land => 20,
        Place::Release => 21,
        Place::Present => 22,
        Place::Signal => 23,
        Place::Wait => 24,
        Place::FrameWait => 25,
    }
}

pub(crate) fn take_profile() -> [u64; 26] {
    std::array::from_fn(|i| PLACE_US[i].swap(0, Ordering::Relaxed))
}

 #[derive(Clone, Copy)]
pub(crate) enum Place {
         Lock,
         Plan,
         Blocked,
         Sweep,
         Begin,
         AskOnce,
         Steps,
         Preludes,
         Flush,
         Snapshots,
    PiecesSend,
    TextureSend,
    SmallSend,
    CardBefore,
              Execute,
         After,
         Sync,
         Queue,
         Join,
              Most,
         Land,
         Release,
         Present,
         Signal,
         Wait,
         FrameWait,
}

 #[derive(Clone, Copy)]
pub(crate) enum Kind {
         Landings,
         Lock,
              Host,
}

thread_local! {
         static STAGE: RefCell<Option<Zone>> = const { RefCell::new(None) };
}

fn of(place: Place) -> Zone {
    use jaxe_tracy::location as at;
    if !jaxe_tracy::connected() {
        return Zone::off();
    }
    Zone::at(match place {
        Place::Lock => at!("submit: the submission lock"),
        Place::Plan => at!("submit: plan_card_order"),
        Place::Blocked => at!("submit: late_blocked"),
        Place::Sweep => at!("submit: sweep"),
        Place::Begin => at!("submit: make_waiting"),
        Place::AskOnce => at!("submit: the write-watch asking"),
        Place::Steps => at!("submit: steps (copies, refreshes, fills)"),
        Place::Preludes => at!("submit: preludes"),
        Place::Flush => at!("submit: flushes"),
        Place::Snapshots => at!("submit: snapshots"),
        Place::PiecesSend => at!("submit: pieces_send"),
        Place::TextureSend => at!("submit: texture_send"),
        Place::SmallSend => at!("submit: small_send"),
        Place::CardBefore => at!("submit: card_before"),
        Place::Execute => at!("submit: execute and signal"),
        Place::After => at!("submit: after the send"),
        Place::Sync => at!("submit: waited-for submission"),
        Place::Queue => at!("the title's ExecuteCommandLists"),
        Place::Join => at!("execute_late: join the line"),
        Place::Most => at!("execute_late: the wait under 256 lists"),
        Place::Land => at!("land: lists reset"),
        Place::Release => at!("release_held"),
        Place::Present => at!("the title's present"),
        Place::Signal => at!("the title's queue Signal"),
        Place::Wait => at!("the title's queue Wait"),
        Place::FrameWait => at!("frame event wait"),
    })
}

 #[must_use]
pub(crate) struct Opened {
    zone: Option<Zone>,
    outer: Option<Zone>,
    prof_outer: Option<(usize, Instant)>,
}

 pub(crate) fn enter(place: Place) -> Opened {
    let now = Instant::now();
    let prof_outer = PROF_ACTIVE.with(|p| p.replace(Some((place_idx(place), now))));
    if let Some((outer_idx, outer_start)) = prof_outer {
        PLACE_US[outer_idx].fetch_add(now.saturating_duration_since(outer_start).as_micros() as u64, Ordering::Relaxed);
    }
    if !jaxe_tracy::ON {
        return Opened { zone: None, outer: None, prof_outer };
    }
    let zone = of(place);
    let outer = STAGE.with(|s| s.take());
    Opened { zone: Some(zone), outer, prof_outer }
}

 pub(crate) fn submission() -> Opened {
    let now = Instant::now();
    let prof_outer = PROF_ACTIVE.with(|p| p.replace(Some((place_idx(Place::Lock), now))));
    if let Some((outer_idx, outer_start)) = prof_outer {
        PLACE_US[outer_idx].fetch_add(now.saturating_duration_since(outer_start).as_micros() as u64, Ordering::Relaxed);
    }
    if !jaxe_tracy::ON {
        return Opened { zone: None, outer: None, prof_outer };
    }
    let zone = jaxe_tracy::zone!("submission");
    let outer = STAGE.with(|s| s.replace(Some(of(Place::Lock))));
    Opened { zone: Some(zone), outer, prof_outer }
}

impl Drop for Opened {
    fn drop(&mut self) {
        let now = Instant::now();
        let active = PROF_ACTIVE.with(|p| p.take());
        if let Some((idx, started)) = active {
            PLACE_US[idx].fetch_add(now.saturating_duration_since(started).as_micros() as u64, Ordering::Relaxed);
        }
        if let Some((outer_idx, _)) = self.prof_outer.take() {
            PROF_ACTIVE.with(|p| p.set(Some((outer_idx, now))));
        }
        if !jaxe_tracy::ON {
            return;
        }
        drop(STAGE.with(|s| s.take()));
        drop(self.zone.take());
        let outer = self.outer.take();
        STAGE.with(|s| *s.borrow_mut() = outer);
    }
}

 pub(crate) fn to(place: Place) {
    let now = Instant::now();
    let prev = PROF_ACTIVE.with(|p| p.replace(Some((place_idx(place), now))));
    if let Some((idx, started)) = prev {
        PLACE_US[idx].fetch_add(now.saturating_duration_since(started).as_micros() as u64, Ordering::Relaxed);
    }
    if !jaxe_tracy::ON {
        return;
    }
    drop(STAGE.with(|s| s.take()));
    let next = of(place);
    STAGE.with(|s| *s.borrow_mut() = Some(next));
}

 pub(crate) fn within(kind: Kind) -> Zone {
    use jaxe_tracy::location as at;
    if !jaxe_tracy::connected() {
        return Zone::off();
    }
    Zone::at(match kind {
        Kind::Landings => at!("wait: landings or the card"),
        Kind::Lock => at!("wait: the submission lock"),
        Kind::Host => at!("host call"),
    })
}

 pub(crate) fn host<R>(f: impl FnOnce() -> R) -> R {
    let _host = within(Kind::Host);
    f()
}
