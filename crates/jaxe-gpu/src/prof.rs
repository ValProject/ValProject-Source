   use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

static ON: AtomicBool = AtomicBool::new(false);

 pub(crate) fn init() {
    let on = std::env::var_os("JAXE_CPU_PROFILE").is_some_and(|v| v == "1");
    ON.store(on, Ordering::Relaxed);
    if on {
        tracing::info!("cpu profile counters on (JAXE_CPU_PROFILE=1)");
    }
}

#[inline(always)]
pub(crate) fn on() -> bool {
    ON.load(Ordering::Relaxed)
}

 #[inline(always)]
pub(crate) fn tsc() -> u64 {
    #[cfg(target_arch = "x86_64")]
    if on() {
        return unsafe { std::arch::x86_64::_rdtsc() };
    }
    0
}

 pub(crate) struct Counter(AtomicU64);

impl Counter {
    pub(crate) const fn new(v: u64) -> Self {
        Self(AtomicU64::new(v))
    }
    #[inline(always)]
    pub(crate) fn fetch_add(&self, v: u64, order: Ordering) -> u64 {
        if on() { self.0.fetch_add(v, order) } else { 0 }
    }
    pub(crate) fn swap(&self, v: u64, order: Ordering) -> u64 {
        self.0.swap(v, order)
    }
    #[allow(dead_code)]
    pub(crate) fn load(&self, order: Ordering) -> u64 {
        self.0.load(order)
    }
}
