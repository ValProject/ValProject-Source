                    use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};

use windows::Win32::Graphics::Direct3D12::*;

  pub(crate) const DIRECT: usize = 0;
pub(crate) const COPY: usize = 1;
  pub(crate) const COMPUTE: usize = 2;
const KINDS: [D3D12_COMMAND_LIST_TYPE; 3] =
    [D3D12_COMMAND_LIST_TYPE_DIRECT, D3D12_COMMAND_LIST_TYPE_COPY, D3D12_COMMAND_LIST_TYPE_COMPUTE];

 struct Pooled {
    allocator: ID3D12CommandAllocator,
    kind: usize,
    state: Mutex<State>,
}

unsafe impl Send for Pooled {}
unsafe impl Sync for Pooled {}

#[derive(Default)]
struct State {
              leases: u32,
         recording: bool,
              taken: bool,
         frame: u64,
}

impl Drop for Pooled {
    fn drop(&mut self) {
        COUNTS[ALIVE].fetch_sub(1, Relaxed);
    }
}

  pub(crate) struct Lease {
    pooled: Arc<Pooled>,
         recording: AtomicBool,
}

impl Lease {
         pub(crate) fn closed(&self) {
        if self.recording.swap(false, Relaxed) {
            lock(&self.pooled).recording = false;
        }
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        let mut state = lock(&self.pooled);
        if *self.recording.get_mut() {
            state.recording = false;
        }
        state.leases -= 1;
        if state.leases == 0 && !state.taken {
            drop(state);
            free(self.pooled.clone());
        }
    }
}

fn lock(pooled: &Pooled) -> std::sync::MutexGuard<'_, State> {
    pooled.state.lock().unwrap_or_else(|e| e.into_inner())
}

 static FREE: Mutex<[Vec<Arc<Pooled>>; 3]> = Mutex::new([Vec::new(), Vec::new(), Vec::new()]);
static FREE_LEN: [std::sync::atomic::AtomicUsize; 3] =
    [const { std::sync::atomic::AtomicUsize::new(0) }; 3];
static TO_RESET: Mutex<Vec<Arc<Pooled>>> = Mutex::new(Vec::new());
static RESET_WAKE: std::sync::Condvar = std::sync::Condvar::new();
static RESET_WORKER: std::sync::Once = std::sync::Once::new();

fn ensure_reset_worker() {
    RESET_WORKER.call_once(|| {
        let _ = std::thread::Builder::new()
            .name("jaxe-alloc-reset".into())
            .spawn(|| loop {
                let batch = {
                    let mut q = TO_RESET.lock().unwrap_or_else(|e| e.into_inner());
                    while q.is_empty() {
                        q = RESET_WAKE.wait(q).unwrap_or_else(|e| e.into_inner());
                    }
                    std::mem::take(&mut *q)
                };
                for pooled in batch {
                    if let Err(e) = unsafe { pooled.allocator.Reset() } {
                        crate::host::fail(format_args!("a command allocator did not reset ({e})"));
                    }
                    COUNTS[RESET].fetch_add(1, Relaxed);
                    let kind = pooled.kind;
                    FREE.lock().unwrap_or_else(|e| e.into_inner())[kind].push(pooled);
                    FREE_LEN[kind].fetch_add(1, Relaxed);
                }
            });
    });
}

thread_local! {
    static BATCH_RESET: RefCell<Option<Vec<Arc<Pooled>>>> = const { RefCell::new(None) };
}

 pub(crate) fn drop_leases_batch(leases: Vec<Lease>) {
    if leases.is_empty() {
        return;
    }
    struct Guard;
    impl Drop for Guard {
        fn drop(&mut self) {
            let pending = BATCH_RESET.with_borrow_mut(|slot| slot.take().unwrap_or_default());
            if !pending.is_empty() {
                ensure_reset_worker();
                TO_RESET.lock().unwrap_or_else(|e| e.into_inner()).extend(pending);
                RESET_WAKE.notify_one();
            }
        }
    }
    BATCH_RESET.with_borrow_mut(|slot| {
        if slot.is_none() {
            *slot = Some(Vec::with_capacity(leases.len()));
        }
    });
    let _guard = Guard;
    drop(leases);
}

  fn free(pooled: Arc<Pooled>) {
    let kind = pooled.kind;
    if FREE_LEN[kind].load(Relaxed) >= 2 {
        let returned = BATCH_RESET.with_borrow_mut(|slot| match slot.as_mut() {
            Some(v) => {
                v.push(pooled);
                None
            }
            None => Some(pooled),
        });
        let Some(pooled) = returned else {
            return;
        };
        ensure_reset_worker();
        TO_RESET.lock().unwrap_or_else(|e| e.into_inner()).push(pooled);
        RESET_WAKE.notify_one();
        return;
    }
    if let Err(e) = unsafe { pooled.allocator.Reset() } {
        crate::host::fail(format_args!("a command allocator did not reset ({e})"));
    }
    COUNTS[RESET].fetch_add(1, Relaxed);
    FREE.lock().unwrap_or_else(|e| e.into_inner())[kind].push(pooled);
    FREE_LEN[kind].fetch_add(1, Relaxed);
}

 struct Taken {
    frame: u64,
    by_kind: [Vec<Arc<Pooled>>; 3],
}

fn drain_preserving_capacity<T>(items: &mut Vec<T>, mut consume: impl FnMut(T)) {
    for item in items.drain(..) {
        consume(item);
    }
}

#[cfg(test)]
mod tests {
    use super::drain_preserving_capacity;

    #[test]
    fn draining_allocators_keeps_the_per_kind_vector_allocation() {
        let mut allocators = Vec::with_capacity(8);
        allocators.extend([1, 2, 3]);
        let allocation = allocators.as_ptr();
        let capacity = allocators.capacity();
        let mut released = Vec::new();

        drain_preserving_capacity(&mut allocators, |allocator| released.push(allocator));

        assert_eq!(released, [1, 2, 3]);
        assert!(allocators.is_empty());
        assert_eq!(allocators.as_ptr(), allocation);
        assert_eq!(allocators.capacity(), capacity);
    }
}

impl Taken {
              fn let_go(&mut self) {
        for kind in &mut self.by_kind {
            drain_preserving_capacity(kind, |pooled| {
                let mut state = lock(&pooled);
                state.taken = false;
                if state.leases == 0 {
                    drop(state);
                    free(pooled);
                }
            });
        }
    }
}

impl Drop for Taken {
    fn drop(&mut self) {
        self.let_go();
    }
}

thread_local! {
    static TAKEN: RefCell<Taken> = const { RefCell::new(Taken { frame: 0, by_kind: [Vec::new(), Vec::new(), Vec::new()] }) };
}

   fn open_with<T>(
    kind: usize,
    with: impl FnOnce(&ID3D12CommandAllocator) -> windows::core::Result<T>,
) -> windows::core::Result<(Lease, T)> {
    let frame = crate::queue::presented();
    let pooled = TAKEN
        .try_with(|taken| -> windows::core::Result<Arc<Pooled>> {
            let mut taken = taken.borrow_mut();
            if taken.frame != frame {
                taken.let_go();
                taken.frame = frame;
            }
            let found = taken.by_kind[kind].iter().find(|p| claim(p, frame)).cloned();
            match found {
                Some(p) => Ok(p),
                None => {
                    let p = take(kind, true)?;
                    claim(&p, frame);
                    taken.by_kind[kind].push(p.clone());
                    Ok(p)
                }
            }
        })
        .unwrap_or_else(|_| {
            let p = take(kind, false)?;
            claim(&p, frame);
            Ok(p)
        })?;
    let lease = Lease { pooled, recording: AtomicBool::new(true) };
    COUNTS[LISTS].fetch_add(1, Relaxed);
    let made = with(&lease.pooled.allocator)?;
    Ok((lease, made))
}

 fn claim(pooled: &Pooled, frame: u64) -> bool {
    let mut state = lock(pooled);
    if state.recording {
        return false;
    }
    state.recording = true;
    state.leases += 1;
    if state.frame != frame {
        state.frame = frame;
        COUNTS[USED].fetch_add(1, Relaxed);
    }
    true
}

  fn take(kind: usize, taken: bool) -> windows::core::Result<Arc<Pooled>> {
    let kept = {
        let mut free = FREE.lock().unwrap_or_else(|e| e.into_inner());
        let p = free[kind].pop();
        if p.is_some() {
            FREE_LEN[kind].fetch_sub(1, Relaxed);
        }
        p
    };
    let pooled = match kept {
        Some(p) => p,
        None => {
            let pending = {
                let mut q = TO_RESET.lock().unwrap_or_else(|e| e.into_inner());
                q.iter().rposition(|p| p.kind == kind).map(|i| q.swap_remove(i))
            };
            if let Some(p) = pending {
                if let Err(e) = unsafe { p.allocator.Reset() } {
                    crate::host::fail(format_args!("a command allocator did not reset ({e})"));
                }
                COUNTS[RESET].fetch_add(1, Relaxed);
                p
            } else {
                let Some(host) = crate::host::host() else {
                    return Err(windows::core::Error::empty());
                };
                crate::made::at(if kind == COPY { "copy command allocator" } else { "command allocator" }, 0);
                let allocator: ID3D12CommandAllocator = unsafe { host.device.CreateCommandAllocator(KINDS[kind]) }?;
                COUNTS[ALIVE].fetch_add(1, Relaxed);
                Arc::new(Pooled { allocator, kind, state: Mutex::default() })
            }
        }
    };
    lock(&pooled).taken = taken;
    Ok(pooled)
}

   pub(crate) fn open(kind: usize, list: &ID3D12GraphicsCommandList) -> windows::core::Result<Lease> {
    open_with(kind, |allocator| unsafe { list.Reset(allocator, None) }).map(|(lease, ())| lease)
}

  pub(crate) fn create(kind: usize, device: &ID3D12Device) -> windows::core::Result<(Lease, ID3D12GraphicsCommandList)> {
    open_with(kind, |allocator| unsafe { device.CreateCommandList(0, KINDS[kind], allocator, None) })
}

 pub(crate) fn closed_list(kind: usize, device: &ID3D12Device) -> windows::core::Result<ID3D12GraphicsCommandList> {
    use windows::core::Interface;
    unsafe { device.cast::<ID3D12Device4>()?.CreateCommandList1(0, KINDS[kind], D3D12_COMMAND_LIST_FLAG_NONE) }
}

const USED: usize = 0;
const RESET: usize = 1;
const LISTS: usize = 2;
const SKIPPED: usize = 3;
const ALIVE: usize = 4;
    static COUNTS: [AtomicU64; 5] = [const { AtomicU64::new(0) }; 5];

  pub(crate) fn skipped() {
    COUNTS[SKIPPED].fetch_add(1, Relaxed);
}

    #[cfg(feature = "diagnostics")]
static UNTOUCHED: AtomicU64 = AtomicU64::new(0);

 #[cfg(feature = "diagnostics")]
pub(crate) fn sent_untouched() {
    UNTOUCHED.fetch_add(1, Relaxed);
}

  pub(crate) fn log(frames: f64) {
    let [used, reset, lists, skipped] = [USED, RESET, LISTS, SKIPPED].map(|i| COUNTS[i].swap(0, Relaxed));
    let free = FREE.lock().unwrap_or_else(|e| e.into_inner()).iter().map(Vec::len).sum::<usize>();
    #[cfg(feature = "diagnostics")]
    let untouched = format!(
        "; host lists sent that hold no work (no draw, dispatch, copy, clear, texture state or bottom-of-pipe write) {:.1}",
        UNTOUCHED.swap(0, Relaxed) as f64 / frames
    );
    #[cfg(not(feature = "diagnostics"))]
    let untouched = "";
    tracing::debug!(
        "command allocators a frame: {:.1} recorded into, {:.1} lists opened on them ({:.1} an allocator), {:.1} reset; \
         {} alive, {free} of them reset and free; host lists not sent as they held nothing {:.1}{untouched}",
        used as f64 / frames,
        lists as f64 / frames,
        lists as f64 / used.max(1) as f64,
        reset as f64 / frames,
        COUNTS[ALIVE].load(Relaxed),
        skipped as f64 / frames,
    );
}
