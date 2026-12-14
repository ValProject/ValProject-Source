                       use std::cell::Cell;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::{AtomicU32, AtomicU64, AtomicUsize};
use std::time::{Duration, Instant};

use jaxe_loader::callhook::{self, Regs};

 const KNOWN_BLAKE3: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";

const WAIT_RESET: usize = 0x0509_8940;
const WAIT_RESET_PROLOGUE: [u8; 5] = [0x56, 0x48, 0x83, 0xec, 0x20];
 const WAIT_END: usize = 0x0509_8990;
const WAIT_END_BYTES: [u8; 7] = [0xc7, 0x41, 0x48, 0x00, 0x00, 0x00, 0x00];
const WAIT_END_AFTER: [u8; 2] = [0xeb, 0xb3];
  const WAKE_WORKERS: usize = 0x04da_4240;
const WAKE_BYTES: [u8; 150] = [
    0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x20, 0x8b, 0x71, 0x14, 0x48, 0x85, 0xf6,  
    0x74, 0x79, 0x48, 0x8b, 0x01, 0x39, 0xf2, 0x49, 0x89, 0xf0, 0x0f, 0x4d, 0xd6, 0x49, 0xc1, 0xe0,  
    0x06, 0x45, 0x31, 0xc9, 0x66, 0x66, 0x66, 0x2e, 0x0f, 0x1f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x00,  
    0x46, 0x8b, 0x54, 0x08, 0x10, 0x49, 0x83, 0xc1, 0x40, 0x44, 0x29, 0xd2, 0x4d, 0x39, 0xc8, 0x75,  
    0xef, 0x85, 0xd2, 0x7e, 0x46, 0xbf, 0x01, 0x00, 0x00, 0x00, 0xbb, 0x10, 0x00, 0x00, 0x00, 0x48,  
    0x8b, 0x01, 0x44, 0x8b, 0x04, 0x18, 0x45, 0x85, 0xc0, 0x75, 0x20, 0xc7, 0x04, 0x18, 0x01, 0x00,  
    0x00, 0x00, 0xff, 0xca, 0x49, 0x89, 0xce, 0x48, 0x8b, 0x44, 0x18, 0x08, 0x89, 0xd5, 0x48, 0x89,  
    0xc1, 0xe8, 0x7a, 0x16, 0x26, 0xfb, 0x4c, 0x89, 0xf1, 0x89, 0xea, 0x48, 0x39, 0xf7, 0x73, 0x0b,  
    0x48, 0xff, 0xc7, 0x48, 0x83, 0xc3, 0x40, 0x85, 0xd2, 0x7f, 0xc4, 0x48, 0x83, 0xc4, 0x20, 0x5b,  
    0x5d, 0x5f, 0x5e, 0x41, 0x5e, 0xc3,
];
  const CREATE_POOL: usize = 0x0582_cab0;
const CREATE_POOL_BYTES: [u8; 21] = [
    0x89, 0xc8, 0x49, 0x89, 0xd0, 0x89, 0xca, 0x48, 0x8d, 0x0d, 0x42, 0x32, 0x99, 0x01, 0x48, 0xc1, 0xe0, 0x06,
    0x48, 0x01, 0xc1,
];
const QUEUE_EMPTY: usize = 0x04d9_da50;
const QUEUE_EMPTY_BYTES: [u8; 11] = [0x8b, 0x01, 0x8b, 0x49, 0x04, 0x39, 0xc8, 0x0f, 0x94, 0xc0, 0xc3];
const POOLS: usize = 0x071b_fd00;
const POOL_STRIDE: usize = 0x40;
  const MAIN_JOIN_RET: u64 = 0x0067_b779;
 const MARK: Duration = Duration::from_millis(12);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Off,
    Report,
    Queued,
    All,
}

static MODE: AtomicU32 = AtomicU32::new(0);
static BASE: AtomicUsize = AtomicUsize::new(0);
static MAIN_TID: AtomicU32 = AtomicU32::new(0);

  static COUNTS: [AtomicU64; 7] = [const { AtomicU64::new(0) }; 7];
static STARTED: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();

thread_local! {
         static OPEN: Cell<(u64, u64)> = const { Cell::new((0, 0)) };
}

fn mode() -> Mode {
    match MODE.load(Relaxed) {
        1 => Mode::Report,
        2 => Mode::Queued,
        3 => Mode::All,
        _ => Mode::Off,
    }
}

fn now_us() -> u64 {
    STARTED.get_or_init(Instant::now).elapsed().as_micros() as u64
}

  fn pool(i: usize) -> Option<(u32, u32, u32)> {
    let p = BASE.load(Relaxed) + POOLS + i * POOL_STRIDE;
    unsafe {
        let workers = (p as *const usize).read_volatile();
        let queues = ((p + 8) as *const usize).read_volatile();
        let index = ((p + 0x10) as *const u32).read_volatile();
        let n = ((p + 0x14) as *const u32).read_volatile();
        let levels = ((p + 0x18) as *const i32).read_volatile();
        if workers == 0 || queues == 0 || index as usize != i || !(1..=64).contains(&n) || !(0..16).contains(&levels) {
            return None;
        }
        let busy = (0..n as usize).map(|k| ((workers + k * 0x40 + 0x10) as *const u32).read_volatile().min(1)).sum();
        let queued = (0..=levels as usize)
            .map(|l| {
                let q = queues + l * 0x6008;
                let (push, pop) = ((q as *const u32).read_volatile(), ((q + 4) as *const u32).read_volatile());
                push.wrapping_sub(pop)
            })
            .filter(|&d| d <= 2048)
            .sum();
        Some((n, busy, queued))
    }
}

unsafe extern "C" fn entered(regs: *mut Regs) {
    let (graph, ret) = unsafe { ((*regs).rcx, (*regs).ret) };
    if graph == 0 {
        return;
    }
    let tid = unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() };
    let main = MAIN_TID.load(Relaxed);
    if main == 0 {
        if ret.wrapping_sub(BASE.load(Relaxed) as u64) != MAIN_JOIN_RET {
            return;
        }
        MAIN_TID.store(tid, Relaxed);
    } else if main != tid {
        return;
    }
    let (count, nodes) = unsafe { (((graph + 0x48) as *const u32).read_volatile(), ((graph + 0xb0) as *const u32).read_volatile()) };
    if count == 0 || nodes == 0 {
        return;
    }
    COUNTS[0].fetch_add(1, Relaxed);
    let m = mode();
    let mut helped = false;
    for i in 0..2 {
        let Some((n, busy, queued)) = pool(i) else { continue };
        if queued > 0 && busy < n {
            helped = true;
        }
        let ask = if m == Mode::All { n } else { (busy + queued).min(n) };
        if matches!(m, Mode::Queued | Mode::All) && ask > busy {
            COUNTS[2].fetch_add(1, Relaxed);
            COUNTS[3].fetch_add(u64::from(ask - busy), Relaxed);
            type Wake = unsafe extern "C" fn(u64, u32);
            unsafe {
                let wake: Wake = std::mem::transmute::<usize, Wake>(BASE.load(Relaxed) + WAKE_WORKERS);
                wake((BASE.load(Relaxed) + POOLS + i * POOL_STRIDE) as u64, ask);
            }
        }
    }
    if helped {
        COUNTS[1].fetch_add(1, Relaxed);
    }
    let _ = OPEN.try_with(|o| o.set((graph, now_us())));
}

unsafe extern "C" fn ended(regs: *mut Regs) {
    let graph = unsafe { (*regs).rcx };
    let Ok((open, at)) = OPEN.try_with(Cell::get) else { return };
    if open == 0 || open != graph {
        return;
    }
    let _ = OPEN.try_with(|o| o.set((0, 0)));
    let us = now_us().saturating_sub(at);
    COUNTS[4].fetch_add(1, Relaxed);
    COUNTS[6].fetch_add(us, Relaxed);
    if us >= MARK.as_micros() as u64 {
        COUNTS[5].fetch_add(1, Relaxed);
    }
}

     pub unsafe fn install(blake3_hex: &str, base: usize) {
    let m = match std::env::var("JAXE_JOIN_WAKE").ok().as_deref().map(str::trim) {
        None | Some("" | "0" | "off") => return,
        Some("report") => Mode::Report,
        Some("1" | "on") => Mode::Queued,
        Some("all") => Mode::All,
        Some(other) => {
            tracing::warn!("join wake (JAXE_JOIN_WAKE={other}): not report, 1 or all; nothing placed");
            return;
        }
    };
    let refused = |why: String| tracing::warn!("join wake (JAXE_JOIN_WAKE): refused: {why}; nothing placed");
    if !blake3_hex.eq_ignore_ascii_case(KNOWN_BLAKE3) {
        return refused(format!("the image {blake3_hex} is not the known build"));
    }
    let checks: [(&str, usize, &[u8]); 5] = [
        ("the pool maker", CREATE_POOL, &CREATE_POOL_BYTES),
        ("the queue-empty test", QUEUE_EMPTY, &QUEUE_EMPTY_BYTES),
        ("the wake loop", WAKE_WORKERS, &WAKE_BYTES),
        ("the join's end", WAIT_END, &WAIT_END_BYTES),
        ("after the join's end", WAIT_END + WAIT_END_BYTES.len(), &WAIT_END_AFTER),
    ];
    for (what, off, want) in checks {
        let found = unsafe { std::slice::from_raw_parts((base + off) as *const u8, want.len()) };
        if found != want {
            return refused(format!("{what} at title+{off:#x} is not the known bytes"));
        }
    }
    BASE.store(base, Relaxed);
    let _ = STARTED.get_or_init(Instant::now);
    if let Err(e) = unsafe { callhook::hook_entry(base + WAIT_RESET, &WAIT_RESET_PROLOGUE, entered) } {
        return refused(format!("the join's entry not hooked ({e})"));
    }
    if let Err(e) = unsafe { callhook::hook_entry(base + WAIT_END, &WAIT_END_BYTES, ended) } {
        tracing::warn!("join wake: the join's end not hooked ({e}); join lengths not counted");
    }
    MODE.store(m as u32, Relaxed);
    tracing::info!(
        mode = match m {
            Mode::Report => "report",
            Mode::Queued => "1",
            _ => "all",
        },
        "join wake (JAXE_JOIN_WAKE): placed at the title's task-graph join; a line every 5 s"
    );
    let _ = std::thread::Builder::new().name("jaxe-join-wake".into()).spawn(|| {
        let mut before = [0u64; 7];
        loop {
            std::thread::sleep(Duration::from_secs(5));
            let now: [u64; 7] = std::array::from_fn(|i| COUNTS[i].load(Relaxed));
            let d: [u64; 7] = std::array::from_fn(|i| now[i].wrapping_sub(before[i]));
            before = now;
            tracing::info!(
                "join wake: main-thread joins with the graph not done {} (work queued while a worker slept in {}); wake calls {}, \
                 workers asked {}; joins ended {}, over 12 ms {}, mean {:.2} ms",
                d[0],
                d[1],
                d[2],
                d[3],
                d[4],
                d[5],
                if d[4] > 0 { d[6] as f64 / d[4] as f64 / 1000.0 } else { 0.0 }
            );
        }
    });
}
