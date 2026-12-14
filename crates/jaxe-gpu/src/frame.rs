          #![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::sync::{Mutex, OnceLock};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use crate::object::{HRESULT, S_FALSE, S_OK, This};

 const TIMEOUT: HRESULT = S_FALSE;
 const ORIGIN: u32 = 0;
  const TOKEN_ON_TIMEOUT: u32 = 2;
const SIXTIETH: Duration = Duration::from_micros(16_667);

   static LAST_BEGIN: Mutex<Option<Instant>> = Mutex::new(None);

   fn even_pacing() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var("JAXE_EVEN_PACING").is_ok_and(|v| v.trim() == "1");
        if on {
            tracing::info!("frame pacing: even (a frame begins at least one interval after the last, never sooner to catch up)");
        }
        on
    })
}

fn skip_zero_sleep() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = matches!(
            std::env::var("JAXE_FRAME_SKIP_ZERO_SLEEP").ok().as_deref().map(str::trim),
            Some("1" | "on" | "ON" | "true" | "TRUE")
        );
        if on {
            tracing::info!("frame wait: skipping zero-duration sleeps (JAXE_FRAME_SKIP_ZERO_SLEEP)");
        }
        on
    })
}

struct Clock {
    start: Instant,
    interval: Duration,
         first: u64,
}

static CLOCK: Mutex<Option<Clock>> = Mutex::new(None);
static FRAME: AtomicU64 = AtomicU64::new(0);

fn clock() -> std::sync::MutexGuard<'static, Option<Clock>> {
    CLOCK.lock().unwrap_or_else(|e| e.into_inner())
}

   pub(crate) extern "system" fn set_interval(
    _: This,
    _output: This,
    length: u32,
    _period: u32,
    _flags: u32,
) -> HRESULT {
    let asked = match length {
        0 => SIXTIETH,
        us => Duration::from_micros(u64::from(us)),
    };
    let interval = match cap_interval() {
        Cap::None => asked,
        Cap::Uncapped => UNCAPPED,
        Cap::Rate(cap) if asked <= SIXTIETH => cap,
        Cap::Rate(cap) => asked.max(cap),
    };
    tracing::info!(?asked, ?interval, "frame interval: asked by the title");
    let first = LAST
        .iter()
        .map(|t| t.load(Ordering::Relaxed))
        .max()
        .unwrap_or(0);
    *clock() = Some(Clock {
        start: Instant::now(),
        interval,
        first,
    });
    S_OK
}

 const UNCAPPED: Duration = Duration::from_millis(1);

 #[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cap {
         None,
         Uncapped,
         Rate(Duration),
}

   static ASKED_CAP: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(AS_SWITCH);
const AS_SWITCH: u32 = u32::MAX;

 pub fn ask_cap(rate: Option<u32>) {
    ASKED_CAP.store(rate.unwrap_or(AS_SWITCH).min(AS_SWITCH), Ordering::Relaxed);
}

fn cap_interval() -> Cap {
    static CAP: OnceLock<Cap> = OnceLock::new();
    match ASKED_CAP.load(Ordering::Relaxed) {
        AS_SWITCH => *CAP.get_or_init(|| cap_from(std::env::var("JAXE_FRAME_RATE").ok().as_deref())),
        rate => cap_from(Some(rate.to_string().as_str())),
    }
}

fn cap_from(v: Option<&str>) -> Cap {
    match v.and_then(|v| v.trim().parse::<u32>().ok()) {
        Some(0) => Cap::Uncapped,
        Some(r @ 1..=1000) => Cap::Rate(Duration::from_secs_f64(1.0 / f64::from(r))),
        _ => Cap::None,
    }
}

#[cfg(test)]
mod cap_tests {
    use super::*;

    #[test]
    fn cap_is_the_shortest_frame() {
        assert_eq!(cap_from(None), Cap::None);
        assert_eq!(cap_from(Some("0")), Cap::Uncapped);
        assert_eq!(cap_from(Some("x")), Cap::None);
        let Cap::Rate(forty) = cap_from(Some("40")) else { panic!() };
        assert_eq!(forty, Duration::from_millis(25));
        assert_eq!(Duration::from_micros(16_667).max(forty), forty);
        let Cap::Rate(thirty) = cap_from(Some("30")) else { panic!() };
        assert!(thirty.as_micros() == 33_333 && Duration::from_micros(33_333).max(thirty) == thirty);
    }
}

 fn clock_interval() -> Duration {
    clock().as_ref().map_or(SIXTIETH, |c| c.interval)
}

 pub(crate) extern "system" fn schedule(
    _: This,
    _kind: u32,
    _offset: u32,
    _list: *const u8,
    _flags: u32,
) -> HRESULT {
    S_OK
}

 pub fn current() -> u64 {
    FRAME.load(Ordering::Relaxed)
}

  static LAST: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

fn last(kind: u32) -> &'static AtomicU64 {
    &LAST[(kind as usize).min(LAST.len() - 1)]
}

   fn next_tick(kind: u32) -> (u64, Duration) {
    let mut clock = clock();
    let c = clock.get_or_insert_with(|| Clock {
        start: Instant::now(),
        interval: SIXTIETH,
        first: 0,
    });
    let elapsed = c.start.elapsed().as_nanos();
    let interval = c.interval.as_nanos().max(1);
    let tick =
        (c.first + (elapsed / interval + 1) as u64).max(last(kind).load(Ordering::Relaxed) + 1);
    let at = u128::from(tick - c.first) * interval;
    (
        tick,
        Duration::from_nanos(at.saturating_sub(elapsed) as u64),
    )
}

    pub(crate) extern "system" fn wait(
    _: This,
    kind: u32,
    timeout_ms: u32,
    _list: *const u8,
    flags: u32,
    token: *mut u64,
) -> HRESULT {
    jaxe_tracy::title_thread_name("title: waits for frame events");
    let _zones = crate::submitzones::enter(crate::submitzones::Place::FrameWait);
    let origin = kind == ORIGIN;
    let (mut tick, mut wait) = next_tick(kind);
    let limit = Duration::from_millis(u64::from(timeout_ms));
    let _timed = crate::framewaits::call(if limit < clock_interval() {
        crate::framewaits::Call::EventPoll
    } else {
        crate::framewaits::Call::EventWait
    });
    let even = origin && even_pacing() && limit >= clock_interval();
    if even {
        let begun = *LAST_BEGIN.lock().unwrap_or_else(|e| e.into_inner());
        let now = Instant::now();
        wait = begun.map_or(Duration::ZERO, |b| (b + clock_interval()).saturating_duration_since(now));
    } else if limit >= wait
        && tick > last(kind).load(Ordering::Relaxed) + 1
    {
        tick -= 1;
        wait = Duration::ZERO;
    }
    crate::framewaits::slept(wait.min(limit).as_micros() as u64);
    let skip_zero = skip_zero_sleep();
    let hr = if wait > limit {
        if !skip_zero || !limit.is_zero() {
            std::thread::sleep(limit);
        }
        TIMEOUT
    } else {
        if !skip_zero || !wait.is_zero() {
            std::thread::sleep(wait);
        }
        last(kind).fetch_max(tick, Ordering::Relaxed);
        if even {
            let now = Instant::now();
            let mut begun = LAST_BEGIN.lock().unwrap_or_else(|e| e.into_inner());
            let target = begun.map_or(now, |b| b + clock_interval());
            *begun = Some(if now.saturating_duration_since(target) < Duration::from_millis(2) { target } else { now });
        }
        S_OK
    };
    #[cfg(feature = "diagnostics")]
    {
        use crate::copystat::{C, add};
        add(C::PaceWaits, 1);
        add(C::PaceUs, wait.min(limit).as_micros() as u64);
    }
    if origin && (hr == S_OK || flags & TOKEN_ON_TIMEOUT != 0) {
        let frame = FRAME.fetch_add(1, Ordering::Relaxed) + 1;
        jaxe_tracy::frame_mark_named!("title frame (origin event)");
        crate::host::tick();
        crate::stall::start();
        crate::reflex::submit_begin();
        if !token.is_null() {
            unsafe { token.write(frame) };
        }
    }
    #[cfg(feature = "diagnostics")]
    tracing::trace!(
        kind,
        timeout_ms,
        flags,
        hr,
        tick,
        wait_us = wait.as_micros() as u64,
        frame = current(),
        "frame wait: returned"
    );
    hr
}

 pub(crate) extern "system" fn statistics(
    _: This,
    _token: u64,
    _kinds: u32,
    count: *mut u32,
    _out: *mut u8,
) -> HRESULT {
    if !count.is_null() {
        unsafe { count.write(0) };
    }
    S_OK
}
