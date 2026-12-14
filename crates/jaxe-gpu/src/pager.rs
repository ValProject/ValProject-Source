                                                                                                                        use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU8, AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};

 pub const PAGE: usize = 64 << 10;
const SLOT: usize = 4 << 10;
  const BIG: u64 = 61442;
 const MAX_ORDER: usize = 20;

  #[derive(Clone, Copy, Debug)]
pub struct Title {
              pub lock: usize,
    pub lock_fn: usize,
    pub unlock_fn: usize,
                   pub used: usize,
    pub budget: usize,
    pub starved: usize,
    pub peak: usize,
              pub categories: usize,
                   pub pause: usize,
}

      pub const STREAMING_PAUSE: u8 = 1 << 1;

    const LOAN_STEP: u64 = 64 << 20;

   const MENU_LOAN: u64 = 384 << 20;

 const CATEGORIES: usize = 10;

 static TITLE: OnceLock<Title> = OnceLock::new();
  static ASKED: AtomicU64 = AtomicU64::new(0);
  static OWN: AtomicU64 = AtomicU64::new(0);
static LOWERED: AtomicU64 = AtomicU64::new(0);
   static CEILING: AtomicU64 = AtomicU64::new(0);
  static CEILING_LOOK: AtomicU64 = AtomicU64::new(0);
 static LOANS: AtomicU64 = AtomicU64::new(0);
  static PAUSE_SAID: AtomicU8 = AtomicU8::new(0);
const SAID_LENT: u8 = 1;
const SAID_HELD: u8 = 2;
const SAID_MENU_LENT: u8 = 4;

static MENU_PAUSED: OnceLock<fn() -> bool> = OnceLock::new();
static MENU_LOOKED: AtomicU64 = AtomicU64::new(0);
static MENU_LOOKED_PAUSED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static MENU_LOOKED_FROM: OnceLock<std::time::Instant> = OnceLock::new();
#[cfg(test)]
static TEST_MENU_PAUSED: AtomicU8 = AtomicU8::new(0);

  pub fn set_menu_paused_probe(probe: fn() -> bool) {
    let _ = MENU_PAUSED.set(probe);
}

 fn menu_paused_now() -> bool {
    #[cfg(test)]
    match TEST_MENU_PAUSED.load(Relaxed) {
        1 => return false,
        2 => return true,
        _ => {}
    }
    let Some(probe) = MENU_PAUSED.get() else {
        return false;
    };
    let ms = MENU_LOOKED_FROM.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64 + 1;
    let last = MENU_LOOKED.load(Relaxed);
    if last != 0 && ms < last + 200 {
        return MENU_LOOKED_PAUSED.load(Relaxed);
    }
    MENU_LOOKED.store(ms, Relaxed);
    let paused = probe();
    MENU_LOOKED_PAUSED.store(paused, Relaxed);
    paused
}
  static IN_FLIGHT: OnceLock<fn(usize, usize) -> bool> = OnceLock::new();
 static ARENA: [AtomicUsize; 2] = [AtomicUsize::new(0), AtomicUsize::new(0)];
  static RESERVED: AtomicUsize = AtomicUsize::new(0);

      pub(crate) fn meets_window(at: u64, len: u64) -> bool {
    let (base, size) = (ARENA[0].load(Relaxed) as u64, RESERVED.load(Relaxed) as u64);
    size != 0 && at < base + size && base < at.saturating_add(len.max(1))
}

 pub(crate) fn in_arena(at: usize, len: usize) -> bool {
    let (base, size) = (ARENA[0].load(Relaxed), ARENA[1].load(Relaxed));
    size != 0 && at >= base && at.checked_add(len).is_some_and(|end| end <= base + size)
}

    pub fn install(title: Title, in_flight: fn(usize, usize) -> bool, budget: Option<u64>) {
    let _ = TITLE.set(title);
    let _ = IN_FLIGHT.set(in_flight);
    ASKED.store(budget.unwrap_or(0), Relaxed);
}

                     fn lower_budget() {
    let t = title();
    let own = unsafe { (t.budget as *const u64).read_volatile() };
    let mut asked = ASKED.load(Relaxed) & !0xFFFF;
    let physical = crate::host::host().map_or(0, |h| h.adapter_memory());
    if asked == 0 && auto::on() && own != 0 {
        asked = auto::floor(own & !0xFFFF);
        let process = crate::cardmem::figures().map_or(0, |f| f.budget);
        let cap = small_card_cap(physical, process);
        if cap < asked {
            tracing::info!(card_mb = physical >> 20, from_mb = asked >> 20, to_mb = cap >> 20, "streamed memory: a card under 10 GB starts the pool at a third of its memory");
            asked = cap;
        }
    }
    if asked == 0 {
        return;
    }
    if own != 0 && asked >= own & !0xFFFF && auto::on() {
        for i in 0..CATEGORIES {
            CATEGORY_OWN[i].store(unsafe { ((t.categories + i * 8) as *const u64).read_volatile() }, Relaxed);
        }
        OWN.store(own, Relaxed);
        LOWERED.store(asked, Relaxed);
        start_management(own, asked, physical);
        return;
    }
    if own == 0 || asked >= own {
        tracing::warn!(
            asked_mb = asked >> 20,
            title_mb = own >> 20,
            "streamed memory: the budget asked for (--stream-budget) is not below the title's, which stays"
        );
        return;
    }
    let mut categories = [[0u64; 2]; CATEGORIES];
    for (i, c) in categories.iter_mut().enumerate() {
        let at = (t.categories + i * 8) as *mut u64;
        unsafe {
            c[0] = at.read_volatile();
            c[1] = scaled(c[0], asked, own);
            at.write_volatile(c[1]);
        }
    }
    unsafe { (t.budget as *mut u64).write_volatile(asked) };
    OWN.store(own, Relaxed);
    LOWERED.store(asked, Relaxed);
    for (i, c) in categories.iter().enumerate() {
        CATEGORY_OWN[i].store(c[0], Relaxed);
    }
    start_management(own, asked, physical);
    let mb = |i: usize| categories.iter().map(|c| format!("{:.1}", c[i] as f64 / 1048576.0)).collect::<Vec<_>>().join(", ");
    tracing::info!(
        "streamed memory: the title's pool budget lowered from {} MB to {} MB (--stream-budget), its category budgets from {} MB to {} MB",
        own >> 20,
        asked >> 20,
        mb(0),
        mb(1)
    );
}

fn is_small_card(physical: u64) -> bool {
    physical != 0 && physical < 10 << 30
}

fn manage_dynamically(auto_on: bool, physical: u64) -> bool {
    auto_on && !is_small_card(physical)
}

fn auto_ceiling(own: u64, floor: u64, physical: u64) -> u64 {
    let own = own & !0xFFFF;
    if physical == 0 || physical >= (14 << 30) {
        return own;
    }
    (physical / 3).max(floor).min(own) & !0xFFFF
}

fn start_management(own: u64, asked: u64, physical: u64) {
    if manage_dynamically(auto::on(), physical) {
        let floor = auto::floor(asked);
        auto::start(own, floor, auto_ceiling(own, floor, physical));
    } else if is_small_card(physical) && auto::on() {
        tracing::info!(
            card_mb = physical >> 20,
            pool_mb = asked >> 20,
            "streamed memory: card under 10 GB keeps a fixed pool budget (JAXE_STREAM_AUTO does not grow it)"
        );
    }
}

     const SMALL_CATEGORY: u64 = 64 << 20;

 fn scaled(c: u64, to: u64, own: u64) -> u64 {
    if c <= SMALL_CATEGORY || own == 0 {
        return c;
    }
    ((u128::from(c) * u128::from(to) / u128::from(own)) as u64) & !0xFFFF
}

    fn small_card_cap(physical: u64, process: u64) -> u64 {
    if !is_small_card(physical) {
        return u64::MAX;
    }
    let base = if process == 0 { physical } else { process.min(physical) };
    let floor = (physical / 4).min(1536 << 20);
    (base / 3).max(floor).min(physical / 3) & !0xFFFF
}

 static CATEGORY_OWN: [AtomicU64; CATEGORIES] = [const { AtomicU64::new(0) }; CATEGORIES];

       mod auto {
    use super::*;

    pub(super) const STEP: u64 = 256 << 20;
    pub(super) const HEADROOM: u64 = 2 << 30;
    pub(super) const GROW_TICKS: u32 = 5;
    const TICK: std::time::Duration = std::time::Duration::from_secs(2);

    pub(super) fn on() -> bool {
        std::env::var("JAXE_STREAM_AUTO").is_ok_and(|v| matches!(v.trim(), "1" | "on"))
    }

              pub(super) fn floor(start: u64) -> u64 {
        std::env::var("JAXE_STREAM_FLOOR_MB")
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .map_or(start, |mb| (mb << 20).min(start))
            & !0xFFFF
    }

                                       pub(super) fn next(now: u64, own: u64, floor: u64, pool_used: u64, used: u64, target: u64) -> u64 {
        let floor = floor.min(own);
        let to = if used > target {
            now.saturating_sub(used - target + STEP).max(floor)
        } else if pool_used + STEP >= now && used + HEADROOM < target {
            (now + STEP).min(own)
        } else {
            now
        };
        to & !0xFFFF
    }

         fn pool_used() -> u64 {
        unsafe { (title().used as *const u64).read_volatile() }
    }

         fn rescale(own: u64, to: u64) {
        let t = title();
        for (i, c) in CATEGORY_OWN.iter().enumerate() {
            let v = scaled(c.load(Relaxed), to, own);
            unsafe { ((t.categories + i * 8) as *mut u64).write_volatile(v) };
        }
    }

    fn in_pause() -> bool {
        let streaming = TITLE.get().is_some_and(|t| {
            t.pause != 0 && unsafe { (t.pause as *const u8).read_volatile() } & STREAMING_PAUSE != 0
        });
        streaming || menu_paused_now()
    }

    pub(super) fn start(own: u64, floor: u64, ceiling: u64) {
        if !on() || own == 0 {
            return;
        }
        tracing::info!(
            own_mb = own >> 20,
            floor_mb = floor >> 20,
            ceiling_mb = ceiling >> 20,
            start_mb = LOWERED.load(Relaxed) >> 20,
            "streamed memory: the pool budget follows the card's memory (JAXE_STREAM_AUTO)"
        );
        let _ = std::thread::Builder::new().name("jaxe-stream-auto".into()).spawn(move || {
            let mut full_ticks: u32 = 0;
            loop {
                std::thread::sleep(TICK);
                let Some(f) = crate::cardmem::figures() else { continue };
                let now = LOWERED.load(Relaxed);
                let candidate = next(now, ceiling, floor, pool_used(), f.used, f.target());
                let to = if candidate < now {
                    full_ticks = 0;
                    candidate
                } else if candidate > now {
                    if in_pause() {
                        full_ticks = 0;
                        continue;
                    }
                    full_ticks += 1;
                    if full_ticks < GROW_TICKS {
                        continue;
                    }
                    full_ticks = 0;
                    candidate
                } else {
                    full_ticks = 0;
                    continue;
                };
                rescale(own, to);
                LOWERED.store(to, Relaxed);
                tracing::info!(
                    from_mb = now >> 20,
                    to_mb = to >> 20,
                    card_used_mb = f.used >> 20,
                    card_target_mb = f.target() >> 20,
                    "streamed memory: pool budget moved with the card's memory (JAXE_STREAM_AUTO)"
                );
            }
        });
    }
}

  pub fn open(base: usize, len: usize) {
    let pages = (len / PAGE) as u32;
    RESERVED.store(len, Relaxed);
    ARENA[0].store(base, Relaxed);
    ARENA[1].store(pages as usize * PAGE, Relaxed);
    *state() = Some(State::new(base, pages));
    lower_budget();
    tracing::debug!(
        base = format_args!("{base:#x}"),
        len = format_args!("{:#x}", pages as usize * PAGE),
        "streamed memory: the layer's allocator serves the pager's hand-outs from this arena (both of the pager's \
         windows)"
    );
    crate::rt::window_opened(base as u64, len as u64);
}

  pub fn not_reserved(len: usize) {
    tracing::error!(
        len = format_args!("{len:#x}"),
        "streamed memory: the arena could not be reserved; the pager's windows stay unset"
    );
}

fn title() -> &'static Title {
    TITLE.get().expect("the allocator is installed before the title runs")
}

 struct Locked(&'static Title);

impl Locked {
    fn take() -> Locked {
        let t = title();
        let lock: extern "system" fn(usize) = unsafe { std::mem::transmute(t.lock_fn) };
        lock(t.lock);
        Locked(t)
    }
}

impl Drop for Locked {
    fn drop(&mut self) {
        let unlock: extern "system" fn(usize) = unsafe { std::mem::transmute(self.0.unlock_fn) };
        unlock(self.0.lock);
    }
}

impl Locked {
    fn used(&self) -> u64 {
        unsafe { (self.0.used as *const u64).read_volatile() }
    }
    fn set_used(&self, v: u64) {
        unsafe { (self.0.used as *mut u64).write_volatile(v) }
    }
    fn budget(&self) -> u64 {
        unsafe { (self.0.budget as *const u64).read_volatile() }
    }
    fn starve(&self) {
        unsafe { (self.0.starved as *mut u8).write_volatile(1) }
    }
    fn peak(&self) {
        let used = self.used();
        unsafe {
            let peak = self.0.peak as *mut u64;
            if peak.read_volatile() < used {
                peak.write_volatile(used);
            }
        }
    }
    fn set_budget(&self, v: u64) {
        unsafe { (self.0.budget as *mut u64).write_volatile(v) }
    }
                   fn streaming_pause(&self) -> bool {
        if !stream_loan_on() {
            return false;
        }
        self.0.pause != 0 && unsafe { (self.0.pause as *const u8).read_volatile() } & STREAMING_PAUSE != 0
    }

              fn menu_paused(&self) -> bool {
        stream_loan_on() && menu_paused_now()
    }

                                                      fn lend(&self, asked: u64) -> bool {
        #[cfg(test)]
        tests::at_lend();
        let pause = self.settle();
        let Some(need) = self.used().checked_add(asked) else {
            return false;
        };
        if need <= self.budget() {
            return true;
        }
        let mb = |b: u64| b >> 20;
        let (ceiling, menu, room) = match pause {
            Pause::Off => return false,
            Pause::Streaming { ceiling, room } => (ceiling, false, room),
            Pause::Menu { ceiling } => (ceiling, true, 0),
        };
        let Some(to) = loan(self.used(), asked, self.budget(), ceiling) else {
            return false;
        };
        if menu {
            if PAUSE_SAID.fetch_or(SAID_MENU_LENT, Relaxed) & SAID_MENU_LENT == 0 {
                tracing::info!(
                    budget_mb = mb(self.budget()),
                    ceiling_mb = mb(ceiling),
                    "streamed memory: the title is on a menu or the map with its pool full at {} MB: hand-outs past \
                     the budget are lent up to {} MB",
                    mb(self.used()),
                    mb(ceiling)
                );
            }
        } else if PAUSE_SAID.fetch_or(SAID_LENT, Relaxed) & SAID_LENT == 0 {
            tracing::info!(
                budget_mb = mb(self.budget()),
                own_mb = mb(OWN.load(Relaxed)),
                card_room_mb = mb(room),
                "streamed memory: the title holds the game for the streaming around a point and its pool is full at \
                 {} MB: hand-outs past the budget are lent in this pause up to {} MB, its use and the card's room \
                 (so that it does not take the pool for deadlocked)",
                mb(self.used()),
                mb(ceiling)
            );
        }
        self.set_budget(to);
        LOANS.fetch_add(1, Relaxed);
        true
    }

                                                           fn pause_ceiling(&self, look: u64, room: u64) -> u64 {
        let ceiling = CEILING.load(Relaxed);
        if ceiling != 0 && CEILING_LOOK.load(Relaxed) == look {
            return ceiling;
        }
        let used = self.used();
        let fresh = loan_ceiling(used, OWN.load(Relaxed), Some(room));
        let ceiling = if ceiling == 0 { fresh } else { ceiling.min(fresh).max(used) };
        CEILING.store(ceiling, Relaxed);
        CEILING_LOOK.store(look, Relaxed);
        ceiling
    }

         fn loans(&self) -> (u64, u64) {
        (self.budget(), LOANS.load(Relaxed))
    }

                                       fn unlend(&self, before: (u64, u64)) {
        LOANS.store(before.1, Relaxed);
        if self.budget() != before.0 {
            self.set_budget(before.0.max(self.used().saturating_add(0xFFFF) & !0xFFFF));
        }
    }

                                                                                    fn settle(&self) -> Pause {
        let lowered = LOWERED.load(Relaxed);
        if lowered == 0 {
            return Pause::Off;
        }
        let budget = self.budget();
        let mb = |b: u64| b >> 20;
        if !self.streaming_pause() {
            if self.menu_paused() {
                CEILING.store(0, Relaxed);
                let own = OWN.load(Relaxed);
                let used_up = self.used().saturating_add(0xFFFF) & !0xFFFF;
                let ceiling = (lowered.saturating_add(MENU_LOAN).min(own) & !0xFFFF).max(used_up);
                if budget > ceiling {
                    self.set_budget(repaid(budget, ceiling, self.used()));
                }
                return Pause::Menu { ceiling };
            }
            if CEILING.load(Relaxed) == 0 && budget == lowered && PAUSE_SAID.load(Relaxed) == 0 {
                return Pause::Off;
            }
            CEILING.store(0, Relaxed);
            if PAUSE_SAID.swap(0, Relaxed) != 0 {
                tracing::info!(
                    loans = LOANS.load(Relaxed),
                    "streamed memory: the title's streaming pause is over with the budget at {} MB (in use {} MB); \
                     it goes back to {} MB{}",
                    mb(budget),
                    mb(self.used()),
                    mb(lowered),
                    if budget > lowered { " as the use falls" } else { "" }
                );
            }
            let to = if budget < lowered { lowered } else { repaid(budget, lowered, self.used()) };
            if to != budget {
                self.set_budget(to);
                if budget > lowered && to == lowered {
                    tracing::info!("streamed memory: the budget lent is back at {} MB", mb(lowered));
                }
            }
            return Pause::Off;
        }
        let (look, room) = crate::cardmem::room();
        let room = room.unwrap_or(0);
        let ceiling = self.pause_ceiling(look, room);
        let used = self.used();
        let held = (ceiling & !0xFFFF).max(used.saturating_add(0xFFFF) & !0xFFFF);
        if budget > held {
            self.set_budget(held);
            if held < lowered && PAUSE_SAID.fetch_or(SAID_HELD, Relaxed) & SAID_HELD == 0 {
                tracing::info!(
                    card_room_mb = mb(room),
                    "streamed memory: the title holds the game for the streaming around a point with {} MB of its \
                     pool in use: its budget stands at {} MB in this pause, under the {} MB asked for, so that the \
                     pool does not grow past the card's room",
                    mb(used),
                    mb(held),
                    mb(lowered)
                );
            }
        }
        Pause::Streaming { ceiling, room }
    }
}

  #[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Pause {
         Off,
              Streaming { ceiling: u64, room: u64 },
              Menu { ceiling: u64 },
}

        fn loan(used: u64, asked: u64, budget: u64, ceiling: u64) -> Option<u64> {
    let ceiling = ceiling & !0xFFFF;
    let need = used.checked_add(asked)?;
    (need <= ceiling).then(|| (need.saturating_add(LOAN_STEP) & !0xFFFF).max(budget).min(ceiling))
}

                 fn loan_ceiling(used: u64, own: u64, room: Option<u64>) -> u64 {
    let _ = room;
    (own & !0xFFFF).max(used)
}

   fn repaid(budget: u64, lowered: u64, used: u64) -> u64 {
    budget.min(lowered.max(used.saturating_add(0xFFFF) & !0xFFFF))
}

 #[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
         Cpu,
         Gpu,
}

#[derive(Clone, Copy, Debug)]
struct Block {
    order: u8,
    kind: Kind,
         committed: u32,
}

  #[derive(Clone, Copy, Debug)]
struct Small {
    gpu: bool,
    used: u16,
}

  fn longest_free(used: u16) -> (u32, u32) {
    let (mut best, mut at, mut run) = ((0, 0), 0, 0);
    for slot in 0..16 {
        if used >> slot & 1 == 0 {
            if run == 0 {
                at = slot;
            }
            run += 1;
            if run > best.1 {
                best = (at, run);
            }
        } else {
            run = 0;
        }
    }
    best
}

 fn first_fit(used: u16, n: u32) -> Option<u32> {
    let mask = ((1u32 << n) - 1) as u16;
    (0..=16 - n).find(|&slot| used & (mask << slot) == 0)
}

  struct Buddy {
    free: Vec<BTreeSet<u32>>,
}

impl Buddy {
    fn new(pages: u32) -> Buddy {
        let mut free = vec![BTreeSet::new(); MAX_ORDER + 1];
        let mut at = 0u32;
        while at < pages {
            let order = (0..=MAX_ORDER as u32)
                .rev()
                .find(|&k| at % (1 << k) == 0 && at as u64 + (1u64 << k) <= pages as u64)
                .unwrap_or(0);
            free[order as usize].insert(at);
            at += 1 << order;
        }
        Buddy { free }
    }

         fn take(&mut self, order: usize) -> Option<u32> {
        let (mut k, at) =
            (order..=MAX_ORDER).filter_map(|k| Some((k, *self.free[k].first()?))).min_by_key(|&(_, at)| at)?;
        self.free[k].remove(&at);
        while k > order {
            k -= 1;
            self.free[k].insert(at + (1 << k));
        }
        Some(at)
    }

    fn give(&mut self, mut at: u32, mut order: usize) {
        while order < MAX_ORDER {
            let buddy = at ^ (1 << order);
            if !self.free[order].remove(&buddy) {
                break;
            }
            at = at.min(buddy);
            order += 1;
        }
        self.free[order].insert(at);
    }
}

  fn order_for(bytes: u64) -> usize {
    let pages = bytes.div_ceil(PAGE as u64).max(1);
    pages.next_power_of_two().trailing_zeros() as usize
}

fn round64k(bytes: u64) -> u64 {
    bytes.wrapping_add(0xFFFF) & !0xFFFF
}

struct State {
    base: usize,
    pages: u32,
    buddy: Buddy,
         blocks: BTreeMap<u32, Block>,
              small: BTreeMap<u32, Small>,
    runs: [[BTreeSet<u32>; 17]; 2],
                   resting: Vec<(u32, usize, u32)>,
              counted: u64,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn state() -> std::sync::MutexGuard<'static, Option<State>> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

impl State {
    fn new(base: usize, pages: u32) -> State {
        State {
            base,
            pages,
            buddy: Buddy::new(pages),
            blocks: BTreeMap::new(),
            small: BTreeMap::new(),
            runs: std::array::from_fn(|_| std::array::from_fn(|_| BTreeSet::new())),
            resting: Vec::new(),
            counted: 0,
        }
    }

    fn address(&self, page: u32) -> usize {
        self.base + page as usize * PAGE
    }

         fn page_of(&self, address: usize) -> Option<u32> {
        let off = address.checked_sub(self.base)?;
        let page = (off / PAGE) as u32;
        (page < self.pages).then_some(page)
    }

                   fn written(&self, page: u32, order: usize) -> bool {
        let Some(f) = IN_FLIGHT.get() else { return false };
        let started = std::time::Instant::now();
        let written = f(self.address(page), PAGE << order);
        add(IN_FLIGHT_ASKS, 1);
        add(IN_FLIGHT_NS, started.elapsed().as_nanos() as u64);
        written
    }

                   fn give(&mut self, page: u32, order: usize, committed: u32) {
        if self.written(page, order) {
            self.resting.push((page, order, committed));
            add(RESTED, 1);
        } else {
            self.decommit(page, committed);
            self.buddy.give(page, order);
        }
    }

         fn settle(&mut self) {
        if self.resting.is_empty() {
            return;
        }
        let resting = std::mem::take(&mut self.resting);
        for (page, order, committed) in resting {
            if self.written(page, order) {
                self.resting.push((page, order, committed));
            } else {
                self.decommit(page, committed);
                self.buddy.give(page, order);
            }
        }
    }

              fn commit(&self, page: u32, pages: u32) -> bool {
        use windows_sys::Win32::System::Memory::{MEM_COMMIT, PAGE_READWRITE, VirtualAlloc};
        let _zone = jaxe_tracy::zone_fine!("streamed: arena pages committed");
        let started = std::time::Instant::now();
        let (at, len) = (self.address(page), pages as usize * PAGE);
        let done = unsafe { VirtualAlloc(at as *const _, len, MEM_COMMIT, PAGE_READWRITE) };
        add(SYSTEM_NS, started.elapsed().as_nanos() as u64);
        if done.is_null() {
            tracing::error!(
                at = format_args!("{at:#x}"),
                len = format_args!("{len:#x}"),
                error = std::io::Error::last_os_error().to_string(),
                "streamed memory: the host refused to commit pages of the arena; the hand-out is refused"
            );
            return false;
        }
        add(COMMITS, 1);
        COMMITTED.fetch_add(len as u64, Relaxed);
        true
    }

                        fn decommit(&self, page: u32, pages: u32) {
        use windows_sys::Win32::System::Memory::{MEM_DECOMMIT, VirtualFree};
        let _zone = jaxe_tracy::zone_fine!("streamed: arena pages decommitted");
        let started = std::time::Instant::now();
        let (at, len) = (self.address(page), pages as usize * PAGE);
        let done = unsafe { VirtualFree(at as *mut _, len, MEM_DECOMMIT) } != 0;
        add(SYSTEM_NS, started.elapsed().as_nanos() as u64);
        if !done {
            tracing::error!(
                at = format_args!("{at:#x}"),
                len = format_args!("{len:#x}"),
                error = std::io::Error::last_os_error().to_string(),
                "streamed memory: the host refused to decommit pages of the arena; they stay committed"
            );
            return;
        }
        add(DECOMMITS, 1);
        COMMITTED.fetch_sub(len as u64, Relaxed);
    }

              fn block(&mut self, bytes: u64, kind: Kind) -> Option<usize> {
        let order = order_for(bytes);
        self.settle();
        let Some(page) = self.buddy.take(order) else {
            add(REFUSED_ROOM, 1);
            return None;
        };
        let committed = (round64k(bytes) / PAGE as u64) as u32;
        if !self.commit(page, committed) {
            self.buddy.give(page, order);
            add(REFUSED_ROOM, 1);
            return None;
        }
        self.blocks.insert(page, Block { order: order as u8, kind, committed });
        self.counted += round64k(bytes);
        Some(self.address(page))
    }

              fn unblock(&mut self, address: usize, bytes: u64, kind: Kind, what: &str) -> Option<Block> {
        let page = self.page_of(address).filter(|&p| self.address(p) == address);
        let Some((page, b)) = page.and_then(|p| Some((p, *self.blocks.get(&p)?))) else {
            breach(format_args!("{what}: {address:#x}+{bytes:#x} is no block handed out; nothing is given back"));
            return None;
        };
        if b.kind != kind || (PAGE << b.order) < round64k(bytes) as usize {
            breach(format_args!(
                "{what}: {address:#x}+{bytes:#x} does not match the block handed out there ({:?}, {:#x} bytes); \
                 nothing is given back",
                b.kind,
                PAGE << b.order
            ));
            return None;
        }
        self.blocks.remove(&page);
        self.give(page, b.order as usize, b.committed);
        self.counted = self.counted.saturating_sub(round64k(bytes));
        crate::pieces::released(address, PAGE << b.order);
        crate::rt::released(address, PAGE << b.order);
        Some(b)
    }

    fn index(&mut self, page: u32, s: Small, on: bool) {
        let run = if s.used == u16::MAX { 0 } else { longest_free(s.used).1 } as usize;
        if run == 0 {
            return;
        }
        let set = &mut self.runs[usize::from(s.gpu)][run];
        if on {
            set.insert(page);
        } else {
            set.remove(&page);
        }
    }

    fn set_small(&mut self, page: u32, s: Small) {
        if let Some(old) = self.small.insert(page, s) {
            self.index(page, old, false);
        }
        self.index(page, s, true);
    }

                   fn slots(&mut self, t: &Locked, n: u32, gpu: bool) -> Option<usize> {
        if n <= 15 {
            let found = (n as usize..=16)
                .filter_map(|run| self.runs[usize::from(gpu)][run].first().copied())
                .min();
            if let Some(page) = found {
                let mut s = self.small[&page];
                let slot = first_fit(s.used, n).expect("a page indexed by its longest free run has it");
                s.used |= (((1u32 << n) - 1) as u16) << slot;
                self.set_small(page, s);
                return Some(self.address(page) + slot as usize * SLOT);
            }
        }
        if t.used() >= t.budget() && !t.lend(PAGE as u64) {
            add(REFUSED_BUDGET, 1);
            return None;
        }
        self.settle();
        let Some(page) = self.buddy.take(0) else {
            add(REFUSED_ROOM, 1);
            return None;
        };
        if !self.commit(page, 1) {
            self.buddy.give(page, 0);
            add(REFUSED_ROOM, 1);
            return None;
        }
        t.set_used(t.used() + PAGE as u64);
        self.counted += PAGE as u64;
        self.set_small(page, Small { gpu, used: ((1u32 << n) - 1) as u16 });
        add(SMALL_PAGES, 1);
        Some(self.address(page))
    }

                        fn unslot(&mut self, t: &Locked, address: usize, n: u32, what: &str) {
        let Some(page) = self.page_of(address) else {
            breach(format_args!("{what}: {address:#x} is outside the arena; nothing is given back"));
            return;
        };
        let slot = ((address - self.address(page)) / SLOT) as u32;
        if n == 0 || slot + n > 16 || address % SLOT != 0 {
            breach(format_args!(
                "{what}: {n} slots from {address:#x} do not lie in one small page; nothing is given back"
            ));
            return;
        }
        if !self.small.contains_key(&page) {
            match self.blocks.get(&page) {
                Some(b) if b.order == 0 => {
                    let gpu = b.kind == Kind::Gpu;
                    self.blocks.remove(&page);
                    self.set_small(page, Small { gpu, used: u16::MAX });
                    add(MADE_SMALL, 1);
                }
                _ => {
                    breach(format_args!(
                        "{what}: {n} slots from {address:#x}, a page that is no small page; nothing is given back"
                    ));
                    return;
                }
            }
        }
        let mut s = self.small[&page];
        let mask = (((1u32 << n) - 1) as u16) << slot;
        if s.used & mask != mask {
            breach(format_args!(
                "{what}: {n} slots from {address:#x}, of which some were not handed out (page {:#06x}); nothing is \
                 given back",
                s.used
            ));
            return;
        }
        s.used &= !mask;
        crate::pieces::released(address, (n as usize) << 12);
        crate::rt::released(address, (n as usize) << 12);
        if s.used != 0 {
            self.set_small(page, s);
            return;
        }
        self.index(page, self.small[&page], false);
        self.small.remove(&page);
        self.give(page, 0, 1);
        t.set_used(t.used().wrapping_sub(PAGE as u64));
        self.counted = self.counted.saturating_sub(PAGE as u64);
        add(SMALL_EMPTIED, 1);
        let at = self.address(page);
        crate::texevents::unmapped(at, PAGE);
    }
}

     unsafe fn chunk(map: *mut u8, i: usize) -> *mut u64 {
    unsafe { map.add(16 + 24 * i).cast::<u64>() }
}

        pub unsafe fn alloc_map(map: *mut u8) -> bool {
    let t = Locked::take();
    let done = unsafe { alloc_map_locked(&t, map) };
    t.settle();
    done
}

    unsafe fn alloc_map_locked(t: &Locked, map: *mut u8) -> bool {
    let (virtuals, physicals) = unsafe { (usize::from(map.read()), usize::from(map.add(1).read())) };
    let count = virtuals + physicals;
    let size = |i: usize| unsafe { chunk(map, i).add(2).read_unaligned() };
    let (mut slots, mut blocks) = (0u32, 0u64);
    for i in 0..count {
        let s = size(i);
        if s.wrapping_add(4095) < 0x10000 {
            slots = slots.wrapping_add((s.wrapping_add(4095) & 0xF000) as u32);
        } else {
            blocks = blocks.wrapping_add(round64k(s));
        }
    }
    let total = blocks.wrapping_add(u64::from(slots.wrapping_add(0xFFFF) & 0xFFFF_0000));
    t.settle();
    let before = t.loans();
    if t.used().wrapping_add(total) > t.budget() && !t.lend(total) {
        t.unlend(before);
        t.starve();
        add(REFUSED_BUDGET, 1);
        return false;
    }
    let mut g = state();
    let Some(st) = g.as_mut() else {
        t.unlend(before);
        breach(format_args!("a resource map's hand-out before the arena was opened; it is refused"));
        return false;
    };
    let mut done = 0;
    for i in 0..count {
        let s = size(i);
        let gpu = i >= virtuals;
        let at = if s < BIG {
            st.slots(t, slots_for(s), gpu)
        } else {
            st.block(round64k(s), if gpu { Kind::Gpu } else { Kind::Cpu })
        };
        let Some(at) = at else { break };
        unsafe { chunk(map, i).add(1).write_unaligned(at as u64) };
        done += 1;
    }
    if done < count {
        for i in (0..done).rev() {
            let s = size(i);
            let at = unsafe { chunk(map, i).add(1).read_unaligned() } as usize;
            if s < BIG {
                st.unslot(t, at, slots_for(s), "a refused map's hand-out back");
            } else {
                let kind = if i >= virtuals { Kind::Gpu } else { Kind::Cpu };
                let _ = st.unblock(at, round64k(s), kind, "a refused map's hand-out back");
            }
        }
        t.unlend(before);
        add(REFUSED_MAPS, 1);
        return false;
    }
    for i in 0..count {
        let s = size(i);
        let gpu = i >= virtuals;
        if s >= BIG {
            t.set_used(t.used().wrapping_add(round64k(s)));
            add(if gpu { BLOCKS_GPU } else { BLOCKS_CPU }, 1);
        } else {
            add(if gpu { SLOTS_GPU } else { SLOTS_CPU }, 1);
        }
    }
    t.peak();
    unsafe { map.add(8).cast::<u64>().write_unaligned(map.add(24).cast::<u64>().read_unaligned()) };
    true
}

  fn slots_for(size: u64) -> u32 {
    (size.wrapping_add(4095) >> 12).clamp(1, 16) as u32
}

       pub unsafe fn free_map(map: *mut u8) {
    let t = Locked::take();
    let (mut virtuals, physicals, kept) =
        unsafe { (usize::from(map.read()), usize::from(map.add(1).read()), map.add(2).cast::<u16>().read_unaligned()) };
    let field = |i: usize, f: usize| unsafe { chunk(map, i).add(f).read_unaligned() };
    let mut g = state();
    let Some(st) = g.as_mut() else {
        breach(format_args!("a resource map's release before the arena was opened; nothing is given back"));
        return;
    };
    let first_physical = virtuals;
    if kept != 0 && virtuals != 0 {
        let i = virtuals - 1;
        let (at, size) = (field(i, 1) as usize, field(i, 2));
        trim(st, &t, at, size, kept);
        virtuals -= 1;
    } else if kept != 0 {
        breach(format_args!("a map with a page count and no virtual chunk; the count is not read"));
    }
    if kept != 0 && physicals != 0 {
        breach(format_args!(
            "a map with a page count and {physicals} physical chunks: the title's release walks its chunks from the \
             first to one before the last, as here"
        ));
    }
    for i in 0..virtuals + physicals {
        let (at, size) = (field(i, 1) as usize, field(i, 2));
        let gpu = i >= first_physical;
        if size < BIG {
            st.unslot(&t, at, slots_for(size), "a map's small chunk");
            add(if gpu { FREED_SLOTS_GPU } else { FREED_SLOTS_CPU }, 1);
            continue;
        }
        let bytes = round64k(size);
        if st.unblock(at, bytes, if gpu { Kind::Gpu } else { Kind::Cpu }, "a map's chunk").is_none() {
            continue;
        }
        t.set_used(t.used().wrapping_sub(bytes));
        add(if gpu { FREED_GPU } else { FREED_CPU }, 1);
        if gpu {
            crate::texevents::unmapped(at, bytes as usize);
        }
    }
    t.settle();
}

    fn trim(st: &mut State, t: &Locked, at: usize, size: u64, kept: u16) {
    add(TRIMS, 1);
    let keep = (u64::from(kept) << 12).wrapping_add(0xFFFF) & 0x1FFF_0000;
    let gone = (size.wrapping_add(4095) & !0xFFFF).wrapping_sub(keep);
    if size >= BIG {
        let Some(page) = st.page_of(at).filter(|&p| st.address(p) == at) else {
            breach(format_args!("a trim of {at:#x}+{size:#x}, which is no block; nothing is given back"));
            return;
        };
        let Some(b) = st.blocks.get(&page).copied() else {
            breach(format_args!("a trim of {at:#x}+{size:#x}, which is no block; nothing is given back"));
            return;
        };
        if b.order != 0 || gone != 0 {
            breach(format_args!(
                "a trim of {at:#x}+{size:#x} to {kept} slots, a block of {} pages: not a shape the title makes; the \
                 chunk is kept whole",
                1u32 << b.order
            ));
            return;
        }
        if kept & 0xF != 0 {
            st.unslot(t, at + (usize::from(kept) << 12), 16 - u32::from(kept & 0xF), "a trim");
        }
        return;
    }
    if gone != 0 {
        breach(format_args!(
            "a trim of the small chunk {at:#x}+{size:#x} to {kept} slots, which the title's release would mishandle; \
             its slots past those go back"
        ));
    }
    let n = slots_for(size);
    if u32::from(kept) < n {
        st.unslot(t, at + (usize::from(kept) << 12), n - u32::from(kept), "a trim of a small chunk");
    }
}

  fn breach(what: std::fmt::Arguments) {
    const SAID: u64 = 64;
    let n = BREACHES.fetch_add(1, Relaxed);
    if n < SAID {
        tracing::error!("streamed memory: {what} (an invariant of the allocator broken; {} so far)", n + 1);
    } else if n == SAID {
        tracing::error!("streamed memory: further broken invariants are counted in the report only");
    }
}

const BLOCKS_CPU: usize = 0;
const BLOCKS_GPU: usize = 1;
const SLOTS_CPU: usize = 2;
const SLOTS_GPU: usize = 3;
const FREED_CPU: usize = 5;
const FREED_GPU: usize = 6;
const FREED_SLOTS_CPU: usize = 7;
const FREED_SLOTS_GPU: usize = 8;
const SMALL_PAGES: usize = 10;
const SMALL_EMPTIED: usize = 11;
const MADE_SMALL: usize = 12;
const TRIMS: usize = 13;
const REFUSED_BUDGET: usize = 14;
const REFUSED_MAPS: usize = 15;
const REFUSED_ROOM: usize = 16;
const RESTED: usize = 21;
const COMMITS: usize = 22;
const DECOMMITS: usize = 23;
 const SYSTEM_NS: usize = 24;
  const IN_FLIGHT_ASKS: usize = 25;
const IN_FLIGHT_NS: usize = 26;
const COUNTS: usize = 27;

static FRAME: [AtomicU64; COUNTS] = [const { AtomicU64::new(0) }; COUNTS];
static BREACHES: AtomicU64 = AtomicU64::new(0);
 static COMMITTED: AtomicU64 = AtomicU64::new(0);

fn add(i: usize, n: u64) {
    FRAME[i].fetch_add(n, Relaxed);
}

  pub(crate) fn line(frames: f64) {
    if ARENA[1].load(Relaxed) == 0 {
        return;
    }
    let c: [f64; COUNTS] = std::array::from_fn(|i| FRAME[i].swap(0, Relaxed) as f64 / frames);
    if !tracing::enabled!(tracing::Level::DEBUG) { return; }
    let (counted, resting) = state().as_ref().map_or((0, 0), |s| (s.counted, s.resting.len()));
    let t = title();
    let (used, budget) =
        unsafe { ((t.used as *const u64).read_volatile(), (t.budget as *const u64).read_volatile()) };
    let mb = |b: u64| b as f64 / (1 << 20) as f64;
    let (textures, texture_bytes, texture_pages) =
        crate::texevents::placed_in(ARENA[0].load(Relaxed) as u64, ARENA[1].load(Relaxed) as u64);
    tracing::debug!(
        "streamed memory per frame (the layer's allocator): handed out {:.1} CPU blocks, {:.1} GPU blocks, {:.1} CPU \
         slot runs, {:.1} GPU slot runs ({:.1} new small pages); given back {:.1} CPU blocks, {:.1} GPU blocks, \
         {:.1} CPU slot runs, {:.1} GPU slot runs ({:.1} small pages emptied, {:.2} trims, {:.2} blocks made small \
         pages); refused {:.2} for the budget, {:.2} maps undone, {:.2} for room in the arena; blocks given back \
         under a read {:.2} (resting now {}); now in use {:.1} MB by its count, {:.1} MB by the title's \
         (g_mem_stream_pool_used, budget {:.1} MB), arena committed {:.1} MB ({:.1} commits and {:.1} decommits a \
         frame, {:.3} ms in them); {:.1} asks whether a storage read writes a block, {:.3} ms in them; \
         textures placed in it now {} of \
         {:.1} MB, {:.1} MB of that on pages that hold nothing else; loaded textures' pages given up to the system \
         since the start {:.1} MB; broken invariants since the start {}",
        c[BLOCKS_CPU],
        c[BLOCKS_GPU],
        c[SLOTS_CPU],
        c[SLOTS_GPU],
        c[SMALL_PAGES],
        c[FREED_CPU],
        c[FREED_GPU],
        c[FREED_SLOTS_CPU],
        c[FREED_SLOTS_GPU],
        c[SMALL_EMPTIED],
        c[TRIMS],
        c[MADE_SMALL],
        c[REFUSED_BUDGET],
        c[REFUSED_MAPS],
        c[REFUSED_ROOM],
        c[RESTED],
        resting,
        mb(counted),
        mb(used),
        mb(budget),
        mb(COMMITTED.load(Relaxed)),
        c[COMMITS],
        c[DECOMMITS],
        c[SYSTEM_NS] / 1e6,
        c[IN_FLIGHT_ASKS],
        c[IN_FLIGHT_NS] / 1e6,
        textures,
        mb(texture_bytes),
        mb(texture_pages),
        mb(crate::mips::given_up_bytes()),
        BREACHES.load(Relaxed),
    );
}

     fn stream_loan_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        let off = std::env::var("JAXE_STREAM_LOAN").ok().is_some_and(|v| {
            let v = v.trim();
            v == "0" || v.eq_ignore_ascii_case("off")
        });
        !off
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    const MIB: u64 = 1 << 20;

              #[test]
    fn auto_pool_grows_with_room_and_falls_by_the_overshoot() {
        let own = 6236 * MIB;
        let target = 14000 * MIB;
        let floor = 3600 * MIB;
        assert_eq!(super::auto::next(3600 * MIB, own, floor, 3500 * MIB, 11500 * MIB, target), 3856 * MIB);
        assert_eq!(super::auto::next(6200 * MIB, own, floor, 6200 * MIB, 11500 * MIB, target), own);
        assert_eq!(super::auto::next(3600 * MIB, own, floor, 2000 * MIB, 10000 * MIB, target), 3600 * MIB);
        assert_eq!(super::auto::next(4000 * MIB, own, floor, 4000 * MIB, 12500 * MIB, target), 4000 * MIB);
        assert_eq!(super::auto::next(5000 * MIB, own, floor, 5000 * MIB, 14500 * MIB, target), 4244 * MIB);
        assert_eq!(super::auto::next(3700 * MIB, own, floor, 3700 * MIB, 16000 * MIB, target), floor);
    }

    #[test]
    fn small_cards_cap_and_small_categories_keep_their_budget() {
        assert_eq!(small_card_cap(16 << 30, 15 << 30), u64::MAX);
        assert_eq!(small_card_cap(0, 8 << 30), u64::MAX);
        assert_eq!(small_card_cap(8 << 30, 7 << 30), ((7u64 << 30) / 3) & !0xFFFF);
        assert_eq!(small_card_cap(8 << 30, 0), ((8u64 << 30) / 3) & !0xFFFF);
        assert_eq!(small_card_cap(8 << 30, 3 << 30), 1536 * MIB);
        assert!(!manage_dynamically(true, 8 << 30));
        assert!(manage_dynamically(true, 10 << 30));
        assert!(manage_dynamically(true, 16 << 30));
        assert!(manage_dynamically(true, 0));
        assert!(!manage_dynamically(false, 16 << 30));
        assert_eq!(scaled(16 * MIB, 2000 * MIB, 6236 * MIB), 16 * MIB);
        assert_eq!(scaled(64 * MIB, 2366 * MIB, 6236 * MIB), 64 * MIB);
        assert_eq!(scaled(80 * MIB, 3118 * MIB, 6236 * MIB), 40 * MIB);
        assert_eq!(scaled(1000 * MIB, 3118 * MIB, 6236 * MIB), 500 * MIB);
        assert_eq!(auto_ceiling(6236 * MIB, 3600 * MIB, 12 << 30), ((12u64 << 30) / 3) & !0xFFFF);
        assert_eq!(auto_ceiling(6236 * MIB, 2000 * MIB, 12 << 30), ((12u64 << 30) / 3) & !0xFFFF);
        assert_eq!(auto_ceiling(3977 * MIB, 2000 * MIB, 12 << 30), 3977 * MIB);
        assert_eq!(auto_ceiling(6236 * MIB, 3600 * MIB, 16 << 30), 6236 * MIB);
    }

    #[test]
    fn the_pause_lends_up_to_the_titles_own_budget_whatever_the_room() {
        assert_eq!(loan_ceiling(1500 * MIB, 3977 * MIB, Some(0)), 3977 * MIB);
        assert_eq!(loan_ceiling(1500 * MIB, 3977 * MIB, None), 3977 * MIB);
        assert_eq!(loan_ceiling(4000 * MIB, 3977 * MIB, Some(0)), 4000 * MIB);
    }

    #[test]
    fn a_loan_fits_the_hand_out_and_a_step_up_to_the_ceiling() {
        assert_eq!(loan(2000 * MIB, 4 * MIB, 2000 * MIB, 3977 * MIB), Some(2068 * MIB));
        assert_eq!(loan(3950 * MIB, 4 * MIB, 3950 * MIB, 3977 * MIB), Some(3977 * MIB));
        assert_eq!(loan(3975 * MIB, 4 * MIB, 3975 * MIB, 3977 * MIB), None);
        assert_eq!(loan(2000 * MIB, 4 * MIB, 3000 * MIB, 3977 * MIB), Some(3000 * MIB));
        assert_eq!(loan(u64::MAX, 1, 0, u64::MAX), None);
        assert_eq!(loan(2000 * MIB, 64 * MIB, 2164 * MIB, 2100 * MIB), Some(2100 * MIB));
        assert_eq!(loan(2000 * MIB, 200 * MIB, 2164 * MIB, 2100 * MIB), None);
        let k64 = 64 << 10;
        assert_eq!(loan(2000 * MIB + k64 / 2, k64, 2000 * MIB, 2000 * MIB + 7 * k64 / 4), None);
        assert_eq!(loan(2000 * MIB, k64, 2000 * MIB, 2000 * MIB + k64 + 1), Some(2000 * MIB + k64));
    }


    #[test]
    fn a_budget_lent_steps_back_with_the_use_and_never_under_it() {
        assert_eq!(repaid(3000 * MIB, 2000 * MIB, 2500 * MIB), 2500 * MIB);
        assert_eq!(repaid(3000 * MIB, 2000 * MIB, 2500 * MIB + 1), 2500 * MIB + 0x10000);
        assert_eq!(repaid(3000 * MIB, 2000 * MIB, 1800 * MIB), 2000 * MIB);
        assert_eq!(repaid(2500 * MIB, 2000 * MIB, 2600 * MIB), 2500 * MIB);
        assert_eq!(repaid(2000 * MIB, 2000 * MIB, 2600 * MIB), 2000 * MIB);
    }

    static T_USED: AtomicU64 = AtomicU64::new(0);
    static T_BUDGET: AtomicU64 = AtomicU64::new(0);
    static T_STARVED: AtomicU8 = AtomicU8::new(0);
    static T_PEAK: AtomicU64 = AtomicU64::new(0);
    static T_CATEGORIES: [AtomicU64; CATEGORIES] = [const { AtomicU64::new(0) }; CATEGORIES];
    static T_PAUSE: AtomicU8 = AtomicU8::new(0);
    static SERIAL: Mutex<()> = Mutex::new(());

    thread_local! {
                                   static AT_LEND: std::cell::RefCell<Option<Box<dyn FnOnce()>>> = const { std::cell::RefCell::new(None) };
    }

         pub(super) fn at_lend() {
        if let Some(f) = AT_LEND.with(|a| a.borrow_mut().take()) {
            f();
        }
    }

         fn unarm_lend() -> bool {
        AT_LEND.with(|a| a.borrow_mut().take()).is_some()
    }

                        fn title_of_statics(used: u64, lowered: u64) -> std::sync::MutexGuard<'static, ()> {
        let serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        extern "system" fn nothing(_: usize) {}
        let _ = TITLE.set(Title {
            lock: 0,
            lock_fn: nothing as *const () as usize,
            unlock_fn: nothing as *const () as usize,
            used: T_USED.as_ptr() as usize,
            budget: T_BUDGET.as_ptr() as usize,
            starved: T_STARVED.as_ptr() as usize,
            peak: T_PEAK.as_ptr() as usize,
            categories: T_CATEGORIES.as_ptr() as usize,
            pause: T_PAUSE.as_ptr() as usize,
        });
        T_USED.store(used, Relaxed);
        T_BUDGET.store(lowered, Relaxed);
        T_STARVED.store(0, Relaxed);
        T_PAUSE.store(0, Relaxed);
        OWN.store(3977 * MIB, Relaxed);
        LOWERED.store(lowered, Relaxed);
        CEILING.store(0, Relaxed);
        LOANS.store(0, Relaxed);
        PAUSE_SAID.store(0, Relaxed);
        TEST_MENU_PAUSED.store(1, Relaxed);
        unarm_lend();
        crate::cardmem::set_room(Some(4096 * MIB));
        serial
    }

    #[test]
    fn menu_pause_lends_up_to_menu_loan_repays_and_yields_to_streaming_pause() {
        let _serial = title_of_statics(2000 * MIB, 2000 * MIB);
        let t = Locked::take();

        assert!(!t.lend(4 * MIB));
        assert_eq!(T_BUDGET.load(Relaxed), 2000 * MIB);

        TEST_MENU_PAUSED.store(2, Relaxed);
        assert!(t.lend(4 * MIB));
        assert_eq!(T_BUDGET.load(Relaxed), 2068 * MIB);
        T_USED.store(2384 * MIB, Relaxed);
        assert!(!t.lend(4 * MIB));

        T_PAUSE.store(STREAMING_PAUSE, Relaxed);
        assert!(t.lend(4 * MIB));
        assert_eq!(CEILING.load(Relaxed), 3977 * MIB);
        assert_eq!(T_BUDGET.load(Relaxed), 2452 * MIB);
        T_USED.store(2400 * MIB, Relaxed);

        T_PAUSE.store(0, Relaxed);
        t.settle();
        assert_eq!(T_BUDGET.load(Relaxed), 2400 * MIB);

        TEST_MENU_PAUSED.store(1, Relaxed);
        T_USED.store(2100 * MIB, Relaxed);
        t.settle();
        assert_eq!(T_BUDGET.load(Relaxed), 2100 * MIB);
        T_USED.store(1900 * MIB, Relaxed);
        t.settle();
        assert_eq!(T_BUDGET.load(Relaxed), 2000 * MIB);
    }

    #[test]
    fn only_the_streaming_pause_lends_and_the_loan_is_repaid_after_it() {
        let _serial = title_of_statics(2000 * MIB, 2000 * MIB);
        let t = Locked::take();

        assert!(!t.lend(4 * MIB));
        assert_eq!(T_BUDGET.load(Relaxed), 2000 * MIB);
        T_PAUSE.store(1, Relaxed);
        assert!(!t.lend(4 * MIB));
        T_PAUSE.store(STREAMING_PAUSE | 1, Relaxed);
        assert!(t.lend(4 * MIB));
        assert_eq!(T_BUDGET.load(Relaxed), 2068 * MIB);
        assert_eq!(CEILING.load(Relaxed), 3977 * MIB);
        T_USED.store(2004 * MIB, Relaxed);
        t.settle();
        assert_eq!(T_BUDGET.load(Relaxed), 2068 * MIB);
        T_PAUSE.store(0, Relaxed);
        t.settle();
        assert_eq!(CEILING.load(Relaxed), 0);
        assert_eq!(T_BUDGET.load(Relaxed), 2004 * MIB);
        T_USED.store(1900 * MIB, Relaxed);
        t.settle();
        assert_eq!(T_BUDGET.load(Relaxed), 2000 * MIB);
        LOWERED.store(0, Relaxed);
        T_PAUSE.store(STREAMING_PAUSE, Relaxed);
        T_USED.store(2000 * MIB, Relaxed);
        assert!(!t.lend(4 * MIB));
        assert_eq!(T_BUDGET.load(Relaxed), 2000 * MIB);
    }

                   fn map_of(sizes: &[u64]) -> Vec<u8> {
        map_of_kinds(sizes, &[])
    }

              fn map_of_kinds(virtuals: &[u64], physicals: &[u64]) -> Vec<u8> {
        let sizes: Vec<u64> = virtuals.iter().chain(physicals).copied().collect();
        let mut map = vec![0u8; 16 + 24 * sizes.len()];
        map[0] = virtuals.len() as u8;
        map[1] = physicals.len() as u8;
        for (i, size) in sizes.iter().enumerate() {
            map[16 + 24 * i + 16..16 + 24 * i + 24].copy_from_slice(&size.to_le_bytes());
        }
        map
    }

                                  #[test]
    fn a_map_refused_after_its_loan_gives_the_loan_back() {
        use windows_sys::Win32::System::Memory::{MEM_RELEASE, MEM_RESERVE, PAGE_READWRITE, VirtualAlloc, VirtualFree};
        let _serial = title_of_statics(2000 * MIB, 2000 * MIB);
        T_PAUSE.store(STREAMING_PAUSE, Relaxed);
        let base = unsafe { VirtualAlloc(std::ptr::null(), 2 * PAGE, MEM_RESERVE, PAGE_READWRITE) } as usize;
        assert_ne!(base, 0, "the test's arena was reserved");
        *state() = Some(State::new(base, 2));

        let mut map = map_of(&[4096, 2 * PAGE as u64]);
        assert!(!unsafe { alloc_map(map.as_mut_ptr()) });
        assert_eq!(T_USED.load(Relaxed), 2000 * MIB, "the small page went back with the map");
        assert_eq!(T_BUDGET.load(Relaxed), 2000 * MIB, "the map's loan went back with it");
        assert_eq!(LOANS.load(Relaxed), 0);
        assert!(state().as_ref().is_some_and(|s| s.small.is_empty() && s.blocks.is_empty()));

        let mut map = map_of(&[2 * PAGE as u64]);
        assert!(unsafe { alloc_map(map.as_mut_ptr()) });
        assert_eq!(T_USED.load(Relaxed), 2000 * MIB + 2 * PAGE as u64);
        assert_eq!(T_BUDGET.load(Relaxed), 2064 * MIB + 2 * PAGE as u64);
        assert_eq!(LOANS.load(Relaxed), 1);
        unsafe { free_map(map.as_mut_ptr()) };
        assert_eq!(T_USED.load(Relaxed), 2000 * MIB);

        *state() = None;
        unsafe { VirtualFree(base as *mut _, 0, MEM_RELEASE) };
    }
}
