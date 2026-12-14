                                        use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

use crate::hostmem::Pool;

  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub(crate) enum Class {
              Cache = 0,
         Placeable,
         TitleDemand,
         Required,
}

 pub(crate) const CLASSES: [(Class, &str); 4] = [
    (Class::Cache, "cache"),
    (Class::Placeable, "placeable"),
    (Class::TitleDemand, "the title's streaming"),
    (Class::Required, "required"),
];

   pub(crate) fn class(pool: Pool) -> Class {
    match pool {
        Pool::Streamed | Pool::Geometry => Class::TitleDemand,
        Pool::Copies | Pool::Bind => Class::Placeable,
        Pool::Textures
        | Pool::FedHeap
        | Pool::RayTracing
        | Pool::FrameGen
        | Pool::Sharpen
        | Pool::Upload
        | Pool::ReadBack
        | Pool::Diagnostics
        | Pool::AliasPool => Class::Required,
    }
}

 static ASKED: AtomicU64 = AtomicU64::new(0);

   pub fn ask(budget: Option<u64>) {
    ASKED.store(budget.unwrap_or(0), Relaxed);
    if let Some(b) = budget {
        tracing::info!("card memory: budget {} MB (--card-budget); the lower of it and the system's holds", b >> 20);
    }
}

 #[derive(Debug, Clone, Copy)]
pub(crate) struct Figures {
         pub(crate) budget: u64,
         pub(crate) system: u64,
         pub(crate) used: u64,
}

impl Figures {
              pub(crate) fn target(&self) -> u64 {
        self.budget.saturating_sub((self.budget / 16).max(MARGIN_LEAST))
    }

                        pub(crate) fn reserve(&self) -> u64 {
        (self.budget / 16).clamp(RESERVE_LEAST, RESERVE_MOST)
    }
}

 const MARGIN_LEAST: u64 = 256 << 20;
 const RESERVE_LEAST: u64 = 256 << 20;
const RESERVE_MOST: u64 = 512 << 20;

 const HELD: Duration = Duration::from_millis(50);

  struct Look {
    frame: u64,
    at: Option<Instant>,
    figures: Option<Figures>,
    heaps: u64,
}

static LOOK: Mutex<Look> = Mutex::new(Look { frame: 0, at: None, figures: None, heaps: 0 });
       static ROOM_LOOK: AtomicU64 = AtomicU64::new(NO_FIGURES as u64);
  const ROOM_UNIT: u64 = 64 << 10;
const NO_FIGURES: u32 = u32::MAX;

   fn publish_room(word: &AtomicU64, room: Option<u64>) {
    let units = room.map_or(NO_FIGURES, |r| (r / ROOM_UNIT).min(u64::from(NO_FIGURES - 1)) as u32);
    let _ = word.fetch_update(std::sync::atomic::Ordering::Release, Relaxed, |w| {
        Some(((w >> 32).wrapping_add(1) & 0xFFFF_FFFF) << 32 | u64::from(units))
    });
}

  fn read_room(word: &AtomicU64) -> (u64, Option<u64>) {
    let w = word.load(std::sync::atomic::Ordering::Acquire);
    let units = w as u32;
    (w >> 32, (units != NO_FIGURES).then(|| u64::from(units) * ROOM_UNIT))
}

      pub(crate) fn room() -> (u64, Option<u64>) {
    read_room(&ROOM_LOOK)
}

 #[cfg(test)]
pub(crate) fn set_room(room: Option<u64>) {
    publish_room(&ROOM_LOOK, room);
}


   fn look() -> (Option<Figures>, u64) {
    let frame = crate::frame::current();
    let mut l = LOOK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if l.at.is_some_and(|at| l.frame == frame && at.elapsed() < HELD) {
        return (l.figures, l.heaps);
    }
    let asked = ASKED.load(Relaxed);
    l.figures = crate::host::host().and_then(|h| h.video_memory()).map(|[system, used, ..]| Figures {
        budget: if asked == 0 { system } else { system.min(asked) },
        system,
        used,
    });
    l.heaps = crate::texheap::bytes().map_or(0, |[heaps, _]| heaps);
    publish_room(&ROOM_LOOK, l.figures.map(|f| f.target().saturating_sub(f.used)));
    PLACED_SINCE.store(0, Relaxed);
    (l.frame, l.at) = (frame, Some(Instant::now()));
    add(LOOKS, 1);
    if l.figures.is_some_and(|f| f.used > f.target()) {
        add(LOOKS_OVER, 1);
    }
    (l.figures, l.heaps)
}

  pub(crate) fn figures() -> Option<Figures> {
    look().0
}

       static TEXTURE_DROP: AtomicU64 = AtomicU64::new(0);

 static TEXTURE_DROP_PLACED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

 pub fn ask_texture_drop(levels: u32) {
    let levels = levels.min(MOST_TEXTURE_DROP);
    if TEXTURE_DROP.swap(u64::from(levels), Relaxed) != u64::from(levels) {
        tracing::info!("card memory: streamed textures {levels} levels below the title's choice");
    }
}

  const MOST_TEXTURE_DROP: u32 = 2;

  pub fn texture_drop() -> u32 {
    TEXTURE_DROP.load(Relaxed) as u32
}

 pub fn texture_drop_placed() {
    TEXTURE_DROP_PLACED.store(true, Relaxed);
}

 pub fn texture_drop_status() -> String {
    if TEXTURE_DROP_PLACED.load(Relaxed) {
        String::new()
    } else {
        jaxe_core::i18n::text("status.texture_drop_inactive").to_owned()
    }
}

   pub(crate) fn may_grow(bytes: u64) -> bool {
    let (Some(f), at_look) = look() else { return true };
    let grown = crate::texheap::bytes().map_or(0, |[heaps, _]| heaps.saturating_sub(at_look));
    f.used + grown + bytes <= f.target()
}

       pub(crate) fn may_place(bytes: u64) -> bool {
    let Some(f) = figures() else { return true };
    reserve_placement(&PLACED_SINCE, f.used, place_limit(f), bytes)
}

fn place_limit(f: Figures) -> u64 {
    let tenths = if f.budget < SMALL_BUDGET { 8 } else { 9 };
    f.target().min(f.budget / 10 * tenths)
}

   const SMALL_BUDGET: u64 = 9 << 30;

   fn reserve_placement(placed: &AtomicU64, used: u64, limit: u64, bytes: u64) -> bool {
    placed
        .fetch_update(Relaxed, Relaxed, |current| {
            let next = current.checked_add(bytes)?;
            (next <= limit.checked_sub(used)?).then_some(next)
        })
        .is_ok()
}

#[cfg(test)]
mod placement_budget_tests {
    use super::*;

    #[test]
    fn only_one_racing_request_can_take_the_last_bytes() {
        let placed = AtomicU64::new(0);
        let barrier = std::sync::Barrier::new(8);
        let winners = std::thread::scope(|s| {
            let workers: Vec<_> = (0..8)
                .map(|_| {
                    s.spawn(|| {
                        barrier.wait();
                        reserve_placement(&placed, 16, 24, 8)
                    })
                })
                .collect();
            workers.into_iter().map(|w| usize::from(w.join().unwrap())).sum::<usize>()
        });
        assert_eq!(winners, 1);
        assert_eq!(placed.load(Relaxed), 8);
        assert!(!reserve_placement(&placed, 25, 24, 0));
        assert!(!reserve_placement(&placed, 0, u64::MAX, u64::MAX));
    }
}

     pub(crate) fn share_pool() -> bool {
    static ASKED: std::sync::LazyLock<Option<bool>> =
        std::sync::LazyLock::new(|| match std::env::var("JAXE_ALIAS_SHARE").as_deref() {
            Ok("1") => Some(true),
            Ok("0") => Some(false),
            _ => None,
        });
    static BY_BUDGET: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    ASKED.unwrap_or_else(|| match BY_BUDGET.get() {
        Some(&share) => share,
        None => figures().is_some_and(|f| *BY_BUDGET.get_or_init(|| f.budget < SHARE_UNDER)),
    })
}

      pub(crate) fn pack_copies() -> bool {
    static ASKED: std::sync::LazyLock<Option<bool>> =
        std::sync::LazyLock::new(|| match std::env::var("JAXE_PACK_COPIES").as_deref() {
            Ok("1") => Some(true),
            Ok("0") => Some(false),
            _ => None,
        });
    static BY_CARD: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    ASKED.unwrap_or_else(|| match BY_CARD.get() {
        Some(&pack) => pack,
        None => figures().is_some_and(|f| {
            *BY_CARD.get_or_init(|| packs_on(crate::host::host().is_some_and(|h| h.is_amd()), f.budget))
        }),
    })
}

  fn packs_on(amd: bool, budget: u64) -> bool {
    amd && budget < SHARE_UNDER
}

     const SHARE_UNDER: u64 = 17 << 30;

 static PLACED_SINCE: AtomicU64 = AtomicU64::new(0);

const LOOKS: usize = 0;
const LOOKS_OVER: usize = 1;
 pub(crate) const KEPT_DROPPED: usize = 2;
pub(crate) const KEPT_DROPPED_BYTES: usize = 3;
  pub(crate) const PAST_TARGET: usize = 4;
pub(crate) const OWN_HEAP: usize = 5;
   pub(crate) const PLACED: usize = 6;
pub(crate) const PLACED_SMALL: usize = 7;
pub(crate) const PLACED_SMALL_SAVED: usize = 8;
const COUNTS: usize = 9;

static COUNT: [AtomicU64; COUNTS] = [const { AtomicU64::new(0) }; COUNTS];

 pub(crate) fn add(what: usize, n: u64) {
    COUNT[what].fetch_add(n, Relaxed);
}

   pub(crate) fn line(a: &crate::hostmem::Account, kept: u64) -> String {
    let c: [u64; COUNTS] = std::array::from_fn(|i| COUNT[i].swap(0, Relaxed));
    let mb = |b: u64| b >> 20;
    let Some(f) = figures() else {
        return "; the card's budget: the system reports no figures, so nothing is bounded".to_owned();
    };
    let mut by = [0u64; CLASSES.len()];
    for (pool, bytes) in a.largest(crate::hostmem::Place::Card) {
        by[class(pool) as usize] += bytes;
    }
    let kept = kept.min(by[Class::TitleDemand as usize]);
    by[Class::TitleDemand as usize] -= kept;
    by[Class::Cache as usize] += kept + a.free[crate::hostmem::Place::Card as usize];
    let named: u64 = by.iter().sum();
    by[Class::Required as usize] += f.used.saturating_sub(named);
    let classes = CLASSES.iter().map(|&(class, name)| format!("{name} {}", mb(by[class as usize]))).collect::<Vec<_>>().join(", ");
    let heaps = crate::texheap::blocks().map_or(String::new(), |[blocks, pooled, all]| {
        format!(
            "; the streamed textures' heaps: {blocks} of {} MB, {} MB in heaps of one texture",
            mb(crate::texheap::BLOCK),
            mb(all.saturating_sub(pooled))
        )
    });
    format!(
        "; the card's budget: target {} of a budget of {}{}, the use {} it by {}; by class: {classes} (what no pool names \
         is with the required){heaps}; since the last line: {} of {} looks over the target, {} kept textures dropped for \
         it ({} MB), {} textures placed in a heap made past it, {} given a heap of their own; of {} streamed textures \
         placed {} on 4 KiB, {} MB less than at 64 KiB",
        mb(f.target()),
        mb(f.budget),
        if f.budget < f.system { " (--card-budget)" } else { "" },
        if f.used > f.target() { "over" } else { "under" },
        mb(f.used.abs_diff(f.target())),
        c[LOOKS_OVER],
        c[LOOKS],
        c[KEPT_DROPPED],
        mb(c[KEPT_DROPPED_BYTES]),
        c[PAST_TARGET],
        c[OWN_HEAP],
        c[PLACED],
        c[PLACED_SMALL],
        mb(c[PLACED_SMALL_SAVED]),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicBool;

    #[test]
    fn copies_are_packed_only_on_an_amd_card_under_the_share_line() {
        let gb = |n: u64| n << 30;
        assert!(packs_on(true, gb(6) + (512 << 20)));
        assert!(packs_on(true, SHARE_UNDER - 1));
        assert!(!packs_on(true, SHARE_UNDER));
        assert!(!packs_on(false, gb(6)));
    }

    #[test]
    fn small_cards_place_to_80_percent_large_to_90() {
        const GIB: u64 = 1 << 30;
        let f8 = Figures { budget: 7 * GIB, system: 7 * GIB, used: 0 };
        assert_eq!(f8.reserve(), (7 * GIB) / 16);
        assert_eq!(place_limit(f8), (7 * GIB) / 10 * 8);

        let f16 = Figures { budget: 15 * GIB, system: 15 * GIB, used: 0 };
        assert_eq!(f16.reserve(), RESERVE_MOST);
        assert_eq!(place_limit(f16), (15 * GIB) / 10 * 9);
        let busy16 = Figures { budget: 11_600 << 20, system: 15 * GIB, used: 0 };
        assert_eq!(place_limit(busy16), (11_600u64 << 20) / 10 * 9);
        const _: () = {
            assert!(16 * GIB < SHARE_UNDER);
            assert!(17 * GIB >= SHARE_UNDER);
        };
    }

    #[test]
    fn a_look_is_read_with_its_own_room() {
        let word = AtomicU64::new(NO_FIGURES as u64);
        assert_eq!(read_room(&word), (0, None));
        publish_room(&word, Some(300 << 20));
        assert_eq!(read_room(&word), (1, Some(300 << 20)));
        publish_room(&word, Some((1 << 20) + 1));
        assert_eq!(read_room(&word), (2, Some(1 << 20)));
        publish_room(&word, None);
        assert_eq!(read_room(&word), (3, None));
        publish_room(&word, Some(u64::MAX));
        assert_eq!(read_room(&word), (4, Some(u64::from(NO_FIGURES - 1) * ROOM_UNIT)));
        word.store((0xFFFF_FFFF << 32) | u64::from(NO_FIGURES), Relaxed);
        publish_room(&word, Some(ROOM_UNIT));
        assert_eq!(read_room(&word), (0, Some(ROOM_UNIT)));
    }

                   fn room_of(count: u64) -> u64 {
        (count % 4093 + 1) * ROOM_UNIT
    }

                             #[test]
    fn a_reader_never_pairs_one_looks_count_with_anothers_room() {
        static WORD: AtomicU64 = AtomicU64::new(NO_FIGURES as u64);
        static DONE: AtomicBool = AtomicBool::new(false);
        let readers: Vec<_> = (0..3)
            .map(|_| {
                std::thread::spawn(|| {
                    let (mut reads, mut last) = (0u64, 0u64);
                    while !DONE.load(Relaxed) {
                        let (count, room) = read_room(&WORD);
                        if count == 0 {
                            assert_eq!(room, None, "before the first look");
                        } else {
                            assert_eq!(room, Some(room_of(count)), "look {count} read with another look's room");
                        }
                        assert!(count >= last, "a look read before one already read");
                        last = count;
                        reads += 1;
                    }
                    reads
                })
            })
            .collect();
        for count in 1..=200_000 {
            publish_room(&WORD, Some(room_of(count)));
        }
        DONE.store(true, Relaxed);
        let reads: u64 = readers.into_iter().map(|r| r.join().expect("a reader held")).sum();
        assert!(reads > 0);
        assert_eq!(read_room(&WORD), (200_000, Some(room_of(200_000))));
    }
}
