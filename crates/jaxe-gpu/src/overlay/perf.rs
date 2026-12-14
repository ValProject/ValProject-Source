                  use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

  static TOGGLES: AtomicU32 = AtomicU32::new(UNREAD);
const UNREAD: u32 = u32::MAX;

 fn toggles() -> u32 {
    let t = TOGGLES.load(Ordering::Acquire);
    if t != UNREAD {
        return t;
    }
    let on = std::env::var("JAXE_PERF_OVERLAY").is_ok_and(|v| !matches!(v.trim(), "" | "0"));
    let _ = TOGGLES.compare_exchange(UNREAD, u32::from(on), Ordering::AcqRel, Ordering::Acquire);
    TOGGLES.load(Ordering::Acquire)
}

 const STATES: u32 = 4;

   pub fn toggle() {
    toggles();
    let _sampler = sampler::lock();
    if TOGGLES.fetch_add(1, Ordering::AcqRel).wrapping_add(1) % STATES == 0 {
        super::hide_corner();
    }
}

 pub(super) fn fps_only() -> bool {
    TOGGLES.load(Ordering::Acquire) % STATES == 3
}

 fn compact() -> bool {
    TOGGLES.load(Ordering::Acquire) % STATES == 1
}

 fn with_cpu() -> bool {
    matches!(toggles() % STATES, 1 | 2) && on(CPU)
}

 pub fn state() -> u32 {
    toggles() % STATES
}

 pub fn set_state(n: u32) {
    toggles();
    let _sampler = sampler::lock();
    let t = TOGGLES.load(Ordering::Acquire);
    let presses = (n % STATES + STATES - t % STATES) % STATES;
    if presses == 0 {
        return;
    }
    TOGGLES.fetch_add(presses, Ordering::AcqRel);
    if n % STATES == 0 {
        super::hide_corner();
    }
}

 pub const FPS: u32 = 1 << 0;
pub const FRAME_GRAPH: u32 = 1 << 1;
pub const LOWS: u32 = 1 << 2;
pub const STUTTER: u32 = 1 << 3;
pub const CPU: u32 = 1 << 4;
pub const GPU: u32 = 1 << 5;
pub const GPU_TEMP: u32 = 1 << 6;
pub const RAM: u32 = 1 << 7;
pub const VRAM: u32 = 1 << 8;
pub const POOLS: u32 = 1 << 9;
pub const ERRORS: u32 = 1 << 10;
pub const SYSTEM: u32 = 1 << 11;
pub const RENDER: u32 = 1 << 12;
pub const FRAME_GEN: u32 = 1 << 13;
pub const PIPELINES: u32 = 1 << 14;
pub const VERSION: u32 = 1 << 15;
pub const VRAM_BAR: u32 = 1 << 16;
pub const ALL_ITEMS: u32 = (1 << 17) - 1;

  pub const ITEMS: &[(&str, u32, bool)] = &[
    ("fps", FPS, false),
    ("graph", FRAME_GRAPH, false),
    ("lows", LOWS, false),
    ("stutter", STUTTER, false),
    ("cpu", CPU, false),
    ("gpu", GPU, false),
    ("gpu_temp", GPU_TEMP, false),
    ("ram", RAM, false),
    ("vram", VRAM, false),
    ("vram_bar", VRAM_BAR, false),
    ("pools", POOLS, true),
    ("errors", ERRORS, false),
    ("system", SYSTEM, true),
    ("render", RENDER, true),
    ("frame_gen", FRAME_GEN, true),
    ("pipelines", PIPELINES, true),
    ("version", VERSION, true),
];

 static ITEMS_ON: AtomicU32 = AtomicU32::new(ALL_ITEMS);

pub fn items() -> u32 {
    ITEMS_ON.load(Ordering::Relaxed)
}

 pub fn set_items(mask: u32) {
    ITEMS_ON.store(mask & ALL_ITEMS, Ordering::Relaxed);
}

 fn on(bit: u32) -> bool {
    items() & bit != 0
}

  static PRESENTS: AtomicU64 = AtomicU64::new(0);

 pub(crate) fn presented() {
    PRESENTS.fetch_add(1, Ordering::Relaxed);
}

  pub(crate) fn presented_besides(pictures: u32) {
    PRESENTS.fetch_add(u64::from(pictures), Ordering::Relaxed);
}

   static BUSY: AtomicU32 = AtomicU32::new(u32::MAX);
static COPIED: AtomicU32 = AtomicU32::new(u32::MAX);

 pub(crate) fn second(busy_percent: f64, copied_mb: f64) {
    BUSY.store((busy_percent as f32).to_bits(), Ordering::Relaxed);
    COPIED.store((copied_mb as f32).to_bits(), Ordering::Relaxed);
}

pub(crate) use sampler::frame;

mod sampler {
    use std::collections::VecDeque;
    use std::sync::{Mutex, MutexGuard};
    use std::time::{Duration, Instant};

    use super::super::{Band, Panel, Row, Span, Tone};
    use crate::hostmem::{Place, Pool};
    use super::{BUSY, COPIED, Ordering, PRESENTS, STATES, TOGGLES, toggles};
    use super::{CPU, ERRORS, FPS, FRAME_GEN, GPU, GPU_TEMP, FRAME_GRAPH, LOWS, PIPELINES, POOLS, RAM, RENDER, STUTTER, SYSTEM};
    use super::{VERSION, VRAM, VRAM_BAR, on};

              const COLUMNS: u16 = 38;
    const GRAPH: usize = COLUMNS as usize * 4;
         const REFRESH: Duration = Duration::from_millis(500);
         const RATE_OVER_MS: f32 = 1000.0;
         const LOWS_OVER_MS: f32 = 60_000.0;
         const LOWS_LEAST: usize = 100;
              const PRESENT_SAMPLES: usize = 3;

         pub(super) struct Sampler {
                 toggles: u32,
        last: Instant,
                 times: VecDeque<f32>,
                          minute: VecDeque<f32>,
        minute_ms: f32,
        refreshed: Option<Instant>,
                 presents: VecDeque<(Instant, u64)>,
    }

    static SAMPLER: Mutex<Option<Sampler>> = Mutex::new(None);

    pub(super) fn lock() -> MutexGuard<'static, Option<Sampler>> {
        SAMPLER.lock().unwrap_or_else(|e| e.into_inner())
    }

              pub(crate) fn frame() {
        if toggles() % STATES == 0 {
            return;
        }
        let mut held = lock();
        let t = TOGGLES.load(Ordering::Acquire);
        if t % STATES == 0 {
            return;
        }
        let now = Instant::now();
        if held.as_ref().is_none_or(|s| s.toggles != t) {
            *held = Some(Sampler {
                toggles: t,
                last: now,
                times: VecDeque::with_capacity(GRAPH + 1),
                minute: VecDeque::new(),
                minute_ms: 0.0,
                refreshed: None,
                presents: VecDeque::with_capacity(PRESENT_SAMPLES + 1),
            });
        }
        let s = held.as_mut().expect("made above");
        if s.refreshed.is_some() {
            let ms = now.duration_since(s.last).as_secs_f32() * 1000.0;
            s.times.push_back(ms);
            if s.times.len() > GRAPH {
                s.times.pop_front();
            }
            s.minute.push_back(ms);
            s.minute_ms += ms;
            while s.minute.len() > 1 && s.minute_ms - s.minute[0] >= LOWS_OVER_MS {
                s.minute_ms -= s.minute.pop_front().unwrap_or(0.0);
            }
        }
        s.last = now;
        if s.refreshed.is_some_and(|at| now.duration_since(at) < REFRESH) {
            return;
        }
        s.refreshed = Some(now);
        s.presents.push_back((now, PRESENTS.load(Ordering::Relaxed)));
        if s.presents.len() > PRESENT_SAMPLES {
            s.presents.pop_front();
        }
        super::super::show_in_corner(s.panel());
    }

    fn span(column: u16, text: impl Into<String>, tone: Tone) -> Span {
        Span {
            column,
            text: text.into(),
            tone,
        }
    }

         fn right(text: impl Into<String>, tone: Tone) -> Span {
        let text = text.into();
        span(COLUMNS.saturating_sub(jaxe_core::i18n::display_width(&text) as u16), text, tone)
    }

         fn line(label: &str, value: impl Into<String>, tone: Tone) -> Row {
        Row {
            band: Band::Plain,
            spans: vec![span(0, label, Tone::Dim), right(value, tone)],
        }
    }

                        fn fit(mut panel: Panel) -> Panel {
        const NARROWEST: u16 = 16;
        static WIDEST: Mutex<(u32, u16)> = Mutex::new((u32::MAX, 0));
        if panel.rows.is_empty() {
            panel.rows.push(line("F10 > HUD", "", Tone::Dim));
        }
        let width = |s: &Span| jaxe_core::i18n::display_width(&s.text) as u16;
        let at_right = |head: bool, n: usize, s: &Span| !(head && n == 0) && s.column + width(s) == COLUMNS;
        let mut need = NARROWEST;
        for row in &panel.rows {
            let head = row.band == Band::Head;
            let (mut left, mut right) = (0u16, 0u16);
            for (n, s) in row.spans.iter().enumerate() {
                let w = if head && n == 0 { width(s) * 2 } else { width(s) };
                if at_right(head, n, s) {
                    right = right.max(w);
                } else {
                    left = left.max(s.column + w);
                }
            }
            let gap = if left > 0 && right > 0 { 2 } else { 0 };
            need = need.max(left + gap + right);
        }
        let need = need.min(COLUMNS);
        let key = super::items() | (TOGGLES.load(Ordering::Acquire) % STATES) << 24;
        let columns = {
            let mut widest = WIDEST.lock().unwrap_or_else(|e| e.into_inner());
            if widest.0 == key {
                widest.1 = widest.1.max(need);
            } else {
                *widest = (key, need);
            }
            widest.1
        };
        let shift = COLUMNS - columns;
        if shift > 0 {
            for row in &mut panel.rows {
                let head = row.band == Band::Head;
                for (n, s) in row.spans.iter_mut().enumerate() {
                    if at_right(head, n, s) {
                        s.column -= shift;
                    }
                }
            }
        }
        panel.columns = columns;
        panel
    }

                   fn rate_and_time(ms: f32) -> String {
        let time = if ms < 99.95 { format!("{ms:.1}") } else { format!("{ms:.0}") };
        format!("{:>3.0} fps {time:>6} ms", 1000.0 / ms.max(0.001))
    }

    fn gb(bytes: u64) -> f64 {
        bytes as f64 / f64::from(1u32 << 30)
    }

              fn size(bytes: u64) -> String {
        if bytes >= 1 << 30 { format!("{:.1} GB", gb(bytes)) } else { format!("{} MB", bytes >> 20) }
    }

              fn colour(pool: Pool) -> [u8; 3] {
        match pool {
            Pool::Streamed => [86, 156, 255],
            Pool::Textures => [255, 146, 72],
            Pool::Copies => [96, 206, 124],
            Pool::FedHeap => [236, 206, 76],
            Pool::Geometry => [184, 124, 255],
            Pool::RayTracing => [255, 98, 124],
            Pool::Bind => [80, 214, 214],
            Pool::FrameGen => [244, 124, 206],
            Pool::Sharpen => [140, 232, 176],
            Pool::Upload => [168, 196, 92],
            Pool::ReadBack => [204, 164, 126],
            Pool::Diagnostics => [164, 164, 196],
            Pool::AliasPool => [226, 232, 120],
        }
    }

         const CYAN: [u8; 3] = [120, 220, 230];
    const ORANGE: [u8; 3] = [245, 140, 50];
    const PINK: [u8; 3] = [240, 90, 160];
    const WHITE: [u8; 3] = [236, 236, 238];

         fn fps_mark() -> Tone {
        Tone::Rgb(super::super::accent())
    }

         fn cpu_name() -> &'static str {
        static NAME: std::sync::OnceLock<String> = std::sync::OnceLock::new();
        NAME.get_or_init(|| {
            let mut raw = [0u8; 48];
            for (i, leaf) in (0x8000_0002u32..=0x8000_0004).enumerate() {
                let r = std::arch::x86_64::__cpuid(leaf);
                raw[i * 16..i * 16 + 4].copy_from_slice(&r.eax.to_le_bytes());
                raw[i * 16 + 4..i * 16 + 8].copy_from_slice(&r.ebx.to_le_bytes());
                raw[i * 16 + 8..i * 16 + 12].copy_from_slice(&r.ecx.to_le_bytes());
                raw[i * 16 + 12..i * 16 + 16].copy_from_slice(&r.edx.to_le_bytes());
            }
            let s = String::from_utf8_lossy(&raw).trim_matches(|c: char| c == '\0' || c.is_whitespace()).to_owned();
            let s = s.replace("(R)", "").replace("(TM)", "").replace("CPU", "");
            let s = s.split_whitespace().filter(|w| !w.ends_with("-Core") && *w != "Processor").collect::<Vec<_>>();
            s.join(" ")
        })
    }

         fn session() -> String {
        use windows_sys::Win32::Foundation::FILETIME;
        use windows_sys::Win32::System::SystemInformation::GetSystemTimeAsFileTime;
        use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
        static STARTED: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
        let ticks = |f: FILETIME| (u64::from(f.dwHighDateTime) << 32) | u64::from(f.dwLowDateTime);
        let mut now = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
        unsafe { GetSystemTimeAsFileTime(&mut now) };
        let now = ticks(now);
        let started = *STARTED.get_or_init(|| {
            let zero = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
            let (mut made, mut ended, mut kernel, mut user) = (zero, zero, zero, zero);
            let ok = unsafe { GetProcessTimes(GetCurrentProcess(), &mut made, &mut ended, &mut kernel, &mut user) } != 0;
            if ok && ticks(made) <= now { ticks(made) } else { now }
        });
        let secs = now.saturating_sub(started) / 10_000_000;
        format!("{}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60)
    }

      fn memory_kind() -> (&'static str, Option<f64>) {
    static KIND: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    static LATENCY: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let kind = KIND.get_or_init(|| {
        std::thread::Builder::new()
            .name("jaxe ram latency".to_owned())
            .spawn(|| LATENCY.store(chase_ns().to_bits(), std::sync::atomic::Ordering::Relaxed))
            .ok();
        smbios_sticks().unwrap_or_else(|| "RAM".to_owned())
    });
    let ns = f64::from_bits(LATENCY.load(std::sync::atomic::Ordering::Relaxed));
    (kind, (ns > 0.0).then_some(ns))
}

 fn smbios_sticks() -> Option<String> {
    use windows_sys::Win32::System::SystemInformation::GetSystemFirmwareTable;
    const RSMB: u32 = u32::from_be_bytes(*b"RSMB");
    let len = unsafe { GetSystemFirmwareTable(RSMB, 0, std::ptr::null_mut(), 0) };
    if len < 8 {
        return None;
    }
    let mut buf = vec![0u8; len as usize];
    if unsafe { GetSystemFirmwareTable(RSMB, 0, buf.as_mut_ptr().cast(), len) } != len {
        return None;
    }
    parse_sticks(&buf[8..])
}

 fn parse_sticks(table: &[u8]) -> Option<String> {
    let word = |b: &[u8], at: usize| b.get(at..at + 2).map(|w| u16::from_le_bytes([w[0], w[1]]));
    let (mut count, mut kind, mut speed) = (0u32, 0u8, 0u32);
    let mut at = 0;
    while at + 4 <= table.len() {
        let (ty, size) = (table[at], usize::from(table[at + 1]));
        if ty == 127 || size < 4 || at + size > table.len() {
            break;
        }
        let s = &table[at..at + size];
        if ty == 17 && word(s, 0x0C).is_some_and(|z| z != 0 && z != 0xFFFF) {
            count += 1;
            kind = s.get(0x12).copied().unwrap_or(kind);
            let configured = word(s, 0x20).filter(|&v| v != 0 && v != 0xFFFF).map(u32::from);
            let rated = word(s, 0x15).filter(|&v| v != 0 && v != 0xFFFF).map(u32::from);
            speed = speed.max(configured.or(rated).unwrap_or(0));
        }
        let mut end = at + size;
        while end + 1 < table.len() && !(table[end] == 0 && table[end + 1] == 0) {
            end += 1;
        }
        at = end + 2;
    }
    let name = match kind {
        0x12 => "DDR",
        0x13 => "DDR2",
        0x18 => "DDR3",
        0x1A => "DDR4",
        0x1B => "LPDDR",
        0x1C => "LPDDR2",
        0x1D => "LPDDR3",
        0x1E => "LPDDR4",
        0x22 => "DDR5",
        0x23 => "LPDDR5",
        _ => "RAM",
    };
    (count > 0).then(|| if speed > 0 { format!("{count}x {name} {speed} MT/s") } else { format!("{count}x {name}") })
}

  fn chase_ns() -> f64 {
    const N: usize = 16 << 20;
    let mut next: Vec<u32> = (0..N as u32).collect();
    let mut seed = 0x9E37_79B9_7F4A_7C15u64;
    for i in (1..N).rev() {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        next.swap(i, (seed % i as u64) as usize);
    }
    let mut at = 0u32;
    let mut best = f64::MAX;
    for _ in 0..3 {
        let t = std::time::Instant::now();
        for _ in 0..1_000_000 {
            at = next[at as usize];
        }
        best = best.min(t.elapsed().as_secs_f64() * 1e9 / 1e6);
    }
    std::hint::black_box(at);
    best
}

     fn system_ram() -> (u64, u64) {
        use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
        let mut m: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
        m.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
        if unsafe { GlobalMemoryStatusEx(&mut m) } == 0 {
            return (0, 0);
        }
        (m.ullTotalPhys.saturating_sub(m.ullAvailPhys), m.ullTotalPhys)
    }

                   fn gpu_sensors() -> Option<(f32, u32)> {
        use std::sync::atomic::AtomicU32;
                 #[repr(C)]
        #[allow(dead_code)]
        struct OpenFromLuid {
            luid_low: u32,
            luid_high: i32,
            adapter: u32,
        }
                 #[repr(C)]
        struct Query {
            adapter: u32,
            kind: u32,
            data: *mut std::ffi::c_void,
            size: u32,
        }
                 #[repr(C)]
        #[allow(dead_code)]
        #[derive(Default)]
        struct PerfData {
            physical_adapter_index: u32,
            memory_frequency: u64,
            max_memory_frequency: u64,
            max_memory_frequency_oc: u64,
            memory_bandwidth: u64,
            pcie_bandwidth: u64,
            fan_rpm: u32,
                         power: u32,
                         temperature: u32,
            power_state_override: u8,
        }
        #[link(name = "gdi32", kind = "raw-dylib")]
        unsafe extern "system" {
            fn D3DKMTOpenAdapterFromLuid(open: *mut OpenFromLuid) -> i32;
            fn D3DKMTQueryAdapterInfo(query: *const Query) -> i32;
        }
        const KMTQAITYPE_ADAPTERPERFDATA: u32 = 62;
                 static ADAPTER: AtomicU32 = AtomicU32::new(0);
        let mut adapter = ADAPTER.load(Ordering::Relaxed);
        if adapter == 0 {
            let host = crate::host::host()?;
            let luid = unsafe { host.device.GetAdapterLuid() };
            let mut open = OpenFromLuid { luid_low: luid.LowPart, luid_high: luid.HighPart, adapter: 0 };
            if unsafe { D3DKMTOpenAdapterFromLuid(&mut open) } < 0 || open.adapter == 0 {
                return None;
            }
            ADAPTER.store(open.adapter, Ordering::Relaxed);
            adapter = open.adapter;
        }
        let mut data = PerfData::default();
        let query = Query {
            adapter,
            kind: KMTQAITYPE_ADAPTERPERFDATA,
            data: (&raw mut data).cast(),
            size: size_of::<PerfData>() as u32,
        };
        let ok = unsafe { D3DKMTQueryAdapterInfo(&query) } >= 0;
        (ok && data.temperature > 0).then(|| (data.temperature as f32 / 10.0, data.fan_rpm))
    }

              fn gpu_heat() -> (String, Tone) {
        match gpu_sensors() {
            Some((t, rpm)) => {
                let tone = if t >= 85.0 { Tone::Rgb(PINK) } else { Tone::Value };
                let text = if rpm > 0 { format!("{t:.0} °C  {rpm} RPM") } else { format!("{t:.0} °C") };
                (text, tone)
            }
            None => (String::new(), Tone::Value),
        }
    }

              fn errors_row() -> Row {
        let (errors, warnings) = jaxe_core::logging::counts();
        let tone = if errors > 0 { Tone::Rgb(PINK) } else { Tone::Value };
        line("ERRORS", format!("{errors}  WARN {warnings}"), tone)
    }

         fn cut(s: &str, max: usize) -> String {
        s.chars().take(max).collect()
    }

         static RT_SEEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
         const GENERATED: [u8; 3] = [132, 204, 148];

              const FREE: [u8; 3] = [112, 132, 162];
    const OTHER: [u8; 3] = [136, 140, 150];
    const UNNAMED: [u8; 3] = [84, 92, 110];

         const ROW_LEAST: u64 = 64 << 20;

                                                      fn memory(rows: &mut Vec<Row>, budget: u64, used: u64, bar: bool, pools: bool) {
        let a = crate::hostmem::now();
        let mut parts: Vec<(&str, u64, [u8; 3])> =
            a.largest(Place::Card).into_iter().map(|(p, bytes)| (p.name(), bytes, colour(p))).collect();
        if a.free[Place::Card as usize] > 0 {
            parts.push((jaxe_core::i18n::text("perf.heaps_free"), a.free[Place::Card as usize], FREE));
        }
        parts.sort_by_key(|&(_, bytes, _)| std::cmp::Reverse(bytes));
        let named = a.total(Place::Card);
        let unnamed = used.saturating_sub(named);
        let scale = budget.max(used).max(named).max(1);
        let share = |bytes: u64| (u128::from(bytes) * u128::from(u16::MAX) / u128::from(scale)) as u16;
        let meter = |parts: Vec<(u16, [u8; 3])>, mark: Option<u16>, thick: u8| Row {
            band: Band::Meter { parts, mark, thick },
            spans: Vec::new(),
        };
        let stacked = parts.iter().map(|&(_, bytes, c)| (share(bytes), c)).chain([(share(unnamed), UNNAMED)]).collect();
        if bar {
            rows.push(meter(stacked, Some(share(budget)), 4));
        }
        if !pools {
            return;
        }
        if unnamed > 0 {
            let at = parts.iter().position(|p| p.1 < unnamed).unwrap_or(parts.len());
            parts.insert(at, (jaxe_core::i18n::text("perf.unnamed_vram"), unnamed, UNNAMED));
        }
        let small: u64 = parts.iter().filter(|p| p.1 < ROW_LEAST).map(|p| p.1).sum();
        parts.retain(|p| p.1 >= ROW_LEAST);
        if small > 0 {
            parts.push((jaxe_core::i18n::text("perf.smaller_pools"), small, OTHER));
        }
        for (name, bytes, c) in parts {
            let tone = if c == UNNAMED { Tone::Dim } else { Tone::Rgb(c) };
            let spans = vec![span(0, name, tone), right(size(bytes), Tone::Text)];
            rows.push(Row { band: Band::Plain, spans });
            rows.push(meter(vec![(share(bytes), c)], None, 2));
        }
    }

         fn cpu_rows(rows: &mut Vec<Row>) {
        use super::super::threads;
        let Some(f) = threads::figures(super::with_cpu) else {
            rows.push(line("CPU", "-", Tone::Dim));
            return;
        };
        rows.push(line("CPU", format!("{:.0}% of all cores", f.process), Tone::Value));
        let tone = |percent: f32| if percent >= 90.0 { Tone::Rgb(PINK) } else { Tone::Value };
        let mut row = |b: &threads::Busy| {
            rows.push(Row {
                band: Band::Plain,
                spans: vec![span(1, cut(&b.name, 26), Tone::Dim), right(format!("{:.0}%", b.percent), tone(b.percent))],
            });
        };
        for b in &f.top {
            row(b);
        }
        if let Some(s) = &f.submitter
            && !f.top.iter().any(|b| b.id == s.id)
        {
            row(s);
        }
        let marks = crate::perflog::marks();
        if marks > 0 {
            rows.push(line("Mark", format!("{marks}"), Tone::Value));
        }
    }

    impl Sampler {
                                   fn stutters(&self) -> Option<(usize, f32)> {
            if self.minute.len() < LOWS_LEAST {
                return None;
            }
            let mut sorted: Vec<f32> = self.minute.iter().copied().collect();
            sorted.sort_by(f32::total_cmp);
            let median = sorted[sorted.len() / 2];
            let over = (2.0 * median).max(median + 4.0);
            let count = self.minute.iter().filter(|&&ms| ms > over).count();
            Some((count, count as f32 * 100.0 / self.minute.len() as f32))
        }

                 fn stutter_row(&self) -> Row {
            match self.stutters() {
                Some((count, share)) => {
                    let tone = if share >= 1.0 { Tone::Rgb(PINK) } else { Tone::Value };
                    line("STUTTER", format!("{share:.1} %  ({count})"), tone)
                }
                None => line("STUTTER", "-", Tone::Dim),
            }
        }

                          fn compact_panel(&self, n: u32, sum: f32, shown: Option<f64>) -> Panel {
            let mut rows = Vec::new();
            let mean_ms = if n > 0 { sum / n as f32 } else { 0.0 };
            let mut head = Vec::new();
            if n > 0 {
                let rate = format!("{:.0}", n as f32 * 1000.0 / sum);
                let mut after = rate.chars().count() as u16 * 2 + 1;
                head.push(span(0, rate, Tone::Rgb(WHITE)));
                if let Some(shown) = shown {
                    let shown = format!("({shown:.0})");
                    let width = shown.chars().count() as u16;
                    head.push(span(after, shown, Tone::Rgb(GENERATED)));
                    after += width + 1;
                }
                head.push(span(after, "FPS", fps_mark()));
                head.push(right(format!("{mean_ms:.1} MS"), Tone::Rgb(WHITE)));
            } else {
                head.push(span(0, "-", Tone::Dim));
                head.push(span(3, "FPS", fps_mark()));
            }
            if on(FPS) {
                rows.push(Row { band: Band::Head, spans: head });
            }
            let longest = self.times.iter().copied().fold(0.0f32, f32::max);
            let mut sorted: Vec<f32> = self.times.iter().copied().collect();
            sorted.sort_by(f32::total_cmp);
            let median = sorted.get(sorted.len() / 2).copied().unwrap_or(0.0);
            let top = longest.max(1000.0 / 30.0);
            let bars = self
                .times
                .iter()
                .map(|&ms| {
                    let tone = if ms > 1.5 * median { Tone::Rgb(PINK) } else { Tone::Rgb(WHITE) };
                    ((ms / top * 255.0).clamp(0.0, 255.0) as u8, tone)
                })
                .collect();
            if on(FRAME_GRAPH) {
                rows.push(Row { band: Band::Bars(bars), spans: Vec::new() });
            }
            let mut slowest: Vec<f32> = self.minute.iter().copied().collect();
            slowest.sort_by(|a, b| b.total_cmp(a));
            if on(LOWS) && slowest.len() >= LOWS_LEAST {
                let low = |share: f32| {
                    let k = ((slowest.len() as f32 * share).ceil() as usize).max(1);
                    slowest[..k].iter().sum::<f32>() / k as f32
                };
                let fps = |ms: f32| 1000.0 / ms.max(0.001);
                rows.push(line("LOWS 1% / 0.1%", format!("{:.0} / {:.0} fps", fps(low(0.01)), fps(low(0.001))), Tone::Value));
            } else if on(LOWS) {
                rows.push(line("LOWS 1% / 0.1%", "-", Tone::Dim));
            }
            if on(STUTTER) {
                rows.push(self.stutter_row());
            }
            if on(CPU) {
                match super::super::threads::figures(super::with_cpu) {
                    Some(f) => rows.push(line("CPU", format!("{:.0} %", f.process), Tone::Value)),
                    None => rows.push(line("CPU", "-", Tone::Dim)),
                }
            }
            if on(GPU) || on(GPU_TEMP) {
                let busy = f32::from_bits(BUSY.load(Ordering::Relaxed));
                let busy = if busy.is_nan() { "-".to_owned() } else { format!("{busy:.0} %") };
                let (heat, heat_tone) = if on(GPU_TEMP) { gpu_heat() } else { (String::new(), Tone::Value) };
                let gpu = match (on(GPU), heat.is_empty()) {
                    (true, true) => busy,
                    (true, false) => format!("{busy}  {heat}"),
                    (false, true) => "-".to_owned(),
                    (false, false) => heat,
                };
                rows.push(line("GPU", gpu, heat_tone));
            }
            if on(RAM) || on(VRAM) {
                let ram = if on(RAM) { format!("RAM {:.1}", gb(crate::host::private_resident())) } else { String::new() };
                let vram = if on(VRAM) {
                    crate::host::host()
                        .and_then(|h| h.video_memory_groups())
                        .map_or(String::new(), |g| format!("VRAM {:.1}/{:.0} GB", gb(g[0][1]), gb(g[0][0])))
                } else {
                    String::new()
                };
                let both = match (ram.is_empty(), vram.is_empty()) {
                    (false, false) => format!("{ram}  {vram}"),
                    (false, true) => format!("{ram} GB"),
                    (true, false) => vram,
                    (true, true) => "-".to_owned(),
                };
                rows.push(line("MEM", both, Tone::Value));
            }
            if on(VRAM_BAR)
                && let Some(g) = crate::host::host().and_then(|h| h.video_memory_groups())
            {
                memory(&mut rows, g[0][0], g[0][1], true, false);
            }
            if on(ERRORS) {
                rows.push(errors_row());
            }
            fit(Panel { columns: COLUMNS, rows })
        }

        fn panel(&self) -> Panel {
            let each = crate::dlssfg::generated_each().max(crate::xefg::status().map_or(0, |(_, n)| n.saturating_sub(1)));
            let shown = match (self.presents.front(), self.presents.back()) {
                (Some(&(t0, c0)), Some(&(t1, c1))) if each > 0 && t1 > t0 => {
                    Some((c1 - c0) as f64 / t1.duration_since(t0).as_secs_f64())
                }
                _ => None,
            };
            let (mut n, mut sum) = (0u32, 0.0f32);
            for &ms in self.times.iter().rev() {
                if sum >= RATE_OVER_MS {
                    break;
                }
                (n, sum) = (n + 1, sum + ms);
            }
            let longest = self.times.iter().copied().fold(0.0f32, f32::max);
            let mut head = Vec::new();
            if n > 0 {
                let rate = format!("{:.0}", n as f32 * 1000.0 / sum);
                let mut after = rate.chars().count() as u16 * 2 + 1;
                head.push(span(0, rate, Tone::Heading));
                if let Some(shown) = shown {
                    let shown = format!("({shown:.0})");
                    let width = shown.chars().count() as u16;
                    head.push(span(after, shown, Tone::Rgb(GENERATED)));
                    after += width + 1;
                }
                head.push(span(after, "fps", Tone::Dim));
                head.push(right(format!("{:.1} ms", sum / n as f32), Tone::Value));
            } else {
                head.push(span(0, "-", Tone::Dim));
                head.push(span(3, "fps", Tone::Dim));
            }
            if super::fps_only() {
                head.retain(|s| !s.text.ends_with(" ms"));
                let columns = head.iter().map(|s| s.column + s.text.chars().count() as u16 * 2).max().unwrap_or(8);
                return Panel { columns, rows: vec![Row { band: Band::Head, spans: head }] };
            }
            if super::compact() {
                return self.compact_panel(n, sum, shown);
            }
            let mut rows = Vec::new();
            let host = crate::host::host();
            let groups = host.as_ref().and_then(|h| h.video_memory_groups());
            let gpu_name = host.as_ref().map(|h| h.adapter_name()).unwrap_or_default();
            let [busy, copied] = [&BUSY, &COPIED].map(|v| f32::from_bits(v.load(Ordering::Relaxed)));
            let (used, total) = system_ram();
            let mean_ms = if n > 0 { sum / n as f32 } else { 0.0 };
            let fig = |label: &str, value: String| vec![span(0, label, Tone::Dim), right(value, Tone::Rgb(ORANGE))];
            if on(SYSTEM) {
            rows.push(Row { band: Band::Plain, spans: {
                let mut v = vec![span(0, cut(cpu_name(), 18), Tone::Rgb(CYAN))];
                v.push(right(format!("{:.1} GB  {mean_ms:.1} MS", gb(crate::host::private_resident())), Tone::Rgb(ORANGE)));
                v
            }});
            rows.push(Row { band: Band::Plain, spans: {
                let mut v = vec![span(0, format!("{:.0} GB RAM", gb(total)), Tone::Rgb(CYAN))];
                v.push(right(format!("{:.0} %  {:.1} GB", used as f64 * 100.0 / total.max(1) as f64, gb(used)), Tone::Rgb(ORANGE)));
                v
            }});
            rows.push(Row { band: Band::Plain, spans: {
                let (sticks, latency) = memory_kind();
                let mut v = vec![span(0, sticks.to_owned(), Tone::Rgb(CYAN))];
                if let Some(ns) = latency {
                    v.push(right(format!("{ns:.0} ns"), Tone::Rgb(ORANGE)));
                }
                v
            }});
            rows.push(Row { band: Band::Plain, spans: {
                let mut v = vec![span(0, cut(&gpu_name.replace("AMD ", "").replace("NVIDIA ", ""), 18), Tone::Rgb(CYAN))];
                let vram = groups.map_or(String::new(), |g| format!("  {:.1} GB", gb(g[0][1])));
                let busy = if busy.is_nan() { String::new() } else { format!("{busy:.0} %") };
                v.push(right(format!("{busy}{vram}"), Tone::Rgb(ORANGE)));
                v
            }});
            rows.push(Row { band: Band::Plain, spans: vec![span(0, "SESSION", Tone::Rgb(CYAN)), right(session(), Tone::Rgb(ORANGE))] });
            }
            let _ = fig;
            head.clear();
            if n > 0 {
                let rate = format!("{:.0}", n as f32 * 1000.0 / sum);
                let mut after = rate.chars().count() as u16 * 2 + 1;
                head.push(span(0, rate, Tone::Rgb(WHITE)));
                if let Some(shown) = shown {
                    let shown = format!("({shown:.0})");
                    let width = shown.chars().count() as u16;
                    head.push(span(after, shown, Tone::Rgb(GENERATED)));
                    after += width + 1;
                }
                head.push(span(after, "FPS", fps_mark()));
                head.push(right(format!("{:.1} MS", mean_ms), Tone::Rgb(WHITE)));
            } else {
                head.push(span(0, "-", Tone::Dim));
                head.push(span(3, "FPS", fps_mark()));
            }
            if on(FPS) {
                rows.push(Row { band: Band::Head, spans: head });
            }
            let _ = copied;
            let mut sorted: Vec<f32> = self.times.iter().copied().collect();
            sorted.sort_by(f32::total_cmp);
            let median = sorted.get(sorted.len() / 2).copied().unwrap_or(0.0);
            let top = longest.max(1000.0 / 30.0);
            let bars = self
                .times
                .iter()
                .map(|&ms| {
                    let tone = if ms > 1.5 * median { Tone::Rgb(PINK) } else { Tone::Rgb(WHITE) };
                    ((ms / top * 255.0).clamp(0.0, 255.0) as u8, tone)
                })
                .collect();
            if on(FRAME_GRAPH) {
                rows.push(Row {
                    band: Band::Bars(bars),
                    spans: Vec::new(),
                });
            }
            let mut slowest: Vec<f32> = self.minute.iter().copied().collect();
            slowest.sort_by(|a, b| b.total_cmp(a));
            let low = |share: f32| {
                let k = ((slowest.len() as f32 * share).ceil() as usize).max(1);
                slowest[..k].iter().sum::<f32>() / k as f32
            };
            if on(LOWS) && slowest.len() >= LOWS_LEAST {
                rows.push(line(jaxe_core::i18n::text("perf.1pct_low"), rate_and_time(low(0.01)), Tone::Value));
                rows.push(line(jaxe_core::i18n::text("perf.01pct_low"), rate_and_time(low(0.001)), Tone::Value));
                rows.push(line(jaxe_core::i18n::text("perf.longest"), rate_and_time(slowest[0]), Tone::Dim));
            } else if on(LOWS) {
                for key in ["perf.1pct_low", "perf.01pct_low", "perf.longest"] {
                    rows.push(line(jaxe_core::i18n::text(key), "-", Tone::Dim));
                }
            }
            if on(STUTTER) {
                rows.push(self.stutter_row());
            }
            if on(CPU) {
                cpu_rows(&mut rows);
            }
            let [busy, copied] = [&BUSY, &COPIED].map(|v| f32::from_bits(v.load(Ordering::Relaxed)));
            if on(GPU) && !busy.is_nan() {
                rows.push(line("GPU", format!("{busy:.0}%  {copied:.0} MB/frame"), Tone::Value));
            }
            if on(GPU_TEMP) {
                let (heat, heat_tone) = gpu_heat();
                if !heat.is_empty() {
                    rows.push(line("GPU TEMP", heat, heat_tone));
                }
            }
            if on(RAM) {
                rows.push(line("RAM", format!("{:.1} GB", gb(crate::host::private_resident())), Tone::Value));
            }
            if let Some(g) = groups {
                let over = |group: [u64; 4]| if group[1] > group[0] { Tone::Fixed } else { Tone::Value };
                let target = crate::cardmem::figures().map_or(g[0][0], |f| f.target());
                if on(VRAM) {
                    rows.push(line("VRAM", format!("{:.1} / {:.1} / {:.1} GB", gb(g[0][1]), gb(target), gb(g[0][0])), over(g[0])));
                }
                if on(VRAM_BAR) || on(POOLS) {
                    memory(&mut rows, g[0][0], g[0][1], on(VRAM_BAR), on(POOLS));
                }
                if on(POOLS) && g[1][1] >= 1 << 29 {
                    rows.push(line(
                        jaxe_core::i18n::text("perf.shared"),
                        format!("{:.1} / {:.1} GB", gb(g[1][1]), gb(g[1][0])),
                        over(g[1]),
                    ));
                }
                if on(POOLS) {
                    rows.push(Row { band: Band::Rule, spans: Vec::new() });
                }
            }
        let (builds, host_rt) = crate::rt::activity();
        let rt_on = builds != RT_SEEN.swap(builds, Ordering::Relaxed);
        let rt_line = match (rt_on, host_rt) {
            (true, _) => ("ON", Tone::Rgb(GENERATED)),
            (false, true) => ("IDLE", Tone::Dim),
            (false, false) => ("OFF", Tone::Dim),
        };
        let major = |v: &str| v.trim().split('.').next().unwrap_or("?").to_owned();
        if on(RENDER) {
        if let Some(console) = std::env::var("JAXE_CONSOLE_SHOWN").ok() {
            rows.push(line("PROFILE", console, Tone::Value));
        }
        rows.push(line("RT", rt_line.0, rt_line.1));
        let up = match (crate::dlss::upscaler(), crate::fsr::version()) {
            (crate::dlss::DLSS, _) => ("DLSS".to_owned(), Tone::Rgb(GENERATED)),
            (crate::dlss::XESS, _) => (format!("XESS {}", crate::xess::version().unwrap_or_default()), Tone::Rgb(GENERATED)),
            (crate::dlss::FSR, Some(v)) => (format!("FSR {} ({v})", major(&v)), Tone::Rgb(GENERATED)),
            (_, Some(v)) => (format!("FSR {} ({v}) GAME", major(&v)), Tone::Value),
            _ => ("GAME OWN".to_owned(), Tone::Dim),
        };
        rows.push(line("UPSCALER", up.0, up.1));
        let [rw, rh, ow, oh] = crate::dlss::sizes();
        if rw > 0 && ow > 0 {
            let ratio = f64::from(ow) / f64::from(rw);
            let mode = match crate::dlss::upscaler() {
                crate::dlss::XESS => crate::xess::mode().unwrap_or("?").to_ascii_uppercase(),
                _ => match ratio {
                    r if r >= 2.8 => "ULTRA PERFORMANCE",
                    r if r >= 1.9 => "PERFORMANCE",
                    r if r >= 1.62 => "BALANCED",
                    r if r >= 1.42 => "QUALITY",
                    r if r >= 1.15 => "ULTRA QUALITY",
                    _ => "NATIVE AA",
                }
                .to_owned(),
            };
            rows.push(line("MODE", format!("{mode} {ratio:.2}x"), Tone::Value));
            rows.push(line("RESOLUTION", format!("{rw}x{rh} > {ow}x{oh}"), Tone::Value));
        }
        }
        if on(FRAME_GEN) {
        let each = crate::dlssfg::generated_each();
        let fg = match crate::dlssfg::running() {
            _ if crate::xefg::status().is_some() => {
                let (v, shown) = crate::xefg::status().unwrap_or_default();
                (format!("XESS FG {v} {shown}X"), Tone::Rgb(GENERATED))
            }
            _ if crate::xefg::on() => ("XESS FG WAITING".to_owned(), Tone::Dim),
            Some(crate::dlssfg::Generator::Dlss) if each > 0 => {
                let name = std::env::var("JAXE_FG_LABEL").unwrap_or_else(|_| "DLSS".to_owned());
                (format!("{} {}X", name.to_uppercase(), each + 1), Tone::Rgb(GENERATED))
            }
            Some(_) if each > 0 => {
                let v = crate::dlssfg::fsr_version();
                (format!("FSR {} ({v}) {}X", major(&v), each + 1), Tone::Rgb(GENERATED))
            }
            _ => ("OFF".to_owned(), Tone::Dim),
        };
        rows.push(line("FRAME GEN", fg.0, fg.1));
        let al = match crate::antilag::status() {
            (true, true, n) => (format!("ON ({n})"), Tone::Rgb(GENERATED)),
            (true, false, _) => ("NOT IN DRIVER".to_owned(), Tone::Dim),
            _ => ("OFF".to_owned(), Tone::Dim),
        };
        rows.push(line("ANTI-LAG 2", al.0, al.1));
        }
        if on(ERRORS) {
            rows.push(errors_row());
        }
        let [made, loaded, making, waiting] = crate::pipeline::host_counts();
            if on(PIPELINES) {
                rows.push(line(jaxe_core::i18n::text("perf.pipelines"), format!("{}", made + loaded), Tone::Value));
            }
            if on(PIPELINES) && waiting > 0 {
                let queued = waiting.saturating_sub(making);
                rows.push(line(
                    jaxe_core::i18n::text("perf.compiling"),
                    jaxe_core::i18n::format("perf.compiling_detail", &[&making, &queued]),
                    Tone::Fixed,
                ));
            }
            if let Some(v) = std::env::var("JAXE_RELEASE").ok().filter(|v| on(VERSION) && !v.trim().is_empty()) {
                rows.push(Row { band: Band::Plain, spans: vec![span(0, format!("ValProject {}", v.trim()), Tone::Dim)] });
            }
            while rows.last().is_some_and(|r| r.band == Band::Rule) {
                rows.pop();
            }
            fit(Panel { columns: COLUMNS, rows })
        }
    }
}
