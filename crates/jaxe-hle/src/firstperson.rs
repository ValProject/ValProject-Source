               use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Instant;

const FIRST_PERSON: u32 = 2;

static ON: AtomicBool = AtomicBool::new(false);
 static HELD: AtomicBool = AtomicBool::new(false);
static SAVED: AtomicU32 = AtomicU32::new(0);
 static LAST: AtomicU32 = AtomicU32::new(u32::MAX);
 static HELD_VIEW: AtomicBool = AtomicBool::new(false);

fn epoch() -> Instant {
    static E: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    *E.get_or_init(Instant::now)
}

fn mode_test() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("JAXE_VIEW_MODE_TEST").is_ok_and(|v| v.trim() == "1"))
}

 static WRITE_ONCE: AtomicU32 = AtomicU32::new(u32::MAX);

  const DISTANCES: [u32; 2] = [0, 1];

   pub fn camera(held: bool) {
    let was = HELD_VIEW.swap(held, Ordering::Relaxed);
    if !held || was {
        return;
    }
    if on() {
        set(false);
        WRITE_ONCE.store(DISTANCES[0], Ordering::Relaxed);
        return;
    }
    let last = LAST.load(Ordering::Relaxed);
    match DISTANCES.iter().position(|&d| d == last) {
        Some(i) if i + 1 < DISTANCES.len() => WRITE_ONCE.store(DISTANCES[i + 1], Ordering::Relaxed),
        _ => set(true),
    }
}

 pub fn set(on: bool) {
    ON.store(on, Ordering::Release);
}

pub fn on() -> bool {
    ON.load(Ordering::Acquire)
}

       pub unsafe fn selecting(mode: *mut u32) {
    let now = unsafe { mode.read_unaligned() };
    if mode_test() {
        static SEEN: AtomicU32 = AtomicU32::new(u32::MAX);
        if SEEN.swap(now, Ordering::Relaxed) != now {
            tracing::info!(mode = now, at_s = epoch().elapsed().as_secs(), "view mode test: the title's view mode");
        }
        let t = epoch().elapsed().as_secs();
        if (180..180 + 7 * 15).contains(&t) {
            let want = ((t - 180) / 15) as u32;
            if now != want {
                unsafe { mode.write_unaligned(want) };
            }
            return;
        }
    }
    if on() {
        if now != FIRST_PERSON {
            if !HELD.swap(true, Ordering::Relaxed) {
                SAVED.store(now, Ordering::Relaxed);
            }
            unsafe { mode.write_unaligned(FIRST_PERSON) };
        }
    } else if HELD.swap(false, Ordering::Relaxed) {
        let asked = WRITE_ONCE.swap(u32::MAX, Ordering::Relaxed);
        let back = if asked != u32::MAX { asked } else { SAVED.load(Ordering::Relaxed) };
        LAST.store(back, Ordering::Relaxed);
        unsafe { mode.write_unaligned(back) };
    } else {
        let asked = WRITE_ONCE.swap(u32::MAX, Ordering::Relaxed);
        if asked != u32::MAX && asked != now {
            unsafe { mode.write_unaligned(asked) };
            LAST.store(asked, Ordering::Relaxed);
        } else {
            LAST.store(now, Ordering::Relaxed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

         static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn fresh() -> std::sync::MutexGuard<'static, ()> {
        let one = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        set(false);
        HELD.store(false, Ordering::Relaxed);
        HELD_VIEW.store(false, Ordering::Relaxed);
        WRITE_ONCE.store(u32::MAX, Ordering::Relaxed);
        LAST.store(u32::MAX, Ordering::Relaxed);
        one
    }

    #[test]
    fn holds_first_person_and_gives_the_titles_mode_back() {
        let _one = fresh();
        let mut mode = 1u32;
        let mut select = || unsafe {
            selecting(&mut mode);
            mode
        };
        assert_eq!(select(), 1);
        set(true);
        assert_eq!(select(), FIRST_PERSON);
        assert_eq!(select(), FIRST_PERSON);
        set(false);
        assert_eq!(select(), 1);
        assert_eq!(select(), 1);
    }

    #[test]
    fn the_camera_key_steps_near_far_first_person_and_back() {
        let _one = fresh();
        let mut mode = 0u32;
        let select = |m: &mut u32| unsafe {
            selecting(m);
            *m
        };
        assert_eq!(select(&mut mode), 0);
        let press = || {
            camera(true);
            camera(false);
        };
        press();
        assert_eq!(select(&mut mode), 1);
        press();
        assert!(on());
        assert_eq!(select(&mut mode), FIRST_PERSON);
        press();
        assert!(!on());
        assert_eq!(select(&mut mode), 0);
        assert_eq!(select(&mut mode), 0);
    }
}
