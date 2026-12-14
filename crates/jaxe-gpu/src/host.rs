      use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};

use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_12_0;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{CreateEventW, INFINITE, WaitForSingleObject};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{Interface, PCWSTR, w};

use crate::askwhy::{Ask, Who};
use crate::hostmem::Pool;

  pub(crate) fn pc_state(state: u32) -> u32 {
    state & 0x01ff_ffff
}

   pub(crate) fn texture_state(state: u32) -> u32 {
    const BUFFER_ONLY: u32 = 0x1 | 0x2 | 0x100 | 0x200;
    pc_state(state) & !BUFFER_ONLY
}

  const TARGET_SLOTS: u32 = D3D12_SIMULTANEOUS_RENDER_TARGET_COUNT;

           struct TargetViews {
    rtvs: ID3D12DescriptorHeap,
    dsvs: ID3D12DescriptorHeap,
}

thread_local! {
    static TARGET_VIEWS: std::cell::OnceCell<TargetViews> = const { std::cell::OnceCell::new() };
}

pub(crate) struct Host {
    pub(crate) dynamic_depth_bias: bool,
    pub(crate) device: ID3D12Device,
         queues: [ID3D12CommandQueue; 2],
         fences: [ID3D12Fence; 2],
              submitted: Mutex<[u64; 2]>,
              signalled: [std::sync::atomic::AtomicU64; 2],
                   waited: Mutex<[u64; 2]>,
              ordered: [std::sync::atomic::AtomicU64; 2],
              sends_made: std::sync::atomic::AtomicBool,
              sends_at: std::sync::atomic::AtomicU64,
                   copy_queue: ID3D12CommandQueue,
    copy_fence: ID3D12Fence,
              copy_sent: std::sync::atomic::AtomicU64,
              copy_waited: Mutex<[u64; 2]>,
                        tiles_fence: ID3D12Fence,
    tiles_sent: std::sync::atomic::AtomicU64,
    tiles_waited: std::sync::atomic::AtomicU64,
         event: HANDLE,
              rtv_size: u32,
         messages: Option<ID3D12InfoQueue>,
    presenter: Mutex<Option<Presenter>>,
              adapter: Option<IDXGIAdapter3>,
}

unsafe impl Send for Host {}
unsafe impl Sync for Host {}

      static RETIRED: Mutex<Vec<(u64, Retired)>> = Mutex::new(Vec::new());
 static STARTED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static FINISHED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

   pub(crate) fn submissions() -> (u64, u64) {
    (STARTED.load(Ordering::Acquire), FINISHED.load(Ordering::Acquire))
}

  type Small = (crate::allocators::Lease, ID3D12GraphicsCommandList);

       type SmallList = (
    u64,
    Option<crate::allocators::Lease>,
    ID3D12GraphicsCommandList,
    Vec<std::sync::Arc<crate::shadow::Shadow>>,
);
static SMALL_LISTS: Mutex<Vec<SmallList>> = Mutex::new(Vec::new());
  static SMALL_COMPUTE_LISTS: Mutex<Vec<SmallList>> = Mutex::new(Vec::new());

 fn small_pool(kind: usize) -> &'static Mutex<Vec<SmallList>> {
    if kind == crate::allocators::COMPUTE { &SMALL_COMPUTE_LISTS } else { &SMALL_LISTS }
}

    type CopyList = (u64, Option<crate::allocators::Lease>, ID3D12GraphicsCommandList);
static COPY_LISTS: Mutex<std::collections::VecDeque<CopyList>> = Mutex::new(std::collections::VecDeque::new());
static READY_COPY_LISTS: Mutex<Vec<ID3D12GraphicsCommandList>> = Mutex::new(Vec::new());

static SMALL_PARTS: [std::sync::atomic::AtomicU64; 3] = [const { std::sync::atomic::AtomicU64::new(0) }; 3];
static TEX_PARTS: [std::sync::atomic::AtomicU64; 4] = [const { std::sync::atomic::AtomicU64::new(0) }; 4];
 static COPY_STATS: [std::sync::atomic::AtomicU64; 9] = [const { std::sync::atomic::AtomicU64::new(0) }; 9];
 static MIPS_STATS: [std::sync::atomic::AtomicU64; 7] = [const { std::sync::atomic::AtomicU64::new(0) }; 7];

  fn keep_small(number: u64, small: Small, held: Vec<std::sync::Arc<crate::shadow::Shadow>>) {
    keep_small_of(crate::allocators::DIRECT, number, small, held);
}

 fn keep_small_of(kind: usize, number: u64, (lease, list): Small, held: Vec<std::sync::Arc<crate::shadow::Shadow>>) {
    lease.closed();
    small_pool(kind).lock().unwrap_or_else(|e| e.into_inner()).push((number, Some(lease), list, held));
}

  fn keep_copy(number: u64, (lease, list): Small) {
    lease.closed();
    COPY_LISTS.lock().unwrap_or_else(|e| e.into_inner()).push_back((number, Some(lease), list));
}

   static COPIES_UNSIGNALLED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

    static COPY_WAITS: [std::sync::atomic::AtomicU64; 2] = [const { std::sync::atomic::AtomicU64::new(0) }; 2];

   static COPY_COUNTS: [std::sync::atomic::AtomicU64; 2 * COPY_CLASSES + 2] =
    [const { std::sync::atomic::AtomicU64::new(0) }; 2 * COPY_CLASSES + 2];
const COPY_LIST_COUNT: usize = 2 * COPY_CLASSES;
const COPY_SIGNAL_COUNT: usize = 2 * COPY_CLASSES + 1;

 #[derive(Clone, Copy)]
#[repr(usize)]
pub(crate) enum CopyClass {
         Heap = 0,
         Object = 1,
         Taken = 2,
         Pieces = 3,
}

 const COPY_CLASSES: usize = 4;

   pub(crate) struct CopyUp {
    pub(crate) class: CopyClass,
    pub(crate) to: ID3D12Resource,
    pub(crate) from: ID3D12Resource,
    pub(crate) offset: u64,
    pub(crate) at: u64,
    pub(crate) len: u64,
}

  #[cfg(test)]
#[derive(Default)]
struct Spans(std::collections::BTreeMap<u64, u64>);

#[cfg(test)]
impl Spans {
    fn clear(&mut self) {
        self.0.clear();
    }

         fn covers(&self, from: u64, to: u64) -> bool {
        if from >= to {
            return true;
        }
        self.0.range(..=from).next_back().is_some_and(|(_, &end)| end >= to)
    }

         fn meets(&self, from: u64, to: u64) -> bool {
        if from >= to {
            return false;
        }
        self.0.range(..to).next_back().is_some_and(|(_, &end)| end > from)
    }

              fn build_from_sorted(&mut self, ranges: &mut [(u64, u64)]) {
        self.0.clear();
        if ranges.is_empty() {
            return;
        }
        ranges.sort_unstable_by(|a, b| a.0.cmp(&b.0).then_with(|| b.1.cmp(&a.1)));
        let mut cur = ranges[0];
        for &r in &ranges[1..] {
            if r.0 <= cur.1 {
                cur.1 = cur.1.max(r.1);
            } else {
                self.0.insert(cur.0, cur.1);
                cur = r;
            }
        }
        self.0.insert(cur.0, cur.1);
    }

    #[inline]
    fn add(&mut self, from: u64, to: u64) {
        if from >= to {
            return;
        }
        if self.0.is_empty() {
            self.0.insert(from, to);
            return;
        }
        self.add_nonempty(from, to, None);
    }

         #[inline]
    fn covers_and_add(&mut self, from: u64, to: u64) -> bool {
        if from >= to {
            return true;
        }
        if self.0.is_empty() {
            self.0.insert(from, to);
            return false;
        }
        let prev = self.0.range(..=from).next_back().map(|(&s, &e)| (s, e));
        if let Some((_, end)) = prev
            && end >= to
        {
            return true;
        }
        self.add_nonempty(from, to, Some(prev));
        false
    }

    #[inline]
    fn add_nonempty(&mut self, from: u64, to: u64, pre_prev: Option<Option<(u64, u64)>>) {
        let mut to_merge: [u64; 16] = [0; 16];
        let mut to_merge_len = 0;
        let mut new_from = from;
        let mut new_to = to;

        let mut first_processed: Option<u64> = None;
        let prev = match pre_prev {
            Some(p) => p,
            None => self.0.range(..from).next_back().map(|(&s, &e)| (s, e)),
        };
        if let Some((start, end)) = prev {
            if end >= from {
                new_from = new_from.min(start);
                new_to = new_to.max(end);
                to_merge[0] = start;
                to_merge_len = 1;
                first_processed = Some(start);
            }
        }

        for (&start, &end) in self.0.range(new_from..) {
            if let Some(first) = first_processed {
                if start == first {
                    continue;
                }
            }
            if start > new_to {
                break;  
            }
            new_from = new_from.min(start);
            new_to = new_to.max(end);
            if to_merge_len < 16 {
                to_merge[to_merge_len] = start;
                to_merge_len += 1;
            }
        }

        if to_merge_len >= 16 {
            let mut heap_merge: Vec<u64> = Vec::with_capacity(to_merge_len + 16);
            heap_merge.extend_from_slice(&to_merge[..16]);
            for (&start, &end) in self.0.range(new_from..) {
                if start > new_to {
                    break;
                }
                heap_merge.push(start);
                new_to = new_to.max(end);
            }
            for start in heap_merge {
                self.0.remove(&start);
            }
        } else {
            for i in 0..to_merge_len {
                self.0.remove(&to_merge[i]);
            }
        }

        self.0.insert(new_from, new_to);
    }
}

 #[derive(Default)]
struct CopyRunsScratch {
    coords_u64: Vec<u64>,
    coords_pair: Vec<(usize, u64)>,
    ranges: Vec<(u32, u32)>,
    dsu_next: Vec<u32>,
    seg_tree: Vec<u64>,
    kept: Vec<bool>,
    runs_data: Vec<usize>,
    run_bounds: Vec<(usize, usize)>,
}

#[inline(always)]
fn dsu_find(next: &mut [u32], mut x: u32) -> u32 {
    while next[x as usize] != x {
        let p = next[x as usize];
        let gp = next[p as usize];
        next[x as usize] = gp;
        x = p;
    }
    x
}

#[inline(always)]
fn seg_push(tree: &mut [u64], node: usize) {
    let v = tree[node];
    let lazy = (v >> 32) as u32;
    if lazy != 0 {
        let packed = u64::from(lazy) | (u64::from(lazy) << 32);
        tree[node * 2] = packed;
        tree[node * 2 + 1] = packed;
        tree[node] = v & 0xFFFF_FFFF;
    }
}

fn seg_has_val(tree: &mut [u64], node: usize, nl: u32, nr: u32, ql: u32, qr: u32, val: u32) -> bool {
    let v = tree[node];
    let max = v as u32;
    if max < val || qr <= nl || nr <= ql {
        return false;
    }
    let lazy = (v >> 32) as u32;
    if lazy == val || (ql <= nl && nr <= qr) {
        return true;
    }
    seg_push(tree, node);
    let mid = nl + (nr - nl) / 2;
    seg_has_val(tree, node * 2, nl, mid, ql, qr, val)
        || seg_has_val(tree, node * 2 + 1, mid, nr, ql, qr, val)
}

fn seg_assign(tree: &mut [u64], node: usize, nl: u32, nr: u32, ql: u32, qr: u32, val: u32) {
    if qr <= nl || nr <= ql {
        return;
    }
    if ql <= nl && nr <= qr {
        tree[node] = u64::from(val) | (u64::from(val) << 32);
        return;
    }
    seg_push(tree, node);
    let mid = nl + (nr - nl) / 2;
    seg_assign(tree, node * 2, nl, mid, ql, qr, val);
    seg_assign(tree, node * 2 + 1, mid, nr, ql, qr, val);
    let lmax = tree[node * 2] as u32;
    let rmax = tree[node * 2 + 1] as u32;
    tree[node] = u64::from(lmax.max(rmax)) | (tree[node] & 0xFFFF_FFFF_0000_0000);
}

fn finish_runs(
    copies_len: usize,
    kept: &mut Vec<bool>,
    ranges: &[(u32, u32)],
    dsu_next: &mut Vec<u32>,
    seg_tree: &mut Vec<u64>,
    runs_data: &mut Vec<usize>,
    run_bounds: &mut Vec<(usize, usize)>,
    coords_len: usize,
) {
    kept.clear();
    kept.resize(copies_len, false);
    runs_data.clear();
    run_bounds.clear();
    if coords_len < 2 {
        return;
    }
    dsu_next.clear();
    dsu_next.extend(0..coords_len as u32);
    for i in (0..copies_len).rev() {
        let (l, r) = ranges[i];
        if l >= r {
            continue;
        }
        let mut cur = dsu_find(dsu_next, l);
        if cur < r {
            kept[i] = true;
            while cur < r {
                let nxt = dsu_find(dsu_next, cur + 1);
                dsu_next[cur as usize] = nxt;
                cur = nxt;
            }
        }
    }
    let num_elem = (coords_len - 1) as u32;
    let tree_len = (num_elem as usize).next_power_of_two() * 2;
    seg_tree.clear();
    seg_tree.resize(tree_len, 0);
    let mut run_id = 1u32;
    let mut cur_start = 0usize;
    for i in 0..copies_len {
        if !kept[i] {
            continue;
        }
        let (l, r) = ranges[i];
        if run_bounds.is_empty() {
            run_bounds.push((0, 0));
        } else if seg_has_val(seg_tree, 1, 0, num_elem, l, r, run_id) {
            let prev_end = runs_data.len();
            if let Some(last) = run_bounds.last_mut() {
                *last = (cur_start, prev_end);
            }
            cur_start = prev_end;
            run_bounds.push((cur_start, cur_start));
            run_id += 1;
        }
        seg_assign(seg_tree, 1, 0, num_elem, l, r, run_id);
        runs_data.push(i);
    }
    if let Some(last) = run_bounds.last_mut() {
        *last = (cur_start, runs_data.len());
    }
}

  fn copy_runs_into(copies: &[(usize, u64, u64)], same_dest: bool, scratch: &mut CopyRunsScratch) {
    scratch.kept.clear();
    scratch.runs_data.clear();
    scratch.run_bounds.clear();
    if copies.is_empty() {
        return;
    }
    scratch.ranges.clear();
    scratch.ranges.reserve(copies.len());
    if same_dest {
        scratch.coords_u64.clear();
        scratch.coords_u64.reserve(copies.len() * 2);
        for &(_, at, len) in copies {
            if len > 0 {
                scratch.coords_u64.push(at);
                scratch.coords_u64.push(at + len);
            }
        }
        scratch.coords_u64.sort_unstable();
        scratch.coords_u64.dedup();
        for &(_, at, len) in copies {
            if len == 0 {
                scratch.ranges.push((0, 0));
            } else {
                let l = scratch.coords_u64.binary_search(&at).unwrap_or(0) as u32;
                let r = scratch.coords_u64.binary_search(&(at + len)).unwrap_or(0) as u32;
                scratch.ranges.push((l, r));
            }
        }
        finish_runs(
            copies.len(),
            &mut scratch.kept,
            &scratch.ranges,
            &mut scratch.dsu_next,
            &mut scratch.seg_tree,
            &mut scratch.runs_data,
            &mut scratch.run_bounds,
            scratch.coords_u64.len(),
        );
    } else {
        scratch.coords_pair.clear();
        scratch.coords_pair.reserve(copies.len() * 2);
        for &(to, at, len) in copies {
            if len > 0 {
                scratch.coords_pair.push((to, at));
                scratch.coords_pair.push((to, at + len));
            }
        }
        scratch.coords_pair.sort_unstable();
        scratch.coords_pair.dedup();
        for &(to, at, len) in copies {
            if len == 0 {
                scratch.ranges.push((0, 0));
            } else {
                let l = scratch.coords_pair.binary_search(&(to, at)).unwrap_or(0) as u32;
                let r = scratch.coords_pair.binary_search(&(to, at + len)).unwrap_or(0) as u32;
                scratch.ranges.push((l, r));
            }
        }
        finish_runs(
            copies.len(),
            &mut scratch.kept,
            &scratch.ranges,
            &mut scratch.dsu_next,
            &mut scratch.seg_tree,
            &mut scratch.runs_data,
            &mut scratch.run_bounds,
            scratch.coords_pair.len(),
        );
    }
}

    pub(crate) fn copy_line(frames: f64) {
    let c: [u64; 2 * COPY_CLASSES + 2] = std::array::from_fn(|i| COPY_COUNTS[i].swap(0, Ordering::Relaxed));
    let waits = COPY_WAITS.each_ref().map(|c| c.swap(0, Ordering::Relaxed));
    if c.iter().all(|&v| v == 0) && waits == [0, 0] {
        return;
    }
    let n = |v: u64| v as f64 / frames;
    let mb = |v: u64| v as f64 / 1e6 / frames;
    let class = |k: CopyClass| (n(c[2 * k as usize]), mb(c[2 * k as usize + 1]));
    let [h, o, t, w] = [CopyClass::Heap, CopyClass::Object, CopyClass::Taken, CopyClass::Pieces].map(class);
    tracing::debug!(
        "the copy queue per frame: copies sent (MB) of the fed graphics heap {:.1} ({:.2}), of buffer objects {:.1} \
         ({:.2}), of taken buffers {:.1} ({:.2}), of pieces {:.1} ({:.2}); {:.1} lists, {:.1} fence \
         signals; host submissions put behind it {:.1}, of them {:.1} it had not reached",
        h.0,
        h.1,
        o.0,
        o.1,
        t.0,
        t.1,
        w.0,
        w.1,
        n(c[COPY_LIST_COUNT]),
        n(c[COPY_SIGNAL_COUNT]),
        n(waits[0]),
        n(waits[1]),
    );
}

 struct Retired(#[allow(dead_code)] Box<dyn std::any::Any>);
unsafe impl Send for Retired {}

 pub(crate) fn now_ms() -> u64 {
    static EPOCH: OnceLock<std::time::Instant> = OnceLock::new();
    EPOCH.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64
}

     static COARSE_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

  pub(crate) fn tick() {
    COARSE_MS.fetch_max(now_ms(), Ordering::Relaxed);
}

     pub(crate) fn moment() -> u64 {
    let ms = match COARSE_MS.load(Ordering::Relaxed) {
        0 => now_ms(),
        ms => ms,
    };
    (crate::frame::current() << 32) | ((ms / 100) & 0xffff_ffff)
}

    pub(crate) fn fresh_id() -> u64 {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

   pub(crate) fn note_used(used: &std::sync::atomic::AtomicU64) {
    let now = moment();
    if used.load(Ordering::Relaxed) != now {
        used.store(now, Ordering::Relaxed);
    }
}

    pub(crate) fn long_ago(moment: u64, ms: u64, frames: u64) -> bool {
    let now = self::moment();
    let tenths = (now & 0xffff_ffff).saturating_sub(moment & 0xffff_ffff);
    (now >> 32).saturating_sub(moment >> 32) >= frames && tenths * 100 >= ms
}

 pub(crate) fn available_physical_ram() -> Option<u64> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut m: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    m.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
    let ok = unsafe { GlobalMemoryStatusEx(&mut m) } != 0;
    ok.then_some(m.ullAvailPhys)
}

  pub(crate) fn ram_idle_ms(available: Option<u64>, [normal, moderate, high]: [u64; 3]) -> u64 {
    const GIB: u64 = 1024 * 1024 * 1024;
    match available {
        Some(bytes) if bytes < 2 * GIB => high,
        Some(bytes) if bytes < 4 * GIB => moderate,
        _ => normal,
    }
}

   fn host_ram_floor_mb() -> u64 {
    static FLOOR: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *FLOOR.get_or_init(|| host_ram_floor_from(std::env::var("JAXE_HOST_RAM_FLOOR_MB").ok().as_deref()))
}

fn host_ram_floor_from(value: Option<&str>) -> u64 {
    value
        .and_then(|v| v.trim().parse::<u64>().ok())
        .unwrap_or(768)
        .min(1 << 26)
}

fn host_ram_ok_for(avail: Option<u64>, floor_mb: u64) -> bool {
    floor_mb == 0 || avail.map_or(true, |a| (a >> 20) >= floor_mb)
}

 pub(crate) fn host_ram_ok() -> bool {
    host_ram_ok_for(available_physical_ram(), host_ram_floor_mb())
}

#[cfg(test)]
mod host_ram_floor_tests {
    use super::*;

    #[test]
    fn the_ram_floor_is_a_megabyte_count_with_a_sane_default() {
        assert_eq!(host_ram_floor_from(None), 768);
        assert_eq!(host_ram_floor_from(Some("512")), 512);
        assert_eq!(host_ram_floor_from(Some(" 0 ")), 0);
        assert_eq!(host_ram_floor_from(Some("soon")), 768);
    }

    #[test]
    fn the_measured_death_state_is_not_room() {
        assert!(!host_ram_ok_for(Some(147 << 20), 768));
        assert!(host_ram_ok_for(Some(768 << 20), 768));
        assert!(!host_ram_ok_for(Some((768 << 20) - (1 << 20)), 768));
    }

    #[test]
    fn unknown_ram_and_a_zero_floor_count_as_room() {
        assert!(host_ram_ok_for(None, 768));
        assert!(host_ram_ok_for(Some(0), 0));
        assert!(host_ram_ok_for(None, 0));
    }
}

    pub(crate) fn references(object: &impl Interface) -> u32 {
    type Method = unsafe extern "system" fn(*mut std::ffi::c_void) -> u32;
    let raw = object.as_raw();
    unsafe {
        let methods = *raw.cast::<*const [Method; 3]>();
        ((*methods)[1])(raw);
        ((*methods)[2])(raw)
    }
}

  fn sweep() {
    tick();
    crate::descriptor::stage::sweep();
    static LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let now = now_ms();
    let last = LAST.load(Ordering::Relaxed);
    if now < last + 1000
        || LAST
            .compare_exchange(last, now, Ordering::Relaxed, Ordering::Relaxed)
            .is_err()
    {
        return;
    }
    crate::pipeline::save_lists_soon();
    crate::shadow::let_go_idle();
    trim_empty_heaps_over_budget(now);
}

    fn trim_empty_heaps_over_budget(now: u64) {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let on = *ON.get_or_init(|| {
        let on = !std::env::var("JAXE_OVERBUDGET_RECLAIM").is_ok_and(|v| matches!(v.trim(), "0" | "off" | "false" | "no"));
        tracing::info!(on, "card memory: empty buffer-pool heaps given back over the budget (JAXE_OVERBUDGET_RECLAIM)");
        on
    });
    if !on {
        return;
    }
    let Some(f) = crate::cardmem::figures() else { return };
    if f.budget == 0 || f.used <= f.budget {
        return;
    }
    static LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    if now < LAST.load(Ordering::Relaxed) + 5_000 {
        return;
    }
    LAST.store(now, Ordering::Relaxed);
    let (heaps, bytes) = crate::heaps::trim_empty();
    if heaps > 0 {
        tracing::info!(
            "card memory: over the budget, {heaps} empty pool heaps given back ({} MB); used {} / budget {} MB",
            bytes >> 20,
            f.used >> 20,
            f.budget >> 20
        );
    }
}

   fn reclaim_pool_views() {
    static LAST: Mutex<(u64, u64, u64)> = Mutex::new((0, 0, 0));
    let before = crate::regions::pool_placements();
    if before < 2 || started() > finished() {
        return;
    }
    let now = now_ms();
    let ended = crate::descriptor::ended_count();
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if last.0 == before && (last.1 == ended || now < last.2 + 1000) {
        return;
    }
    let entries = (last.0 == before)
        .then(|| crate::descriptor::ended_in(last.1, ended))
        .flatten()
        .map(|mut entries| {
            entries.sort_unstable();
            entries.dedup();
            entries
        });
    let count = crate::descriptor::reclaim_pool_views(before, entries.as_deref());
    if count > 0 || last.0 != before {
        tracing::info!(before, count, "alias pool: retired ended views of superseded placements");
    }
    *last = (before, ended, now);
}

 pub(crate) fn finished() -> u64 {
    FINISHED.load(Ordering::Acquire)
}

 pub(crate) fn started() -> u64 {
    STARTED.load(Ordering::Acquire)
}

  fn notes_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("JAXE_NOTE_BUFFERS").is_some_and(|v| v == "1"))
}

     pub(crate) fn note_buffer(what: &'static str, buffer: &ID3D12Resource, size: u64) {
    if size < (1 << 20) || !notes_on() {
        return;
    }
    let at = unsafe { buffer.GetGPUVirtualAddress() };
    tracing::debug!(what, size, at = format_args!("{at:#x}"), "noted host objects: a buffer made");
    Gone::attach(buffer, what, format!("size={size} at={at:#x}"));
}

    pub(crate) fn note_texture(what: &'static str, texture: &ID3D12Resource) {
    if !notes_on() {
        return;
    }
    let Some(host) = host() else { return };
    let (desc, size) = unsafe {
        let desc = texture.GetDesc();
        (desc, host.device.GetResourceAllocationInfo(0, &[desc]).SizeInBytes)
    };
    if size < (1 << 20) {
        return;
    }
    let shape = format!(
        "size={size} {}x{}x{} levels={} format={} flags={:#x}",
        desc.Width, desc.Height, desc.DepthOrArraySize, desc.MipLevels, desc.Format.0, desc.Flags.0
    );
    tracing::debug!(what, "noted host objects: a texture made, {shape}");
    Gone::attach(texture, what, shape);
}

     #[repr(C)]
struct Gone {
    methods: &'static GoneMethods,
    refs: AtomicU32,
    what: &'static str,
    shape: String,
         #[cfg(feature = "diagnostics")]
    object: usize,
}

#[repr(C)]
struct GoneMethods {
    query: unsafe extern "system" fn(*mut std::ffi::c_void, *const windows::core::GUID, *mut *mut std::ffi::c_void) -> windows::core::HRESULT,
    add_ref: unsafe extern "system" fn(*mut std::ffi::c_void) -> u32,
    release: unsafe extern "system" fn(*mut std::ffi::c_void) -> u32,
}

 const GONE_KEY: windows::core::GUID = windows::core::GUID::from_u128(0x5d1c_7a3e_9b42_4f0e_8c61_2a7d_e3b9_0f14);

static GONE_METHODS: GoneMethods = GoneMethods { query: Gone::query, add_ref: Gone::add_ref, release: Gone::release };

impl Gone {
              fn attach(object: &ID3D12Resource, what: &'static str, shape: String) {
        Gone::attach_as(object, &GONE_KEY, what, shape);
    }

         fn attach_as(object: &ID3D12Resource, key: &windows::core::GUID, what: &'static str, shape: String) {
        let gone = Box::into_raw(Box::new(Gone {
            methods: &GONE_METHODS,
            refs: AtomicU32::new(1),
            what,
            shape,
            #[cfg(feature = "diagnostics")]
            object: object.as_raw() as usize,
        }));
        let unknown = unsafe { windows::core::IUnknown::from_raw(gone.cast()) };
        if let Err(e) = unsafe { object.SetPrivateDataInterface(key, &unknown) } {
            tracing::warn!(error = %e, what, "noted host objects: one takes no private data; its end is not said");
        }
    }

    unsafe extern "system" fn query(
        this: *mut std::ffi::c_void,
        iid: *const windows::core::GUID,
        out: *mut *mut std::ffi::c_void,
    ) -> windows::core::HRESULT {
        if out.is_null() {
            return windows::Win32::Foundation::E_POINTER;
        }
        unsafe {
            if !iid.is_null() && *iid == windows::core::IUnknown::IID {
                Gone::add_ref(this);
                *out = this;
                return windows::Win32::Foundation::S_OK;
            }
            *out = std::ptr::null_mut();
        }
        windows::Win32::Foundation::E_NOINTERFACE
    }

    unsafe extern "system" fn add_ref(this: *mut std::ffi::c_void) -> u32 {
        unsafe { &*this.cast::<Gone>() }.refs.fetch_add(1, Ordering::Relaxed) + 1
    }

    unsafe extern "system" fn release(this: *mut std::ffi::c_void) -> u32 {
        let left = unsafe { &*this.cast::<Gone>() }.refs.fetch_sub(1, Ordering::AcqRel) - 1;
        if left == 0 {
            let gone = unsafe { Box::from_raw(this.cast::<Gone>()) };
            #[cfg(feature = "diagnostics")]
            if gone.what == crate::shows::WHAT {
                crate::shows::gone(gone.object, &gone.shape);
                return left;
            }
            tracing::debug!(what = gone.what, "noted host objects: one gone, {}", gone.shape);
            #[cfg(feature = "diagnostics")]
            if gone.what == LET_GO_WHAT {
                let mut let_go = LET_GO.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(map) = let_go.as_mut() {
                    map.remove(&gone.object);
                    LET_GO_N.store(map.len(), Ordering::Relaxed);
                }
            }
        }
        left
    }
}

 #[cfg(feature = "diagnostics")]
const SHOWN_KEY: windows::core::GUID = windows::core::GUID::from_u128(0x5d1c_7a3e_9b42_4f0e_8c61_2a7d_e3b9_0f16);

  #[cfg(feature = "diagnostics")]
pub(crate) fn watch_shown(object: &ID3D12Resource, shape: String) {
    Gone::attach_as(object, &SHOWN_KEY, crate::shows::WHAT, shape);
}

           #[cfg(feature = "diagnostics")]
static LET_GO: Mutex<Option<FastMap<usize, String>>> = Mutex::new(None);
#[cfg(feature = "diagnostics")]
static LET_GO_N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
#[cfg(feature = "diagnostics")]
const LET_GO_WHAT: &str = "a texture let go at a held slot's null";
 #[cfg(feature = "diagnostics")]
const LET_GO_KEY: windows::core::GUID = windows::core::GUID::from_u128(0x5d1c_7a3e_9b42_4f0e_8c61_2a7d_e3b9_0f15);

       #[cfg(feature = "diagnostics")]
pub(crate) fn let_go_at_null(texture: &ID3D12Resource, slot: u32, handle: u64, showed: &str, others: impl FnOnce() -> (usize, Vec<u32>)) {
         const LET_GO_LOOKS: u64 = 8;
    const LET_GO_SAID: u64 = 4000;
    static LOOKS: Mutex<(u64, u64)> = Mutex::new((u64::MAX, 0));
    static SAID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let raw = texture.as_raw() as usize;
    let frame = crate::frame::current();
    let beside = references(texture).saturating_sub(2);
    let d = unsafe { texture.GetDesc() };
    let shape = format!(
        "{}x{}x{} levels={} format={} flags={:#x}",
        d.Width, d.Height, d.DepthOrArraySize, d.MipLevels, d.Format.0, d.Flags.0
    );
    let slots = if beside == 0 {
        "none looked for".to_string()
    } else {
        let look = {
            let mut looks = LOOKS.lock().unwrap_or_else(|e| e.into_inner());
            if looks.0 != frame {
                *looks = (frame, 0);
            }
            looks.1 += 1;
            looks.1 <= LET_GO_LOOKS
        };
        if look {
            let (n, first) = others();
            format!("{n} {first:?}")
        } else {
            "not looked for (the frame's walks are spent)".to_string()
        }
    };
    let said = format!(
        "slot {slot} at {handle:#x}, frame {frame}, {shape}, object {raw:#x}; it showed {showed}; references beside the slot's {beside} (other slots of the heap, lists, staged views, the texture's owner); other slots that keep it: {slots}"
    );
    let first = {
        let mut let_go = LET_GO.lock().unwrap_or_else(|e| e.into_inner());
        let map = let_go.get_or_insert_with(Default::default);
        let first = map.insert(raw, said.clone()).is_none();
        LET_GO_N.store(map.len(), Ordering::Relaxed);
        first
    };
    if SAID.fetch_add(1, Ordering::Relaxed) < LET_GO_SAID {
        tracing::trace!("freed view slots: a held slot's null lets go of a host texture{}: {said}", if first { "" } else { " (let go by another such null before)" });
    }
    if first {
        name(texture, || format!("let go at null: slot {slot} frame {frame} {shape}"));
        Gone::attach_as(texture, &LET_GO_KEY, LET_GO_WHAT, said);
    }
}

   #[cfg(feature = "diagnostics")]
pub(crate) fn shown_after_let_go(texture: &ID3D12Resource, slot: u32, by: &str) {
    if LET_GO_N.load(Ordering::Relaxed) == 0 {
        return;
    }
    static SAID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let let_go = LET_GO.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(said) = let_go.as_ref().and_then(|map| map.get(&(texture.as_raw() as usize)))
        && SAID.fetch_add(1, Ordering::Relaxed) < 400
    {
        tracing::debug!(
            "freed view slots: slot {slot} is made ({by}) of a host texture a held slot's null let go of (frame {}): {said}",
            crate::frame::current()
        );
    }
}

  pub(crate) fn retire<T: 'static>(object: T) {
    let started = STARTED.load(Ordering::Acquire);
    if started <= FINISHED.load(Ordering::Acquire) {
        RETIREMENTS[0].fetch_add(1, Ordering::Relaxed);
        drop(object);
        return;
    }
    RETIREMENTS[1].fetch_add(1, Ordering::Relaxed);
    RETIRED
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push((started, Retired(Box::new(object))));
}

 pub(crate) fn retire_vec<T: 'static>(objects: Vec<T>) {
    if !objects.is_empty() {
        retire(objects);
    }
}

 fn bury(finished: u64) {
    let done: Vec<(u64, Retired)> = {
        let mut retired = RETIRED.lock().unwrap_or_else(|e| e.into_inner());
        if retired.is_empty() {
            return;
        }
        let (done, keep) = std::mem::take(&mut *retired)
            .into_iter()
            .partition(|(at, _)| *at <= finished);
        *retired = keep;
        done
    };
    drop(done);
}

  static RETIREMENTS: [std::sync::atomic::AtomicU64; 2] = [const { std::sync::atomic::AtomicU64::new(0) }; 2];

  pub(crate) fn retired_waiting() -> usize {
    RETIRED.lock().unwrap_or_else(|e| e.into_inner()).len()
}

        static TRAIL: Mutex<std::collections::VecDeque<(u64, u32, String)>> = Mutex::new(std::collections::VecDeque::new());
 const TRAIL_MOST: usize = 96;

 pub(crate) fn now_us() -> u64 {
    static EPOCH: OnceLock<std::time::Instant> = OnceLock::new();
    EPOCH.get_or_init(std::time::Instant::now).elapsed().as_micros() as u64
}

 pub(crate) fn thread_id() -> u32 {
    unsafe { windows::Win32::System::Threading::GetCurrentThreadId() }
}

 pub(crate) fn trail(what: impl FnOnce() -> String) {
    let entry = (now_us(), thread_id(), what());
    let mut trail = TRAIL.lock().unwrap_or_else(|e| e.into_inner());
    if trail.len() >= TRAIL_MOST {
        trail.pop_front();
    }
    trail.push_back(entry);
}

   static SUBMITTING: [std::sync::atomic::AtomicU64; 3] = [const { std::sync::atomic::AtomicU64::new(0) }; 3];

fn submitting(phase: u64, lists: usize) {
    if phase == 1 {
        crate::overlay::threads::submitter_is(thread_id());
    }
    SUBMITTING[1].store(lists as u64, Ordering::Relaxed);
    SUBMITTING[2].store(now_us(), Ordering::Relaxed);
    SUBMITTING[0].store(phase, Ordering::Relaxed);
}

  pub(crate) fn submitting_now() -> String {
    let phase = match SUBMITTING[0].load(Ordering::Relaxed) {
        0 => "between submissions",
        1 => "preparing a submission",
        2 => "waiting for the card to run a submission",
        _ => "copying back what a submission wrote",
    };
    format!(
        "the submitting thread is {phase} (of {} lists) for {:.1} ms",
        SUBMITTING[1].load(Ordering::Relaxed),
        now_us().saturating_sub(SUBMITTING[2].load(Ordering::Relaxed)) as f64 / 1000.0
    )
}

   pub(crate) fn removal_context() -> String {
    use std::fmt::Write;
    let now = now_us();
    let ms = |at: u64| now.saturating_sub(at) as f64 / 1000.0;
    let phase = SUBMITTING[0].load(Ordering::Relaxed);
    let open = STARTED.load(Ordering::Relaxed).saturating_sub(FINISHED.load(Ordering::Relaxed));
    let card = match (phase, open) {
        (2, _) => String::new(),
        (_, 0) => " (nothing of ours was running on the card)".to_owned(),
        (_, n) => format!(" ({n} submissions started and not finished)"),
    };
    let phase = match phase {
        0 => "between submissions",
        1 => "preparing a submission",
        2 => "waiting for the card to run a submission",
        _ => "copying back what a submission wrote",
    };
    let mut text = format!(
        "the submitting thread was {phase}{card}, of {} lists, for {:.1} ms; {}; objects let go at once {} and after a running submission {}; submissions started {} finished {}",
        SUBMITTING[1].load(Ordering::Relaxed),
        ms(SUBMITTING[2].load(Ordering::Relaxed)),
        crate::pipeline::removal_note(),
        RETIREMENTS[0].load(Ordering::Relaxed),
        RETIREMENTS[1].load(Ordering::Relaxed),
        STARTED.load(Ordering::Relaxed),
        FINISHED.load(Ordering::Relaxed),
    );
    let trail = TRAIL.lock().unwrap_or_else(|e| e.into_inner());
    let _ = write!(text, "; the last {} things done, newest last:", trail.len());
    for (at, thread, what) in trail.iter() {
        let _ = write!(text, "\n  {:.1} ms before, thread {thread}: {what}", ms(*at));
    }
    text
}

     pub(crate) fn log_removal_context() {
    static SAID: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if SAID.swap(true, Ordering::Relaxed) {
        return;
    }
    tracing::error!("device removal: {}", removal_context());
    #[cfg(not(feature = "diagnostics"))]
    crate::rt::summary_at_removal();
    let line = match LINE.try_lock() {
        Ok(line) => line,
        Err(std::sync::TryLockError::Poisoned(e)) => e.into_inner(),
        Err(std::sync::TryLockError::WouldBlock) => {
            tracing::error!("device removal: the line of flights sent ahead was held by another thread; its flights are not said");
            return;
        }
    };
    let flights = flights_of(&line);
    if !flights.is_empty() {
        say_flights(&flights, "in the line at the removal", 0, true);
    }
}

   static SUBMISSION_US: [std::sync::atomic::AtomicU64; 2] =
    [std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0)];

   static COPY_BACK: [std::sync::atomic::AtomicU64; 2] =
    [std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0)];

              static CARD_CLOCK_US: [std::sync::atomic::AtomicU64; 6] = [const { std::sync::atomic::AtomicU64::new(0) }; 6];

   static WORKING: [std::sync::atomic::AtomicU64; 2] = [const { std::sync::atomic::AtomicU64::new(0) }; 2];

  fn working(on: bool) -> bool {
    let now = now_us() + 1;
    let since = WORKING[1].swap(if on { now } else { 0 }, Ordering::Relaxed);
    if since != 0 {
        WORKING[0].fetch_add(now.saturating_sub(since), Ordering::Relaxed);
    }
    since != 0
}

 fn worked() -> u64 {
    let since = WORKING[1].load(Ordering::Relaxed);
    let now = if since != 0 { (now_us() + 1).saturating_sub(since) } else { 0 };
    WORKING[0].load(Ordering::Relaxed) + now
}

  fn stood(since: std::time::Instant) {
    CARD_CLOCK_US[2].fetch_add(since.elapsed().as_micros() as u64, Ordering::Relaxed);
}

 struct CardClock {
         fences: [ID3D12Fence; 2],
              host: [ID3D12Fence; 2],
    state: Mutex<ClockState>,
         sent: [std::sync::Condvar; 2],
         waits: [std::sync::Condvar; 2],
}

 struct ClockState {
         sent: [u64; 2],
              idle: [Option<std::time::Instant>; 2],
         none: Option<(std::time::Instant, u64)>,
                   waits: [std::collections::VecDeque<(u64, u64)>; 2],
                   held: [Option<std::time::Instant>; 2],
              both: Option<std::time::Instant>,
}

  fn clock_both(state: &mut ClockState) {
    let on = (0..2).all(|q| state.idle[q].is_none() && state.held[q].is_none());
    if on {
        state.both.get_or_insert_with(std::time::Instant::now);
    } else if let Some(since) = state.both.take() {
        CARD_CLOCK_US[3].fetch_add(since.elapsed().as_micros() as u64, Ordering::Relaxed);
    }
}

    fn card_clock_held(clock: &'static CardClock, queue: usize) {
    let Ok(event) = (unsafe { CreateEventW(None, false, false, None) }) else {
        return;
    };
    let reached = |fence: &ID3D12Fence, value: u64| {
        unsafe {
            if fence.GetCompletedValue() < value && fence.SetEventOnCompletion(value, event).is_ok() {
                WaitForSingleObject(event, INFINITE);
            }
        }
    };
    let other = crate::queues::other(queue);
    loop {
        let (before, value) = {
            let mut state = clock.state.lock().unwrap_or_else(|e| e.into_inner());
            let _noted = crate::stall::doing(crate::stall::Doing::Idle, 0);
            loop {
                if let Some(wait) = state.waits[queue].pop_front() {
                    break wait;
                }
                state = clock.waits[queue].wait(state).unwrap_or_else(|e| e.into_inner());
            }
        };
        reached(&clock.fences[queue], before);
        if unsafe { clock.host[other].GetCompletedValue() } >= value {
            continue;
        }
        {
            let mut state = clock.state.lock().unwrap_or_else(|e| e.into_inner());
            state.held[queue] = Some(std::time::Instant::now());
            clock_both(&mut state);
        }
        reached(&clock.host[other], value);
        let mut state = clock.state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(since) = state.held[queue].take() {
            CARD_CLOCK_US[4 + queue].fetch_add(since.elapsed().as_micros() as u64, Ordering::Relaxed);
        }
        clock_both(&mut state);
    }
}

unsafe impl Send for CardClock {}
unsafe impl Sync for CardClock {}

   fn card_clock_watch(clock: &'static CardClock, queue: usize) {
    let Ok(event) = (unsafe { CreateEventW(None, false, false, None) }) else {
        return;
    };
    let other = crate::queues::other(queue);
    let mut seen = 0;
    loop {
        let target = {
            let mut state = clock.state.lock().unwrap_or_else(|e| e.into_inner());
            let _noted = crate::stall::doing(crate::stall::Doing::Idle, 0);
            while state.sent[queue] == seen {
                state = clock.sent[queue].wait(state).unwrap_or_else(|e| e.into_inner());
            }
            state.sent[queue]
        };
        unsafe {
            if clock.fences[queue].SetEventOnCompletion(target, event).is_ok() {
                WaitForSingleObject(event, INFINITE);
            }
        }
        seen = target;
        let mut state = clock.state.lock().unwrap_or_else(|e| e.into_inner());
        if state.sent[queue] == target && state.idle[queue].is_none() {
            let now = std::time::Instant::now();
            state.idle[queue] = Some(now);
            clock_both(&mut state);
            if state.idle[other].is_some() {
                state.none = Some((now, worked()));
            }
        }
    }
}

     #[derive(Default)]
struct PresentsAhead {
              flying: std::collections::VecDeque<(u64, std::time::Instant)>,
    presents: u64,
         air: (u64, u64),
         call: (u64, u64),
              land: (u64, u64, u64),
}

static PRESENTS_AHEAD: Mutex<Option<PresentsAhead>> = Mutex::new(None);

fn presents_ahead() -> std::sync::MutexGuard<'static, Option<PresentsAhead>> {
    PRESENTS_AHEAD.lock().unwrap_or_else(|e| e.into_inner())
}

  fn present_ahead(flown: u64, air: u64, call: std::time::Duration) {
    let mut p = presents_ahead();
    let p = p.get_or_insert_with(PresentsAhead::default);
    let us = call.as_micros() as u64;
    p.presents += 1;
    p.air = (p.air.0 + air, p.air.1.max(air));
    p.call = (p.call.0 + us, p.call.1.max(us));
    p.flying.push_back((flown, std::time::Instant::now()));
}

 fn presents_landed(last: u64) {
    let mut p = presents_ahead();
    let Some(p) = p.as_mut() else { return };
    while let Some(&(flown, since)) = p.flying.front() {
        if flown > last {
            break;
        }
        p.flying.pop_front();
        let us = since.elapsed().as_micros() as u64;
        p.land = (p.land.0 + 1, p.land.1 + us, p.land.2.max(us));
    }
}

 fn presents_ahead_line() {
    let mut p = presents_ahead();
    let Some(p) = p.as_mut() else { return };
    if p.presents == 0 {
        return;
    }
    let n = p.presents as f64;
    tracing::debug!(
        "presents sent ahead: {} since the last line; earlier presents the card had not finished at each: {:.2} on \
         average, {} at most; the swap chain's Present call {:.2} ms on average, {:.1} ms the longest; from that call \
         to the present's flight landing {:.1} ms on average, {:.1} ms the longest ({} landed)",
        p.presents,
        p.air.0 as f64 / n,
        p.air.1,
        p.call.0 as f64 / n / 1000.0,
        p.call.1 as f64 / 1000.0,
        if p.land.0 == 0 { 0.0 } else { p.land.1 as f64 / p.land.0 as f64 / 1000.0 },
        p.land.2 as f64 / 1000.0,
        p.land.0,
    );
    (p.presents, p.air, p.call, p.land) = (0, (0, 0), (0, 0), (0, 0, 0));
}

  fn card_clock_line(frames: f64, ms: f64) -> f64 {
    let [idle, behind, stood, both, graphics, compute] =
        CARD_CLOCK_US.each_ref().map(|c| c.swap(0, Ordering::Relaxed) as f64 / 1000.0 / frames);
    let busy = if ms > 0.0 { (100.0 * (1.0 - idle / ms)).clamp(0.0, 100.0) } else { 0.0 };
    crate::perflog::card(crate::perflog::Card { busy, idle, behind, stood, both, graphics, compute });
    tracing::debug!(
        "the card's clock per frame: nothing of ours queued {idle:.1} ms (the card about {:.0}% busy by this count), \
         {behind:.1} ms of that while the submitting thread was working (the card idle behind us), the rest while the title \
         had not submitted; the submitting thread stood waiting for the card {stood:.1} ms; both host queues had \
         something of ours to run, neither standing at a wait for the other, {both:.1} ms; standing at a wait for \
         the other queue: the graphics queue {graphics:.1} ms, the compute queue {compute:.1} ms",
        busy
    );
    busy
}

  pub(crate) static PREPARING: [std::sync::atomic::AtomicU64; 2] = [
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
];

    pub(crate) static MADE: [std::sync::atomic::AtomicU64; 6] = [const { std::sync::atomic::AtomicU64::new(0) }; 6];

        pub(crate) static ALIVE: [std::sync::atomic::AtomicU64; 8] = [const { std::sync::atomic::AtomicU64::new(0) }; 8];

           pub(crate) static LISTS: [std::sync::atomic::AtomicU64; 4] = [const { std::sync::atomic::AtomicU64::new(0) }; 4];

 #[cfg(feature = "diagnostics")]
pub(crate) fn private_bytes() -> u64 {
    use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let mut c = PROCESS_MEMORY_COUNTERS {
        cb: size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
        ..Default::default()
    };
    unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) };
    c.PagefileUsage as u64
}

          pub(crate) fn private_resident() -> u64 {
    use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
                   #[repr(C)]
    #[derive(Default)]
    struct Counters {
        cb: u32,
        _page_faults: u32,
        _before: [usize; 6],
        pagefile: usize,
        _between: [usize; 2],
        private_working_set: usize,
        _shared_commit: u64,
    }
    let mut c = Counters { cb: size_of::<Counters>() as u32, ..Default::default() };
    let filled = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), (&raw mut c).cast(), c.cb) } != 0;
    if filled && c.private_working_set != 0 {
        return c.private_working_set as u64;
    }
    c = Counters { cb: size_of::<PROCESS_MEMORY_COUNTERS>() as u32, ..Default::default() };
    unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), (&raw mut c).cast(), c.cb) };
    c.pagefile as u64
}

   static ON_FAILURE: OnceLock<fn(&str) -> !> = OnceLock::new();

 pub fn on_failure(report: fn(&str) -> !) {
    let _ = ON_FAILURE.set(report);
}

        static ON_HANG: OnceLock<fn(&str)> = OnceLock::new();

  pub fn on_hang(report: fn(&str)) {
    let _ = ON_HANG.set(report);
}

   fn say_hang(host: &Host, what: &str) -> bool {
    static SAID: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if SAID.swap(true, Ordering::Relaxed) {
        return false;
    }
    let done = host.fences.each_ref().map(|f| unsafe { f.GetCompletedValue() });
    let sent = [host.signalled[0].load(Ordering::Acquire), host.signalled[1].load(Ordering::Acquire)];
    if let Some(report) = ON_HANG.get() {
        report(&hang_text(what, done, sent, &submitting_now()));
    }
    true
}

  fn say_answered(what: &str, ms: u64) {
    if let Some(report) = ON_HANG.get() {
        report(&answered_text(what, ms));
    }
}

  fn hang_text(what: &str, done: [u64; 2], sent: [u64; 2], submitting: &str) -> String {
    format!(
        "not responding: {what} has waited 10 s for the card: graphics queue at fence {} of {}, compute queue at {} of \
         {}; {submitting}. The run goes on. If the title crashes within about 20 s of its frames stopping here, with no \
         host GPU failure line, it ended at this wait; if the card answers, a line after this one says so",
        done[0], sent[0], done[1], sent[1]
    )
}

 fn answered_text(what: &str, ms: u64) -> String {
    format!(
        "responding again: {what}'s wait for the card ended after {ms} ms and the host device is still there. A crash \
         long after this line is not this wait's"
    )
}

#[cfg(test)]
#[test]
fn hang_text_says_both_queues() {
    let text = hang_text("the relay", [10, 4], [12, 4], "the submitting thread is between submissions (of 0 lists) for 10.0 ms");
    assert!(text.starts_with("not responding: the relay has waited 10 s for the card"), "{text}");
    assert!(text.contains("graphics queue at fence 10 of 12, compute queue at 4 of 4"), "{text}");
    assert!(text.contains("between submissions"), "{text}");
    let text = answered_text("the relay", 12_533);
    assert!(text.starts_with("responding again: the relay's wait for the card ended after 12533 ms"), "{text}");
    for line in [hang_text("the relay", [0; 2], [0; 2], ""), answered_text("the relay", 1)] {
        assert!(!line.contains("device removed") && !line.contains("unhandled exception") && !line.contains("panicked"));
    }
}

   #[derive(Clone, Copy, Debug)]
struct DeviceMade {
    ms: u64,
    removed: bool,
}

static DEVICE_MADE: OnceLock<DeviceMade> = OnceLock::new();

  static DEVICE_MADE_AT: OnceLock<std::time::Instant> = OnceLock::new();

    const SLOW_MAKING_MS: u64 = 1000;

   const START_MS: u64 = 60_000;

  const DRIVER_ADVICE: &str = "the graphics driver has most likely not come back from an earlier GPU failure (the crash \
                             before this run); restart the PC (or the graphics driver: Windows+Ctrl+Shift+B) before \
                             starting the game again";

        fn start_note(started: u64, made: Option<DeviceMade>, since_ms: u64) -> Option<String> {
    let made = made?;
    if made.removed {
        return Some(format!(
            "the host device was removed already when it was made, before this run gave the card any work: \
             {DRIVER_ADVICE}"
        ));
    }
    if started > 1 {
        return None;
    }
    let when = if started == 0 { "before this run's first submission" } else { "at this run's first submission" };
    let since = since_ms as f64 / 1000.0;
    if made.ms >= SLOW_MAKING_MS && since_ms <= START_MS {
        Some(format!(
            "the host device was removed {when}, {since:.1} s after it was made, and making it took {} ms (a few ms \
             where the driver is well): {DRIVER_ADVICE}",
            made.ms
        ))
    } else {
        Some(format!(
            "the host device was removed {when}, {since:.1} s after it was made (making it took {} ms)",
            made.ms
        ))
    }
}

#[cfg(test)]
#[test]
fn start_note_tells_a_driver_that_has_not_come_back() {
    let made = |ms, removed| Some(DeviceMade { ms, removed });
    let note = start_note(40, made(0, true), 5).unwrap();
    assert!(note.contains("removed already when it was made") && note.contains("restart the PC"), "{note}");
    let note = start_note(1, made(3002, false), 14_355).unwrap();
    assert!(note.contains("at this run's first submission, 14.4 s after") && note.contains("3002 ms"), "{note}");
    assert!(note.contains("restart the PC"), "{note}");
    let note = start_note(0, made(3002, false), 14_343).unwrap();
    assert!(note.contains("before this run's first submission") && note.contains("restart the PC"), "{note}");
    let note = start_note(0, made(3002, false), 600_000).unwrap();
    assert!(note.contains("600.0 s after it was made") && !note.contains("restart"), "{note}");
    let note = start_note(0, made(4, false), 2_000).unwrap();
    assert!(note.contains("first submission") && !note.contains("restart"), "{note}");
    assert_eq!(start_note(296_883, made(4, false), 9_000_000), None);
    assert_eq!(start_note(296_883, made(3002, false), 9_000_000), None);
    assert_eq!(start_note(1, None, 0), None);
}

   static ON_REPORT: Mutex<Vec<fn()>> = Mutex::new(Vec::new());

 pub fn on_report(report: fn()) {
    ON_REPORT.lock().unwrap_or_else(|e| e.into_inner()).push(report);
}

  static ON_EVERY_REPORT: OnceLock<fn()> = OnceLock::new();

    #[inline]
pub(crate) fn draw_fast() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = matches!(
            std::env::var("JAXE_DRAW_FAST").ok().as_deref().map(str::trim),
            Some("1" | "on" | "ON" | "true" | "TRUE")
        );
        if on {
            tracing::info!("gpu: cached list7 calls, paired keeps, and reused submit set enabled (JAXE_DRAW_FAST)");
        }
        on
    })
}

 pub fn on_every_report(report: fn()) {
    let _ = ON_EVERY_REPORT.set(report);
}

   static ON_FRAME_THREAD: OnceLock<fn()> = OnceLock::new();

 pub fn on_frame_thread(start: fn()) {
    let _ = ON_FRAME_THREAD.set(start);
}

     pub(crate) fn frame_thread() {
    if let Some(start) = ON_FRAME_THREAD.get() {
        start();
    }
}

   pub(crate) fn fail(what: std::fmt::Arguments) -> ! {
    let mut text = what.to_string();
    let mut removed = false;
    if let Some(host) = host() {
        if let Err(e) = unsafe { host.device.GetDeviceRemovedReason() } {
            removed = true;
            text.push_str(&format!("; device removed: {e}"));
            if dred_on() && !has_dred_report(&text) {
                text.push_str(&host.removal_data(&[]));
            }
            log_removal_context();
            let since_ms = DEVICE_MADE_AT.get().map_or(0, |at| at.elapsed().as_millis() as u64);
            if let Some(note) = start_note(STARTED.load(Ordering::Relaxed), DEVICE_MADE.get().copied(), since_ms) {
                text.push_str(&format!("; {note}"));
            }
        }
        if let Some(note) = crate::minmax_watch::note(&format!("{text} {}", removal_context())) {
            text.push_str(&format!("; {note}"));
        }
        match host.log_messages() {
            Some(first) => text.push_str(&format!("; debug layer: {first}")),
            None if host.messages.is_none() => text.push_str(
                "; no debug layer messages (JAXE_D3D12_DEBUG=1, where the D3D12 has the layer; \
                 vkd3d-proton has none, and reports a fault in its own log with VKD3D_CONFIG=fault and \
                 VKD3D_DEBUG=err)",
            ),
            None => {}
        }
    }
    tracing::error!("{text}");
    crate::pipeline::save_pipeline_cache();
    #[cfg(feature = "aftermath")]
    if removed {
        crate::aftermath::wait_dump();
    }
    if removed && let Some(config) = vkd3d_reports_faults() {
        tracing::error!("device removal: the process ends in 6 s, after vkd3d-proton's fault report (VKD3D_CONFIG={config})");
        std::thread::sleep(std::time::Duration::from_secs(6));
    }
    match ON_FAILURE.get() {
        Some(report) => report(&text),
        None => std::process::abort(),
    }
}

 fn has_dred_report(text: &str) -> bool {
    [
        "; page fault",
        "; breadcrumbs",
        "; no device-removed data",
        "; no breadcrumbs",
    ]
    .iter()
    .any(|marker| text.contains(marker))
}

#[cfg(test)]
#[test]
fn failure_text_detects_existing_dred_report() {
    for report in [
        "; page fault at 0x1234",
        "; breadcrumbs (done/count, list) []",
        "; no device-removed data from this D3D12",
        "; no breadcrumbs (0x887A0004)",
    ] {
        assert!(has_dred_report(report), "{report}");
    }
    assert!(!has_dred_report("host GPU device removed after a submission"));
}

    fn vkd3d_reports_faults() -> Option<String> {
    let config = std::env::var("VKD3D_CONFIG").ok()?;
    config
        .split([',', ';'])
        .any(|o| o == "fault" || o == "breadcrumbs" || o == "breadcrumbs_sync" || o == "breadcrumbs_trace")
        .then_some(config)
}

  pub(crate) fn host() -> Option<&'static Host> {
    static HOST: OnceLock<Option<Host>> = OnceLock::new();
    HOST.get_or_init(|| match create() {
        Ok(host) => Some(host),
        Err(e) => {
            tracing::error!(error = %e, "host device: no D3D12 device; command lists will not run");
            None
        }
    })
    .as_ref()
}

fn create() -> windows::core::Result<Host> {
    crate::pipeline::prepare_host();
    crate::pix::load();
    #[cfg(feature = "aftermath")]
    crate::aftermath::enable();
    unsafe {
        let debug = std::env::var_os("JAXE_D3D12_DEBUG").is_some();
        if debug {
            let mut layer: Option<ID3D12Debug> = None;
            match D3D12GetDebugInterface(&mut layer) {
                Ok(()) => layer.iter().for_each(|l| l.EnableDebugLayer()),
                Err(e) => tracing::warn!(error = %e, "D3D12 debug layer: not available (JAXE_D3D12_DEBUG)"),
            }
            if std::env::var_os("JAXE_D3D12_GBV").is_some()
                && let Some(l) = &layer
            {
                if let Ok(d1) = l.cast::<ID3D12Debug1>() {
                    d1.SetEnableGPUBasedValidation(true);
                }
                if let Ok(d2) = l.cast::<ID3D12Debug2>() {
                    d2.SetGPUBasedValidationFlags(
                        D3D12_GPU_BASED_VALIDATION_FLAGS_DISABLE_STATE_TRACKING,
                    );
                }
                tracing::debug!("D3D12 debug layer: GPU-based validation on (JAXE_D3D12_GBV)");
            }
        }
        if dred_on() {
            let mut dred: Option<ID3D12DeviceRemovedExtendedDataSettings> = None;
            if D3D12GetDebugInterface(&mut dred).is_ok()
                && let Some(dred) = dred
            {
                dred.SetAutoBreadcrumbsEnablement(D3D12_DRED_ENABLEMENT_FORCED_ON);
                dred.SetPageFaultEnablement(D3D12_DRED_ENABLEMENT_FORCED_ON);
            }
        }
        let (device, dynamic_depth_bias) = create_host_device()?;
        let making = std::time::Instant::now();
        let _ = DEVICE_MADE_AT.set(making);
        if device.GetDeviceRemovedReason().is_err() {
            let _ = DEVICE_MADE.set(DeviceMade { ms: 0, removed: true });
            tracing::error!(
                "host device: removed already when it was made, before this run gave the card any work: {DRIVER_ADVICE}"
            );
        }
        #[cfg(feature = "aftermath")]
        crate::aftermath::initialize(&device);
        let mut o1 = D3D12_FEATURE_DATA_D3D12_OPTIONS1::default();
        if device
            .CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS1, (&raw mut o1).cast(), size_of_val(&o1) as u32)
            .is_ok()
        {
            crate::prof::init();
            tracing::info!(min = o1.WaveLaneCountMin, max = o1.WaveLaneCountMax, "host device: wave lanes");
            let max = std::env::var("JAXE_HOST_MAX_WAVE")
                .ok()
                .and_then(|v| v.trim().parse::<u32>().ok())
                .filter(|&n| n >= o1.WaveLaneCountMin && n <= o1.WaveLaneCountMax && n.is_power_of_two())
                .unwrap_or(o1.WaveLaneCountMax);
            tracing::info!(lanes = max, "host device: shaders translated for waves of this many lanes");
            jaxe_shader::emit::set_host_max_wave(max);
        }
        let mut o4 = D3D12_FEATURE_DATA_D3D12_OPTIONS4::default();
        let native16 = device
            .CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS4, (&raw mut o4).cast(), size_of_val(&o4) as u32)
            .is_ok()
            && o4.Native16BitShaderOpsSupported.as_bool();
        jaxe_shader::emit::set_host_native_16bit(native16);
        tracing::info!(
            native16,
            asked = jaxe_shader::emit::shader_opt() & jaxe_shader::emit::OPT_NATIVE_F16 != 0,
            "host device: native 16-bit operations; 16-bit float results rounded by the card where asked (JAXE_SHADER_OPT bit 128)"
        );
        let messages = debug
            .then(|| device.cast::<ID3D12InfoQueue>().ok())
            .flatten();
        let queue: ID3D12CommandQueue = device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC {
            Type: D3D12_COMMAND_LIST_TYPE_DIRECT,
            ..Default::default()
        })?;
        let compute: ID3D12CommandQueue = device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC {
            Type: crate::queues::compute_type(),
            ..Default::default()
        })?;
        let fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE)?;
        let compute_fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE)?;
        let copy_queue: ID3D12CommandQueue = device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC {
            Type: D3D12_COMMAND_LIST_TYPE_COPY,
            ..Default::default()
        })?;
        let copy_fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE)?;
        let tiles_fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE)?;
        let event = CreateEventW(None, false, false, None)?;
        let rtv_size = device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_RTV);
        let adapter = CreateDXGIFactory2::<IDXGIFactory4>(DXGI_CREATE_FACTORY_FLAGS(0))
            .and_then(|factory| factory.EnumAdapterByLuid::<IDXGIAdapter3>(device.GetAdapterLuid()))
            .ok();
        let is_amd = adapter
            .as_ref()
            .and_then(|a| a.GetDesc1().ok())
            .is_some_and(|d| d.VendorId == 0x1002);
        jaxe_shader::emit::set_host_amd(is_amd);
        let rdna2 = is_amd && {
            let mut options = [0i32; 4];
            device
                .CheckFeatureSupport(D3D12_FEATURE(65), options.as_mut_ptr().cast(), size_of_val(&options) as u32)
                .is_err()
                || options[1] == 0
        };
        jaxe_shader::emit::set_host_rdna2(rdna2);
        let made = DeviceMade {
            ms: making.elapsed().as_millis() as u64,
            removed: device.GetDeviceRemovedReason().is_err(),
        };
        if DEVICE_MADE.set(made).is_ok() && (made.removed || made.ms >= SLOW_MAKING_MS) {
            tracing::warn!(
                ms = made.ms,
                removed = made.removed,
                "host device: removed already, or slow to make: the graphics driver may not have come back from an \
                 earlier GPU failure (restart the PC if the run ends at once)"
            );
        }
        if is_amd {
            tracing::info!(
                bvh_fences = jaxe_shader::emit::bvh_fences_enabled(),
                rdna2,
                heap_first_lane = jaxe_shader::emit::heap_first_lane(),
                heap_nonuniform = ?jaxe_shader::emit::heap_nonuniform_programs()
                    .iter()
                    .map(|h| format!("{h:016x}"))
                    .collect::<Vec<_>>(),
                "host device: AMD GPU detected (AMD workarounds active; NVIDIA unaffected); RDNA 2 (no byte offset views): heap indices read as one value for the wave (JAXE_HEAP_FIRST_LANE)"
            );
        }
        tracing::info!(dynamic_depth_bias, "host device: D3D12 device made");
        Ok(Host {
            dynamic_depth_bias,
            device,
            queues: [queue, compute],
            fences: [fence, compute_fence],
            submitted: Mutex::new([0; 2]),
            signalled: [const { std::sync::atomic::AtomicU64::new(0) }; 2],
            waited: Mutex::new([0; 2]),
            ordered: [const { std::sync::atomic::AtomicU64::new(0) }; 2],
            sends_made: std::sync::atomic::AtomicBool::new(false),
            sends_at: std::sync::atomic::AtomicU64::new(0),
            copy_queue,
            copy_fence,
            copy_sent: std::sync::atomic::AtomicU64::new(0),
            copy_waited: Mutex::new([0; 2]),
            tiles_fence,
            tiles_sent: std::sync::atomic::AtomicU64::new(0),
            tiles_waited: std::sync::atomic::AtomicU64::new(0),
            event,
            rtv_size,
            messages,
            presenter: Mutex::new(None),
            adapter,
        })
    }
}

    unsafe fn create_host_device() -> windows::core::Result<(ID3D12Device, bool)> {
    let mut last_err: Option<windows::core::Error> = None;
    if let Ok(factory) = unsafe { CreateDXGIFactory2::<IDXGIFactory6>(DXGI_CREATE_FACTORY_FLAGS(0)) } {
        let mut idx = 0u32;
        while let Ok(adapter) = unsafe {
            factory.EnumAdapterByGpuPreference::<IDXGIAdapter1>(idx, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE)
        } {
            idx += 1;
            let desc = unsafe { adapter.GetDesc1() }.ok();
            if let Some(ref d) = desc
                && (d.Flags & (DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32)) != 0
            {
                continue;
            }
            let name = desc
                .as_ref()
                .map(|d| {
                    let end = d.Description.iter().position(|&c| c == 0).unwrap_or(d.Description.len());
                    String::from_utf16_lossy(&d.Description[..end])
                })
                .unwrap_or_else(|| format!("adapter #{idx}"));
            let vendor = desc.as_ref().map_or(0, |d| d.VendorId);
            let vram_mb = desc.as_ref().map_or(0, |d| d.DedicatedVideoMemory >> 20);
            let mut candidate: Option<ID3D12Device> = None;
            let created = unsafe { D3D12CreateDevice(&adapter, D3D_FEATURE_LEVEL_12_0, &mut candidate) }
                .and_then(|()| candidate.ok_or_else(windows::core::Error::empty));
            match created {
                Ok(dev) => match enhanced_barriers(&dev) {
                    Ok(dynamic_depth_bias) => {
                        tracing::info!(
                            adapter = %name,
                            vendor = format_args!("{vendor:#06x}"),
                            vram_mb,
                            "host device: selected high-performance adapter"
                        );
                        return Ok((dev, dynamic_depth_bias));
                    }
                    Err(e) => {
                        tracing::info!(
                            adapter = %name,
                            vendor = format_args!("{vendor:#06x}"),
                            vram_mb,
                            error = %e,
                            "host device: skipping adapter without enhanced barriers"
                        );
                        last_err = Some(e);
                    }
                },
                Err(e) => {
                    tracing::info!(
                        adapter = %name,
                        vendor = format_args!("{vendor:#06x}"),
                        vram_mb,
                        error = %e,
                        "host device: skipping adapter (D3D12CreateDevice failed)"
                    );
                    last_err = Some(e);
                }
            }
        }
    }
    let mut device: Option<ID3D12Device> = None;
    unsafe { D3D12CreateDevice(None, D3D_FEATURE_LEVEL_12_0, &mut device) }.map_err(|e| last_err.clone().unwrap_or(e))?;
    let device = device.ok_or_else(|| last_err.clone().unwrap_or_else(windows::core::Error::empty))?;
    let dynamic_depth_bias = enhanced_barriers(&device).map_err(|e| last_err.unwrap_or(e))?;
    Ok((device, dynamic_depth_bias))
}

       fn enhanced_barriers(device: &ID3D12Device) -> windows::core::Result<bool> {
    let mut options = D3D12_FEATURE_DATA_D3D12_OPTIONS12::default();
    let ok = unsafe {
        device
            .CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS12, (&raw mut options).cast(), size_of_val(&options) as u32)
            .is_ok()
    };
    if !ok || !options.EnhancedBarriersSupported.as_bool() {
        return Err(windows::core::Error::new(
            DXGI_ERROR_UNSUPPORTED,
            "the host device has no D3D12 enhanced barriers (D3D12_OPTIONS12.EnhancedBarriersSupported), which \
             the layer requires",
        ));
    }
    device.cast::<ID3D12Device10>().map_err(|e| {
        windows::core::Error::new(
            e.code(),
            "the host device is no ID3D12Device10 (D3D12 enhanced barriers: a texture made in a layout), which the \
             layer requires",
        )
    })?;
    let list = crate::allocators::closed_list(crate::allocators::DIRECT, device)?;
    list.cast::<ID3D12GraphicsCommandList7>()
        .map(drop)
        .map_err(|e| {
            windows::core::Error::new(
                e.code(),
                "the host device's command lists are no ID3D12GraphicsCommandList7 (D3D12 enhanced barriers), \
                 which the layer requires",
            )
        })?;
    let mut bias = D3D12_FEATURE_DATA_D3D12_OPTIONS16::default();
    let supported = unsafe {
        device.CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS16, (&raw mut bias).cast(), size_of_val(&bias) as u32)
    };
    Ok(supported.is_ok() && bias.DynamicDepthBiasSupported.as_bool() && list.cast::<ID3D12GraphicsCommandList9>().is_ok())
}

 const HELD_LATELY: usize = 8;

  pub(crate) struct HostList {
    pub(crate) list: ID3D12GraphicsCommandList,
                   pub(crate) kind: usize,
              pub(crate) list7: ID3D12GraphicsCommandList7,
         pub(crate) list9: Option<ID3D12GraphicsCommandList9>,
         deferred: Mutex<Deferred>,
                        held_lately: [std::sync::atomic::AtomicUsize; HELD_LATELY],
              scratch: Mutex<Scratch>,
                                       named: Mutex<FastMap<usize, Named>>,
                        entries: Mutex<Vec<(std::sync::Arc<crate::resource::HostTexture>, [u32; 6], u32)>>,
                   away: Mutex<Vec<(std::sync::Arc<crate::resource::HostTexture>, u32)>>,
              twins: Mutex<FastMap<usize, std::sync::Arc<crate::resource::Twin>>>,
                        pass_state: std::sync::atomic::AtomicBool,
                   uses_changed: std::sync::atomic::AtomicU64,
    texture_writes: std::sync::atomic::AtomicU64,
                   prelude: OnceLock<Option<ID3D12GraphicsCommandList>>,
                   behind: OnceLock<Option<ID3D12GraphicsCommandList>>,
                             leases: Mutex<[Option<crate::allocators::Lease>; 3]>,
         pipelines: Mutex<FastSet<String>>,
                   budget: OnceLock<Option<(ID3D12Resource, usize)>>,
                   card_budget: OnceLock<Option<ID3D12Resource>>,
              indirect_args: Mutex<Option<(ID3D12Resource, u64)>>,
                   card_constants: Mutex<Option<(ID3D12Resource, u64, bool)>>,
                   card_reads: Mutex<Vec<(usize, usize, usize)>>,
              repeat: std::sync::atomic::AtomicU8,
         hudless: std::sync::atomic::AtomicU64,
                   card_fills: Mutex<Vec<(ID3D12Resource, u64, std::sync::Arc<crate::shadow::Shadow>, u64, u64)>>,
                        card_declared: Mutex<Vec<(std::sync::Arc<crate::shadow::Shadow>, usize, usize)>>,
                        card_closed: Mutex<Vec<(std::sync::Arc<crate::shadow::Shadow>, usize, usize, std::sync::Arc<crate::shadow::Shadow>)>>,
              id: std::sync::atomic::AtomicU64,
              refresh_epoch: std::sync::atomic::AtomicU64,
         _alive: Counted,
         queries: crate::query::OnList,
              pub(crate) zones: crate::cardzones::OnList,
                   notes: Mutex<Vec<Note>>,
    dirty: std::sync::atomic::AtomicU16,
              #[cfg(feature = "diagnostics")]
    stamps: OnceLock<Option<(ID3D12QueryHeap, ID3D12Resource)>>,
              #[cfg(feature = "diagnostics")]
    barrier_marks: Mutex<crate::barriers::Marks>,
}

  type Prelude = (ID3D12CommandAllocator, ID3D12GraphicsCommandList);

 const LEASE_LIST: usize = 0;
const LEASE_PRELUDE: usize = 1;
const LEASE_BEHIND: usize = 2;

 #[cfg(feature = "diagnostics")]
pub(crate) const STAMPS: u32 = 4096;

 type Note = (String, Option<(u64, u64)>);

  #[derive(Clone, Copy, Default)]
pub(crate) struct Repeat {
                             pub(crate) syncs: bool,
                   pub(crate) again: bool,
              pub(crate) worked: bool,
}

 struct Named {
         _copy: std::sync::Arc<crate::resource::HostTexture>,
                        last: u32,
    seen: u32,
              write: bool,
}

impl Named {
    fn of(copy: &std::sync::Arc<crate::resource::HostTexture>) -> Named {
        Named { _copy: copy.clone(), last: 0, seen: 0, write: false }
    }
}

    const WRITE_STATES: u32 = 0x4 | 0x8 | 0x10 | 0x100 | 0x400 | 0x1000 | 0x2_0000 | 0x8_0000 | 0x40_0000 | 0x80_0000;

              pub(crate) const PLANE_CORNERS: &str = r#"
float4 corner(uint i : SV_VertexID) : SV_Position {
    return float4(float(i & 1) * 4.0 - 1.0, float(i >> 1) * 4.0 - 1.0, 0.0, 1.0);
}
"#;
pub(crate) const PLANE_STEPS: &str = r#"
Texture2DArray<uint> twin : register(t0);
float plane(float4 p : SV_Position) : SV_Depth {
    return float(twin.Load(int4(int2(p.xy), 0, 0))) * asfloat(0x37800080);
}
"#;
pub(crate) const PLANE_FLOATS: &str = r#"
Texture2DArray<float> twin : register(t0);
float plane(float4 p : SV_Position) : SV_Depth {
    return twin.Load(int4(int2(p.xy), 0, 0));
}
"#;

    const PLANE_VIEWS: u32 = 256;

   struct PlanePass {
    views: ID3D12DescriptorHeap,
    cpu: usize,
    gpu: u64,
    step: u32,
    next: AtomicU32,
    made: Mutex<Vec<(bool, i32, Option<PlanePipeline>)>>,
}

  type PlanePipeline = (ID3D12RootSignature, ID3D12PipelineState);

unsafe impl Send for PlanePass {}
unsafe impl Sync for PlanePass {}

fn plane_pass() -> Option<&'static PlanePass> {
    static PASS: OnceLock<Option<PlanePass>> = OnceLock::new();
    PASS.get_or_init(|| {
        let host = host()?;
        let kind = D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV;
        unsafe {
            let views: ID3D12DescriptorHeap = host
                .device
                .CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                    Type: kind,
                    NumDescriptors: PLANE_VIEWS,
                    Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                    NodeMask: 0,
                })
                .ok()?;
            Some(PlanePass {
                cpu: views.GetCPUDescriptorHandleForHeapStart().ptr,
                gpu: views.GetGPUDescriptorHandleForHeapStart().ptr,
                step: host.device.GetDescriptorHandleIncrementSize(kind),
                views,
                next: AtomicU32::new(0),
                made: Mutex::default(),
            })
        }
    })
    .as_ref()
}

  pub(crate) fn compile(
    source: &str,
    entry: windows::core::PCSTR,
    target: windows::core::PCSTR,
) -> windows::core::Result<Vec<u8>> {
    use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
    use windows::Win32::Graphics::Direct3D::ID3DBlob;
    let mut code: Option<ID3DBlob> = None;
    let mut errors: Option<ID3DBlob> = None;
    let compiled = unsafe {
        D3DCompile(
            source.as_ptr().cast(),
            source.len(),
            windows::core::s!("jaxe"),
            None,
            None,
            entry,
            target,
            0,
            0,
            &mut code,
            Some(&mut errors),
        )
    };
    if let Err(e) = compiled {
        if let Some(errors) = errors {
            let text = unsafe {
                std::slice::from_raw_parts(
                    errors.GetBufferPointer().cast::<u8>(),
                    errors.GetBufferSize(),
                )
            };
            tracing::warn!("shaders of ours: one did not compile: {}", String::from_utf8_lossy(text));
        }
        return Err(e);
    }
    let code = code.ok_or_else(windows::core::Error::empty)?;
    let bytes = unsafe {
        std::slice::from_raw_parts(code.GetBufferPointer().cast::<u8>(), code.GetBufferSize())
    };
    Ok(bytes.to_vec())
}

impl PlanePass {
              fn pipeline(&self, steps: bool, format: DXGI_FORMAT) -> Option<PlanePipeline> {
        let mut made = self.made.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((_, _, pipeline)) = made.iter().find(|m| (m.0, m.1) == (steps, format.0)) {
            return pipeline.clone();
        }
        let pipeline = match Self::make(steps, format) {
            Ok(pipeline) => Some(pipeline),
            Err(e) => {
                tracing::warn!(
                    error = %e,
                    steps,
                    format = format.0,
                    "depth planes: no pipeline to draw one from its twin; such planes stay as they are"
                );
                None
            }
        };
        made.push((steps, format.0, pipeline.clone()));
        pipeline
    }

    fn make(steps: bool, format: DXGI_FORMAT) -> windows::core::Result<PlanePipeline> {
        use windows::core::s;
        let device = &host().ok_or_else(windows::core::Error::empty)?.device;
        let vs = compile(PLANE_CORNERS, s!("corner"), s!("vs_5_1"))?;
        let source = if steps { PLANE_STEPS } else { PLANE_FLOATS };
        let ps = compile(source, s!("plane"), s!("ps_5_1"))?;
        let code = |bytes: &[u8]| D3D12_SHADER_BYTECODE {
            pShaderBytecode: bytes.as_ptr().cast(),
            BytecodeLength: bytes.len(),
        };
        unsafe {
            let range = D3D12_DESCRIPTOR_RANGE {
                RangeType: D3D12_DESCRIPTOR_RANGE_TYPE_SRV,
                NumDescriptors: 1,
                BaseShaderRegister: 0,
                RegisterSpace: 0,
                OffsetInDescriptorsFromTableStart: D3D12_DESCRIPTOR_RANGE_OFFSET_APPEND,
            };
            let param = D3D12_ROOT_PARAMETER {
                ParameterType: D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE,
                Anonymous: D3D12_ROOT_PARAMETER_0 {
                    DescriptorTable: D3D12_ROOT_DESCRIPTOR_TABLE {
                        NumDescriptorRanges: 1,
                        pDescriptorRanges: &range,
                    },
                },
                ShaderVisibility: D3D12_SHADER_VISIBILITY_PIXEL,
            };
            let root = root_signature_from_params(device, &[param])?;
            let desc = D3D12_GRAPHICS_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::transmute_copy(&root),
                VS: code(&vs[..]),
                PS: code(&ps[..]),
                SampleMask: u32::MAX,
                RasterizerState: D3D12_RASTERIZER_DESC {
                    FillMode: D3D12_FILL_MODE_SOLID,
                    CullMode: D3D12_CULL_MODE_NONE,
                    DepthClipEnable: true.into(),
                    ..Default::default()
                },
                DepthStencilState: D3D12_DEPTH_STENCIL_DESC {
                    DepthEnable: true.into(),
                    DepthWriteMask: D3D12_DEPTH_WRITE_MASK_ALL,
                    DepthFunc: D3D12_COMPARISON_FUNC_ALWAYS,
                    ..Default::default()
                },
                PrimitiveTopologyType: D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE,
                DSVFormat: format,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                ..Default::default()
            };
            let pipeline: ID3D12PipelineState = device.CreateGraphicsPipelineState(&desc)?;
            Ok((root, pipeline))
        }
    }
}

       fn record_plane_pass(
    list: &ID3D12GraphicsCommandList,
    depth: &ID3D12Resource,
    plane: &ID3D12Resource,
) {
    let (Some(host), Some(pass)) = (host(), plane_pass()) else {
        return;
    };
    let (of, twin) = unsafe { (depth.GetDesc(), plane.GetDesc()) };
    let steps = twin.Format.0 == 53;
    let format = DXGI_FORMAT(match of.Format.0 {
        44 => 45,
        19 => 20,
        typed => typed,
    });
    let Some((root, pipeline)) = pass.pipeline(steps, format) else {
        return;
    };
    let slices = u32::from(of.DepthOrArraySize);
    let mips = u32::from(of.MipLevels);
    if slices == 0 || mips == 0 {
        return;
    }
    unsafe {
        list.SetDescriptorHeaps(&[Some(pass.views.clone())]);
        list.SetGraphicsRootSignature(&root);
        list.SetPipelineState(&pipeline);
        list.IASetPrimitiveTopology(
            windows::Win32::Graphics::Direct3D::D3D_PRIMITIVE_TOPOLOGY(4),
        );
    }
    for slice in 0..slices {
        for mip in 0..mips {
            let slot = pass.next.fetch_add(1, Ordering::Relaxed) % PLANE_VIEWS;
            let view = D3D12_SHADER_RESOURCE_VIEW_DESC {
                Format: DXGI_FORMAT(if steps { 57 } else { 41 }),
                ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2DARRAY,
                Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                    Texture2DArray: D3D12_TEX2D_ARRAY_SRV {
                        MostDetailedMip: mip,
                        MipLevels: 1,
                        FirstArraySlice: slice,
                        ArraySize: 1,
                        ..Default::default()
                    },
                },
            };
            let target = D3D12_DEPTH_STENCIL_VIEW_DESC {
                Format: format,
                ViewDimension: D3D12_DSV_DIMENSION_TEXTURE2DARRAY,
                Anonymous: D3D12_DEPTH_STENCIL_VIEW_DESC_0 {
                    Texture2DArray: D3D12_TEX2D_ARRAY_DSV {
                        MipSlice: mip,
                        FirstArraySlice: slice,
                        ArraySize: 1,
                    },
                },
                ..Default::default()
            };
            let target = host.dsv(depth, Some(&target));
            let (width, height) = ((of.Width >> mip).max(1) as u32, (of.Height >> mip).max(1));
            let cpu = D3D12_CPU_DESCRIPTOR_HANDLE {
                ptr: pass.cpu + (slot * pass.step) as usize,
            };
            let gpu = D3D12_GPU_DESCRIPTOR_HANDLE {
                ptr: pass.gpu + u64::from(slot * pass.step),
            };
            unsafe {
                host.device
                    .CreateShaderResourceView(plane, Some(&view), cpu);
                crate::shows::wrote(cpu, Some(plane), "as a pass's view of a plane");
                list.SetGraphicsRootDescriptorTable(0, gpu);
                list.OMSetRenderTargets(0, None, false, Some(&target));
                list.RSSetViewports(&[D3D12_VIEWPORT {
                    TopLeftX: 0.0,
                    TopLeftY: 0.0,
                    Width: width as f32,
                    Height: height as f32,
                    MinDepth: 0.0,
                    MaxDepth: 1.0,
                }]);
                list.RSSetScissorRects(&[RECT {
                    left: 0,
                    top: 0,
                    right: width as i32,
                    bottom: height as i32,
                }]);
                list.DrawInstanced(3, 1, 0, 0);
            }
            crate::resource::PLANES[0].fetch_add(1, Ordering::Relaxed);
        }
    }
}

      fn record_twin_copy(
    list: &ID3D12GraphicsCommandList,
    depth: &crate::resource::HostTexture,
    twin: &crate::resource::Twin,
    sub: [u32; 6],
    colour: bool,
) {
    let whole = sub == crate::barriers::WHOLE;
    let [mips, slices, _] = depth.shape();
    let depth = &depth.texture;
    let (from, to) = if colour {
        (depth, &twin.colour.texture)
    } else {
        (&twin.colour.texture, depth)
    };
    crate::resource::TWINS[2 + usize::from(colour)].fetch_add(1, Ordering::Relaxed);
    if colour && twin.plane.is_some() {
        crate::resource::PLANES[1].fetch_add(1, Ordering::Relaxed);
    }
    let subresource = |texture: &ID3D12Resource, index: u32| D3D12_TEXTURE_COPY_LOCATION {
        pResource: unsafe { std::mem::transmute_copy(texture) },
        Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
        Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
            SubresourceIndex: index,
        },
    };
    let Some(through) = &twin.through else {
        unsafe {
            if whole {
                list.CopyResource(to, from);
            } else if sub[1] == 0 {
                list.CopyTextureRegion(&subresource(to, sub[0]), 0, 0, 0, &subresource(from, sub[0]), None);
            } else {
                for slice in sub[2]..(sub[2] + sub[3]).min(slices) {
                    for mip in sub[0]..(sub[0] + sub[1]).min(mips) {
                        let index = mip + slice * mips;
                        list.CopyTextureRegion(&subresource(to, index), 0, 0, 0, &subresource(from, index), None);
                    }
                }
            }
        }
        return;
    };
    let rows = &twin.through_rows;
    let planes = rows.len() as u32;
    if planes == 0 {
        return;
    }
    let (first_from, first_to) = if colour { (planes, 0) } else { (0, planes) };
    let placed = |row: &D3D12_PLACED_SUBRESOURCE_FOOTPRINT| D3D12_TEXTURE_COPY_LOCATION {
        pResource: unsafe { std::mem::transmute_copy(through) },
        Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
        Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
            PlacedFootprint: *row,
        },
    };
    let (common, source, dest) = (
        D3D12_RESOURCE_STATE_COMMON,
        D3D12_RESOURCE_STATE_COPY_SOURCE,
        D3D12_RESOURCE_STATE_COPY_DEST,
    );
    unsafe {
        list.ResourceBarrier(&[transition(through, common, dest)]);
        for (i, row) in rows.iter().enumerate() {
            let index = first_from + i as u32;
            list.CopyTextureRegion(&placed(row), 0, 0, 0, &subresource(from, index), None);
        }
        list.ResourceBarrier(&[transition(through, dest, source)]);
        for (i, row) in rows.iter().enumerate() {
            let index = first_to + i as u32;
            list.CopyTextureRegion(&subresource(to, index), 0, 0, 0, &placed(row), None);
        }
        list.ResourceBarrier(&[transition(through, source, common)]);
    }
}

       pub(crate) fn dred_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("JAXE_D3D12_DRED").is_some())
}

   static MESH_GROUPS: [std::sync::atomic::AtomicU64; 2] = [const { std::sync::atomic::AtomicU64::new(0) }; 2];

   static BUDGET_SPENT: [std::sync::atomic::AtomicU64; 2] = [const { std::sync::atomic::AtomicU64::new(0) }; 2];

   static CLAMP_NOTES: [std::sync::atomic::AtomicU64; 2] = [const { std::sync::atomic::AtomicU64::new(0) }; 2];

   #[cfg(feature = "diagnostics")]
fn timing() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("JAXE_GPU_TIMING").is_some())
}

 #[cfg(feature = "diagnostics")]
pub(crate) fn timing_run() -> bool {
    timing()
}

   #[cfg(feature = "diagnostics")]
pub(crate) fn heap_kind(resource: &ID3D12Resource) -> String {
    let mut heap = D3D12_HEAP_PROPERTIES::default();
    if unsafe { resource.GetHeapProperties(Some(&mut heap), None) }.is_err() {
        return "heap unknown (reserved?)".into();
    }
    match heap.Type.0 {
        1 => "default".into(),
        2 => "upload (PC memory)".into(),
        3 => "readback (PC memory)".into(),
        5 => "gpu-upload (card memory)".into(),
        4 => format!(
            "custom {} cpu-page {}",
            match heap.MemoryPoolPreference.0 {
                1 => "L0 (PC memory)",
                2 => "L1 (card memory)",
                _ => "pool unknown",
            },
            match heap.CPUPageProperty.0 {
                1 => "not-available",
                2 => "write-combine",
                3 => "write-back",
                _ => "unknown",
            }
        ),
        t => format!("type {t}"),
    }
}

        fn aftermath_wanted() -> bool {
    #[cfg(feature = "aftermath")]
    return crate::aftermath::wanted();
    #[cfg(not(feature = "aftermath"))]
    false
}

pub(crate) fn names_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        dred_on() || aftermath_wanted() || std::env::var_os("JAXE_NAME_OBJECTS").is_some()
    })
}

 pub(crate) fn name(object: &impl Interface, text: impl FnOnce() -> String) {
    if names_on()
        && let Ok(object) = object.cast::<ID3D12Object>()
    {
        let _ = unsafe { object.SetName(&windows::core::HSTRING::from(text())) };
    }
}

  struct Counted {
         fresh: std::sync::atomic::AtomicBool,
}

impl Counted {
    fn new() -> Counted {
        ALIVE[0].fetch_add(1, Ordering::Relaxed);
        LISTS[3].fetch_add(1, Ordering::Relaxed);
        Counted {
            fresh: std::sync::atomic::AtomicBool::new(true),
        }
    }

         fn used(&self) {
        if self.fresh.swap(false, Ordering::Relaxed) {
            LISTS[3].fetch_sub(1, Ordering::Relaxed);
        }
    }
}

impl Drop for Counted {
    fn drop(&mut self) {
        ALIVE[0].fetch_sub(1, Ordering::Relaxed);
        self.used();
    }
}

  struct Chunk {
    buffer: ID3D12Resource,
    data: usize,
    gpu: u64,
              card: bool,
}

unsafe impl Send for Chunk {}

  #[derive(Default)]
struct Scratch {
    chunks: Vec<(Chunk, u64)>,
    current: usize,
    used: u64,
}

unsafe impl Send for Scratch {}

impl Drop for Scratch {
    fn drop(&mut self) {
        give_chunks(std::mem::take(&mut self.chunks));
    }
}

const SCRATCH_CHUNK: u64 = 4 << 20;
   const SCRATCH_FIRST: u64 = 256 << 10;
 const SPARE_MOST: u64 = 128 << 20;


                  pub(crate) static SCRATCH_ON_CARD: [std::sync::atomic::AtomicU64; 2] = [const { std::sync::atomic::AtomicU64::new(0) }; 2];

  #[track_caller]
fn scratch_buffer(host: &Host, size: u64) -> Option<(ID3D12Resource, *mut u8)> {
    if let Some(made) = host.card_mapped_buffer(Pool::Bind, size) {
        crate::made::at("card-mapped buffer", size);
        SCRATCH_ON_CARD[0].fetch_add(1, Ordering::Relaxed);
        SCRATCH_ON_CARD[1].fetch_add(size, Ordering::Relaxed);
        return Some(made);
    }
    host.upload_buffer(Pool::Bind, size)
}

  struct Spare<T> {
    kept: Vec<(T, u64)>,
    bytes: u64,
}

impl<T> Spare<T> {
    const fn new() -> Self {
        Spare { kept: Vec::new(), bytes: 0 }
    }

         fn take(&mut self, size: u64) -> Option<T> {
        let at = self.kept.iter().rposition(|(_, s)| *s == size)?;
        self.bytes -= size;
        Some(self.kept.remove(at).0)
    }

              fn give(&mut self, thing: T, size: u64, most: u64) -> Option<T> {
        if self.bytes + size > most {
            return Some(thing);
        }
        self.bytes += size;
        self.kept.push((thing, size));
        None
    }
}

 static SPARE: Mutex<Spare<Chunk>> = Mutex::new(Spare::new());

 fn take_chunk(host: &Host, size: u64) -> Option<Chunk> {
    if let Some(chunk) = SPARE.lock().unwrap_or_else(|e| e.into_inner()).take(size)
    {
        ALIVE[3].fetch_sub(1, Ordering::Relaxed);
        ALIVE[4].fetch_sub(size, Ordering::Relaxed);
        ALIVE[5].fetch_add(1, Ordering::Relaxed);
        return Some(chunk);
    }
    let (buffer, data) = scratch_buffer(host, size)?;
    name(&buffer, || "list scratch".into());
    let gpu = unsafe { buffer.GetGPUVirtualAddress() };
    let card = unsafe {
        let mut heap = D3D12_HEAP_PROPERTIES::default();
        buffer.GetHeapProperties(Some(&mut heap), None).is_ok() && heap.Type.0 == 5  
    };
    ALIVE[1].fetch_add(1, Ordering::Relaxed);
    ALIVE[2].fetch_add(size, Ordering::Relaxed);
    Some(Chunk {
        buffer,
        data: data as usize,
        gpu,
        card,
    })
}

   #[derive(Default)]
pub(crate) struct ScratchChunks(Vec<(Chunk, u64)>);

impl ScratchChunks {
    #[inline]
    pub(crate) const fn new() -> Self {
        Self(Vec::new())
    }

    pub(crate) fn append(&mut self, other: &mut Self) {
        self.0.append(&mut other.0);
    }
}

pub(crate) fn give_chunks_batched(chunks: ScratchChunks) {
    give_chunks(chunks.0);
}

fn give_chunks(chunks: Vec<(Chunk, u64)>) {
    if chunks.is_empty() {
        return;
    }
    let mut freed = Vec::new();
    {
        let mut spare = SPARE.lock().unwrap_or_else(|e| e.into_inner());
        for (chunk, size) in chunks {
            match spare.give(chunk, size, SPARE_MOST) {
                None => {
                    ALIVE[3].fetch_add(1, Ordering::Relaxed);
                    ALIVE[4].fetch_add(size, Ordering::Relaxed);
                }
                Some(chunk) => {
                    ALIVE[1].fetch_sub(1, Ordering::Relaxed);
                    ALIVE[2].fetch_sub(size, Ordering::Relaxed);
                    freed.push(chunk);
                }
            }
        }
    }
    drop(freed);
}

  struct CardWork {
                        sync: Vec<Prelude>,
              check: Vec<Prelude>,
         fetch: Prelude,
    root: ID3D12RootSignature,
    pso: ID3D12PipelineState,
              differs: (ID3D12Resource, usize, u64),
         fetched: Option<(ID3D12Resource, usize, u64)>,
              taken: u32,
         out: u32,
              inflight: Option<CardInflight>,
}

 struct CardInflight {
    root: ID3D12RootSignature,
    pso: ID3D12PipelineState,
                   table: (ID3D12Resource, usize, u64),
              fetched: (ID3D12Resource, usize, u32),
                   landed: u32,
                                       brought: Vec<(std::sync::Arc<crate::shadow::Shadow>, usize, usize, u64)>,
}

unsafe impl Send for CardWork {}

static CARD_WORK: Mutex<Option<CardWork>> = Mutex::new(None);

pub(crate) fn root_param_constants(
    shader_register: u32,
    num_32bit_values: u32,
) -> D3D12_ROOT_PARAMETER {
    D3D12_ROOT_PARAMETER {
        ParameterType: D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS,
        Anonymous: D3D12_ROOT_PARAMETER_0 {
            Constants: D3D12_ROOT_CONSTANTS {
                ShaderRegister: shader_register,
                RegisterSpace: 0,
                Num32BitValues: num_32bit_values,
            },
        },
        ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
    }
}

pub(crate) fn root_param_descriptor(
    parameter_type: D3D12_ROOT_PARAMETER_TYPE,
    shader_register: u32,
) -> D3D12_ROOT_PARAMETER {
    D3D12_ROOT_PARAMETER {
        ParameterType: parameter_type,
        Anonymous: D3D12_ROOT_PARAMETER_0 {
            Descriptor: D3D12_ROOT_DESCRIPTOR {
                ShaderRegister: shader_register,
                RegisterSpace: 0,
            },
        },
        ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
    }
}

  pub(crate) fn root_signature_from_params(
    device: &ID3D12Device,
    params: &[D3D12_ROOT_PARAMETER],
) -> windows::core::Result<ID3D12RootSignature> {
    let desc = D3D12_ROOT_SIGNATURE_DESC {
        NumParameters: params.len() as u32,
        pParameters: params.as_ptr(),
        NumStaticSamplers: 0,
        pStaticSamplers: std::ptr::null(),
        Flags: D3D12_ROOT_SIGNATURE_FLAG_NONE,
    };
    unsafe {
        let mut blob: Option<windows::Win32::Graphics::Direct3D::ID3DBlob> = None;
        D3D12SerializeRootSignature(&desc, D3D_ROOT_SIGNATURE_VERSION_1, &mut blob, None)?;
        let blob = blob.ok_or_else(windows::core::Error::empty)?;
        let bytes =
            std::slice::from_raw_parts(blob.GetBufferPointer().cast::<u8>(), blob.GetBufferSize());
        device.CreateRootSignature(0, bytes)
    }
}

pub(crate) fn card_compare_root_signature(
    device: &ID3D12Device,
) -> windows::core::Result<ID3D12RootSignature> {
    root_signature_from_params(
        device,
        &[
            root_param_constants(0, 6),
            root_param_descriptor(D3D12_ROOT_PARAMETER_TYPE_SRV, 0),
            root_param_descriptor(D3D12_ROOT_PARAMETER_TYPE_UAV, 0),
            root_param_descriptor(D3D12_ROOT_PARAMETER_TYPE_UAV, 1),
        ],
    )
}

  pub(crate) fn card_fetch_root_signature(device: &ID3D12Device) -> windows::core::Result<ID3D12RootSignature> {
    root_signature_from_params(
        device,
        &[
            root_param_constants(0, 8),
            root_param_descriptor(D3D12_ROOT_PARAMETER_TYPE_SRV, 0),
            root_param_descriptor(D3D12_ROOT_PARAMETER_TYPE_UAV, 0),
            root_param_descriptor(D3D12_ROOT_PARAMETER_TYPE_UAV, 1),
            root_param_descriptor(D3D12_ROOT_PARAMETER_TYPE_UAV, 2),
        ],
    )
}

                            pub(crate) const CARD_COMPARE_WIDE: &str = r#"
cbuffer Span : register(b0) {
    uint first;
    uint skew;
    uint size;
    uint pieces;
    uint out_at;
    uint compare;
};
StructuredBuffer<uint> now : register(t0);
RWStructuredBuffer<uint> hashes : register(u0);
RWStructuredBuffer<uint> differs : register(u1);
groupshared uint4 part[64];
[numthreads(64, 1, 1)]
void main(uint3 group : SV_GroupID, uint t : SV_GroupIndex) {
    uint piece = first + group.x;
    uint lo = piece * 65536u;
    lo = lo > skew ? lo - skew : 0u;
    uint hi = min((piece + 1u) * 65536u - skew, size);
    lo = lo & ~15u;
    hi = (hi + 15u) & ~15u;
    uint4 h = uint4(0x9E3779B9u, 0x85EBCA6Bu, 0xC2B2AE35u, 0x27D4EB2Fu) ^ ((t + 1u) * 0x9E3779B1u);
    [loop]
    for (uint at = lo + t * 16u; at < hi; at += 1024u) {
        uint w = at / 4u;
        uint4 v = uint4(now[w], now[w + 1u], now[w + 2u], now[w + 3u]);
        h = (h ^ v) * uint4(0x01000193u, 0x9E3779B1u, 0x85EBCA77u, 0xC2B2AE3Du);
        h = h.yzwx ^ (h >> 15);
    }
    // Two rounds in which every word goes into every other.
    h = (h ^ (h >> 16)) * 0x85EBCA6Bu;
    h += h.yzwx;
    h = (h ^ (h >> 13)) * 0xC2B2AE35u;
    h += h.zwxy;
    h ^= h >> 16;
    part[t] = h;
    GroupMemoryBarrierWithGroupSync();
    if (t != 0u || group.x >= pieces) return;
    uint4 all = uint4(0u, 0u, 0u, 0u);
    [loop]
    for (uint i = 0u; i < 64u; i++) {
        all += part[i];
    }
    uint hw = piece * 4u;
    if (compare != 0u) {
        uint4 old = uint4(hashes[hw], hashes[hw + 1u], hashes[hw + 2u], hashes[hw + 3u]);
        differs[(out_at / 4u) + group.x] = any(all != old) ? 1u : 0u;
        if (compare == 2u) {
            hashes[hw] = all.x;
            hashes[hw + 1u] = all.y;
            hashes[hw + 2u] = all.z;
            hashes[hw + 3u] = all.w;
        }
    } else {
        hashes[hw] = all.x;
        hashes[hw + 1u] = all.y;
        hashes[hw + 2u] = all.z;
        hashes[hw + 3u] = all.w;
    }
}
"#;

                           fn inflight_fetch() -> bool {
    late()
}

   const INFLIGHT_FETCH_BYTES: u64 = 64 << 20;

   pub(crate) const INFLIGHT_SLOT: u64 = (64 << 10) + 16;

       pub(crate) fn inflight_slots(bytes: u64) -> u32 {
    let wanted = (bytes >> 16).clamp(1, 1 << 15);
    1u32 << (63 - wanted.leading_zeros())
}

 pub(crate) const INFLIGHT_NONE: u32 = 0xffff_ffff;

     pub(crate) fn inflight_piece_from(span: &crate::shadow::CardSpan, i: u32) -> usize {
    let lo = (span.first + i) as usize * 65536;
    let lo = lo.saturating_sub(span.skew as usize);
    lo & !15
}

        pub(crate) fn inflight_gets_slot(k: u32, floor: u32, slots: u32) -> bool {
    k.wrapping_sub(floor) < slots
}

              pub(crate) const CARD_FETCH: &str = r#"
#define SLOT 65552u
#define NONE 0xffffffffu
cbuffer Span : register(b0) {
    uint first;    // the first piece
    uint skew;     // where the copy starts in its piece 0
    uint size;     // the copy's buffer, in bytes (a multiple of 64 KiB)
    uint pieces;
    uint out_at;   // the first piece's dword in `differs`, in bytes
    uint landed;   // every ticket below it is landed
    uint slots;    // slots of `fetched`
    uint groups;   // groups dispatched
};
StructuredBuffer<uint> now : register(t0);
RWStructuredBuffer<uint> differs : register(u0);
RWStructuredBuffer<uint> table : register(u1);
RWStructuredBuffer<uint> fetched : register(u2);
groupshared uint ticket;
[numthreads(64, 1, 1)]
void main(uint3 group : SV_GroupID, uint t : SV_GroupIndex) {
    [loop]
    for (uint i = group.x; i < pieces; i += groups) {
        if (t == 0u) {
            uint entry = NONE;
            if (differs[(out_at / 4u) + i] != 0u) {
                uint k;
                InterlockedAdd(table[0], 1u, k);
                entry = k;
            }
            table[1u + (out_at / 4u) + i] = entry;
            ticket = entry;
        }
        GroupMemoryBarrierWithGroupSync();
        uint k = ticket;
        GroupMemoryBarrierWithGroupSync();
        if (k != NONE && (k - landed) < slots) {
            uint piece = first + i;
            uint lo = piece * 65536u;
            lo = lo > skew ? lo - skew : 0u;
            uint hi = min((piece + 1u) * 65536u - skew, size);
            lo = lo & ~15u;
            hi = (hi + 15u) & ~15u;
            uint into = (k % slots) * (SLOT / 4u);
            [loop]
            for (uint at = lo + t * 16u; at < hi; at += 1024u) {
                uint w = at / 4u;
                uint d = into + (at - lo) / 4u;
                fetched[d] = now[w];
                fetched[d + 1u] = now[w + 1u];
                fetched[d + 2u] = now[w + 2u];
                fetched[d + 3u] = now[w + 3u];
            }
        }
    }
}
"#;

   static CARD_PASSES: [std::sync::atomic::AtomicU64; 3] = [const { std::sync::atomic::AtomicU64::new(0) }; 3];

 struct CardRange {
    shadow: std::sync::Arc<crate::shadow::Shadow>,
         declared: (usize, usize),
    span: crate::shadow::CardSpan,
         at: u32,
         compared: bool,
}

 struct CardPlan {
    ranges: Vec<CardRange>,
         check: Option<ID3D12CommandList>,
              _synced: Vec<std::sync::Arc<crate::shadow::Shadow>>,
              lists: Vec<(bool, Prelude)>,
              sent_as: u64,
              inflight: bool,
              inflight_landed: u32,
}

  #[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum StepFrom {
         CopyRegion,
         CopyResource,
         FillTable,
              FillRoot,
              FillUpload,
         FillFootprint,
}

impl StepFrom {
    #[cfg(feature = "diagnostics")]
    pub(crate) const N: usize = 6;
    #[cfg(feature = "diagnostics")]
    pub(crate) const ALL: [StepFrom; Self::N] =
        [Self::CopyRegion, Self::CopyResource, Self::FillTable, Self::FillRoot, Self::FillUpload, Self::FillFootprint];

    #[cfg(feature = "diagnostics")]
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::CopyRegion => "title buffer-region copies",
            Self::CopyResource => "title whole-buffer copies",
            Self::FillTable => "fills for table constant views",
            Self::FillRoot => "fills for root constant views not on 256 bytes",
            Self::FillUpload => "fills of upload blocks",
            Self::FillFootprint => "fills of texture copy footprints",
        }
    }
}

 enum Step {
              Copy(usize, usize, usize, StepFrom),
              Fill(usize, usize, usize, StepFrom),
                   Refresh(std::sync::Arc<crate::shadow::Shadow>, usize, usize, Ask),
         Run(Box<dyn Fn() + Send>),
         Host(Box<dyn Fn() + Send>),
         HostRead(usize, usize, Box<dyn Fn() + Send>),
         GpuWrite(std::sync::Arc<crate::shadow::Shadow>, usize, usize),
                                  Exact(std::sync::Arc<crate::shadow::Shadow>, usize, usize, Ask),
}

   #[derive(Default)]
struct Deferred {
         copies: Vec<Step>,
              gpu_writes: Vec<usize>,
    uploads: Vec<ID3D12Resource>,
         upload_bytes: u64,
                   kept: Vec<windows::core::IUnknown>,
              kept_ids: FastSet<usize>,
              copies_held: FastMap<usize, std::sync::Arc<crate::shadow::Shadow>>,
              held: Vec<Box<dyn std::any::Any + Send>>,
              refreshed: FastSet<(usize, usize, usize)>,
         textures: FastSet<usize>,
              writes: Vec<(usize, crate::queue::Written, usize)>,
                        backs: Vec<(ID3D12Resource, usize, [usize; 3])>,
              wrote: FastMap<usize, std::sync::Arc<crate::resource::HostTexture>>,
              texture_backs: Vec<crate::copyback::Back>,
              readbacks: Vec<crate::copyback::readbacks::Writes>,
              readback_backs: Vec<crate::copyback::readbacks::Back>,
              budget_zeroed: bool,
              indirect_used: u64,
              open_uses: Vec<std::sync::Arc<crate::bufobj::Object>>,
              at_close: crate::fillclose::AtClose,
              #[cfg(feature = "diagnostics")]
    heap_constants: crate::constcheck::Held,
                   #[cfg(feature = "diagnostics")]
    fed_reads: crate::heapfeed::Reads,
                   ends_at_write: bool,
}

impl Deferred {
              fn hold_upload(&mut self, buffer: ID3D12Resource, size: u64) {
        ALIVE[6].fetch_add(1, Ordering::Relaxed);
        ALIVE[7].fetch_add(size, Ordering::Relaxed);
        self.upload_bytes += size;
        self.uploads.push(buffer);
    }
}

impl Deferred {
                   fn clear(&mut self) {
        let Deferred {
            copies,
            gpu_writes,
            uploads,
            upload_bytes,
            kept,
            kept_ids,
            copies_held,
            held,
            refreshed,
            textures,
            writes,
            backs,
            wrote,
            texture_backs,
            readbacks,
            readback_backs,
            budget_zeroed,
            indirect_used,
            open_uses,
            at_close,
            #[cfg(feature = "diagnostics")]
            heap_constants,
            #[cfg(feature = "diagnostics")]
            fed_reads,
            ends_at_write,
        } = self;
        ALIVE[6].fetch_sub(uploads.len() as u64, Ordering::Relaxed);
        ALIVE[7].fetch_sub(*upload_bytes, Ordering::Relaxed);
        copies.reuse();
        gpu_writes.reuse();
        uploads.reuse();
        *upload_bytes = 0;
        kept.reuse();
        kept_ids.reuse();
        copies_held.reuse();
        held.reuse();
        refreshed.reuse();
        textures.reuse();
        writes.reuse();
        backs.reuse();
        wrote.reuse();
        texture_backs.reuse();
        readbacks.reuse();
        readback_backs.reuse();
        *budget_zeroed = false;
        *indirect_used = 0;
        open_uses.reuse();
        at_close.reuse();
        #[cfg(feature = "diagnostics")]
        heap_constants.reuse();
        #[cfg(feature = "diagnostics")]
        fed_reads.reuse();
        *ends_at_write = false;
    }
}

           pub(crate) const KEEP_BYTES: usize = 256 << 10;

   pub(crate) type FastHash = std::hash::BuildHasherDefault<crate::descriptor::stage::KeyHasher>;
pub(crate) type FastMap<K, V> = std::collections::HashMap<K, V, FastHash>;
pub(crate) type FastSet<K> = std::collections::HashSet<K, FastHash>;

  pub(crate) trait Reuse {
    fn reuse(&mut self);
}

impl<T> Reuse for Vec<T> {
    fn reuse(&mut self) {
        if self.capacity().saturating_mul(std::mem::size_of::<T>()) > KEEP_BYTES {
            *self = Vec::new();
        } else {
            self.clear();
        }
    }
}

impl<K, V, S: Default> Reuse for std::collections::HashMap<K, V, S> {
    fn reuse(&mut self) {
        if self.capacity().saturating_mul(std::mem::size_of::<(K, V)>()) > KEEP_BYTES {
            *self = Self::default();
        } else {
            self.clear();
        }
    }
}

impl<K, S: Default> Reuse for std::collections::HashSet<K, S> {
    fn reuse(&mut self) {
        if self.capacity().saturating_mul(std::mem::size_of::<K>()) > KEEP_BYTES {
            *self = Self::default();
        } else {
            self.clear();
        }
    }
}

impl Drop for Deferred {
    fn drop(&mut self) {
        ALIVE[6].fetch_sub(self.uploads.len() as u64, Ordering::Relaxed);
        ALIVE[7].fetch_sub(self.upload_bytes, Ordering::Relaxed);
    }
}

                                                                                                  pub(crate) fn late() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("JAXE_GPU_TIMING").is_none())
}

   static RELAY_MOVED: std::sync::Condvar = std::sync::Condvar::new();

  static LINE_LANDED: std::sync::Condvar = std::sync::Condvar::new();

      static QUEUE_ORDER: Mutex<u64> = Mutex::new(0);

    struct FetchMark {
    fence: ID3D12Fence,
    value: u64,
    told: u64,
}
unsafe impl Send for FetchMark {}
static RELAY_FETCH: Mutex<Option<FetchMark>> = Mutex::new(None);

    static RELAY_STATS: [std::sync::atomic::AtomicU64; 5] = [const { std::sync::atomic::AtomicU64::new(0) }; 5];

    static INFLIGHT_STATS: [std::sync::atomic::AtomicU64; 4] = [const { std::sync::atomic::AtomicU64::new(0) }; 4];

                  pub(crate) fn fallback_fetched_mark(inflight: bool, after: u64, landed: Option<u64>) -> u64 {
    match (inflight, landed) {
        (false, _) => after,
        (true, Some(landed)) => landed.min(after),
        (true, None) => 0,
    }
}

   pub(crate) fn inflight_raise(landed: u32, k: u32) -> u32 {
    let next = k.wrapping_add(1);
    if (next.wrapping_sub(landed) as i32) > 0 { next } else { landed }
}

             fn inflight_tickets_landed(plans: &[&CardPlan]) {
    let mut work = CARD_WORK.lock().unwrap_or_else(|e| e.into_inner());
    let Some(work) = work.as_mut() else {
        return;
    };
    let dwords = (work.differs.2 / 4) as usize;
    let Some(inflight) = work.inflight.as_mut() else {
        return;
    };
    let table = unsafe { std::slice::from_raw_parts((inflight.table.1 as *const u32).add(1), dwords) };
    for plan in plans.iter().filter(|p| p.inflight) {
        for r in plan.ranges.iter().filter(|r| r.compared) {
            for p in 0..r.span.pieces {
                if let Some(&k) = table.get((r.at + p) as usize)
                    && k != INFLIGHT_NONE
                {
                    inflight.landed = inflight_raise(inflight.landed, k);
                }
            }
        }
    }
    if let Some(last) = plans.iter().map(|p| p.sent_as).max() {
        inflight.brought.retain(|b| b.3 > last);
    }
}

       fn landable(line: &[Option<(usize, u64)>], completed: [u64; 2]) -> usize {
    line.iter().position(|f| f.is_some_and(|(q, f)| f > completed[q])).unwrap_or(line.len())
}

        fn flagged_pieces(flags: &[(usize, u32, bool)]) -> std::collections::HashSet<(usize, u32)> {
    flags.iter().filter(|f| f.2).map(|f| (f.0, f.1)).collect()
}

         const LATE_MOST: usize = 256;

  type Declared = (std::sync::Arc<crate::shadow::Shadow>, Vec<(usize, usize)>);

      type Closed = (std::sync::Arc<crate::shadow::Shadow>, Vec<(usize, usize)>, std::sync::Arc<crate::shadow::Shadow>);

 fn closed_ranges(runs: &[&HostList]) -> Vec<Closed> {
    let mut out: Vec<Closed> = Vec::new();
    for list in runs {
        for (copy, address, len, from) in list.card_closed.lock().unwrap_or_else(|e| e.into_inner()).iter() {
            let range = (*address, *address + *len);
            match out.iter_mut().find(|(c, _, f)| std::sync::Arc::ptr_eq(c, copy) && std::sync::Arc::ptr_eq(f, from)) {
                Some((_, ranges, _)) => {
                    if !ranges.contains(&range) {
                        ranges.push(range);
                    }
                }
                None => out.push((copy.clone(), vec![range], from.clone())),
            }
        }
    }
    out
}

  fn closed_in_line(closed: &[Closed]) -> impl Iterator<Item = (usize, usize, usize)> + '_ {
    closed
        .iter()
        .flat_map(|(_, ranges, from)| ranges.iter().map(move |&(a, b)| (std::sync::Arc::as_ptr(from) as usize, a, b)))
}

  fn merge_release_ranges(
    into: &mut std::borrow::Cow<'_, [(usize, usize)]>,
    ranges: &[(usize, usize)],
    mut duplicate: impl FnMut((usize, usize)),
) {
    for &range in ranges {
        if into.contains(&range) {
            duplicate(range);
        } else {
            into.to_mut().push(range);
        }
    }
}

#[cfg(test)]
mod release_range_tests {
    use super::merge_release_ranges;
    use std::borrow::Cow;

    #[test]
    fn duplicate_ranges_keep_the_borrowed_slice() {
        let back = [(4, 8), (12, 16)];
        let closed = [(4, 8), (12, 16)];
        let mut merged = Cow::Borrowed(&back[..]);
        let mut duplicates = Vec::new();

        merge_release_ranges(&mut merged, &closed, |range| duplicates.push(range));

        assert!(matches!(merged, Cow::Borrowed(_)));
        assert_eq!(&*merged, &back);
        assert_eq!(duplicates, closed);
    }

    #[test]
    fn new_ranges_clone_only_when_the_merge_is_needed() {
        let back = [(4, 8), (12, 16)];
        let closed = [(4, 8), (20, 24)];
        let mut merged = Cow::Borrowed(&back[..]);
        let mut duplicates = Vec::new();

        merge_release_ranges(&mut merged, &closed, |range| duplicates.push(range));

        assert!(matches!(merged, Cow::Owned(_)));
        assert_eq!(&*merged, &[(4, 8), (12, 16), (20, 24)]);
        assert_eq!(duplicates, [(4, 8)]);
    }
}

                         fn release(flight: &Flight) {
    let mut all: Vec<(
        &std::sync::Arc<crate::shadow::Shadow>,
        std::borrow::Cow<'_, [(usize, usize)]>,
    )> = flight
        .back
        .iter()
        .map(|(shadow, ranges)| {
            (shadow, std::borrow::Cow::Borrowed(ranges.as_slice()))
        })
        .collect();
    for (shadow, ranges, _) in &flight.closed {
        match all.iter_mut().find(|(s, _)| std::sync::Arc::ptr_eq(s, shadow)) {
            Some((_, list)) => {
                let number = flight.number;
                merge_release_ranges(list, ranges, |range| {
                    crate::shadow::race(1, || {
                        format!("flight {number}: {range:x?} both written and closed, or closed twice")
                    });
                });
            }
            None => all.push((shadow, std::borrow::Cow::Borrowed(ranges.as_slice()))),
        }
    }
    for (shadow, ranges) in &all {
        shadow.copy_back_done(ranges);
    }
    #[cfg(feature = "diagnostics")]
    {
        let open: Vec<(&std::sync::Arc<crate::shadow::Shadow>, (usize, usize))> = all
            .iter()
            .flat_map(|(shadow, ranges)| ranges.iter().map(move |&range| (*shadow, range)))
            .filter(|(shadow, range)| !shadow.holds(*range))
            .collect();
        if open.is_empty() {
            return;
        }
        let line = line();
        for (shadow, range) in open {
            let held = line.line.iter().find_map(|item| match item {
                Late::Run(f)
                    if f.back.iter().any(|(s, r)| std::sync::Arc::ptr_eq(s, shadow) && r.contains(&range))
                        || f.closed.iter().any(|(s, r, _)| std::sync::Arc::ptr_eq(s, shadow) && r.contains(&range)) =>
                {
                    Some(f.number)
                }
                _ => None,
            });
            if let Some(later) = held {
                let number = flight.number;
                crate::shadow::race(0, || format!("flight {number} released {range:x?}, which flight {later} in the air declared"));
            }
        }
    }
}

  struct Sent {
         number: u64,
              queue: usize,
    fence: u64,
    card: Option<CardPlan>,
    back: Vec<Declared>,
         closed: Vec<Closed>,
         backs: Vec<(usize, usize)>,
                        writes: Vec<(usize, crate::queue::Written, usize, u64)>,
              touch: Option<Box<Touch>>,
         layers: Vec<crate::cardzones::Layer>,
         sent_at: crate::cardzones::Sending,
}

   struct Flight {
    number: u64,
              queue: usize,
    fence: u64,
    lists: Vec<crate::list::Detached>,
    order: Vec<usize>,
    card: Option<CardPlan>,
    back: Vec<Declared>,
    closed: Vec<Closed>,
    backs: Vec<(usize, usize)>,
         touch: Option<Box<Touch>>,
         layers: Vec<crate::cardzones::Layer>,
         sent_at: crate::cardzones::Sending,
}

     #[derive(Default)]
struct PreludeNotes {
    moves: Vec<usize>,
    read: Vec<usize>,
}

 #[derive(Clone, Copy)]
struct TexUse {
              write: bool,
                   bracket: bool,
}

        #[derive(Default)]
struct Touch {
    textures: FastMap<usize, TexUse>,
         reads: FastMap<usize, Vec<(usize, usize)>>,
    writes: FastMap<usize, Vec<(usize, usize)>>,
              steps: FastMap<usize, Vec<(usize, usize)>>,
              held: FastSet<usize>,
         card: FastSet<usize>,
         fills: FastSet<usize>,
                        from: u64,
}

impl Touch {
                   fn of(runs: &[&HostList], card: Option<&CardPlan>, noted: &PreludeNotes, from: u64) -> Touch {
        use std::sync::Arc;
        let mut t = Touch { from, ..Touch::default() };
        let add = |to: &mut FastMap<usize, Vec<(usize, usize)>>, shadow: usize, from: usize, end: usize| {
            to.entry(shadow).or_default().push((from, end));
        };
        for list in runs {
            for (&key, n) in list.named.lock().unwrap_or_else(|e| e.into_inner()).iter() {
                t.textures.entry(key).or_insert(TexUse { write: false, bracket: false }).write |= n.write;
            }
            {
                let deferred = list.deferred();
                for step in &deferred.copies {
                    match step {
                        Step::Refresh(shadow, address, len, _) | Step::Exact(shadow, address, len, _) => {
                            add(&mut t.reads, Arc::as_ptr(shadow) as usize, *address, *address + *len)
                        }
                        Step::GpuWrite(shadow, address, len) => {
                            add(&mut t.writes, Arc::as_ptr(shadow) as usize, *address, *address + *len)
                        }
                        _ => {}
                    }
                }
                for &key in deferred.copies_held.keys() {
                    t.held.insert(key);
                }
            }
            for (shadow, address, len) in list.card_declared.lock().unwrap_or_else(|e| e.into_inner()).iter() {
                add(&mut t.writes, Arc::as_ptr(shadow) as usize, *address, *address + *len);
            }
            for (shadow, address, len, from) in list.card_closed.lock().unwrap_or_else(|e| e.into_inner()).iter() {
                add(&mut t.writes, Arc::as_ptr(shadow) as usize, *address, *address + *len);
                add(&mut t.steps, Arc::as_ptr(from) as usize, *address, *address + *len);
            }
            for &(shadow, from, end) in list.card_reads.lock().unwrap_or_else(|e| e.into_inner()).iter() {
                add(&mut t.steps, shadow, from, end);
            }
        }
        for &key in &noted.moves {
            t.textures.entry(key).or_insert(TexUse { write: false, bracket: false }).bracket = true;
        }
        t.fills.extend(noted.read.iter().copied());
        if let Some(plan) = card {
            t.card.extend(plan.ranges.iter().map(|r| Arc::as_ptr(&r.shadow) as usize));
        }
        for ranges in t.reads.values_mut().chain(t.writes.values_mut()).chain(t.steps.values_mut()) {
            *ranges = crate::shadow::joined(std::mem::take(ranges));
        }
        t
    }

         fn names(&self, shadow: usize) -> bool {
        self.held.contains(&shadow)
            || self.reads.contains_key(&shadow)
            || self.writes.contains_key(&shadow)
            || self.steps.contains_key(&shadow)
            || self.card.contains(&shadow)
            || self.fills.contains(&shadow)
    }
}

  #[derive(Default)]
struct Shared {
         order: bool,
                   textures: bool,
    ranges: bool,
              held: bool,
}

                        fn meet(a: &Touch, b: &Touch) -> Shared {
    let mut s = Shared::default();
    for (k, u) in &a.textures {
        let Some(v) = b.textures.get(k) else { continue };
        if u.write || v.write {
            s.order = true;
            s.textures = true;
        } else if u.bracket || v.bracket {
            s.order = true;
        }
    }
    for (x, y) in [(a, b), (b, a)] {
        for (k, w) in &x.writes {
            if y.reads.get(k).is_some_and(|r| ranges_meet(r, w)) || y.writes.get(k).is_some_and(|r| ranges_meet(r, w)) {
                s.order = true;
                s.ranges = true;
            }
            if y.steps.get(k).is_some_and(|r| ranges_meet(r, w)) || y.card.contains(k) || y.fills.contains(k) {
                s.order = true;
            }
        }
        if x.fills.iter().any(|k| y.card.contains(k)) {
            s.order = true;
        }
    }
    if !a.card.is_empty() && !b.card.is_empty() {
        s.order = true;
    }
    s.held = a.held.iter().any(|k| b.names(*k)) || b.held.iter().any(|k| a.names(*k));
    s
}

           fn untold(t: &Touch, newest: &Touch) -> u32 {
    t.textures.iter().filter(|(k, u)| u.bracket && !u.write && !newest.textures.contains_key(*k)).count() as u32
}

               fn bracketed(t: &Touch, f: &Touch, floor: u64) -> u32 {
    let into = floor > f.from;
    f.textures.iter().filter(|(k, u)| u.bracket && (into || !u.write) && !t.textures.contains_key(*k)).count() as u32
}

         fn across(
    queue: usize,
    t: &Touch,
    flights: &[(u64, Option<&Touch>)],
    waited: u64,
    floor: u64,
) -> (u64, Option<(u64, [u32; 2])>) {
    let mut shared = 0;
    let mut pairs = [0u64; 3];
    let (mut latest, mut found) = (0, [0u32; 2]);
    for &(fence, other) in flights {
        let Some(other) = other else {
            shared = fence;
            continue;
        };
        let s = meet(t, other);
        if s.order {
            shared = fence;
        }
        for (n, on) in pairs.iter_mut().zip([s.textures, s.ranges, s.held]) {
            *n += u64::from(on);
        }
        if fence > waited {
            let n = bracketed(t, other, floor);
            if n > 0 {
                latest = fence;
                found[1] += n;
            }
        }
    }
    crate::queues::unordered(queue, pairs);
    if let Some(&(fence, Some(newest))) = flights.last()
        && fence > waited
    {
        let n = untold(t, newest);
        if n > 0 {
            latest = fence;
            found[0] = n;
        }
    }
    (shared, (latest > 0).then_some((latest, found)))
}

  fn ranges_meet(ranges: &[(usize, usize)], other: &[(usize, usize)]) -> bool {
    other.iter().any(|&(from, to)| touches(ranges, from, to))
}

  #[allow(clippy::large_enum_variant)]
enum Late {
    Run(Flight),
                   Write(usize, crate::queue::Written, usize, u64),
         Signal(usize, u64),
}

struct Line {
    line: Vec<Late>,
              written: Vec<(usize, usize)>,
              by_copy: Vec<(usize, usize, usize)>,
         lists: usize,
              settling: bool,
              poke: bool,
                   landed: Vec<(std::time::Instant, Vec<crate::list::Detached>, Vec<usize>)>,
              in_hand: Vec<(usize, crate::queue::Written, usize)>,
}


unsafe impl Send for Line {}

static LINE: Mutex<Line> = Mutex::new(Line {
    line: Vec::new(),
    written: Vec::new(),
    by_copy: Vec::new(),
    lists: 0,
    settling: false,
    poke: false,
    landed: Vec::new(),
    in_hand: Vec::new(),
});
 static LINE_MOVED: std::sync::Condvar = std::sync::Condvar::new();

fn line() -> std::sync::MutexGuard<'static, Line> {
    LINE.lock().unwrap_or_else(|e| e.into_inner())
}

 const WHY_SYNC: usize = 2;
const WHY_VALUE: usize = 4;
const WHY_STALE: usize = 5;
const WHY_READ: usize = 6;
const WHY_RUN: usize = 7;
const WHY_MOST: usize = 8;
const WHY_FENCE: usize = 10;

      static LATE_STATS: [std::sync::atomic::AtomicU64; 18] = [const { std::sync::atomic::AtomicU64::new(0) }; 18];

  static LATE_WAITED: [std::sync::atomic::AtomicU64; 11] = [const { std::sync::atomic::AtomicU64::new(0) }; 11];

          #[cfg(feature = "diagnostics")]
static READ_SETTLES: [std::sync::atomic::AtomicU64; 10] = [const { std::sync::atomic::AtomicU64::new(0) }; 10];

        #[cfg(feature = "diagnostics")]
static READ_FIRST: [std::sync::atomic::AtomicU64; 8] = [const { std::sync::atomic::AtomicU64::new(0) }; 8];

  #[cfg(feature = "diagnostics")]
fn read_first(step: &Step, written: &[(usize, usize)], by_copy: &[(usize, usize, usize)]) {
    let (kind, from, len) = match step {
        &Step::Fill(_, src, len, _) => {
            let only = crate::shadow::find(src as u64, len as u64).is_some_and(|c| {
                let owner = std::sync::Arc::as_ptr(&c) as usize;
                by_copy.iter().filter(|&&(_, a, b)| a < src + len && src < b).all(|&(o, _, _)| o == owner)
            });
            (if only { 0 } else { 1 }, src, len)
        }
        &Step::Copy(_, src, len, _) => (2, src, len),
        &Step::HostRead(src, len, _) => (3, src, len),
        &Step::Refresh(_, at, len, _) => (4, at, len),
        &Step::Exact(_, at, len, _) => (4, at, len),
        _ => (5, 0, 0),
    };
    READ_FIRST[kind].fetch_add(1, Ordering::Relaxed);
    READ_FIRST[6].fetch_add(len as u64, Ordering::Relaxed);
    let met: usize = written.iter().filter(|r| r.0 < from + len && from < r.1).map(|r| r.1 - r.0).sum();
    READ_FIRST[7].fetch_add(met as u64, Ordering::Relaxed);
}

 #[cfg(feature = "diagnostics")]
struct ReadSettle {
    started: std::time::Instant,
    fetching: u64,
}

#[cfg(feature = "diagnostics")]
impl ReadSettle {
    fn flying() -> u64 {
        line().line.iter().filter(|l| matches!(l, Late::Run(_))).count() as u64
    }

    fn begin(runs: &[&HostList]) -> Self {
        READ_SETTLES[1].fetch_add(Self::flying(), Ordering::Relaxed);
        let (written, by_copy) = {
            let line = line();
            (line.written.clone(), line.by_copy.clone())
        };
        let (mut before, mut total) = (None, 0u64);
        for list in runs {
            for step in &list.deferred().copies {
                if before.is_none() && blocked_by_steps(&written, &by_copy, std::iter::once(step)).is_some() {
                    before = Some(total);
                    read_first(step, &written, &by_copy);
                }
                total += 1;
            }
        }
        READ_SETTLES[8].fetch_add(before.unwrap_or(total), Ordering::Relaxed);
        READ_SETTLES[9].fetch_add(total, Ordering::Relaxed);
        ReadSettle {
            started: std::time::Instant::now(),
            fetching: RELAY_STATS[3].load(Ordering::Relaxed),
        }
    }

    fn end(self) {
        let left = Self::flying();
        READ_SETTLES[0].fetch_add(1, Ordering::Relaxed);
        READ_SETTLES[2].fetch_add(left, Ordering::Relaxed);
        READ_SETTLES[3].fetch_add(self.started.elapsed().as_micros() as u64, Ordering::Relaxed);
        READ_SETTLES[4].fetch_add(RELAY_STATS[3].load(Ordering::Relaxed).saturating_sub(self.fetching), Ordering::Relaxed);
        READ_SETTLES[5].fetch_add(u64::from(left == 0), Ordering::Relaxed);
    }
}

    fn sweep_settle_ms() -> u64 {
    ram_idle_ms(available_physical_ram(), [60_000, 15_000, 5_000])
}

    #[allow(clippy::type_complexity)]
static IN_AIR: std::sync::RwLock<(Vec<(usize, usize)>, Vec<(usize, usize, usize)>)> =
    std::sync::RwLock::new((Vec::new(), Vec::new()));
static IN_AIR_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
static IN_AIR_EMPTY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

 fn in_air_changed(written: &[(usize, usize)], by_copy: &[(usize, usize, usize)]) {
    let mut now = IN_AIR.write().unwrap_or_else(|e| e.into_inner());
    now.0.clear();
    now.0.extend_from_slice(written);
    now.1.clear();
    now.1.extend_from_slice(by_copy);
    IN_AIR_EMPTY.store(written.is_empty(), std::sync::atomic::Ordering::Release);
    IN_AIR_GEN.fetch_add(1, std::sync::atomic::Ordering::Release);
}

  pub(crate) fn flights_write(from: usize, to: usize) -> bool {
    if IN_AIR_EMPTY.load(std::sync::atomic::Ordering::Acquire) {
        return false;
    }
    thread_local! {
        static TL: std::cell::RefCell<(u64, Vec<(usize, usize)>)> = const { std::cell::RefCell::new((0, Vec::new())) };
    }
    TL.with_borrow_mut(|tl| {
        let g = IN_AIR_GEN.load(std::sync::atomic::Ordering::Acquire);
        if tl.0 != g {
            let air = IN_AIR.read().unwrap_or_else(|e| e.into_inner());
            tl.1.clear();
            tl.1.extend_from_slice(&air.0);
            tl.0 = IN_AIR_GEN.load(std::sync::atomic::Ordering::Acquire);
        }
        touches(&tl.1, from, to)
    })
}

    pub(crate) fn flights_write_only(copy: &crate::shadow::Shadow, from: usize, to: usize) -> bool {
    let owner = copy as *const crate::shadow::Shadow as usize;
    let now = IN_AIR.read().unwrap_or_else(|e| e.into_inner());
    now.1
        .iter()
        .filter(|&&(_, a, b)| a < to && from < b)
        .all(|&(o, _, _)| o == owner)
}

                               pub(crate) fn fill_late() -> bool {
    late()
}

    static FILL_LATE: [std::sync::atomic::AtomicU64; 6] = [const { std::sync::atomic::AtomicU64::new(0) }; 6];

   pub(crate) static CONSTANTS_IN_PLACE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
           pub(crate) static CARD_CONSTANTS: [std::sync::atomic::AtomicU64; 12] =
    [const { std::sync::atomic::AtomicU64::new(0) }; 12];

                            pub(crate) fn copy_late() -> bool {
    late()
}

                                     pub(crate) fn refresh_late() -> bool {
    late()
}

    struct CardCopy {
    src: std::sync::Arc<crate::shadow::Shadow>,
    from: u64,
    dst: std::sync::Arc<crate::shadow::Shadow>,
    to: u64,
    len: u64,
}

  enum Planned {
                        Copy(
        std::sync::Arc<crate::shadow::Shadow>,
        std::sync::Arc<crate::shadow::Shadow>,
        usize,
        usize,
        Vec<(std::sync::Arc<crate::shadow::Shadow>, usize, usize)>,
    ),
         Refresh(Vec<(std::sync::Arc<crate::shadow::Shadow>, usize, usize)>),
                   Fill(std::sync::Arc<crate::shadow::Shadow>, ID3D12Resource, u64, u64, usize, usize, usize),
                        Wait(usize, usize, usize),
}

thread_local! {
                   static CARD_COPIES: std::cell::RefCell<Vec<CardCopy>> = const { std::cell::RefCell::new(Vec::new()) };
         static PLANNED: std::cell::RefCell<FastMap<usize, Planned>> =
        std::cell::RefCell::new(FastMap::default());
         static LINE_SNAP: std::cell::RefCell<(
        Vec<(usize, usize)>,
        Vec<(usize, usize, usize)>,
        Vec<(usize, std::sync::Arc<crate::shadow::Shadow>)>,
    )> = const { std::cell::RefCell::new((Vec::new(), Vec::new(), Vec::new())) };
    static CARD_ORDER_SCRATCH: std::cell::RefCell<(
        Vec<PlanItem>,
        FastMap<usize, Vec<(usize, usize, usize)>>,
        Vec<usize>,
        Vec<usize>,
    )> = std::cell::RefCell::new((Vec::new(), FastMap::default(), Vec::new(), Vec::new()));
         static ASK_SCRATCH: std::cell::RefCell<(FastMap<usize, (usize, usize)>, Vec<(usize, usize)>)> =
        std::cell::RefCell::new((FastMap::default(), Vec::new()));
}

struct PlanItem {
    list: usize,
    at: usize,
    kind: u8,
    from: usize,
    to: usize,
    src: usize,
    shadow: Option<std::sync::Arc<crate::shadow::Shadow>>,
}

 fn planned(step: &Step) -> bool {
    PLANNED.with(|p| {
        let p = p.borrow();
        !p.is_empty() && p.contains_key(&(step as *const Step as usize))
    })
}

       static CARD_ORDER: [std::sync::atomic::AtomicU64; 10] = [const { std::sync::atomic::AtomicU64::new(0) }; 10];

     static RECHECK: [std::sync::atomic::AtomicU64; 9] = [const { std::sync::atomic::AtomicU64::new(0) }; 9];

    fn plan_card_order(runs: &[&HostList]) {
    let _zone = jaxe_tracy::zone!("plan_card_order");
    use std::sync::Arc;
    PLANNED.with(|p| p.borrow_mut().clear());
    CARD_COPIES.with(|c| c.borrow_mut().clear());
    if !(copy_late() || refresh_late() || fill_late()) {
        return;
    }
    let card = CARD_WORK.lock().unwrap_or_else(|e| e.into_inner()).is_some();
    LINE_SNAP.with(|snap| {
        let mut snap = snap.borrow_mut();
        let (written, by_copy, owners) = &mut *snap;
        written.clear();
        by_copy.clear();
        owners.clear();
        {
            let line = line();
            if line.written.is_empty() {
                return;
            }
            for item in &line.line {
                if let Late::Run(flight) = item {
                    for shadow in flight.back.iter().map(|(s, _)| s).chain(flight.closed.iter().map(|(_, _, from)| from)) {
                        let key = Arc::as_ptr(shadow) as usize;
                        if !owners.iter().any(|o| o.0 == key) {
                            owners.push((key, shadow.clone()));
                        }
                    }
                }
            }
            written.extend_from_slice(&line.written);
            by_copy.extend_from_slice(&line.by_copy);
        }
        CARD_ORDER_SCRATCH.with(|scratch| {
            let mut scratch = scratch.borrow_mut();
            let (items, gpu_writes, reads, writes) = &mut *scratch;
            items.clear();
            for list_vec in gpu_writes.values_mut() {
                list_vec.clear();
            }
            reads.clear();
            writes.clear();
            let any_written = |from: usize, to: usize| touches(written, from, to);
            for (i, list) in runs.iter().enumerate() {
                for step in &list.deferred().copies {
                    let at = step as *const Step as usize;
                    let item = |kind, from, len, src, shadow| PlanItem { list: i, at, kind, from, to: from + len, src, shadow };
                    items.push(match step {
                        &Step::Copy(dst, src, len, _) => item(0, dst, len, src, None),
                        &Step::Fill(dst, src, len, _) => item(1, src, len, dst, None),
                        Step::Refresh(shadow, address, len, _) => item(2, *address, *len, 0, Some(shadow.clone())),
                        Step::Exact(shadow, address, len, _) => item(3, *address, *len, 0, Some(shadow.clone())),
                        &Step::HostRead(src, len, _) => item(3, src, len, 0, None),
                        Step::GpuWrite(shadow, address, len) => item(4, *address, *len, 0, Some(shadow.clone())),
                        Step::Run(_) => item(5, 0, 0, 0, None),
                        Step::Host(_) => continue,
                    });
                }
            }
            for t in items.iter().filter(|t| t.kind == 4) {
                if let Some(c) = &t.shadow {
                    gpu_writes.entry(Arc::as_ptr(c) as usize).or_default().push((t.list, t.from, t.to));
                }
            }
            let shaders_write = |copy: usize, before_list: usize, from: usize, to: usize| {
                gpu_writes.get(&copy).is_some_and(|w| w.iter().any(|&(l, a, b)| l < before_list && a < to && from < b))
            };
            if items.iter().any(|t| t.kind == 5) {
                items.clear();
                return;
            }
            if fill_late() {
                let met = items.iter().filter(|t| t.kind == 1 && any_written(t.from, t.to)).count();
                FILL_LATE[3].fetch_add(met as u64, Ordering::Relaxed);
            }
            let one_owner = |from: usize, to: usize| -> Option<usize> {
                let mut iter = by_copy.iter().filter(|&&(_, a, b)| a < to && from < b).map(|&(o, _, _)| o);
                let first = iter.next()?;
                iter.all(|o| o == first).then_some(first)
            };
            let usable = |c: &crate::shadow::Shadow, from: usize, len: usize| {
                !c.writes_stay() && c.offset_in(from as u64).is_some() && c.left(from as u64) >= len as u64
            };
            let key = |c: &Arc<crate::shadow::Shadow>| Arc::as_ptr(c) as usize;
            fn take(reads: &mut Vec<usize>, writes: &mut Vec<usize>, from: &[usize], to: usize) -> bool {
                if from.iter().any(|f| writes.contains(f) || *f == to) || reads.contains(&to) {
                    return false;
                }
                reads.extend(from.iter().copied());
                writes.push(to);
                true
            }
            PLANNED.with(|plan_cell| {
                let mut plan = plan_cell.borrow_mut();
                plan.clear();
                for (n, t) in items.iter().enumerate() {
                    match t.kind {
                        1 if fill_late() => {
                            let (src, len, dst) = (t.from, t.to - t.from, t.src);
                            if !any_written(src, src + len) {
                                continue;
                            }
                            if let Some(owner) = one_owner(src, src + len)
                                && let Some(shadow) = crate::shadow::find(src as u64, len as u64)
                                && key(&shadow) == owner
                                && usable(&shadow, src, len)
                                && let Some(from) = shadow.offset_in(src as u64)
                                && let Some((chunk, at)) = runs[t.list].fill_chunk(dst, len)
                                && !shaders_write(owner, t.list, src, src + len)
                            {
                                plan.insert(t.at, Planned::Fill(shadow, chunk, at, from, t.list, src, src + len));
                            } else {
                                plan.insert(t.at, Planned::Wait(t.list, src, src + len));
                            }
                        }
                        0 if copy_late() && card => {
                            let (dst, src, len) = (t.from, t.src, t.to - t.from);
                            if !any_written(src, src + len) && !any_written(dst, dst + len) {
                                continue;
                            }
                            let why: Result<Planned, &str> = (|| {
                                if touches(written, dst, dst + len) {
                                    return Err("flights write its destination");
                                }
                                let source = crate::shadow::find(src as u64, len as u64).ok_or("no host copy of its source")?;
                                let dest = crate::shadow::find(dst as u64, len as u64).ok_or("no host copy of its destination")?;
                                if !usable(&source, src, len) || !usable(&dest, dst, len) || key(&source) == key(&dest) {
                                    return Err("the fed heap's copy, too short, or the same copy");
                                }
                                if by_copy.iter().any(|&(o, a, b)| a < src + len && src < b && o != key(&source)) {
                                    return Err("another copy's shaders write its source");
                                }
                                let mut extra: Vec<(Arc<crate::shadow::Shadow>, usize, usize)> = Vec::new();
                                for (m, u) in items.iter().enumerate() {
                                    if m == n {
                                        continue;
                                    }
                                    if m > n && u.kind == 0 && u.src < dst + len && dst < u.src + (u.to - u.from) {
                                        return Err("another title buffer copy after it reads its destination");
                                    }
                                    if !(u.from < dst + len && dst < u.to) {
                                        continue;
                                    }
                                    match (u.kind, &u.shadow) {
                                        (2 | 4, Some(c)) if key(c) == key(&dest) => {}
                                        (1, _) if m < n && !(fill_late() && any_written(u.from, u.to)) => {}
                                        (2 | 3, _) if m < n => {}
                                        (2, Some(c)) => {
                                            if key(c) == key(&source) {
                                                return Err("its source's copy holds its destination's bytes");
                                            }
                                            if extra.iter().any(|e| key(&e.0) == key(c)) {
                                                continue;
                                            }
                                            let (start, n) = c.span();
                                            let (a, b) = (dst.max(start as usize), (dst + len).min((start + n) as usize));
                                            if a >= b || !usable(c, a, b - a) {
                                                return Err("another copy over its destination is the fed heap's, or too short");
                                            }
                                            extra.push((c.clone(), a, b));
                                        }
                                        (4, _) => return Err("another copy's shaders write its destination in this submission"),
                                        (0, _) => return Err("another title buffer copy writes its destination"),
                                        (1, _) => return Err("a fill after it reads its destination"),
                                        (3, _) => return Err("a texture, a read on the CPU or an exact refresh after it reads its destination"),
                                        _ => return Err("another step of the submission touches its destination"),
                                    }
                                }
                                let tos: Vec<usize> = std::iter::once(key(&dest)).chain(extra.iter().map(|e| key(&e.0))).collect();
                                if tos.iter().any(|&to| to == key(&source) || reads.contains(&to)) || writes.contains(&key(&source)) {
                                    return Err("its copies meet another card copy of the list");
                                }
                                for &to in &tos {
                                    take(reads, writes, &[key(&source)], to);
                                }
                                Ok(Planned::Copy(source, dest, src, len, extra))
                            })();
                            #[cfg(feature = "diagnostics")]
                            say_blocked_copy(runs[t.list], dst, src, len, by_copy, why.as_ref().err().copied());
                            match why {
                                Ok(p) => {
                                    plan.insert(t.at, p);
                                }
                                Err(_) => {
                                    CARD_ORDER[2].fetch_add(1, Ordering::Relaxed);
                                }
                            }
                        }
                        2 if refresh_late() && card => {
                            let Some(copy) = &t.shadow else { continue };
                            let (from, to) = (t.from, t.to);
                            let mine = key(copy);
                            if !touches_other(written, by_copy, mine, from, to) {
                                continue;
                            }
                            let why: Result<Planned, &str> = (|| {
                                let mut pieces = Vec::new();
                                let mut sources = Vec::new();
                                for &(o, a, b) in by_copy.iter().filter(|&&(o, a, b)| o != mine && a < to && from < b) {
                                    let (a, b) = (a.max(from), b.min(to));
                                    if o == 0 {
                                        return Err("a read-back writes those bytes");
                                    }
                                    if by_copy.iter().any(|&(p, c, d)| p != o && c < b && a < d) {
                                        return Err("two copies' shaders write the same bytes");
                                    }
                                    let source = owners.iter().find(|w| w.0 == o).map(|w| w.1.clone()).ok_or("the writing flight is being landed")?;
                                    if !usable(&source, a, b - a) || !usable(copy, a, b - a) {
                                        return Err("the fed heap's copy, or too short");
                                    }
                                    if shaders_write(mine, usize::MAX, a, b) {
                                        return Err("its own shaders write those bytes in this submission");
                                    }
                                    sources.push(o);
                                    pieces.push((source, a, b));
                                }
                                if !take(reads, writes, &sources, mine) {
                                    return Err("its copies meet another card copy of the list");
                                }
                                Ok(Planned::Refresh(pieces))
                            })();
                            #[cfg(feature = "diagnostics")]
                            say_blocked_refresh(copy, from, to, by_copy, why.as_ref().err().copied());
                            match why {
                                Ok(p) => {
                                    plan.insert(t.at, p);
                                }
                                Err(_) => {
                                    CARD_ORDER[5].fetch_add(1, Ordering::Relaxed);
                                }
                            }
                        }
                        _ => {}
                    }
                }
            });
            items.clear();
        });
        owners.clear();
    });
}

        fn recheck_plan() -> bool {
    let stale = |w: &crate::shadow::Shadow, a: usize, n: usize, kind: usize| -> bool {
        let Some(why) = w.stale_why(a, n) else {
            return false;
        };
        RECHECK[kind * 3 + why].fetch_add(1, Ordering::Relaxed);
        true
    };
    PLANNED.with(|p| {
        let mut p = p.borrow_mut();
        let before = p.len();
        let mut waits = Vec::new();
        p.retain(|at, planned| match planned {
            Planned::Copy(source, _, src, len, _) => !stale(source, *src, *len, 0),
            &mut Planned::Fill(ref shadow, _, _, _, list, from, to) => {
                if stale(shadow, from, to - from, 2) {
                    waits.push((*at, Planned::Wait(list, from, to)));
                    return false;
                }
                true
            }
            Planned::Refresh(pieces) => !pieces.iter().fold(false, |any, (w, a, b)| stale(w, *a, b - a, 1) || any),
            Planned::Wait(..) => true,
        });
        let dropped = before - p.len();
        CARD_ORDER[6].fetch_add(dropped as u64, Ordering::Relaxed);
        p.extend(waits);
        before > p.len()
    })
}

    #[cfg(feature = "diagnostics")]
fn say_blocked_copy(list: &HostList, dst: usize, src: usize, len: usize, by_copy: &[(usize, usize, usize)], why: Option<&str>) {
    static SAID: Mutex<Vec<(usize, usize, usize)>> = Mutex::new(Vec::new());
    {
        let mut said = SAID.lock().unwrap_or_else(|e| e.into_inner());
        if said.len() >= 24 || said.contains(&(dst, src, len)) {
            return;
        }
        said.push((dst, src, len));
    }
    let span = |at: usize| crate::shadow::find(at as u64, len as u64).map(|c| {
        let (a, n) = c.span();
        format!("{a:#x}+{n:#x}{}", if c.carded() { " on the card" } else { "" })
    });
    let met: Vec<String> = by_copy
        .iter()
        .filter(|&&(_, a, b)| a < src + len && src < b || a < dst + len && dst < b)
        .map(|&(o, a, b)| format!("{a:#x}..{b:#x} by {o:#x}"))
        .collect();
    let pipelines: Vec<String> = list.pipelines.lock().unwrap_or_else(|e| e.into_inner()).iter().take(4).cloned().collect();
    tracing::debug!(
        dst = format_args!("{dst:#x}"),
        src = format_args!("{src:#x}"),
        len,
        source = ?span(src),
        destination = ?span(dst),
        met = ?met,
        pipelines = ?pipelines,
        on_card = why.is_none(),
        why_not = why.unwrap_or(""),
        "settles: a title buffer copy reads or writes bytes flights' shaders write (the first 24)"
    );
}

  #[cfg(feature = "diagnostics")]
fn say_blocked_refresh(copy: &crate::shadow::Shadow, from: usize, to: usize, by_copy: &[(usize, usize, usize)], why: Option<&str>) {
    static SAID: Mutex<Vec<(u64, usize, usize)>> = Mutex::new(Vec::new());
    let (start, n) = copy.span();
    {
        let mut said = SAID.lock().unwrap_or_else(|e| e.into_inner());
        if said.len() >= 24 || said.contains(&(start, from, to)) {
            return;
        }
        said.push((start, from, to));
    }
    let met: Vec<String> = by_copy
        .iter()
        .filter(|&&(_, a, b)| a < to && from < b)
        .map(|&(o, a, b)| format!("{a:#x}..{b:#x} by {o:#x}"))
        .collect();
    tracing::debug!(
        copy = format_args!("{start:#x}+{n:#x}{}", if copy.carded() { " on the card" } else { "" }),
        id = format_args!("{:#x}", copy as *const _ as usize),
        range = format_args!("{from:#x}..{to:#x}"),
        met = ?met,
        on_card = why.is_none(),
        why_not = why.unwrap_or(""),
        "settles: a refresh meets bytes another copy's shaders write (the first 24)"
    );
}

 fn touches(ranges: &[(usize, usize)], from: usize, to: usize) -> bool {
    if from >= to {
        return false;
    }
    let at = ranges.partition_point(|r| r.1 <= from);
    ranges.get(at).is_some_and(|r| r.0 < to)
}

  fn touches_other(
    written: &[(usize, usize)],
    by_copy: &[(usize, usize, usize)],
    copy: usize,
    from: usize,
    to: usize,
) -> bool {
    touches(written, from, to)
        && by_copy
            .iter()
            .any(|&(owner, a, b)| owner != copy && a < to && b > from)
}

 fn join_ranges(ranges: &mut Vec<(usize, usize)>, more: impl IntoIterator<Item = (usize, usize)>) {
    ranges.extend(more.into_iter().filter(|r| r.0 < r.1));
    ranges.sort_unstable();
    let mut out: Vec<(usize, usize)> = Vec::with_capacity(ranges.len());
    for &(from, to) in ranges.iter() {
        match out.last_mut() {
            Some(last) if from <= last.1 => last.1 = last.1.max(to),
            _ => out.push((from, to)),
        }
    }
    *ranges = out;
}

 fn join_copy_ranges(
    ranges: &mut Vec<(usize, usize, usize)>,
    more: impl IntoIterator<Item = (usize, usize, usize)>,
) {
    ranges.extend(more.into_iter().filter(|r| r.1 < r.2));
    ranges.sort_unstable();
    let mut out: Vec<(usize, usize, usize)> = Vec::with_capacity(ranges.len());
    for &(owner, from, to) in ranges.iter() {
        match out.last_mut() {
            Some(last) if last.0 == owner && from <= last.2 => last.2 = last.2.max(to),
            _ => out.push((owner, from, to)),
        }
    }
    *ranges = out;
}

 fn flying() -> bool {
    if !late() {
        return false;
    }
    let line = line();
    line.settling || line.line.iter().any(|l| matches!(l, Late::Run(_)))
}

     fn late_blocked(runs: &[&HostList]) -> Option<usize> {
    let _zone = jaxe_tracy::zone!("late_blocked");
    LINE_SNAP.with(|snap| {
        let mut snap = snap.borrow_mut();
        let (written, by_copy, _) = &mut *snap;
        written.clear();
        by_copy.clear();
        {
            let line = line();
            if line.written.is_empty() {
                return None;
            }
            written.extend_from_slice(&line.written);
            by_copy.extend_from_slice(&line.by_copy);
        }
        blocked_by(written, by_copy, runs, true)
    })
}

     fn blocked_by_steps<'a>(
    written: &[(usize, usize)],
    by_copy: &[(usize, usize, usize)],
    steps: impl IntoIterator<Item = &'a Step>,
) -> Option<(usize, Option<usize>)> {
    if written.is_empty() {
        return None;
    }
    let any_written = |from: usize, to: usize| touches(written, from, to);
    let mut read_stat: Option<Option<usize>> = None;
    for step in steps {
        match step {
            &Step::Copy(dst, src, len, _) => {
                if planned(step) {
                    continue;
                }
                if read_stat.is_none() && (any_written(src, src + len) || any_written(dst, dst + len)) {
                    read_stat = Some(Some(15));
                }
            }
            &Step::Fill(_, src, len, _) => {
                if read_stat.is_none() && !planned(step) && any_written(src, src + len) {
                    read_stat = Some(Some(16));
                }
            }
            &Step::HostRead(src, len, _) => {
                if read_stat.is_none() && any_written(src, src + len) {
                    read_stat = Some(Some(16));
                }
            }
            Step::Refresh(shadow, address, len, _) => {
                if read_stat.is_none() && !planned(step) {
                    let (from, to) = (*address, *address + *len);
                    let copy = std::sync::Arc::as_ptr(shadow) as usize;
                    if touches_other(written, by_copy, copy, from, to) {
                        read_stat = Some(Some(17));
                    }
                }
            }
            Step::Exact(shadow, address, len, _) => {
                if read_stat.is_none() {
                    let (from, to) = (*address, *address + *len);
                    let copy = std::sync::Arc::as_ptr(shadow) as usize;
                    if touches_other(written, by_copy, copy, from, to) {
                        read_stat = Some(Some(17));
                    }
                }
            }
            Step::Run(_) => return Some((WHY_RUN, None)),
            Step::GpuWrite(..) | Step::Host(_) => {}
        }
    }
    read_stat.map(|stat| (WHY_READ, stat))
}

   fn blocked_by(
    written: &[(usize, usize)],
    by_copy: &[(usize, usize, usize)],
    runs: &[&HostList],
    count: bool,
) -> Option<usize> {
    if written.is_empty() {
        return None;
    }
    let mut read_stat: Option<Option<usize>> = None;
    for list in runs {
        let deferred = list.deferred();
        if let Some((why, stat)) = blocked_by_steps(written, by_copy, &deferred.copies) {
            if why == WHY_RUN {
                return Some(WHY_RUN);
            }
            if read_stat.is_none() {
                read_stat = Some(stat);
            }
        }
    }
    if let Some(stat) = read_stat {
        if count
            && let Some(slot) = stat
        {
            LATE_STATS[slot].fetch_add(1, Ordering::Relaxed);
        }
        return Some(WHY_READ);
    }
    None
}

     fn stale_under_flights(runs: &[&HostList]) -> bool {
    thread_local! {
        static STALE_SPANS: std::cell::RefCell<Vec<(std::sync::Arc<crate::shadow::Shadow>, usize, usize)>> =
            const { std::cell::RefCell::new(Vec::new()) };
    }
    STALE_SPANS.with(|cell| {
        let mut spans = cell.borrow_mut();
        spans.clear();
        for list in runs {
            for step in &list.deferred().copies {
                let refreshed = match step {
                    Step::Refresh(shadow, address, len, _) => Some((shadow, address, len)),
                    Step::Exact(shadow, address, len, _) => Some((shadow, address, len)),
                    _ => None,
                };
                if let Some((shadow, address, len)) = refreshed
                    && shadow.writes_pending()
                {
                    match spans.iter_mut().find(|s| std::sync::Arc::ptr_eq(&s.0, shadow)) {
                        Some(s) => (s.1, s.2) = (s.1.min(*address), s.2.max(*address + *len)),
                        None => spans.push((shadow.clone(), *address, *address + *len)),
                    }
                }
            }
        }
        if spans.is_empty() {
            return false;
        }
        let mut runs_left = 512;
        let stale = spans
            .iter()
            .any(|(shadow, from, to)| shadow.merge_under_writes(*from, *to - *from, &mut runs_left));
        spans.clear();
        stale
    })
}

   pub(crate) fn late_signal(fence: usize, value: u64) -> bool {
    if !late() {
        return false;
    }
    let mut line = line();
    if line.line.is_empty() && !line.settling {
        return false;
    }
    line.line.push(Late::Signal(fence, value));
    LATE_STATS[14].fetch_add(1, Ordering::Relaxed);
    drop(line);
    LINE_MOVED.notify_one();
    RELAY_MOVED.notify_one();
    true
}

           pub(crate) fn late_met(wait: &crate::list::ValueWait) -> Option<[u64; 2]> {
    let (address, bytes) = wait.place();
    {
        let line = line();
        if line.line.is_empty() && line.in_hand.is_empty() {
            return None;
        }
        let mut unsure = touches(&line.written, address, address + bytes);
        let mut flight = None;
        let writes = line.in_hand.iter().map(|(at, what, n)| (None, at, what, n)).chain(line.line.iter().filter_map(|item| match item {
            Late::Run(f) => {
                flight = Some((f.queue, f.fence));
                None
            }
            Late::Write(at, what, n, mark) => Some((flight.map(|(q, f)| (q, f, *mark)), at, what, n)),
            Late::Signal(..) => None,
        }));
        for (by, at, what, n) in writes {
            if *at >= address + bytes || address >= *at + *n {
                continue;
            }
            match what {
                crate::queue::Written::Value(v) if *at == address && *n >= bytes => {
                    if wait.holds_for(*v) {
                        LATE_STATS[13].fetch_add(1, Ordering::Relaxed);
                        let mut after = [0; 2];
                        if let Some((queue, fence, mark)) = by {
                            after[queue] = if mark == 0 { fence } else { mark.min(fence) };
                            crate::queues::met_at(mark != 0 && mark < fence);
                        }
                        return Some(after);
                    }
                }
                _ => unsure = true,
            }
        }
        if !unsure {
            return None;
        }
    }
    settle_now(WHY_VALUE);
    wait.met().then_some([0; 2])
}

  pub(crate) fn settle_now(why: usize) {
    if !late() {
        return;
    }
    let Some(host) = host() else {
        return;
    };
    let locking = crate::submitzones::within(crate::submitzones::Kind::Lock);
    let mut submitted = host.submitted.lock().unwrap_or_else(|e| e.into_inner());
    drop(locking);
    host.settle(&mut submitted, why);
}

 pub(crate) fn settle_for_fence() {
    settle_now(WHY_FENCE);
}

   static LAND_STATS: [std::sync::atomic::AtomicU64; 2] = [const { std::sync::atomic::AtomicU64::new(0) }; 2];

           fn lander() {
    frame_thread();
    loop {
        let landed = {
            let mut line = line();
            while line.landed.is_empty() {
                let _noted = crate::stall::doing(crate::stall::Doing::Idle, 0);
                line = LINE_LANDED.wait(line).unwrap_or_else(|e| e.into_inner());
            }
            std::mem::take(&mut line.landed)
        };
        let _zones = crate::submitzones::enter(crate::submitzones::Place::Land);
        if landed.len() == 1 {
            let Some((at, lists, order)) = landed.into_iter().next() else { unreachable!() };
            crate::list::recycle(lists, &order);
            LAND_STATS[1].fetch_max(at.elapsed().as_micros() as u64, Ordering::Relaxed);
        } else {
            let mut max_at = None::<std::time::Instant>;
            let mut batches = Vec::with_capacity(landed.len());
            for (at, lists, order) in landed {
                max_at = Some(match max_at {
                    Some(prev) if prev < at => prev,
                    _ => at,
                });
                batches.push((lists, order));
            }
            crate::list::recycle_many(batches);
            if let Some(at) = max_at {
                LAND_STATS[1].fetch_max(at.elapsed().as_micros() as u64, Ordering::Relaxed);
            }
        }
    }
}

   fn late_helper() {
    frame_thread();
    loop {
        {
            let mut line = line();
            while !line.poke {
                let _noted = crate::stall::doing(crate::stall::Doing::Idle, 0);
                line = LINE_MOVED.wait(line).unwrap_or_else(|e| e.into_inner());
            }
            line.poke = false;
        }
        let _zone = jaxe_tracy::zone!("queues looked at after a landing");
        crate::queue::release_held(false, crate::queue::Releaser::Helper);
    }
}

  fn late_threads() {
    static HELPER: std::sync::Once = std::sync::Once::new();
    HELPER.call_once(|| {
        if let Err(e) = std::thread::Builder::new().name("jaxe-late-wait".into()).spawn(late_helper) {
            tracing::warn!(error = %e, "submissions: no thread to look at what queues hold once flights land");
        }
        if let Err(e) = std::thread::Builder::new().name("jaxe-land".into()).spawn(lander) {
            fail(format_args!("no thread to reset the lists of landed submissions: {e}"));
        }
        tracing::debug!("submissions: sent to the card without a wait for each, landed by a thread of their own");
        if let Err(e) = std::thread::Builder::new().name("jaxe-relay".into()).spawn(relay_worker) {
            fail(format_args!("no thread to land submissions sent ahead: {e}"));
        }
    });
}

    fn relay_wait(why: usize, done: impl Fn(&Line) -> bool) {
    let mut line = line();
    if done(&line) {
        return;
    }
    LATE_STATS[1].fetch_add(1, Ordering::Relaxed);
    LATE_STATS[why].fetch_add(1, Ordering::Relaxed);
    if line.line.iter().any(|item| matches!(item, Late::Run(f) if f.queue == crate::queues::COMPUTE)) {
        crate::queues::settled();
    }
    let was_working = working(false);
    let zone = crate::submitzones::within(crate::submitzones::Kind::Landings);
    let waiting = std::time::Instant::now();
    let noted = crate::stall::doing(crate::stall::Doing::LineWait, why as u64);
    while !done(&line) {
        line = LINE_LANDED.wait(line).unwrap_or_else(|e| e.into_inner());
    }
    drop(noted);
    drop(line);
    drop(zone);
    stood(waiting);
    working(was_working);
    let us = waiting.elapsed().as_micros() as u64;
    LATE_STATS[12].fetch_add(us, Ordering::Relaxed);
    LATE_WAITED[why.min(10)].fetch_add(us, Ordering::Relaxed);
    SUBMISSION_US[1].fetch_add(us, Ordering::Relaxed);
}

   struct RelayFetch {
    list: Prelude,
    fence: ID3D12Fence,
    event: HANDLE,
         sent: u64,
         buffer: Option<(ID3D12Resource, usize, u64)>,
}

       fn relay_worker() {
    frame_thread();
    let Some(host) = host() else {
        return;
    };
    #[cfg(feature = "diagnostics")]
    crate::copystat::own_thread();
    crate::shadow::wide_behind();
    let Ok(event) = (unsafe { CreateEventW(None, false, false, None) }) else {
        fail(format_args!("no event for the thread that lands submissions sent ahead"));
    };
    let mut fetch: Option<RelayFetch> = None;
    loop {
        let next = {
            let mut line = line();
            loop {
                if line.line.is_empty() {
                    let _noted = crate::stall::doing(crate::stall::Doing::Idle, 0);
                    line = RELAY_MOVED.wait(line).unwrap_or_else(|e| e.into_inner());
                    continue;
                }
                let fences: Vec<Option<(usize, u64)>> = line
                    .line
                    .iter()
                    .map(|l| match l {
                        Late::Run(flight) => Some((flight.queue, flight.fence)),
                        _ => None,
                    })
                    .collect();
                let completed = host.fences.each_ref().map(|f| unsafe { f.GetCompletedValue() });
                let n = landable(&fences, completed);
                if n == 0 {
                    break Err(fences[0].unwrap_or((crate::queues::GRAPHICS, 0)));
                }
                line.settling = true;
                let items: Vec<Late> = line.line.drain(..n).collect();
                line.in_hand = items
                    .iter()
                    .filter_map(|l| match l {
                        Late::Write(at, what, bytes, _) => Some((*at, *what, *bytes)),
                        _ => None,
                    })
                    .collect();
                break Ok(items);
            }
        };
        match next {
            Ok(items) => host.relay_land(items, &mut fetch),
            Err((queue, target)) => {
                let waiting = std::time::Instant::now();
                let waited = unsafe {
                    host.fences[queue].SetEventOnCompletion(target, event).map(|()| {
                        wait_card(event, "the relay");
                    })
                };
                if waited.is_err() {
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
                RELAY_STATS[2].fetch_add(waiting.elapsed().as_micros() as u64, Ordering::Relaxed);
            }
        }
    }
}

     fn relay_hand_back(back: &[Declared]) {
    let _zone = jaxe_tracy::zone!("relay: hand back what shaders wrote");
    let mut work: Vec<(std::sync::Arc<crate::shadow::Shadow>, usize, usize)> = Vec::new();
    for (shadow, declared) in back {
        if shadow.carded() {
            continue;
        }
        let mut spans: Vec<(usize, usize)> = Vec::new();
        join_ranges(&mut spans, declared.iter().copied());
        for &(from, to) in &spans {
            shadow.relay_compared(from, to - from);
        }
        work.extend(spans.into_iter().map(|(from, to)| (shadow.clone(), from, to)));
    }
    if work.is_empty() {
        return;
    }
    #[cfg(feature = "diagnostics")]
    let scanning = std::time::Instant::now();
    let found = crate::shadow::find_all(&work);
    #[cfg(feature = "diagnostics")]
    crate::copystat::add(crate::copystat::C::BackScanUs, scanning.elapsed().as_micros() as u64);
    let (mut now, mut title) = (Vec::new(), Vec::new());
    for ((shadow, from, to), found) in work.iter().zip(found) {
        let mut written = 0;
        for (at, n) in found {
            written += shadow.relay_merge(at, n, &mut now, &mut title);
        }
        COPY_BACK[1].fetch_add(written as u64, Ordering::Relaxed);
        #[cfg(feature = "diagnostics")]
        crate::copystat::compared(*from, to - from, written);
        let _ = (from, to);
    }
}

  fn late_line(frames: f64) {
    if !late() {
        return;
    }
    let s: Vec<f64> = LATE_STATS.iter().map(|s| s.swap(0, Ordering::Relaxed) as f64 / frames).collect();
    tracing::debug!(
        "submissions sent ahead per frame: {:.1} in {:.1} settles, {:.1} ms waiting for the card in them; \
         settled for: a synchronous submission or present {:.1}, a wait for a memory value {:.1}, \
         title memory changed under shader writes {:.1}, title memory read {:.1} (by a buffer copy {:.1}, a fill of upload memory {:.1}, \
         another copy {:.1}), a step of ours {:.1}, lists in the air {:.1}, \
         a blocking fence wait {:.1}; \
         {:.1} waits for memory values met by a flight's bottom-of-pipe write, {:.1} fence signals set behind flights",
        s[0],
        s[1],
        s[12] / 1000.0,
        s[WHY_SYNC],
        s[WHY_VALUE],
        s[WHY_STALE],
        s[WHY_READ],
        s[15],
        s[16],
        s[17],
        s[WHY_RUN],
        s[WHY_MOST],
        s[WHY_FENCE],
        s[13],
        s[14],
    );
    {
        let most = LAND_STATS[0].swap(0, Ordering::Relaxed);
        let longest = LAND_STATS[1].swap(0, Ordering::Relaxed) as f64 / 1000.0;
        let r = crate::queue::release_waited().map(|us| us as f64 / 1000.0 / frames);
        tracing::debug!(
            "landed lists: at most {most} waiting at once for their reset, {longest:.2} ms the longest from a landing to its reset; \
             waiting to look at what queues hold, per frame: the title's queue calls {:.2} ms, its presents {:.2}, \
             fence signals {:.2}, the thread that looks after a landing {:.2}, the memory value watcher {:.2}",
            r[0],
            r[1],
            r[2],
            r[3],
            r[4],
        );
    }
    {
        let w: Vec<f64> = LATE_WAITED.iter().map(|w| w.swap(0, Ordering::Relaxed) as f64 / 1000.0 / frames).collect();
        tracing::debug!(
            "of the waiting for the card in settles, per frame, by what settled: a synchronous submission or present {:.1} ms, \
             a wait for a memory value {:.1}, title memory changed under shader writes {:.1}, \
             title memory read {:.1}, a step of ours {:.1}, lists in the air {:.1}, a blocking fence wait {:.1}",
            w[WHY_SYNC],
            w[WHY_VALUE],
            w[WHY_STALE],
            w[WHY_READ],
            w[WHY_RUN],
            w[WHY_MOST],
            w[WHY_FENCE],
        );
    }
    #[cfg(feature = "diagnostics")]
    {
        let r: Vec<u64> = READ_SETTLES.iter().map(|r| r.swap(0, Ordering::Relaxed)).collect();
        let n = r[0].max(1) as f64;
        tracing::debug!(
            "settles for title memory read per frame (with the relay): {:.1}, each {:.1} ms; flights in the air when \
             one began {:.1}, still in the air when it ended {:.1} (the card kept busy behind it), {:.1} of them \
             left nothing in the air (the card idle until the next submission is prepared); {:.1} ms of the \
             relay's waits for fetches of card copies' pieces ended inside them (a fetch runs behind every flight \
             sent before it, so pieces come down inside their own flight where they can); \
             of the settling submissions' steps, {:.0} of {:.0} came before the first one the flights block (those \
             could be done while waiting); settles for the sweep (at least {} ms apart): {:.2} a frame, {:.1} \
             ms a frame",
            r[0] as f64 / frames,
            r[3] as f64 / 1e3 / n,
            r[1] as f64 / n,
            r[2] as f64 / n,
            r[5] as f64 / frames,
            r[4] as f64 / 1e3 / frames,
            r[8] as f64 / n,
            r[9] as f64 / n,
            sweep_settle_ms(),
            r[6] as f64 / frames,
            r[7] as f64 / 1e3 / frames,
        );
        let l: Vec<u64> = FILL_LATE.iter().map(|r| r.swap(0, Ordering::Relaxed)).collect();
        tracing::debug!(
            "  fills of upload memory that met flights' writes when their submission began, per frame \
             (on: {}): {:.1}; done on the card in their list's prelude {:.1} ({:.3} MB, in {:.1} \
             lists' preludes, each a barrier that waits for the work before it, the copies and a barrier for the \
             scratch); the others on the CPU after the flights they meet: before their list's steps {:.1} waits \
             ({:.1} ms), the rest found those flights landed by then",
            u8::from(fill_late()),
            l[3] as f64 / frames,
            l[0] as f64 / frames,
            l[4] as f64 / 1e6 / frames,
            l[5] as f64 / frames,
            l[1] as f64 / frames,
            l[2] as f64 / 1e3 / frames,
        );
        tracing::debug!(
            "  tables' constant views in the fed graphics heap, read in the heap view with no copy: {:.1} a frame",
            CONSTANTS_IN_PLACE.swap(0, Ordering::Relaxed) as f64 / frames,
        );
        let c: Vec<f64> = CARD_CONSTANTS.iter().map(|c| c.swap(0, Ordering::Relaxed) as f64 / frames).collect();
        tracing::debug!(
            "  constant views of bytes in a buffer on the card, a frame: tables' views of what flights write {:.1} \
             bound where they are, {:.1} copied on the card for not lying on 256 bytes, {:.1} for the view's room; \
             of memory the GPU owns {:.1} bound where they are, {:.1} copied for not lying on 256 bytes, {:.1} for \
             the view's room; root views of memory the GPU owns not on 256 bytes, copied {:.1}; of the tables' \
             views not on 256 bytes of their host buffer, {:.1} at a title address on 256 bytes, {:.1} inside a \
             piece: {:.1} filled on the CPU from its system copy (no copy), and copied on the card {:.1} of a \
             piece a program was declared to write, {:.1} with no scratch memory (a copy on the card is three \
             legacy barrier calls and ends an open render pass)",
            c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7], c[8], c[9], c[10], c[11],
        );
        let w: Vec<f64> = WIDE_REFRESH.iter().map(|r| r.swap(0, Ordering::Relaxed) as f64).collect();
        let lw: Vec<f64> = crate::watch::LOCK_WAITS.iter().map(|r| r.swap(0, Ordering::Relaxed) as f64).collect();
        tracing::debug!(
            "the refreshes spread over threads per frame: {:.1} flushes, {:.1} ms of wall time, \
             {:.0} jobs (a copy each) of {:.1} ms in all (so {:.1} threads at once on average), the longest job of each \
             flush {:.1} ms summed, the submitting thread in jobs itself {:.1} ms (it stood {:.1} ms waiting for the \
             others); waits for the guards' lock {:.1} ms ({:.0} of 0.1 ms or more), for the write-watch journal's {:.1} \
             ms ({:.0}), all threads",
            w[0] / frames,
            w[1] / 1e3 / frames,
            w[2] / frames,
            w[3] / 1e3 / frames,
            w[3] / w[1].max(1.0),
            w[4] / 1e3 / frames,
            w[5] / 1e3 / frames,
            (w[1] - w[5]).max(0.0) / 1e3 / frames,
            lw[0] / 1e3 / frames,
            lw[2] / frames,
            lw[1] / 1e3 / frames,
            lw[3] / frames,
        );
        let p = crate::shadow::wide_stats().map(|v| v as f64);
        let notes = crate::stall::notes();
        tracing::debug!(
            "  the threads kept for work spread over threads, per frame: calls from the submitting side {:.1}, {:.1} ms \
             of wall time, {:.1} ms of it waiting for the kept threads after its own jobs; calls from the thread that \
             lands flights {:.1}, {:.1} ms, {:.1} ms waiting; jobs of another call run by a caller {:.1}; the stall \
             diagnostic's notes {:.0} and lock takers noted {:.0}",
            p[0] / frames,
            p[1] / 1e3 / frames,
            p[2] / 1e3 / frames,
            p[3] / frames,
            p[4] / 1e3 / frames,
            p[5] / 1e3 / frames,
            p[6] / frames,
            notes[0] as f64 / frames,
            notes[1] as f64 / frames,
        );
        let g = crate::shadow::gaps_stats().map(|v| v as f64);
        tracing::debug!(
            "  refreshes around ranges shaders of flights in the air may be writing, per frame: {:.0}, in {:.0} gaps",
            g[0] / frames,
            g[1] / frames,
        );
        let d = crate::shadow::snap_stats().map(|v| v as f64);
        tracing::debug!(
            "  shader-written ranges declared per frame: {:.0} declarations (their time: the phase \
             \"submission: shader-written ranges declared\"; {:.1} ms waiting for the copy's declared ranges' lock, {:.1} for the flights' counts', {:.1} for the snapshot's), each finding {:.1} \
             declared ranges and {:.1} flights' counted ranges in its copy on average; {:.0} found the snapshot's memory \
             without its lock, {:.1} snapshot buffers made ({:.1} ms); {:.1} MB noted for snapshots, taken in {:.1} \
             takings of {:.1} ms",
            d[0] / frames,
            d[2] / 1e3 / frames,
            d[3] / 1e3 / frames,
            d[4] / 1e3 / frames,
            d[1] / d[0].max(1.0),
            d[11] / d[0].max(1.0),
            d[12] / frames,
            d[6] / frames,
            d[7] / 1e3 / frames,
            d[10] / 1e6 / frames,
            d[8] / frames,
            d[9] / 1e3 / frames,
        );
        let k: Vec<[f64; 2]> = crate::safecopy::NOT_IN_PLACE
            .iter()
            .map(|r| [r[0].swap(0, Ordering::Relaxed) as f64 / frames, r[1].swap(0, Ordering::Relaxed) as f64 / 1e6 / frames])
            .collect();
        tracing::debug!(
            "reads of title memory through the kernel per frame, by why not in place: into title memory {:.0} \
             ({:.1} MB), the runtime changing the mapping {:.0} ({:.1} MB), the guards' lock held {:.0} ({:.1} MB), view \
             memory not read-only by us now (open for writing, absent, an alias) {:.0} ({:.1} MB), memory the guards \
             do not keep (write-watched heaps, windows) {:.0} ({:.1} MB)",
            k[0][0], k[0][1], k[2][0], k[2][1], k[3][0], k[3][1], k[4][0], k[4][1], k[5][0], k[5][1],
        );
        let c: Vec<u64> = CARD_ORDER.iter().map(|r| r.swap(0, Ordering::Relaxed)).collect();
        tracing::debug!(
            "  done on the card in queue order instead of settling, per frame: title buffer copies whose bytes \
             flights write (on: {}) {:.1} ({:.3} MB; with {:.1} card copies of their bytes into other \
             copies over the destination that the submission refreshes after the copy), {:.1} left to the settle; \
             refreshes over bytes another copy's shaders write (on: {}) {:.1} followed by card \
             copies ({:.3} MB; {:.1} of them of copies not in the card's memory: windows), {:.1} left to the settle \
             (the first ones of each kind are said once, with why); {:.1} steps taken off the plan after the asking \
             (the title wrote their source under the flights' writes: copies, refreshes and fills), \
             and the waits that made {:.1} ms",
            u8::from(copy_late()),
            c[0] as f64 / frames,
            c[1] as f64 / 1e6 / frames,
            c[8] as f64 / frames,
            c[2] as f64 / frames,
            u8::from(refresh_late()),
            c[3] as f64 / frames,
            c[4] as f64 / 1e6 / frames,
            c[9] as f64 / frames,
            c[5] as f64 / frames,
            c[6] as f64 / frames,
            c[7] as f64 / 1e3 / frames,
        );
        let r: Vec<f64> = RECHECK.iter().map(|r| r.swap(0, Ordering::Relaxed) as f64 / frames).collect();
        tracing::debug!(
            "  steps taken off the plan after the asking, per frame, by why their source counted as written under \
             the flights' writes (not write-watched / the asking did not cover it / a 64 KiB page of it written \
             since the copy took it): title buffer copies {:.1} / {:.1} / {:.1}, refreshes (by piece) {:.1} / {:.1} / \
             {:.1}, fills {:.1} / {:.1} / {:.1}",
            r[0], r[1], r[2], r[3], r[4], r[5], r[6], r[7], r[8],
        );
        let f: Vec<u64> = READ_FIRST.iter().map(|r| r.swap(0, Ordering::Relaxed)).collect();
        tracing::debug!(
            "  the first blocked step of those settles, per frame: a fill of upload memory only one host copy's \
             shaders may write {:.1} (a copy on the card behind the flights could take it without the settle), \
             another fill {:.1}, a title buffer copy {:.1}, a read of ours {:.1}, a refresh of a copy over bytes \
             another copy's shaders write {:.1}, a step that may write title memory {:.1}; it read {:.3} MB on \
             average, and met {:.1} MB of declared shader writes",
            f[0] as f64 / frames,
            f[1] as f64 / frames,
            f[2] as f64 / frames,
            f[3] as f64 / frames,
            f[4] as f64 / frames,
            f[5] as f64 / frames,
            f[6] as f64 / 1e6 / n,
            f[7] as f64 / 1e6 / n,
        );
    }
    {
        let r: Vec<f64> = RELAY_STATS.iter().map(|r| r.swap(0, Ordering::Relaxed) as f64 / frames).collect();
        tracing::debug!(
            "the relay per frame: {:.1} flights landed in {:.1} landings by the thread that copies back, \
             beside the submitting thread; that thread waited {:.1} ms for the card with nothing to land and {:.1} ms for \
             fetches of card copies' pieces, and was {:.1} ms landing in all (the frame line's \"copying back\" is its time; \
             \"settles\" above are waits of other threads for it)",
            r[1],
            r[0],
            r[2] / 1000.0,
            r[3] / 1000.0,
            r[4] / 1000.0,
        );
        if inflight_fetch() {
            let i: Vec<f64> = INFLIGHT_STATS.iter().map(|i| i.swap(0, Ordering::Relaxed) as f64 / frames).collect();
            tracing::debug!(
                "card copies' pieces fetched inside their flights per frame: {:.1} pieces \
                 ({:.2} MB) merged with no fetch of their own; {:.1} landings fetched after their flight (the wait above), {:.1} of \
                 them because a flight's pieces overflowed the slots",
                i[0],
                i[1] / (1 << 20) as f64,
                i[3],
                i[2],
            );
        }
    }
    {
        let [pages, runs, bytes] = crate::shadow::merged_stats().map(|n| n as f64 / frames);
        tracing::debug!(
            "title bytes put in under flights' shader writes per frame: {pages:.0} pages looked at, \
             {runs:.0} changed runs, {:.2} MB",
            bytes / (1 << 20) as f64
        );
    }
}

  fn declared_writes(runs: &[&HostList]) -> Vec<Declared> {
    let mut back: Vec<Declared> = Vec::new();
    let mut add = |shadow: &std::sync::Arc<crate::shadow::Shadow>, address: usize, len: usize| {
        let range = (address, address + len);
        match back.iter_mut().find(|(s, _)| std::sync::Arc::ptr_eq(s, shadow)) {
            Some((_, ranges)) => {
                if !ranges.contains(&range) {
                    ranges.push(range);
                }
            }
            None => back.push((shadow.clone(), vec![range])),
        }
    };
    for list in runs {
        for step in &list.deferred().copies {
            if let Step::GpuWrite(shadow, address, len) = step {
                add(shadow, *address, *len);
            }
        }
        for (shadow, address, len) in list.card_declared.lock().unwrap_or_else(|e| e.into_inner()).iter() {
            add(shadow, *address, *len);
        }
    }
    back
}

       fn read_backs(list: &HostList) {
    #[cfg(feature = "diagnostics")]
    list.deferred().heap_constants.compare();
    let texture_backs = std::mem::take(&mut list.deferred().texture_backs);
    if !texture_backs.is_empty() {
        crate::copyback::ran(texture_backs);
    }
    let readback_backs = std::mem::take(&mut list.deferred().readback_backs);
    if !readback_backs.is_empty() {
        crate::copyback::readbacks::land(readback_backs);
    }
    for (buffer, at, [row, rows, pitch]) in &list.deferred().backs {
        let mut data = std::ptr::null_mut();
        unsafe {
            if buffer.Map(0, None, Some(&mut data)).is_ok() && !data.is_null() {
                let from = data.cast::<u8>().cast_const();
                for line in 0..*rows {
                    std::ptr::copy_nonoverlapping(from.add(line * row.next_multiple_of(256)), (*at as *mut u8).add(line * pitch), *row);
                }
                buffer.Unmap(0, None);
            }
        }
    }
}

  fn hand_back(back: &[Declared]) {
    let _zone = jaxe_tracy::zone!("hand back what shaders wrote");
    let mut work: Vec<(std::sync::Arc<crate::shadow::Shadow>, usize, usize)> = Vec::new();
    for (shadow, declared) in back {
        if shadow.carded() {
            continue;
        }
        let mut sorted = declared.clone();
        sorted.sort_unstable();
        let mut spans: Vec<(usize, usize)> = Vec::new();
        for (from, to) in sorted {
            match spans.last_mut() {
                Some(last) if from <= last.1 => last.1 = last.1.max(to),
                _ => spans.push((from, to)),
            }
        }
        work.extend(spans.into_iter().map(|(from, to)| (shadow.clone(), from, to)));
    }
    #[cfg(feature = "diagnostics")]
    let scanning = std::time::Instant::now();
    let found = crate::shadow::find_all(&work);
    #[cfg(feature = "diagnostics")]
    crate::copystat::add(crate::copystat::C::BackScanUs, scanning.elapsed().as_micros() as u64);
    for ((shadow, from, to), found) in work.iter().zip(found) {
        let written = shadow.copy_back_with(*from, to - from, found);
        COPY_BACK[1].fetch_add(written as u64, Ordering::Relaxed);
        #[cfg(feature = "diagnostics")]
        crate::copystat::compared(*from, to - from, written);
    }
    for (shadow, declared) in back {
        shadow.copy_back_done(declared);
    }
}

impl Host {
              pub(crate) fn mesh_shaders(&self) -> bool {
        static MESH: OnceLock<bool> = OnceLock::new();
        *MESH.get_or_init(|| {
            let mut options = D3D12_FEATURE_DATA_D3D12_OPTIONS7::default();
            let mut model = D3D12_FEATURE_DATA_SHADER_MODEL {
                HighestShaderModel: D3D_SHADER_MODEL_6_6,
            };
            let ok = unsafe {
                self.device
                    .CheckFeatureSupport(
                        D3D12_FEATURE_D3D12_OPTIONS7,
                        (&raw mut options).cast(),
                        size_of_val(&options) as u32,
                    )
                    .is_ok()
                    && self
                        .device
                        .CheckFeatureSupport(
                            D3D12_FEATURE_SHADER_MODEL,
                            (&raw mut model).cast(),
                            size_of_val(&model) as u32,
                        )
                        .is_ok()
            };
            let mesh = ok
                && options.MeshShaderTier != D3D12_MESH_SHADER_TIER_NOT_SUPPORTED
                && model.HighestShaderModel.0 >= D3D_SHADER_MODEL_6_6.0;
            tracing::info!(supported = mesh, "host device: mesh shaders");
            mesh
        })
    }

                             pub(crate) fn format_casting(&self) -> (Option<&'static ID3D12Device10>, bool, bool) {
        static CASTING: OnceLock<(Option<ID3D12Device10>, bool, bool)> = OnceLock::new();
        let (device, relaxed, device10) = CASTING.get_or_init(|| {
            let mut options = D3D12_FEATURE_DATA_D3D12_OPTIONS12::default();
            let ok = unsafe {
                self.device
                    .CheckFeatureSupport(
                        D3D12_FEATURE_D3D12_OPTIONS12,
                        (&raw mut options).cast(),
                        size_of_val(&options) as u32,
                    )
                    .is_ok()
            };
            let relaxed = ok && options.RelaxedFormatCastingSupported.as_bool();
            let device = self.device.cast::<ID3D12Device10>().ok();
            let device10 = device.is_some();
            (device.filter(|_| relaxed), relaxed, device10)
        });
        (device.as_ref(), *relaxed, *device10)
    }

              pub(crate) fn device10(&self) -> Option<&'static ID3D12Device10> {
        static DEVICE: OnceLock<Option<ID3D12Device10>> = OnceLock::new();
        DEVICE.get_or_init(|| self.device.cast().ok()).as_ref()
    }

         pub(crate) fn depth_bounds(&self) -> bool {
        static BOUNDS: OnceLock<bool> = OnceLock::new();
        *BOUNDS.get_or_init(|| {
            let mut options = D3D12_FEATURE_DATA_D3D12_OPTIONS2::default();
            let ok = unsafe {
                self.device
                    .CheckFeatureSupport(
                        D3D12_FEATURE_D3D12_OPTIONS2,
                        (&raw mut options).cast(),
                        size_of_val(&options) as u32,
                    )
                    .is_ok()
            };
            let supported = ok && options.DepthBoundsTestSupported.as_bool();
            tracing::info!(supported, "host device: depth bounds test");
            supported
        })
    }

         #[track_caller]
    pub(crate) fn new_list(&self) -> windows::core::Result<HostList> {
        self.counted_list(true, crate::allocators::DIRECT)
    }

         #[track_caller]
    pub(crate) fn new_list_for(&self, kind: usize) -> windows::core::Result<HostList> {
        self.counted_list(true, kind)
    }

         #[track_caller]
    pub(crate) fn new_closed_list_for(&self, kind: usize) -> windows::core::Result<HostList> {
        self.counted_list(false, kind)
    }

              #[allow(dead_code)]
    #[track_caller]
    pub(crate) fn new_closed_list(&self) -> windows::core::Result<HostList> {
        self.counted_list(false, crate::allocators::DIRECT)
    }

    #[track_caller]
    fn counted_list(&self, open: bool, kind: usize) -> windows::core::Result<HostList> {
        crate::made::at("host list", 0);
        #[cfg(feature = "diagnostics")]
        let started = std::time::Instant::now();
        #[cfg(feature = "diagnostics")]
        let before = private_bytes();
        let list = self.make_list(open, kind);
        LISTS[0].fetch_add(1, Ordering::Relaxed);
        #[cfg(feature = "diagnostics")]
        LISTS[2].fetch_add(private_bytes().wrapping_sub(before), Ordering::Relaxed);
        #[cfg(feature = "diagnostics")]
        {
            use crate::copystat::{C, add};
            add(C::HostLists, 1);
            add(C::HostListNs, started.elapsed().as_nanos() as u64);
        }
        list
    }

                   #[track_caller]
    fn own_pair(&self) -> Option<Prelude> {
        crate::made::at("allocator and list", 0);
        let made: windows::core::Result<Prelude> = unsafe {
            (|| {
                let allocator: ID3D12CommandAllocator =
                    self.device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT)?;
                let list: ID3D12GraphicsCommandList =
                    self.device
                        .CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, None)?;
                list.Close()?;
                Ok((allocator, list))
            })()
        };
        match made {
            Ok(pair) => Some(pair),
            Err(e) => {
                tracing::warn!(error = %e, "copies in the card's memory: no allocator and list");
                None
            }
        }
    }

                   #[track_caller]
    fn closed_list(&self, kind: usize) -> Option<ID3D12GraphicsCommandList> {
        crate::made::at(if kind == crate::allocators::COPY { "copy list" } else { "list" }, 0);
        match crate::allocators::closed_list(kind, &self.device) {
            Ok(list) => Some(list),
            Err(e) => {
                tracing::warn!(error = %e, "host lists: no list of our own");
                None
            }
        }
    }

              #[track_caller]
    fn prelude_list(&self, kind: usize) -> Option<ID3D12GraphicsCommandList> {
        LISTS[1].fetch_add(1, Ordering::Relaxed);
        self.closed_list(kind)
    }

              fn make_list(&self, open: bool, kind: usize) -> windows::core::Result<HostList> {
        let _zone = jaxe_tracy::zone!("host list made");
        let (lease, list) = if open {
            let (lease, list) = crate::allocators::create(kind, &self.device)?;
            (Some(lease), list)
        } else {
            (None, crate::allocators::closed_list(kind, &self.device)?)
        };
        {
            let prelude = OnceLock::new();
            #[cfg(feature = "diagnostics")]
            crate::passes::watch(&list);
            let list7 = list.cast::<ID3D12GraphicsCommandList7>()?;
            let list9 = self.dynamic_depth_bias.then(|| list.cast::<ID3D12GraphicsCommandList9>().ok()).flatten();
            Ok(HostList {
                list,
                kind,
                list7,
                list9,
                deferred: Mutex::default(),
                held_lately: Default::default(),
                scratch: Mutex::default(),
                named: Mutex::default(),
                entries: Mutex::default(),
                away: Mutex::default(),
                twins: Mutex::default(),
                pass_state: std::sync::atomic::AtomicBool::new(false),
                uses_changed: std::sync::atomic::AtomicU64::new(0),
                texture_writes: std::sync::atomic::AtomicU64::new(0),
                prelude,
                behind: OnceLock::new(),
                leases: Mutex::new([lease, None, None]),
                pipelines: Mutex::default(),
                budget: OnceLock::new(),
                card_budget: OnceLock::new(),
                indirect_args: Mutex::default(),
                card_constants: Mutex::default(),
                card_reads: Mutex::default(),
                repeat: std::sync::atomic::AtomicU8::new(0),
                hudless: std::sync::atomic::AtomicU64::new(0),
                card_fills: Mutex::default(),
                card_declared: Mutex::default(),
                card_closed: Mutex::default(),
                id: std::sync::atomic::AtomicU64::new(fresh_id()),
                refresh_epoch: std::sync::atomic::AtomicU64::new(0),
                _alive: Counted::new(),
                queries: crate::query::OnList::default(),
                zones: crate::cardzones::OnList::default(),
                notes: Mutex::default(),
                dirty: std::sync::atomic::AtomicU16::new(0),
                #[cfg(feature = "diagnostics")]
                stamps: OnceLock::new(),
                #[cfg(feature = "diagnostics")]
                barrier_marks: Mutex::default(),
            })
        }
    }

              fn card_clock_held_enabled() -> bool {
        static ON: OnceLock<bool> = OnceLock::new();
        *ON.get_or_init(|| {
            tracing::enabled!(tracing::Level::DEBUG)
                || std::env::var_os("JAXE_CARD_CLOCK").is_some_and(|v| v == "1")
        })
    }

              fn card_clock(&self) -> Option<&'static CardClock> {
        if !crate::overlay::shown() && !Self::card_clock_held_enabled() {
            return None;
        }
        static CLOCK: OnceLock<Option<CardClock>> = OnceLock::new();
        static WATCH: std::sync::Once = std::sync::Once::new();
        let clock = CLOCK
            .get_or_init(|| {
                let fence = || unsafe { self.device.CreateFence::<ID3D12Fence>(0, D3D12_FENCE_FLAG_NONE) }.ok();
                let now = std::time::Instant::now();
                Some(CardClock {
                    fences: [fence()?, fence()?],
                    host: self.fences.clone(),
                    state: Mutex::new(ClockState {
                        sent: [0; 2],
                        idle: [Some(now); 2],
                        none: None,
                        waits: Default::default(),
                        held: [None; 2],
                        both: None,
                    }),
                    sent: [std::sync::Condvar::new(), std::sync::Condvar::new()],
                    waits: [std::sync::Condvar::new(), std::sync::Condvar::new()],
                })
            })
            .as_ref()?;
        WATCH.call_once(|| {
            for queue in [crate::queues::GRAPHICS, crate::queues::COMPUTE] {
                let name = format!("jaxe-card-clock-{}", crate::queues::name(queue));
                if let Err(e) = std::thread::Builder::new().name(name).spawn(move || card_clock_watch(clock, queue)) {
                    tracing::warn!(error = %e, "card's clock: no thread; its idle times stay 0");
                }
                if Self::card_clock_held_enabled() {
                    let name = format!("jaxe-card-clock-{}-held", crate::queues::name(queue));
                    if let Err(e) = std::thread::Builder::new().name(name).spawn(move || card_clock_held(clock, queue)) {
                        tracing::warn!(error = %e, "card's clock: no thread; its held times stay 0");
                    }
                }
            }
        });
        Some(clock)
    }

                        fn small_list(&self) -> Option<Small> {
        self.small_list_of(crate::allocators::DIRECT)
    }

         fn small_list_of(&self, kind: usize) -> Option<Small> {
        let finished = FINISHED.load(Ordering::Acquire);
        let kept = {
            let mut pool = small_pool(kind).lock().unwrap_or_else(|e| e.into_inner());
            for (_, lease, ..) in pool.iter_mut().filter(|(n, ..)| *n <= finished) {
                *lease = None;
            }
            pool.iter().position(|(n, ..)| *n <= finished).map(|i| pool.swap_remove(i).2)
        };
        let list = match kept {
            Some(list) => list,
            None => self.closed_list(kind)?,
        };
        match crate::submitzones::host(|| crate::allocators::open(kind, &list)) {
            Ok(lease) => Some((lease, list)),
            Err(e) => {
                tracing::warn!(error = %e, "submissions: a list sent ahead of one did not open");
                None
            }
        }
    }

                                  fn sync_list(&self, number: u64, kind: usize) -> Option<ID3D12CommandList> {
        let (lease, list) = self.small_list_of(kind)?;
        crate::cardzones::layer(&list, false, "layer: title's waits for earlier work, recorded again");
        let recorded = crate::barriers::sync_on(&list).is_ok();
        if recorded {
            crate::cardzones::layer_close(&list);
        }
        let closed = unsafe { list.Close() }.is_ok();
        let out = if recorded && closed { list.cast().ok() } else { None };
        keep_small_of(kind, number, (lease, list), Vec::new());
        out
    }

                                                                                                                                      fn small_send(&self, number: u64) {
        let _zone = jaxe_tracy::zone!("small_send");
        let owned = if crate::shadow::owned_sends_waiting() { crate::shadow::owned_sends(number) } else { Vec::new() };
        if owned.is_empty() {
            return;
        }
        let (owned, up): (Vec<_>, Vec<_>) = owned.into_iter().partition(|send| send.copy.readback().is_some());
        if !up.is_empty() {
            let copies: Vec<CopyUp> = up
                .iter()
                .map(|send| CopyUp {
                    class: if send.copy.uploaded() { CopyClass::Object } else { CopyClass::Taken },
                    to: send.copy.buffer.clone(),
                    from: send.upload.clone(),
                    offset: send.offset,
                    at: 0,
                    len: send.len,
                })
                .collect();
            self.copy_send(number, &copies);
            for send in up {
                if send.own_buffer() {
                    retire(send.upload);
                }
                retire(send.copy);
            }
        }
        if owned.is_empty() {
            return;
        }
        self.graphics_send(crate::queues::SEND_READBACK, |t| owned.iter().any(|send| t.names(std::sync::Arc::as_ptr(&send.copy) as usize)));
        let Some((lease, list)) = self.small_list() else {
            fail(format_args!("no host list to send readback objects' bytes up"));
        };
        crate::cardzones::layer(&list, true, "layer: readback objects' bytes up");
        let sent = unsafe {
            (|| -> windows::core::Result<()> {
                list.ResourceBarrier(&[D3D12_RESOURCE_BARRIER { Type: D3D12_RESOURCE_BARRIER_TYPE_UAV, ..Default::default() }]);
                for send in &owned {
                    list.CopyBufferRegion(&send.copy.buffer, 0, &send.upload, send.offset, send.len);
                }
                crate::cardzones::layer_close(&list);
                crate::submitzones::host(|| -> windows::core::Result<()> {
                    list.Close()?;
                    self.queues[crate::queues::GRAPHICS].ExecuteCommandLists(&[Some(list.cast()?)]);
                    Ok(())
                })?;
                Ok(())
            })()
        };
        if let Err(e) = sent {
            fail(format_args!("readback objects' bytes could not be sent up ({e})"));
        }
        self.card_sent(crate::queues::GRAPHICS);
        let mut held: Vec<std::sync::Arc<crate::shadow::Shadow>> = Vec::new();
        for send in owned {
            if send.own_buffer() {
                retire(send.upload);
            }
            held.push(send.copy);
        }
        keep_small(number, (lease, list), held);
    }

                   fn copy_list(&self) -> Option<Small> {
        let kept_ready = { READY_COPY_LISTS.lock().unwrap_or_else(|e| e.into_inner()).pop() };
        let kept = match kept_ready {
            Some(list) => Some(list),
            None => {
                let finished = FINISHED.load(Ordering::Acquire);
                let mut leases = [const { None }; 8];
                let mut n_leases = 0usize;
                let mut extra = Vec::new();
                let got = {
                    let mut pool = COPY_LISTS.lock().unwrap_or_else(|e| e.into_inner());
                    let mut first = None;
                    while pool.front().is_some_and(|(n, ..)| *n <= finished) {
                        if let Some((_, lease, list)) = pool.pop_front() {
                            if n_leases < leases.len() {
                                leases[n_leases] = lease;
                                n_leases += 1;
                            } else {
                                drop(lease);
                            }
                            if first.is_none() {
                                first = Some(list);
                            } else {
                                extra.push(list);
                            }
                        }
                        if n_leases == leases.len() && first.is_some() {
                            break;
                        }
                    }
                    first
                };
                drop(leases);
                if !extra.is_empty() {
                    READY_COPY_LISTS.lock().unwrap_or_else(|e| e.into_inner()).extend(extra);
                }
                got
            }
        };
        let list = match kept {
            Some(list) => list,
            None => self.closed_list(crate::allocators::COPY)?,
        };
        match crate::submitzones::host(|| crate::allocators::open(crate::allocators::COPY, &list)) {
            Ok(lease) => Some((lease, list)),
            Err(e) => {
                tracing::warn!(error = %e, "copy queue: no list");
                None
            }
        }
    }

              fn take_copy_lists(&self, want: usize, out: &mut Vec<ID3D12GraphicsCommandList>) {
        thread_local! {
            static FINISHED_LEASES: std::cell::RefCell<Vec<crate::allocators::Lease>> =
                const { std::cell::RefCell::new(Vec::new()) };
            static EXTRA_READY: std::cell::RefCell<Vec<ID3D12GraphicsCommandList>> =
                const { std::cell::RefCell::new(Vec::new()) };
        }
        {
            let mut ready = READY_COPY_LISTS.lock().unwrap_or_else(|e| e.into_inner());
            let take = want.min(ready.len());
            if take > 0 {
                let start = ready.len() - take;
                out.extend(ready.drain(start..));
            }
        }
        let finished = FINISHED.load(Ordering::Acquire);
        FINISHED_LEASES.with_borrow_mut(|leases| {
            EXTRA_READY.with_borrow_mut(|extra| {
                leases.clear();
                extra.clear();
                {
                    let mut pool = COPY_LISTS.lock().unwrap_or_else(|e| e.into_inner());
                    while pool.front().is_some_and(|(n, ..)| *n <= finished) {
                        if let Some((_, lease, list)) = pool.pop_front() {
                            if let Some(l) = lease {
                                leases.push(l);
                            }
                            if out.len() < want {
                                out.push(list);
                            } else {
                                extra.push(list);
                            }
                        }
                    }
                }
                if !extra.is_empty() {
                    READY_COPY_LISTS.lock().unwrap_or_else(|e| e.into_inner()).extend(extra.drain(..));
                }
                leases.clear();
            });
        });
    }

         fn copy_send_raw<'a, T: 'a>(
        &self,
        number: u64,
        count: usize,
        same_dest: bool,
        get: impl Fn(usize) -> (CopyClass, &'a T, &'a ID3D12Resource, u64, u64, u64),
        to_res: impl Fn(&'a T) -> &'a ID3D12Resource,
    ) {
        if count == 0 {
            return;
        }
        COPY_STATS[0].fetch_add(1, Ordering::Relaxed);
        if count == 1 {
            COPY_STATS[1].fetch_add(1, Ordering::Relaxed);
            let t_rec = std::time::Instant::now();
            let (class, to_ref, from, offset, at, len) = get(0);
            let to = to_res(to_ref);
            let Some((lease, list)) = self.copy_list() else {
                fail(format_args!("no list for the copy queue"));
            };
            let built = unsafe {
                (|| -> windows::core::Result<ID3D12CommandList> {
                    list.CopyBufferRegion(to, at, from, offset, len);
                    list.Close()?;
                    list.cast()
                })()
            };
            let cmd = match built {
                Ok(cmd) => cmd,
                Err(e) => fail(format_args!("copies could not be sent on the copy queue ({e})")),
            };
            let rec_us = t_rec.elapsed().as_micros() as u64;
            let t_exec = std::time::Instant::now();
            crate::submitzones::host(|| unsafe { self.copy_queue.ExecuteCommandLists(&[Some(cmd)]) });
            keep_copy(number, (lease, list));
            let exec_us = t_exec.elapsed().as_micros() as u64;
            COPY_STATS[3].fetch_add(1, Ordering::Relaxed);
            COPY_STATS[4].fetch_add(1, Ordering::Relaxed);
            COPY_STATS[6].fetch_add(rec_us, Ordering::Relaxed);
            COPY_STATS[7].fetch_add(exec_us, Ordering::Relaxed);
            COPY_STATS[8].fetch_add(len, Ordering::Relaxed);
            COPY_COUNTS[2 * class as usize].fetch_add(1, Ordering::Relaxed);
            COPY_COUNTS[2 * class as usize + 1].fetch_add(len, Ordering::Relaxed);
            COPY_COUNTS[COPY_LIST_COUNT].fetch_add(1, Ordering::Relaxed);
            COPIES_UNSIGNALLED.store(true, Ordering::Relaxed);
            return;
        }
        COPY_STATS[2].fetch_add(count as u64, Ordering::Relaxed);
        thread_local! {
            static PLACES_SCRATCH: std::cell::RefCell<Vec<(usize, u64, u64)>> =
                const { std::cell::RefCell::new(Vec::new()) };
            static RUNS_SCRATCH: std::cell::RefCell<CopyRunsScratch> =
                std::cell::RefCell::new(CopyRunsScratch {
                    coords_u64: Vec::new(),
                    coords_pair: Vec::new(),
                    ranges: Vec::new(),
                    dsu_next: Vec::new(),
                    seg_tree: Vec::new(),
                    kept: Vec::new(),
                    runs_data: Vec::new(),
                    run_bounds: Vec::new(),
                });
            static REUSE_LISTS: std::cell::RefCell<Vec<ID3D12GraphicsCommandList>> =
                const { std::cell::RefCell::new(Vec::new()) };
            static EXEC_SCRATCH: std::cell::RefCell<Vec<Option<ID3D12CommandList>>> =
                const { std::cell::RefCell::new(Vec::new()) };
            static CLOSED_SCRATCH: std::cell::RefCell<Vec<Small>> =
                const { std::cell::RefCell::new(Vec::new()) };
        }
        PLACES_SCRATCH.with_borrow_mut(|places| {
            RUNS_SCRATCH.with_borrow_mut(|rs| {
                let t_runs = std::time::Instant::now();
                places.clear();
                for i in 0..count {
                    let (_, to_ref, _, _, at, len) = get(i);
                    places.push((to_res(to_ref).as_raw() as usize, at, len));
                }
                copy_runs_into(places, same_dest, rs);
                let runs_us = t_runs.elapsed().as_micros() as u64;
                COPY_STATS[3].fetch_add(rs.runs_data.len() as u64, Ordering::Relaxed);
                COPY_STATS[5].fetch_add(runs_us, Ordering::Relaxed);
                REUSE_LISTS.with_borrow_mut(|reused| {
                    EXEC_SCRATCH.with_borrow_mut(|exec_lists| {
                        CLOSED_SCRATCH.with_borrow_mut(|closed_lists| {
                            let t_rec = std::time::Instant::now();
                            reused.clear();
                            exec_lists.clear();
                            closed_lists.clear();
                            let num_runs = rs.run_bounds.len();
                            self.take_copy_lists(num_runs, reused);
                            let mut class_counts = [(0u64, 0u64); COPY_CLASSES];
                            for r in 0..num_runs {
                                let (start, end) = rs.run_bounds[r];
                                let list = match reused.pop() {
                                    Some(l) => l,
                                    None => match self.closed_list(crate::allocators::COPY) {
                                        Some(l) => l,
                                        None => fail(format_args!("no list for the copy queue")),
                                    },
                                };
                                let lease = match crate::submitzones::host(|| crate::allocators::open(crate::allocators::COPY, &list)) {
                                    Ok(lease) => lease,
                                    Err(e) => fail(format_args!("copy queue: no allocator ({e})")),
                                };
                                let built = unsafe {
                                    (|| -> windows::core::Result<ID3D12CommandList> {
                                        let mut pend: Option<(&'a T, &'a ID3D12Resource, usize, usize, u64, u64, u64)> = None;
                                        for &idx in &rs.runs_data[start..end] {
                                            let (class, to_ref, from, offset, at, len) = get(idx);
                                            class_counts[class as usize].0 += 1;
                                            class_counts[class as usize].1 += len;
                                            let to_raw = to_res(to_ref).as_raw() as usize;
                                            let from_raw = from.as_raw() as usize;
                                            if let Some((pt_ref, pf_ref, p_to, p_from, p_off, p_at, p_len)) = pend {
                                                if p_to == to_raw && p_from == from_raw && p_at + p_len == at && p_off + p_len == offset {
                                                    pend = Some((pt_ref, pf_ref, p_to, p_from, p_off, p_at, p_len + len));
                                                    continue;
                                                }
                                                list.CopyBufferRegion(to_res(pt_ref), p_at, pf_ref, p_off, p_len);
                                            }
                                            pend = Some((to_ref, from, to_raw, from_raw, offset, at, len));
                                        }
                                        if let Some((pt_ref, pf_ref, _, _, p_off, p_at, p_len)) = pend {
                                            list.CopyBufferRegion(to_res(pt_ref), p_at, pf_ref, p_off, p_len);
                                        }
                                        list.Close()?;
                                        lease.closed();
                                        list.cast()
                                    })()
                                };
                                let cmd = match built {
                                    Ok(cmd) => cmd,
                                    Err(e) => fail(format_args!("copies could not be sent on the copy queue ({e})")),
                                };
                                exec_lists.push(Some(cmd));
                                closed_lists.push((lease, list));
                            }
                            let rec_us = t_rec.elapsed().as_micros() as u64;
                            let t_exec = std::time::Instant::now();
                            if !exec_lists.is_empty() {
                                crate::submitzones::host(|| unsafe { self.copy_queue.ExecuteCommandLists(exec_lists) });
                                exec_lists.clear();
                                {
                                    let mut pool = COPY_LISTS.lock().unwrap_or_else(|e| e.into_inner());
                                    for (lease, list) in closed_lists.drain(..) {
                                        pool.push_back((number, Some(lease), list));
                                    }
                                }
                                let mut total_bytes = 0u64;
                                for (k, &(cnt, bytes)) in class_counts.iter().enumerate() {
                                    if cnt != 0 {
                                        total_bytes += bytes;
                                        COPY_COUNTS[2 * k].fetch_add(cnt, Ordering::Relaxed);
                                        COPY_COUNTS[2 * k + 1].fetch_add(bytes, Ordering::Relaxed);
                                    }
                                }
                                COPY_STATS[4].fetch_add(num_runs as u64, Ordering::Relaxed);
                                COPY_STATS[6].fetch_add(rec_us, Ordering::Relaxed);
                                COPY_STATS[7].fetch_add(t_exec.elapsed().as_micros() as u64, Ordering::Relaxed);
                                COPY_STATS[8].fetch_add(total_bytes, Ordering::Relaxed);
                                COPY_COUNTS[COPY_LIST_COUNT].fetch_add(num_runs as u64, Ordering::Relaxed);
                                COPIES_UNSIGNALLED.store(true, Ordering::Relaxed);
                            }
                            reused.clear();
                        });
                    });
                });
            });
        });
    }

    pub(crate) fn copy_send_same(
        &self,
        number: u64,
        class: CopyClass,
        to: &ID3D12Resource,
        copies: &[(&ID3D12Resource, u64, u64, u64)],
    ) {
        let _zone = jaxe_tracy::zone!("copy_send_same");
        self.copy_send_raw(
            number,
            copies.len(),
            true,
            |i| {
                let (from, offset, at, len) = copies[i];
                (class, to, from, offset, at, len)
            },
            |t| t,
        );
    }

                                                                     pub(crate) fn copy_send(&self, number: u64, copies: &[CopyUp]) {
        let _zone = jaxe_tracy::zone!("copy_send");
        self.copy_send_raw(
            number,
            copies.len(),
            false,
            |i| {
                let c = &copies[i];
                (c.class, &c.to, &c.from, c.offset, c.at, c.len)
            },
            |t| t,
        );
    }

                                                 fn behind_copies(&self, queue: usize) {
        if COPIES_UNSIGNALLED.swap(false, Ordering::Relaxed) {
            let value = self.copy_sent.load(Ordering::Acquire) + 1;
            if let Err(e) = unsafe { self.copy_queue.Signal(&self.copy_fence, value) } {
                fail(format_args!("the copy queue's fence could not be signalled ({e})"));
            }
            self.copy_sent.store(value, Ordering::Release);
            COPY_COUNTS[COPY_SIGNAL_COUNT].fetch_add(1, Ordering::Relaxed);
        }
        let value = self.copy_sent.load(Ordering::Acquire);
        let mut waited = self.copy_waited.lock().unwrap_or_else(|e| e.into_inner());
        if value <= waited[queue] {
            return;
        }
        waited[queue] = value;
        COPY_WAITS[0].fetch_add(1, Ordering::Relaxed);
        if unsafe { self.copy_fence.GetCompletedValue() } >= value {
            return;
        }
        if let Err(e) = unsafe { self.queues[queue].Wait(&self.copy_fence, value) } {
            fail(format_args!("a host queue could not be told to wait for the copy queue ({e})"));
        }
        COPY_WAITS[1].fetch_add(1, Ordering::Relaxed);
        crate::cardzones::behind(queue, crate::cardzones::WAIT_COPY);
    }

                                                                fn pieces_send(&self, number: u64) {
        let _zone = jaxe_tracy::zone!("pieces_send");
        let copies = crate::pieces::take();
        if copies.is_empty() {
            return;
        }
        crate::sparse::send(self);
        self.copies_behind_tiles();
        self.copy_send(number, &copies);
        crate::pieces::sent(&copies);
        retire_vec(copies);
    }

                                                           fn texture_send(&self, number: u64) {
        use crate::mips::Op;
        use crate::texevents::Hosted;
        let _zone = jaxe_tracy::zone!("texture_send");
        struct Seen {
            hosted: std::sync::Arc<Hosted>,
            texture: ID3D12Resource,
            state: D3D12_RESOURCE_STATES,
            batch_gen: u32,
        }
        struct Scratch {
            ops: Vec<Op>,
            seen: Vec<Seen>,
            seen_idx: FastMap<usize, usize>,
            shows: Vec<(u64, std::sync::Arc<Hosted>)>,
            buffers: Vec<ID3D12Resource>,
            barriers: Vec<D3D12_RESOURCE_BARRIER>,
            batch_ops: Vec<(usize, usize, usize)>,
            drain_seen: FastSet<usize>,
            drain_textures: Vec<usize>,
            to_copy: Vec<D3D12_RESOURCE_BARRIER>,
            to_read: Vec<D3D12_RESOURCE_BARRIER>,
        }
        thread_local! {
            static TEX_SCRATCH: std::cell::RefCell<Scratch> = std::cell::RefCell::new(Scratch {
                ops: Vec::new(),
                seen: Vec::new(),
                seen_idx: FastMap::with_hasher(FastHash::new()),
                shows: Vec::new(),
                buffers: Vec::new(),
                barriers: Vec::new(),
                batch_ops: Vec::new(),
                drain_seen: FastSet::with_hasher(FastHash::new()),
                drain_textures: Vec::new(),
                to_copy: Vec::new(),
                to_read: Vec::new(),
            });
        }
        TEX_SCRATCH.with_borrow_mut(|sc| {
            let t0 = std::time::Instant::now();
            crate::mips::submission();
            crate::mips::take_into(&mut sc.ops);
            let mips_take_us = t0.elapsed().as_micros() as u64;
            let t1 = std::time::Instant::now();
            let drained = crate::texevents::take();
            TEX_PARTS[1].fetch_add(t1.elapsed().as_micros() as u64, Ordering::Relaxed);

            let t2 = std::time::Instant::now();
            let has_mips = !sc.ops.is_empty();
            let has_drain_uploads = drained.as_ref().is_some_and(|d| !d.uploads.is_empty());

            if has_mips || has_drain_uploads {
                self.graphics_send(
                    if has_mips { crate::queues::SEND_MIP_HANDLES } else { crate::queues::SEND_EVENT_TEXTURES },
                    |_| false,
                );
                let Some((lease, list)) = self.small_list() else {
                    fail(format_args!("no host list for the texture sends"));
                };
                crate::cardzones::layer(
                    &list,
                    true,
                    if has_mips && has_drain_uploads {
                        "layer: mip handles & texture uploads"
                    } else if has_mips {
                        "layer: mip handles' copies"
                    } else {
                        "layer: texture uploads"
                    },
                );

                sc.seen.clear();
                sc.seen_idx.clear();
                sc.shows.clear();
                sc.buffers.clear();
                sc.barriers.clear();
                sc.batch_ops.clear();
                let mut mips_created = 0u64;
                let mut mips_barriers = 0u64;
                let mut mips_find_us = 0u64;
                let mut mips_rec_us = 0u64;
                let mut mips_exec_us = 0u64;
                if has_mips {
                    MIPS_STATS[0].fetch_add(sc.ops.len() as u64, Ordering::Relaxed);
                    let mut find = |seen: &mut Vec<Seen>, seen_idx: &mut FastMap<usize, usize>, hosted: &std::sync::Arc<Hosted>| -> Option<usize> {
                        let ptr = std::sync::Arc::as_ptr(hosted) as usize;
                        if let Some(&i) = seen_idx.get(&ptr) {
                            return Some(i);
                        }
                        let t_f = std::time::Instant::now();
                        let was_made = hosted.made().is_some();
                        let texture = hosted.texture(crate::texevents::Maker::Drain)?.clone();
                        mips_find_us += t_f.elapsed().as_micros() as u64;
                        if !was_made {
                            mips_created += 1;
                        }
                        let state = if hosted.ready() { hosted.rest() } else { D3D12_RESOURCE_STATE_COPY_DEST };
                        let i = seen.len();
                        seen.push(Seen { hosted: hosted.clone(), texture, state, batch_gen: 0 });
                        seen_idx.insert(ptr, i);
                        Some(i)
                    };
                    fn move_to(seen: &mut [Seen], i: usize, state: D3D12_RESOURCE_STATES, barriers: &mut Vec<D3D12_RESOURCE_BARRIER>) {
                        if seen[i].state != state {
                            barriers.push(transition(&seen[i].texture, seen[i].state, state));
                            seen[i].state = state;
                        }
                    }
                    unsafe fn flush_mips_batch(
                        list: &ID3D12GraphicsCommandList,
                        ops: &[Op],
                        seen: &[Seen],
                        barriers: &mut Vec<D3D12_RESOURCE_BARRIER>,
                        batch_ops: &mut Vec<(usize, usize, usize)>,
                        barriers_count: &mut u64,
                        rec_us: &mut u64,
                    ) {
                        let t_r = std::time::Instant::now();
                        if !barriers.is_empty() {
                            *barriers_count += 1;
                            unsafe { list.ResourceBarrier(barriers) };
                            barriers.clear();
                        }
                        for (op_idx, a, b) in batch_ops.drain(..) {
                            match &ops[op_idx] {
                                Op::Upload { buffer, copies, .. } => {
                                    for &(subresource, footprint) in copies {
                                        let to = D3D12_TEXTURE_COPY_LOCATION {
                                            pResource: unsafe { std::mem::transmute_copy(&seen[a].texture) },
                                            Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                                            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: subresource },
                                        };
                                        let from = D3D12_TEXTURE_COPY_LOCATION {
                                            pResource: unsafe { std::mem::transmute_copy(buffer) },
                                            Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                                            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: footprint },
                                        };
                                        unsafe { list.CopyTextureRegion(&to, 0, 0, 0, &from, None) };
                                    }
                                }
                                Op::Copy { subresources, .. } => {
                                    for &(source, destination) in subresources {
                                        let to = D3D12_TEXTURE_COPY_LOCATION {
                                            pResource: unsafe { std::mem::transmute_copy(&seen[b].texture) },
                                            Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                                            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: destination },
                                        };
                                        let from = D3D12_TEXTURE_COPY_LOCATION {
                                            pResource: unsafe { std::mem::transmute_copy(&seen[a].texture) },
                                            Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                                            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: source },
                                        };
                                        unsafe { list.CopyTextureRegion(&to, 0, 0, 0, &from, None) };
                                    }
                                }
                                Op::Shows { .. } => {}
                            }
                        }
                        *rec_us += t_r.elapsed().as_micros() as u64;
                    }
                    let mut batch_gen: u32 = 1;
                    for (op_idx, op) in sc.ops.iter().enumerate() {
                        match op {
                            Op::Upload { into, buffer, .. } => {
                                sc.buffers.push(buffer.clone());
                                let Some(i) = find(&mut sc.seen, &mut sc.seen_idx, into) else { continue };
                                if sc.seen[i].batch_gen == batch_gen
                                    && sc.seen[i].state != D3D12_RESOURCE_STATE_COPY_DEST
                                {
                                    unsafe {
                                        flush_mips_batch(
                                            &list,
                                            &sc.ops,
                                            &sc.seen,
                                            &mut sc.barriers,
                                            &mut sc.batch_ops,
                                            &mut mips_barriers,
                                            &mut mips_rec_us,
                                        );
                                    }
                                    batch_gen = batch_gen.wrapping_add(1).max(1);
                                }
                                move_to(&mut sc.seen, i, D3D12_RESOURCE_STATE_COPY_DEST, &mut sc.barriers);
                                sc.seen[i].batch_gen = batch_gen;
                                sc.batch_ops.push((op_idx, i, 0));
                            }
                            Op::Copy { from, into, .. } => {
                                let (Some(f), Some(i)) = (
                                    find(&mut sc.seen, &mut sc.seen_idx, from),
                                    find(&mut sc.seen, &mut sc.seen_idx, into),
                                ) else {
                                    continue;
                                };
                                if (sc.seen[f].batch_gen == batch_gen
                                    && sc.seen[f].state != D3D12_RESOURCE_STATE_COPY_SOURCE)
                                    || (sc.seen[i].batch_gen == batch_gen
                                        && sc.seen[i].state != D3D12_RESOURCE_STATE_COPY_DEST)
                                {
                                    unsafe {
                                        flush_mips_batch(
                                            &list,
                                            &sc.ops,
                                            &sc.seen,
                                            &mut sc.barriers,
                                            &mut sc.batch_ops,
                                            &mut mips_barriers,
                                            &mut mips_rec_us,
                                        );
                                    }
                                    batch_gen = batch_gen.wrapping_add(1).max(1);
                                }
                                move_to(&mut sc.seen, f, D3D12_RESOURCE_STATE_COPY_SOURCE, &mut sc.barriers);
                                move_to(&mut sc.seen, i, D3D12_RESOURCE_STATE_COPY_DEST, &mut sc.barriers);
                                sc.seen[f].batch_gen = batch_gen;
                                sc.seen[i].batch_gen = batch_gen;
                                sc.batch_ops.push((op_idx, f, i));
                            }
                            Op::Shows { handle, hosted } => {
                                let _ = find(&mut sc.seen, &mut sc.seen_idx, hosted);
                                sc.shows.push((*handle, hosted.clone()));
                            }
                        }
                    }
                    unsafe {
                        flush_mips_batch(
                            &list,
                            &sc.ops,
                            &sc.seen,
                            &mut sc.barriers,
                            &mut sc.batch_ops,
                            &mut mips_barriers,
                            &mut mips_rec_us,
                        );
                        let t_r = std::time::Instant::now();
                        for i in 0..sc.seen.len() {
                            let rest = sc.seen[i].hosted.rest();
                            move_to(&mut sc.seen, i, rest, &mut sc.barriers);
                        }
                        if !sc.barriers.is_empty() {
                            mips_barriers += 1;
                            list.ResourceBarrier(&sc.barriers);
                            sc.barriers.clear();
                        }
                        mips_rec_us += t_r.elapsed().as_micros() as u64;
                    }
                }

                sc.drain_seen.clear();
                sc.drain_textures.clear();
                sc.to_copy.clear();
                sc.to_read.clear();
                if let Some(d) = drained.as_ref()
                    && !d.uploads.is_empty()
                {
                    let read = crate::texevents::shader_read();
                    for (idx, u) in d.uploads.iter().enumerate() {
                        let ptr = std::ptr::from_ref(&*u.hosted) as usize;
                        if sc.drain_seen.insert(ptr)
                            && let Some(texture) = u.hosted.texture(crate::texevents::Maker::Drain)
                        {
                            sc.drain_textures.push(idx);
                            if u.hosted.ready() || sc.seen_idx.contains_key(&ptr) {
                                sc.to_copy.push(transition(texture, read, D3D12_RESOURCE_STATE_COPY_DEST));
                            }
                            sc.to_read.push(transition(texture, D3D12_RESOURCE_STATE_COPY_DEST, read));
                        }
                    }
                    let drain_rec = unsafe {
                        (|| -> windows::core::Result<()> {
                            if !sc.to_copy.is_empty() {
                                list.ResourceBarrier(&sc.to_copy);
                            }
                            for upload in &d.uploads {
                                let Some((buffer, copies)) = upload.copies() else { continue };
                                let Some(texture) = upload.hosted.made() else { continue };
                                for (subresource, footprint) in copies {
                                    let to = D3D12_TEXTURE_COPY_LOCATION {
                                        pResource: std::mem::transmute_copy(texture),
                                        Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                                        Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: subresource },
                                    };
                                    let from = D3D12_TEXTURE_COPY_LOCATION {
                                        pResource: std::mem::transmute_copy(buffer),
                                        Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                                        Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: footprint },
                                    };
                                    list.CopyTextureRegion(&to, 0, 0, 0, &from, None);
                                }
                            }
                            if !sc.to_read.is_empty() {
                                list.ResourceBarrier(&sc.to_read);
                            }
                            Ok(())
                        })()
                    };
                    if let Err(e) = drain_rec {
                        fail(format_args!("the texture events' uploads could not be sent ({e})"));
                    }
                }

                let t_exec = std::time::Instant::now();
                let sent = unsafe {
                    crate::cardzones::layer_close(&list);
                    crate::submitzones::host(|| -> windows::core::Result<()> {
                        list.Close()?;
                        self.queues[crate::queues::GRAPHICS].ExecuteCommandLists(&[Some(list.cast()?)]);
                        Ok(())
                    })
                };
                if let Err(e) = sent {
                    fail(format_args!("the texture sends could not be executed ({e})"));
                }
                keep_small(number, (lease, list), Vec::new());
                self.card_sent(crate::queues::GRAPHICS);
                mips_exec_us += t_exec.elapsed().as_micros() as u64;

                let t_post = std::time::Instant::now();
                if has_mips {
                    for s in &sc.seen {
                        s.hosted.drained();
                    }
                    for (handle, hosted) in &sc.shows {
                        hosted.set_sent(number);
                        crate::texevents::handle_sent(*handle, hosted);
                        crate::mips::sent(*handle);
                    }
                    retire_vec(std::mem::take(&mut sc.buffers));
                    sc.seen.clear();
                    sc.seen_idx.clear();
                    sc.ops.clear();
                    for (handle, _) in sc.shows.drain(..) {
                        let slots = crate::texevents::slots_showing(handle);
                        crate::mips::remade(slots.len() as u64);
                        for slot in slots {
                            crate::descriptor::remake(slot, crate::descriptor::host::By::Drain);
                        }
                    }
                }
                if let Some(d) = drained.as_ref() {
                    for &idx in &sc.drain_textures {
                        d.uploads[idx].hosted.set_sent(number);
                    }
                }
                if has_mips {
                    MIPS_STATS[1].fetch_add(mips_created, Ordering::Relaxed);
                    MIPS_STATS[2].fetch_add(mips_barriers, Ordering::Relaxed);
                    MIPS_STATS[3].fetch_add(mips_find_us, Ordering::Relaxed);
                    MIPS_STATS[4].fetch_add(mips_rec_us, Ordering::Relaxed);
                    MIPS_STATS[5].fetch_add(mips_exec_us, Ordering::Relaxed);
                    MIPS_STATS[6].fetch_add(t_post.elapsed().as_micros() as u64, Ordering::Relaxed);
                }
            }
            sc.ops.clear();
            sc.seen.clear();
            sc.seen_idx.clear();
            sc.shows.clear();
            sc.buffers.clear();
            sc.barriers.clear();
            sc.batch_ops.clear();
            sc.drain_seen.clear();
            sc.drain_textures.clear();
            sc.to_copy.clear();
            sc.to_read.clear();

            if let Some(drained) = drained {
                crate::texevents::linger_batch(drained.unbind, number);
                for upload in drained.uploads {
                    if let Some(buffer) = upload.buffer() {
                        sc.buffers.push(buffer);
                    }
                }
                retire_vec(std::mem::take(&mut sc.buffers));
                for handle in drained.mirrors {
                    crate::descriptor::mirror_now(handle);
                }
            }
            let tail_us = t2.elapsed().as_micros() as u64;
            if has_mips && !has_drain_uploads {
                TEX_PARTS[0].fetch_add(mips_take_us + tail_us, Ordering::Relaxed);
            } else if has_drain_uploads && !has_mips {
                TEX_PARTS[0].fetch_add(mips_take_us, Ordering::Relaxed);
                TEX_PARTS[2].fetch_add(tail_us, Ordering::Relaxed);
            } else {
                TEX_PARTS[0].fetch_add(mips_take_us + tail_us / 2, Ordering::Relaxed);
                TEX_PARTS[2].fetch_add(tail_us - tail_us / 2, Ordering::Relaxed);
            }
            let t3 = std::time::Instant::now();
            let due = crate::texevents::due();
            if !due.is_empty() {
                let began = std::time::Instant::now();
                for handle in due {
                    crate::descriptor::mirror_now(handle);
                    crate::texevents::tried(handle);
                }
                crate::texevents::flips_took(began.elapsed().as_micros() as u64);
            }
            for (handle, hosted) in crate::texevents::lingered(finished()) {
                if let Some(texture) = hosted.made()
                    && crate::descriptor::unmake_shown(handle, texture)
                {
                    crate::slotfree::nulled(
                        handle,
                        false,
                        || "a released texture of the registry".to_string(),
                        || "by the end of a linger".to_string(),
                    );
                    crate::texevents::nulled();
                }
            }
            TEX_PARTS[3].fetch_add(t3.elapsed().as_micros() as u64, Ordering::Relaxed);
        });
    }

                                  fn object_send(&self, number: u64) {
        let _zone = jaxe_tracy::zone!("object_send");
        let uploads = crate::texevents::take_objects();
        if uploads.is_empty() {
            return;
        }
        self.graphics_send(crate::queues::SEND_OBJECT_TEXTURES, |t| uploads.iter().any(|u| t.textures.contains_key(&(std::sync::Arc::as_ptr(&u.host) as usize))));
        let mut seen = std::collections::BTreeSet::new();
        let mut to_copy = Vec::new();
        let mut back = Vec::new();
        for u in &uploads {
            if !seen.insert(std::sync::Arc::as_ptr(&u.host) as usize) {
                continue;
            }
            let (there, from) = crate::barriers::bracket(&u.host, crate::barriers::ACCESS_COPY_DEST);
            to_copy.extend(there);
            back.extend(from);
        }
        let Some((lease, list)) = self.small_list() else {
            fail(format_args!("no host list for the texture events' uploads into texture objects"));
        };
        crate::cardzones::layer(&list, true, "layer: uploads into texture objects");
        let sent = unsafe {
            (|| -> windows::core::Result<()> {
                crate::barriers::record_textures(&list, &to_copy);
                for u in &uploads {
                    for &(subresource, footprint) in &u.copies {
                        let to = D3D12_TEXTURE_COPY_LOCATION {
                            pResource: std::mem::transmute_copy(&u.host.texture),
                            Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: subresource },
                        };
                        let from = D3D12_TEXTURE_COPY_LOCATION {
                            pResource: std::mem::transmute_copy(&u.buffer),
                            Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: footprint },
                        };
                        list.CopyTextureRegion(&to, 0, 0, 0, &from, None);
                    }
                }
                crate::barriers::record_textures(&list, &back);
                crate::cardzones::layer_close(&list);
                crate::submitzones::host(|| -> windows::core::Result<()> {
                    list.Close()?;
                    self.queues[crate::queues::GRAPHICS].ExecuteCommandLists(&[Some(list.cast()?)]);
                    Ok(())
                })?;
                Ok(())
            })()
        };
        if let Err(e) = sent {
            fail(format_args!("the texture events' uploads into texture objects could not be sent ({e})"));
        }
        keep_small(number, (lease, list), Vec::new());
        self.card_sent(crate::queues::GRAPHICS);
        for u in uploads {
            retire(u.buffer);
            retire(u.host);
        }
    }

                        fn card_sent(&self, queue: usize) {
        let Some(clock) = self.card_clock() else {
            return;
        };
        let _host = crate::submitzones::within(crate::submitzones::Kind::Host);
        let mut state = clock.state.lock().unwrap_or_else(|e| e.into_inner());
        state.sent[queue] += 1;
        let _ = unsafe { self.queues[queue].Signal(&clock.fences[queue], state.sent[queue]) };
        if state.idle[queue].take().is_some() {
            if let Some((since, worked_then)) = state.none.take() {
                CARD_CLOCK_US[0].fetch_add(since.elapsed().as_micros() as u64, Ordering::Relaxed);
                CARD_CLOCK_US[1].fetch_add(worked().saturating_sub(worked_then), Ordering::Relaxed);
            }
            clock_both(&mut state);
        }
        drop(state);
        clock.sent[queue].notify_one();
    }

                   pub(crate) fn card_ready(&self) -> bool {
        static READY: OnceLock<bool> = OnceLock::new();
        *READY.get_or_init(|| match self.make_card_work() {
            Ok(work) => {
                *CARD_WORK.lock().unwrap_or_else(|e| e.into_inner()) = Some(work);
                true
            }
            Err(e) => {
                tracing::warn!(error = %e, "copies in the card's memory: off; the compare pass could not be made");
                false
            }
        })
    }

    fn make_card_work(&self) -> windows::core::Result<CardWork> {
        use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
        use windows::Win32::Graphics::Direct3D::ID3DBlob;
        let mut code: Option<ID3DBlob> = None;
        let mut errors: Option<ID3DBlob> = None;
        let source = CARD_COMPARE_WIDE;
        let compiled = unsafe {
            D3DCompile(
                source.as_ptr().cast(),
                source.len(),
                windows::core::s!("card compare"),
                None,
                None,
                windows::core::s!("main"),
                windows::core::s!("cs_5_1"),
                0,
                0,
                &mut code,
                Some(&mut errors),
            )
        };
        if let Err(e) = compiled {
            if let Some(errors) = errors {
                let text = unsafe {
                    std::slice::from_raw_parts(
                        errors.GetBufferPointer().cast::<u8>(),
                        errors.GetBufferSize(),
                    )
                };
                tracing::warn!("card compare: its shader did not compile: {}", String::from_utf8_lossy(text));
            }
            return Err(e);
        }
        let code = code.ok_or_else(windows::core::Error::empty)?;
        let list = || self.own_pair().ok_or_else(windows::core::Error::empty);
        const RESULTS: u64 = 1 << 20;
        let (differs, data) = self.shared_buffer(Pool::ReadBack, RESULTS).ok_or_else(windows::core::Error::empty)?;
        name(&differs, || "card compare results".into());
        let root = card_compare_root_signature(&self.device)?;
        unsafe {
            let bytes = std::slice::from_raw_parts(code.GetBufferPointer().cast::<u8>(), code.GetBufferSize());
            let pso: ID3D12PipelineState = self.device.CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::transmute_copy(&root),
                CS: D3D12_SHADER_BYTECODE {
                    pShaderBytecode: bytes.as_ptr().cast(),
                    BytecodeLength: bytes.len(),
                },
                ..Default::default()
            })?;
            Ok(CardWork {
                sync: vec![list()?],
                check: vec![list()?],
                fetch: list()?,
                root,
                pso,
                differs: (differs, data as usize, RESULTS),
                fetched: None,
                taken: 0,
                out: 0,
                inflight: if inflight_fetch() { self.make_card_inflight(RESULTS) } else { None },
            })
        }
    }

              fn make_card_inflight(&self, results: u64) -> Option<CardInflight> {
        use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
        use windows::Win32::Graphics::Direct3D::ID3DBlob;
        let made = (|| -> windows::core::Result<CardInflight> {
            let mut code: Option<ID3DBlob> = None;
            unsafe {
                D3DCompile(
                    CARD_FETCH.as_ptr().cast(),
                    CARD_FETCH.len(),
                    windows::core::s!("card fetch in flight"),
                    None,
                    None,
                    windows::core::s!("main"),
                    windows::core::s!("cs_5_1"),
                    0,
                    0,
                    &mut code,
                    None,
                )?;
            }
            let code = code.ok_or_else(windows::core::Error::empty)?;
            let slots = inflight_slots(INFLIGHT_FETCH_BYTES);
            let (table, table_data) =
                self.shared_buffer(Pool::ReadBack, 4 + results).ok_or_else(windows::core::Error::empty)?;
            name(&table, || "card fetch in flight: tickets".into());
            let fetched_bytes = u64::from(slots) * INFLIGHT_SLOT;
            let (fetched, fetched_data) =
                self.shared_buffer(Pool::ReadBack, fetched_bytes).ok_or_else(windows::core::Error::empty)?;
            name(&fetched, || "card fetch in flight: pieces".into());
            unsafe { table_data.cast::<u32>().write_volatile(0) };
            let root = card_fetch_root_signature(&self.device)?;
            unsafe {
                let bytes = std::slice::from_raw_parts(code.GetBufferPointer().cast::<u8>(), code.GetBufferSize());
                let pso: ID3D12PipelineState = self.device.CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                    pRootSignature: std::mem::transmute_copy(&root),
                    CS: D3D12_SHADER_BYTECODE {
                        pShaderBytecode: bytes.as_ptr().cast(),
                        BytecodeLength: bytes.len(),
                    },
                    ..Default::default()
                })?;
                Ok(CardInflight {
                    root,
                    pso,
                    table: (table, table_data as usize, 4 + results),
                    fetched: (fetched, fetched_data as usize, slots),
                    landed: 0,
                    brought: Vec::new(),
                })
            }
        })();
        match made {
            Ok(inflight) => {
                tracing::debug!(
                    slots = inflight.fetched.2,
                    "card copies' pieces: flagged ones are fetched inside their flights"
                );
                Some(inflight)
            }
            Err(e) => {
                tracing::warn!(error = %e, "card copies' pieces: no fetch inside flights; they are fetched after their flight lands");
                None
            }
        }
    }

                                                      fn card_before(&self, runs: &[&HostList], flown: bool) -> Option<CardPlan> {
        let _zone = jaxe_tracy::zone!("card_before: copies in the card's memory up");
        use std::sync::Arc;
        thread_local! {
            static DECLARED_SCRATCH: std::cell::RefCell<(
                FastMap<usize, usize>,
                FastSet<(usize, usize, usize)>,
                Vec<(Arc<crate::shadow::Shadow>, Vec<(usize, usize)>)>,
            )> = std::cell::RefCell::new((FastMap::default(), FastSet::default(), Vec::new()));
        }
        let mut declared = DECLARED_SCRATCH.with_borrow_mut(|(by_ptr, seen, out)| {
            by_ptr.clear();
            seen.clear();
            out.clear();
            let mut push_range = |shadow: &Arc<crate::shadow::Shadow>, address: usize, len: usize| {
                let ptr = Arc::as_ptr(shadow) as usize;
                let range = (address, address + len);
                if !seen.insert((ptr, range.0, range.1)) {
                    return;
                }
                if let Some(&idx) = by_ptr.get(&ptr) {
                    out[idx].1.push(range);
                } else {
                    by_ptr.insert(ptr, out.len());
                    out.push((shadow.clone(), vec![range]));
                }
            };
            for list in runs {
                let deferred = list.deferred();
                for &idx in &deferred.gpu_writes {
                    if let Some(Step::GpuWrite(shadow, address, len)) = deferred.copies.get(idx)
                        && shadow.carded()
                    {
                        push_range(shadow, *address, *len);
                    }
                }
                drop(deferred);
                for (shadow, address, len) in list.card_declared.lock().unwrap_or_else(|e| e.into_inner()).iter() {
                    if shadow.carded() {
                        push_range(shadow, *address, *len);
                    }
                }
            }
            std::mem::take(out)
        });
        let air = self
            .flights(crate::queues::COMPUTE, 0, |flights, waited| {
                let latest = flights.iter().rev().find(|f| f.0 > waited)?.0;
                let mut named: Option<FastSet<usize>> = Some(FastSet::default());
                for (_, t) in flights.iter().filter(|f| f.0 > waited) {
                    match (t, named.as_mut()) {
                        (Some(t), Some(n)) => n.extend(
                            t.held.iter().chain(t.reads.keys()).chain(t.writes.keys()).chain(t.steps.keys()).chain(t.card.iter()).copied(),
                        ),
                        _ => named = None,
                    }
                }
                Some((latest, named))
            })
            .flatten();
        let mut order = late().then(|| QUEUE_ORDER.lock().unwrap_or_else(|e| e.into_inner()));
        let sent_as = match order.as_mut() {
            Some(order) => {
                **order += 1;
                **order
            }
            None => 0,
        };
        let mut dirty = crate::shadow::card_dirty(sent_as);
        let copies = CARD_COPIES.with(|c| std::mem::take(&mut *c.borrow_mut()));
        if declared.is_empty() && dirty.is_empty() && copies.is_empty() {
            return None;
        }
        let mut work = CARD_WORK.lock().unwrap_or_else(|e| e.into_inner());
        let work = work.as_mut()?;
        let mut whole: Vec<Arc<crate::shadow::Shadow>> = Vec::new();
        for (shadow, _) in &declared {
            if shadow.card_make_before(|size| {
                let before = self.uav_buffer(Pool::Copies, crate::shadow::card_hash_bytes(size))?;
                name(&before, || "title buffer on the card, hashes of its pieces".into());
                Some(before)
            }) {
                whole.push(shadow.clone());
                if !dirty.iter().any(|(s, _)| Arc::ptr_eq(s, shadow)) {
                    dirty.push((shadow.clone(), Vec::new()));
                }
            }
        }
        if !dirty.is_empty() || !copies.is_empty() {
            self.sends_made.store(true, Ordering::Relaxed);
        }
        if let Some((latest, named)) = &air
            && (!dirty.is_empty() || !copies.is_empty())
        {
            let key = |s: &Arc<crate::shadow::Shadow>| Arc::as_ptr(s) as usize;
            let touches = named.as_ref().is_none_or(|n| {
                dirty.iter().map(|(s, _)| key(s)).any(|k| n.contains(&k))
                    || copies.iter().any(|c| n.contains(&key(&c.src)) || n.contains(&key(&c.dst)))
            });
            let why = if touches { crate::queues::WHY_SEND } else { crate::queues::WHY_UNTOLD };
            if self.order(crate::queues::GRAPHICS, *latest, why) && !touches {
                crate::queues::untold_send(crate::queues::SEND_COPIES);
            }
        }
        if !copies.is_empty() {
            self.behind_copies(crate::queues::GRAPHICS);
        }
        let mut used: Vec<(bool, Prelude)> = Vec::new();
        let mut sync_exec: Vec<Option<ID3D12CommandList>> = Vec::new();
        if !dirty.is_empty() {
            let Some(sync) = work.sync.pop().or_else(|| self.own_pair()) else {
                fail(format_args!("no host list to bring host copies in the card's memory up to date"));
            };
            let (allocator, list) = &sync;
            let recorded = unsafe {
                (|| -> windows::core::Result<ID3D12CommandList> {
                    crate::submitzones::host(|| -> windows::core::Result<()> {
                        allocator.Reset()?;
                        list.Reset(allocator, None)
                    })?;
                    crate::cardzones::layer(list, true, "layer: card copies brought up to date");
                    let copies = |shadow: &crate::shadow::Shadow, staging: &ID3D12Resource, ranges: &[(usize, usize)]| {
                        for &(a, b) in ranges {
                            list.CopyBufferRegion(&shadow.buffer, a as u64, staging, a as u64, (b - a) as u64);
                            crate::shadow::CARD_STATS[0].fetch_add((b - a) as u64, Ordering::Relaxed);
                        }
                        crate::shadow::CARD_STATS[1].fetch_add(ranges.len() as u64, Ordering::Relaxed);
                    };
                    let mut barriers = Vec::new();
                    for (shadow, ranges) in &dirty {
                        let Some((staging, before, _)) = shadow.card_sides() else {
                            continue;
                        };
                        copies(shadow, staging, ranges);
                        if before.is_some() && !ranges.is_empty() {
                            barriers.push(transition(
                                &shadow.buffer,
                                D3D12_RESOURCE_STATE_COPY_DEST,
                                D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
                            ));
                        }
                    }
                    if !barriers.is_empty() {
                        list.ResourceBarrier(&barriers);
                    }
                    let mut root_bound = false;
                    for (shadow, ranges) in &dirty {
                        let Some((_, before, size)) = shadow.card_sides() else {
                            continue;
                        };
                        let Some(before) = before else {
                            continue;
                        };
                        if !root_bound {
                            list.SetComputeRootSignature(&work.root);
                            list.SetPipelineState(&work.pso);
                            list.SetComputeRootUnorderedAccessView(3, work.differs.0.GetGPUVirtualAddress());
                            root_bound = true;
                        }
                        list.SetComputeRootShaderResourceView(1, shadow.buffer.GetGPUVirtualAddress());
                        list.SetComputeRootUnorderedAccessView(2, before.GetGPUVirtualAddress());
                        let runs: Vec<crate::shadow::CardSpan> = if whole.iter().any(|s| Arc::ptr_eq(s, shadow)) {
                            vec![shadow.card_run(0, usize::MAX)]
                        } else {
                            ranges.iter().map(|&(a, b)| shadow.card_run(a, b)).collect()
                        };
                        CARD_PASSES[0].fetch_add(runs.len() as u64, Ordering::Relaxed);
                        CARD_PASSES[1].fetch_add(runs.iter().map(|r| u64::from(r.pieces)).sum::<u64>(), Ordering::Relaxed);
                        for run in runs {
                            let constants = [run.first, run.skew, size as u32, run.pieces, 0, 0];
                            list.SetComputeRoot32BitConstants(0, 6, constants.as_ptr().cast(), 0);
                            list.Dispatch(run.pieces, 1, 1);
                        }
                    }
                    crate::cardzones::layer_close(list);
                    list.Close()?;
                    list.cast()
                })()
            };
            match recorded {
                Ok(cmd) => sync_exec.push(Some(cmd)),
                Err(e) => fail(format_args!("host copies in the card's memory could not be brought up to date ({e})")),
            }
            used.push((false, sync));
        }
        if !copies.is_empty() {
            let Some(sync) = work.sync.pop().or_else(|| self.own_pair()) else {
                fail(format_args!("no host list for copies between host copies on the card"));
            };
            let (allocator, list) = &sync;
            let recorded = unsafe {
                (|| -> windows::core::Result<ID3D12CommandList> {
                    crate::submitzones::host(|| -> windows::core::Result<()> {
                        allocator.Reset()?;
                        list.Reset(allocator, None)
                    })?;
                    crate::cardzones::layer(list, true, "layer: copies between card copies");
                    for c in &copies {
                        list.CopyBufferRegion(&c.dst.buffer, c.to, &c.src.buffer, c.from, c.len);
                    }
                    crate::cardzones::layer_close(list);
                    list.Close()?;
                    list.cast()
                })()
            };
            match recorded {
                Ok(cmd) => sync_exec.push(Some(cmd)),
                Err(e) => fail(format_args!("copies between host copies on the card could not be sent ({e})")),
            }
            used.push((false, sync));
        }
        if !sync_exec.is_empty() {
            crate::submitzones::host(|| {
                unsafe { self.queues[crate::queues::GRAPHICS].ExecuteCommandLists(&sync_exec) };
            });
            self.card_sent(crate::queues::GRAPHICS);
        }
        let held: Vec<Arc<crate::shadow::Shadow>> = copies.into_iter().flat_map(|c| [c.src, c.dst]).collect();
        drop(order);
        let mut plan = CardPlan {
            ranges: Vec::new(),
            check: None,
            _synced: dirty.into_iter().map(|(shadow, _)| shadow).chain(held).collect(),
            lists: used,
            sent_as,
            inflight: false,
            inflight_landed: 0,
        };
        let mut at = work.taken;
        let mut sorted: Vec<(usize, usize)> = Vec::new();
        let mut spans: Vec<(usize, usize)> = Vec::new();
        for (shadow, ranges) in &mut declared {
            sorted.clear();
            sorted.extend_from_slice(ranges);
            sorted.sort_unstable();
            spans.clear();
            for &(from, to) in &sorted {
                match spans.last_mut() {
                    Some(last) if from <= last.1 => last.1 = last.1.max(to),
                    _ => spans.push((from, to)),
                }
            }
            let twin = shadow.card_sides().is_some_and(|(_, before, _)| before.is_some());
            for &(from, to) in &spans {
                let Some(span) = shadow.card_span(from, to) else {
                    continue;
                };
                let compared = twin && u64::from(at + span.pieces) * 4 <= work.differs.2;
                plan.ranges.push(CardRange {
                    shadow: shadow.clone(),
                    declared: (from, to),
                    span,
                    at,
                    compared,
                });
                if compared {
                    at += span.pieces;
                }
            }
        }
        work.taken = at;
        if plan.ranges.iter().any(|r| r.compared) {
            let Some(check) = work.check.pop().or_else(|| self.own_pair()) else {
                fail(format_args!("no host list for the compare of host copies in the card's memory"));
            };
            let (allocator, list) = &check;
            let recorded = unsafe {
                (|| -> windows::core::Result<ID3D12CommandList> {
                    allocator.Reset()?;
                    list.Reset(allocator, None)?;
                    crate::cardzones::layer(list, false, "layer: compare of card copies");
                    list.ResourceBarrier(&[D3D12_RESOURCE_BARRIER {
                        Type: D3D12_RESOURCE_BARRIER_TYPE_UAV,
                        Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
                        Anonymous: D3D12_RESOURCE_BARRIER_0 {
                            UAV: std::mem::ManuallyDrop::new(D3D12_RESOURCE_UAV_BARRIER {
                                pResource: std::mem::ManuallyDrop::new(None),
                            }),
                        },
                    }]);
                    list.SetComputeRootSignature(&work.root);
                    list.SetPipelineState(&work.pso);
                    list.SetComputeRootUnorderedAccessView(3, work.differs.0.GetGPUVirtualAddress());
                    for r in plan.ranges.iter().filter(|r| r.compared) {
                        let Some((_, Some(before), size)) = r.shadow.card_sides() else {
                            continue;
                        };
                        let store = flown;
                        let constants = [r.span.first, r.span.skew, size as u32, r.span.pieces, r.at * 4, if store { 2 } else { 1 }];
                        list.SetComputeRoot32BitConstants(0, 6, constants.as_ptr().cast(), 0);
                        list.SetComputeRootShaderResourceView(1, r.shadow.buffer.GetGPUVirtualAddress());
                        list.SetComputeRootUnorderedAccessView(2, before.GetGPUVirtualAddress());
                        list.Dispatch(r.span.pieces, 1, 1);
                        CARD_PASSES[2].fetch_add(1, Ordering::Relaxed);
                    }
                    if flown && let Some(inflight) = &work.inflight {
                        list.ResourceBarrier(&[D3D12_RESOURCE_BARRIER {
                            Type: D3D12_RESOURCE_BARRIER_TYPE_UAV,
                            Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
                            Anonymous: D3D12_RESOURCE_BARRIER_0 {
                                UAV: std::mem::ManuallyDrop::new(D3D12_RESOURCE_UAV_BARRIER {
                                    pResource: std::mem::ManuallyDrop::new(None),
                                }),
                            },
                        }]);
                        list.SetComputeRootSignature(&inflight.root);
                        list.SetPipelineState(&inflight.pso);
                        list.SetComputeRootUnorderedAccessView(2, work.differs.0.GetGPUVirtualAddress());
                        list.SetComputeRootUnorderedAccessView(3, inflight.table.0.GetGPUVirtualAddress());
                        list.SetComputeRootUnorderedAccessView(4, inflight.fetched.0.GetGPUVirtualAddress());
                        let mut every = true;
                        for r in plan.ranges.iter().filter(|r| r.compared) {
                            let Some((_, Some(_), size)) = r.shadow.card_sides() else {
                                every = false;
                                continue;
                            };
                            let groups = r.span.pieces.clamp(1, 65535);
                            let constants =
                                [r.span.first, r.span.skew, size as u32, r.span.pieces, r.at * 4, inflight.landed, inflight.fetched.2, groups];
                            list.SetComputeRoot32BitConstants(0, 8, constants.as_ptr().cast(), 0);
                            list.SetComputeRootShaderResourceView(1, r.shadow.buffer.GetGPUVirtualAddress());
                            list.Dispatch(groups, 1, 1);
                        }
                        plan.inflight = every;
                        plan.inflight_landed = inflight.landed;
                    }
                    crate::cardzones::layer_close(list);
                    list.Close()?;
                    list.cast()
                })()
            };
            match recorded {
                Ok(list) => plan.check = Some(list),
                Err(e) => fail(format_args!("the compare of host copies in the card's memory could not be recorded ({e})")),
            }
            plan.lists.push((true, check));
        }
        work.out += 1;
        Some(plan)
    }

                   fn card_results_low(&self) -> bool {
        CARD_WORK
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
            .is_some_and(|work| u64::from(work.taken) * 8 > work.differs.2)
    }

                        fn card_done(&self, plan: CardPlan) {
        let mut work = CARD_WORK.lock().unwrap_or_else(|e| e.into_inner());
        let Some(work) = work.as_mut() else {
            return;
        };
        for (check, list) in plan.lists {
            if check { work.check.push(list) } else { work.sync.push(list) }
        }
        work.out = work.out.saturating_sub(1);
        if !late() || work.out == 0 {
            work.taken = 0;
        }
    }

         fn make_relay_fetch(&self) -> Option<RelayFetch> {
        let list = self.own_pair()?;
        unsafe {
            let fence: ID3D12Fence = self.device.CreateFence(0, D3D12_FENCE_FLAG_NONE).ok()?;
            let event = CreateEventW(None, false, false, None).ok()?;
            Some(RelayFetch {
                list,
                fence,
                event,
                sent: 0,
                buffer: None,
            })
        }
    }

                                            pub(crate) fn read_now(
        &self,
        texture: &ID3D12Resource,
        parts: &[(u32, D3D12_PLACED_SUBRESOURCE_FOOTPRINT)],
        total: u64,
    ) -> Option<Vec<u8>> {
        struct Own {
            list: Prelude,
            fence: ID3D12Fence,
            event: HANDLE,
            sent: u64,
        }
        unsafe impl Send for Own {}
        static OWN: Mutex<Option<Own>> = Mutex::new(None);
        let _zone = jaxe_tracy::zone!("mips: a level read back");
        let mut own = OWN.lock().unwrap_or_else(|e| e.into_inner());
        if own.is_none() {
            let list = self.own_pair()?;
            *own = unsafe {
                let fence: ID3D12Fence = self.device.CreateFence(0, D3D12_FENCE_FLAG_NONE).ok()?;
                let event = CreateEventW(None, false, false, None).ok()?;
                Some(Own { list, fence, event, sent: 0 })
            };
        }
        let o = own.as_mut()?;
        let buffer = self.read_back_buffer(Pool::ReadBack, total)?;
        o.sent += 1;
        let ((allocator, list), fence, event, sent) = (&o.list, &o.fence, o.event, o.sent);
        let ran = unsafe {
            (|| -> windows::core::Result<()> {
                allocator.Reset()?;
                list.Reset(allocator, None)?;
                for (sub, footprint) in parts {
                    let to = D3D12_TEXTURE_COPY_LOCATION {
                        pResource: std::mem::transmute_copy(&buffer),
                        Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                        Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: *footprint },
                    };
                    let from = D3D12_TEXTURE_COPY_LOCATION {
                        pResource: std::mem::transmute_copy(texture),
                        Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                        Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: *sub },
                    };
                    list.CopyTextureRegion(&to, 0, 0, 0, &from, None);
                }
                list.Close()?;
                let graphics = &self.queues[crate::queues::GRAPHICS];
                graphics.ExecuteCommandLists(&[Some(list.cast::<ID3D12CommandList>()?)]);
                graphics.Signal(fence, sent)?;
                self.card_sent(crate::queues::GRAPHICS);
                fence.SetEventOnCompletion(sent, event)?;
                let _waiting = jaxe_tracy::zone!("wait: the card (a level read back)");
                WaitForSingleObject(event, INFINITE);
                Ok(())
            })()
        };
        if let Err(e) = ran {
            tracing::warn!(error = %e, "mips: a level could not be read back from the card");
            return None;
        }
        let mut data = std::ptr::null_mut();
        let read = D3D12_RANGE { Begin: 0, End: total as usize };
        let written = D3D12_RANGE::default();
        unsafe {
            buffer.Map(0, Some(&raw const read), Some(&mut data)).ok()?;
            let bytes = std::slice::from_raw_parts(data.cast::<u8>(), total as usize).to_vec();
            buffer.Unmap(0, Some(&raw const written));
            Some(bytes)
        }
    }

                                                                          fn relay_card_back(&self, plans: &[&CardPlan], fetch: &mut Option<RelayFetch>) {
        let _zone = jaxe_tracy::zone!("relay: card copies back");
        if inflight_fetch() {
            let landed = self.relay_card_inflight(plans);
            inflight_tickets_landed(plans);
            if landed {
                return;
            }
        }
        let differs = {
            let work = CARD_WORK.lock().unwrap_or_else(|e| e.into_inner());
            work.as_ref().map(|work| (work.differs.1, (work.differs.2 / 4) as usize))
        };
        let mut pieces: Vec<(std::sync::Arc<crate::shadow::Shadow>, usize, usize, u64)> = Vec::new();
        let mut total = 0u64;
        if let Some((differs, dwords)) = differs {
            let differs = unsafe { std::slice::from_raw_parts(differs as *const u32, dwords) };
            let mut seen = std::collections::HashSet::new();
            for plan in plans {
                let flags: Vec<(usize, u32, bool)> = plan
                    .ranges
                    .iter()
                    .flat_map(|r| {
                        (0..r.span.pieces).map(move |p| {
                            let flagged = !r.compared || differs.get((r.at + p) as usize).is_none_or(|&d| d != 0);
                            (std::sync::Arc::as_ptr(&r.shadow) as usize, r.span.first + p, flagged)
                        })
                    })
                    .collect();
                let fetched = flagged_pieces(&flags);
                for r in &plan.ranges {
                    let copy = std::sync::Arc::as_ptr(&r.shadow) as usize;
                    for p in 0..r.span.pieces {
                        if !fetched.contains(&(copy, r.span.first + p)) {
                            continue;
                        }
                        let (lo, hi) = r.shadow.card_piece(&r.span, p);
                        if lo < hi && seen.insert((copy, lo, hi)) {
                            pieces.push((r.shadow.clone(), lo, hi, total));
                            total += (hi - lo) as u64;
                        }
                    }
                    crate::shadow::CARD_STATS[2].fetch_add(u64::from(r.span.pieces), Ordering::Relaxed);
                }
            }
        }
        if pieces.is_empty() {
            if inflight_fetch() {
                if let Some(last) = plans.iter().map(|p| p.sent_as).max() {
                    crate::shadow::relay_fetched(last);
                }
                return;
            }
            crate::shadow::relay_fetched(*QUEUE_ORDER.lock().unwrap_or_else(|e| e.into_inner()));
            return;
        }
        if inflight_fetch() {
            INFLIGHT_STATS[3].fetch_add(1, Ordering::Relaxed);
        }
        if fetch.is_none() {
            *fetch = self.make_relay_fetch();
        }
        let Some(f) = fetch.as_mut() else {
            fail(format_args!("no list, fence or event to fetch what shaders wrote to the card's memory"));
        };
        if f.buffer.as_ref().is_none_or(|b| b.2 < total) {
            let size = total.next_multiple_of(16 << 20);
            f.buffer = self.shared_buffer(Pool::ReadBack, size).map(|(buffer, data)| (buffer, data as usize, size));
        }
        let Some((buffer, data, _)) = f.buffer.clone() else {
            fail(format_args!("no memory to fetch what shaders wrote to the card's memory ({total} bytes)"));
        };
        f.sent += 1;
        let ((allocator, list), fence, event, sent) = (f.list.clone(), f.fence.clone(), f.event, f.sent);
        let waiting = std::time::Instant::now();
        let ran = unsafe {
            (|| -> windows::core::Result<u64> {
                allocator.Reset()?;
                list.Reset(&allocator, None)?;
                for (shadow, lo, hi, at) in &pieces {
                    list.CopyBufferRegion(&buffer, *at, &shadow.buffer, *lo as u64, (*hi - *lo) as u64);
                }
                list.Close()?;
                let lists = [Some(list.cast::<ID3D12CommandList>()?)];
                let order = QUEUE_ORDER.lock().unwrap_or_else(|e| e.into_inner());
                let graphics = &self.queues[crate::queues::GRAPHICS];
                self.order(
                    crate::queues::GRAPHICS,
                    self.signalled[crate::queues::COMPUTE].load(Ordering::Acquire),
                    crate::queues::WHY_SEND,
                );
                graphics.ExecuteCommandLists(&lists);
                graphics.Signal(&fence, sent)?;
                {
                    let mut mark = RELAY_FETCH.lock().unwrap_or_else(|e| e.into_inner());
                    let told = mark.as_ref().map_or(0, |m| m.told);
                    *mark = Some(FetchMark { fence: fence.clone(), value: sent, told });
                }
                let after = *order;
                drop(order);
                self.card_sent(crate::queues::GRAPHICS);
                fence.SetEventOnCompletion(sent, event)?;
                let waiting = jaxe_tracy::zone!("wait: the card (card copies fetched)");
                WaitForSingleObject(event, INFINITE);
                drop(waiting);
                Ok(after)
            })()
        };
        let after = match ran {
            Ok(after) => after,
            Err(e) => fail(format_args!("what shaders wrote to the card's memory could not be fetched ({e})")),
        };
        if inflight_fetch()
            && after > 1
            && let Some(inflight) = CARD_WORK.lock().unwrap_or_else(|e| e.into_inner()).as_mut().and_then(|w| w.inflight.as_mut())
        {
            inflight.brought.extend(pieces.iter().map(|(shadow, lo, hi, _)| (shadow.clone(), *lo, *hi, after - 1)));
        }
        let us = waiting.elapsed().as_micros() as u64;
        RELAY_STATS[3].fetch_add(us, Ordering::Relaxed);
        {
            use crate::shadow::CARD_STATS;
            CARD_STATS[3].fetch_add(pieces.len() as u64, Ordering::Relaxed);
            CARD_STATS[4].fetch_add(total, Ordering::Relaxed);
            CARD_STATS[5].fetch_add(1, Ordering::Relaxed);
            CARD_STATS[6].fetch_add(us, Ordering::Relaxed);
        }
        for chunk in pieces.chunk_by(|a, b| std::sync::Arc::ptr_eq(&a.0, &b.0)) {
            chunk[0].0.opening(chunk.iter().map(|(_, lo, hi, _)| (*lo, *hi - *lo)));
        }
        let mut title = Vec::new();
        let mut written = 0;
        for (shadow, lo, hi, at) in &pieces {
            let gpu = unsafe { std::slice::from_raw_parts((data + *at as usize) as *const u8, hi - lo) };
            let merged = shadow.card_merge_relay(*lo, gpu, after, &mut title);
            written += merged;
        }
        COPY_BACK[1].fetch_add(written as u64, Ordering::Relaxed);
        let landed = plans.iter().map(|p| p.sent_as).max();
        crate::shadow::relay_fetched(fallback_fetched_mark(inflight_fetch(), after, landed));
    }

                                                                                                                                                                                   fn relay_card_inflight(&self, plans: &[&CardPlan]) -> bool {
        let _zone = jaxe_tracy::zone!("relay: card copies fetched in flight");
        use std::sync::Arc;
        type Piece = (Arc<crate::shadow::Shadow>, usize, usize, usize, u64);
        let mut pieces: Vec<Piece> = Vec::new();
        {
            let work = CARD_WORK.lock().unwrap_or_else(|e| e.into_inner());
            let Some(work) = work.as_ref() else {
                return false;
            };
            let Some(inflight) = &work.inflight else {
                return false;
            };
            let dwords = (work.differs.2 / 4) as usize;
            let (differs, table) = unsafe {
                (
                    std::slice::from_raw_parts(work.differs.1 as *const u32, dwords),
                    std::slice::from_raw_parts((inflight.table.1 as *const u32).add(1), dwords),
                )
            };
            let slots = inflight.fetched.2;
            for plan in plans {
                if plan.ranges.is_empty() {
                    continue;
                }
                if !plan.inflight || plan.ranges.iter().any(|r| !r.compared) {
                    return false;
                }
                let mut tickets: std::collections::HashMap<(usize, u32), u32> = std::collections::HashMap::new();
                let mut flags: Vec<(usize, u32, bool)> = Vec::new();
                for r in &plan.ranges {
                    let copy = Arc::as_ptr(&r.shadow) as usize;
                    for p in 0..r.span.pieces {
                        let at = (r.at + p) as usize;
                        let (Some(&flag), Some(&entry)) = (differs.get(at), table.get(at)) else {
                            return false;
                        };
                        if flag != 0 {
                            if entry == INFLIGHT_NONE {
                                return false;
                            }
                            if !inflight_gets_slot(entry, plan.inflight_landed, slots) {
                                INFLIGHT_STATS[2].fetch_add(1, Ordering::Relaxed);
                                return false;
                            }
                            tickets.insert((copy, r.span.first + p), entry);
                        }
                        flags.push((copy, r.span.first + p, flag != 0));
                    }
                }
                let fetched = flagged_pieces(&flags);
                let mut seen = std::collections::HashSet::new();
                for r in &plan.ranges {
                    let copy = Arc::as_ptr(&r.shadow) as usize;
                    for p in 0..r.span.pieces {
                        let piece = r.span.first + p;
                        if !fetched.contains(&(copy, piece)) {
                            continue;
                        }
                        let (lo, hi) = r.shadow.card_piece(&r.span, p);
                        if lo >= hi || !seen.insert((copy, lo, hi)) {
                            continue;
                        }
                        let from = inflight_piece_from(&r.span, p);
                        let Some(&k) = tickets.get(&(copy, piece)) else {
                            return false;
                        };
                        if lo < from || (hi - from) as u64 > INFLIGHT_SLOT {
                            return false;
                        }
                        let slot = inflight.fetched.1 + (k % slots) as usize * INFLIGHT_SLOT as usize;
                        let newer: Vec<(usize, usize)> = inflight
                            .brought
                            .iter()
                            .filter(|b| b.3 >= plan.sent_as && Arc::ptr_eq(&b.0, &r.shadow) && b.1 < hi && b.2 > lo)
                            .map(|b| (b.1, b.2))
                            .collect();
                        for (a, b) in crate::shadow::outside(lo, hi, newer) {
                            pieces.push((r.shadow.clone(), a, b, slot + (a - from), plan.sent_as));
                        }
                    }
                }
            }
        }
        let mut title = Vec::new();
        let (mut written, mut bytes) = (0, 0u64);
        for (shadow, lo, hi, at, after) in &pieces {
            let gpu = unsafe { std::slice::from_raw_parts(*at as *const u8, hi - lo) };
            written += shadow.card_merge_relay(*lo, gpu, *after, &mut title);
            bytes += (hi - lo) as u64;
        }
        for plan in plans {
            for r in &plan.ranges {
                crate::shadow::CARD_STATS[2].fetch_add(u64::from(r.span.pieces), Ordering::Relaxed);
            }
        }
        COPY_BACK[1].fetch_add(written as u64, Ordering::Relaxed);
        INFLIGHT_STATS[0].fetch_add(pieces.len() as u64, Ordering::Relaxed);
        INFLIGHT_STATS[1].fetch_add(bytes, Ordering::Relaxed);
        if let Some(last) = plans.iter().map(|p| p.sent_as).max() {
            crate::shadow::relay_fetched(last);
        }
        true
    }

                                            fn relay_land(&self, items: Vec<Late>, fetch: &mut Option<RelayFetch>) {
        let _zone = jaxe_tracy::zone!("relay: land flights");
        let landing = std::time::Instant::now();
        let _phase = crate::vmcalls::enter(crate::vmcalls::Phase::RelayLand);
        {
            let flights: Vec<&Flight> = items
                .iter()
                .filter_map(|l| match l {
                    Late::Run(flight) => Some(flight),
                    _ => None,
                })
                .collect();
            if !flights.is_empty() {
                if unsafe { self.device.GetDeviceRemovedReason() }.is_err() {
                    say_flights(&flights, "landing at the removal", 3, true);
                    let runs: Vec<&HostList> = flights.iter().flat_map(|f| f.order.iter().map(|&i| f.lists[i].host())).collect();
                    fail(format_args!(
                        "host GPU device removed after {} submissions sent ahead of {} lists{}{}",
                        flights.len(),
                        runs.len(),
                        self.removal_data(&runs),
                        last_notes(&runs)
                    ));
                }
                let plans: Vec<&CardPlan> = flights.iter().filter_map(|f| f.card.as_ref()).collect();
                self.relay_card_back(&plans, fetch);
                let mut back: Vec<Declared> = Vec::new();
                for flight in &flights {
                    for (shadow, ranges) in &flight.back {
                        match back.iter_mut().find(|(s, _)| std::sync::Arc::ptr_eq(s, shadow)) {
                            Some((_, all)) => {
                                for range in ranges {
                                    if !all.contains(range) {
                                        all.push(*range);
                                    }
                                }
                            }
                            None => back.push((shadow.clone(), ranges.clone())),
                        }
                    }
                }
                relay_hand_back(&back);
                for flight in &flights {
                    release(flight);
                }
                COPY_BACK[0].fetch_add(landing.elapsed().as_micros() as u64, Ordering::Relaxed);
                RELAY_STATS[0].fetch_add(1, Ordering::Relaxed);
                RELAY_STATS[1].fetch_add(flights.len() as u64, Ordering::Relaxed);
            }
        }
        let mut last = 0;
        let mut landed = Vec::new();
        for item in items {
            match item {
                Late::Run(mut flight) => {
                    last = flight.number;
                    for (run, &i) in flight.order.iter().enumerate() {
                        crate::cardzones::layers_landed(&mut flight.layers, run, flight.sent_at);
                        read_backs(flight.lists[i].host());
                        crate::cardzones::landed(flight.queue, flight.lists[i].host(), flight.sent_at);
                    }
                    crate::cardzones::layers_landed(&mut flight.layers, usize::MAX, flight.sent_at);
                    if let Some(card) = flight.card {
                        self.card_done(card);
                    }
                    landed.push((flight.lists, flight.order));
                }
                Late::Write(at, what, bytes, _) => what.write(at as *mut u8, bytes),
                Late::Signal(fence, value) => crate::fence::set(fence as crate::object::This, value),
            }
        }
        if last > 0 {
            FINISHED.store(last, Ordering::Release);
            presents_landed(last);
        }
        self.log_messages();
        {
            let mut line = line();
            let Line {
                line: items,
                written,
                by_copy,
                lists,
                settling,
                poke,
                landed: kept,
                in_hand,
                ..
            } = &mut *line;
            if !landed.is_empty() {
                let at = std::time::Instant::now();
                kept.extend(landed.into_iter().map(|(lists, order)| (at, lists, order)));
                let waiting: usize = kept.iter().map(|(_, lists, _)| lists.len()).sum();
                LAND_STATS[0].fetch_max(waiting as u64, Ordering::Relaxed);
            }
            in_hand.clear();
            written.clear();
            by_copy.clear();
            *lists = 0;
            let mut ranges = Vec::new();
            let mut copy_ranges = Vec::new();
            for item in items.iter() {
                if let Late::Run(flight) = item {
                    *lists += flight.order.len().max(1);
                    for (shadow, r) in &flight.back {
                        let owner = std::sync::Arc::as_ptr(shadow) as usize;
                        ranges.extend(r.iter().copied());
                        copy_ranges.extend(r.iter().map(|&(a, b)| (owner, a, b)));
                    }
                    ranges.extend(flight.backs.iter().copied());
                    copy_ranges.extend(flight.backs.iter().map(|&(a, b)| (0, a, b)));
                    for (owner, a, b) in closed_in_line(&flight.closed) {
                        ranges.push((a, b));
                        copy_ranges.push((owner, a, b));
                    }
                }
            }
            join_ranges(written, ranges);
            join_copy_ranges(by_copy, copy_ranges);
            in_air_changed(written, by_copy);
            *settling = false;
            *poke = true;
        }
        LINE_MOVED.notify_all();
        LINE_LANDED.notify_all();
        if last > 0 {
            bury(last);
        }
        RELAY_STATS[4].fetch_add(landing.elapsed().as_micros() as u64, Ordering::Relaxed);
    }

                                            fn card_back(
        &self,
        plan: &CardPlan,
        submitted: &mut [u64; 2],
        seen: &mut std::collections::HashSet<(usize, usize, usize)>,
    ) {
        let _zone = jaxe_tracy::zone!("card copies back");
        if plan.ranges.is_empty() {
            return;
        }
        let mut work = CARD_WORK.lock().unwrap_or_else(|e| e.into_inner());
        let Some(work) = work.as_mut() else {
            return;
        };
        let differs = unsafe { std::slice::from_raw_parts(work.differs.1 as *const u32, (work.differs.2 / 4) as usize) };
        let mut pieces: Vec<(usize, usize, usize, u64)> = Vec::new();
        let mut total = 0u64;
        for (i, r) in plan.ranges.iter().enumerate() {
            for p in 0..r.span.pieces {
                if r.compared && differs[(r.at + p) as usize] == 0 {
                    continue;
                }
                let (lo, hi) = r.shadow.card_piece(&r.span, p);
                if lo < hi && seen.insert((std::sync::Arc::as_ptr(&r.shadow) as usize, lo, hi)) {
                    pieces.push((i, lo, hi, total));
                    total += (hi - lo) as u64;
                }
            }
            crate::shadow::CARD_STATS[2].fetch_add(u64::from(r.span.pieces), Ordering::Relaxed);
        }
        let mut written = vec![0usize; plan.ranges.len()];
        if !pieces.is_empty() {
            if work.fetched.as_ref().is_none_or(|f| f.2 < total) {
                let size = total.next_multiple_of(16 << 20);
                work.fetched =
                    self.shared_buffer(Pool::ReadBack, size).map(|(buffer, data)| (buffer, data as usize, size));
            }
            let Some((fetched, data, _)) = &work.fetched else {
                fail(format_args!("no memory to fetch what shaders wrote to the card's memory ({total} bytes)"));
            };
            let waiting = std::time::Instant::now();
            let (allocator, list) = &work.fetch;
            let ran = unsafe {
                (|| -> windows::core::Result<()> {
                    allocator.Reset()?;
                    list.Reset(allocator, None)?;
                    for &(i, lo, hi, at) in &pieces {
                        list.CopyBufferRegion(fetched, at, &plan.ranges[i].shadow.buffer, lo as u64, (hi - lo) as u64);
                    }
                    list.Close()?;
                    self.queues[crate::queues::GRAPHICS].ExecuteCommandLists(&[Some(list.cast()?)]);
                    self.card_sent(crate::queues::GRAPHICS);
                    let value = self.signal(submitted, crate::queues::GRAPHICS)?;
                    self.fences[crate::queues::GRAPHICS].SetEventOnCompletion(value, self.event)?;
                    let was_working = working(false);
                    wait_card(self.event, "a submission waited for at once");
                    stood(waiting);
                    working(was_working);
                    Ok(())
                })()
            };
            if let Err(e) = ran {
                fail(format_args!("what shaders wrote to the card's memory could not be fetched ({e})"));
            }
            {
                use crate::shadow::CARD_STATS;
                CARD_STATS[3].fetch_add(pieces.len() as u64, Ordering::Relaxed);
                CARD_STATS[4].fetch_add(total, Ordering::Relaxed);
                CARD_STATS[5].fetch_add(1, Ordering::Relaxed);
                CARD_STATS[6].fetch_add(waiting.elapsed().as_micros() as u64, Ordering::Relaxed);
            }
            for chunk in pieces.chunk_by(|a, b| a.0 == b.0) {
                plan.ranges[chunk[0].0].shadow.opening(chunk.iter().map(|&(_, lo, hi, _)| (lo, hi - lo)));
            }
            let mut title = Vec::new();
            for &(i, lo, hi, at) in &pieces {
                let gpu = unsafe { std::slice::from_raw_parts((*data + at as usize) as *const u8, hi - lo) };
                let merged = plan.ranges[i].shadow.card_merge(lo, gpu, &mut title);
                written[i] += merged;
            }
        }
        for (r, written) in plan.ranges.iter().zip(written) {
            COPY_BACK[1].fetch_add(written as u64, Ordering::Relaxed);
            let (from, to) = r.declared;
            #[cfg(feature = "diagnostics")]
            crate::copystat::compared(from, to - from, written);
            let _ = (from, to);
        }
    }

              pub(crate) fn execute(&self, runs: &[&HostList]) {
        let _ = self.submit(runs, false, false, crate::queues::GRAPHICS, [0; 2]);
    }

                                       fn order(&self, queue: usize, value: u64, why: usize) -> bool {
        let mut waited = self.waited.lock().unwrap_or_else(|e| e.into_inner());
        if value <= waited[queue] || unsafe { self.fences[crate::queues::other(queue)].GetCompletedValue() } >= value {
            return false;
        }
        if let Err(e) = unsafe { self.queues[queue].Wait(&self.fences[crate::queues::other(queue)], value) } {
            fail(format_args!("a host queue could not be told to wait for the other ({e})"));
        }
        waited[queue] = value;
        crate::queues::waited(queue, why);
        crate::cardzones::behind(queue, crate::cardzones::WAIT_OTHER);
        if Self::card_clock_held_enabled()
            && let Some(clock) = self.card_clock()
        {
            let mut state = clock.state.lock().unwrap_or_else(|e| e.into_inner());
            let before = state.sent[queue];
            state.waits[queue].push_back((before, value));
            drop(state);
            clock.waits[queue].notify_one();
        }
        true
    }

              pub(crate) fn queue_clock(&self, queue: usize) -> Option<(u64, u64)> {
        let (mut card, mut ours) = (0, 0);
        unsafe {
            self.queues[queue].GetClockCalibration(&mut card, &mut ours).ok()?;
            Some((card, self.queues[queue].GetTimestampFrequency().ok()?))
        }
    }

              fn signal(&self, submitted: &mut [u64; 2], queue: usize) -> windows::core::Result<u64> {
        submitted[queue] += 1;
        let value = submitted[queue];
        unsafe { self.queues[queue].Signal(&self.fences[queue], value) }?;
        self.signalled[queue].store(value, Ordering::Release);
        Ok(value)
    }

                        fn send_lists(
        &self,
        submitted: &mut [u64; 2],
        queue: usize,
        lists: &[Option<ID3D12CommandList>],
    ) -> windows::core::Result<u64> {
        if !lists.is_empty() {
            crate::cardzones::sending(self, queue);
            unsafe { self.queues[queue].ExecuteCommandLists(lists) };
        }
        #[cfg(feature = "diagnostics")]
        {
            let other = crate::queues::other(queue);
            let waited = self.waited.lock().unwrap_or_else(|e| e.into_inner())[queue];
            let done = unsafe { self.fences[other].GetCompletedValue() };
            crate::queues::sent(queue, self.signalled[other].load(Ordering::Acquire) > waited.max(done));
        }
        #[cfg(not(feature = "diagnostics"))]
        crate::queues::sent(queue, false);
        self.signal(submitted, queue)
    }

                                            fn send_groups(
        &self,
        submitted: &mut [u64; 2],
        queue: usize,
        lists: &[Option<ID3D12CommandList>],
        ends: &[usize],
    ) -> windows::core::Result<(Vec<u64>, u64)> {
        let mut marks = Vec::with_capacity(ends.len());
        let mut start = 0;
        for &end in ends {
            crate::cardzones::sending(self, queue);
            unsafe { self.queues[queue].ExecuteCommandLists(&lists[start..end]) };
            marks.push(self.signal(submitted, queue)?);
            crate::queues::marked(queue);
            start = end;
        }
        let last = self.send_lists(submitted, queue, &lists[start..])?;
        Ok((marks, last))
    }

                             fn flights<R>(&self, of: usize, floor: u64, f: impl FnOnce(&[(u64, Option<&Touch>)], u64) -> R) -> Option<R> {
        let latest = self.signalled[of].load(Ordering::Acquire);
        let waited = self.waited.lock().unwrap_or_else(|e| e.into_inner())[crate::queues::other(of)];
        let done = unsafe { self.fences[of].GetCompletedValue() };
        let floor = floor.max(done);
        if latest <= floor {
            return None;
        }
        let line = line();
        let flights: Vec<(u64, Option<&Touch>)> = line
            .line
            .iter()
            .filter_map(|item| match item {
                Late::Run(flight) if flight.queue == of && flight.fence > floor => Some((flight.fence, flight.touch.as_deref())),
                _ => None,
            })
            .collect();
        if flights.is_empty() {
            return None;
        }
        Some(f(&flights, waited))
    }

                                       fn graphics_send(&self, kind: usize, touches: impl Fn(&Touch) -> bool) {
        self.sends_made.store(true, Ordering::Relaxed);
        let decided = self.flights(crate::queues::COMPUTE, 0, |flights, waited| {
            let mut latest = None;
            let mut named = false;
            for f in flights.iter().filter(|f| f.0 > waited) {
                latest = Some(f.0);
                if f.1.is_none_or(&touches) {
                    named = true;
                }
            }
            latest.map(|l| (l, named))
        });
        if let Some(Some((latest, named))) = decided {
            let why = if named { crate::queues::WHY_SEND } else { crate::queues::WHY_UNTOLD };
            if self.order(crate::queues::GRAPHICS, latest, why) && !named {
                crate::queues::untold_send(kind);
            }
        }
    }

                             fn sends_signal(&self, submitted: &mut [u64; 2], late: bool) {
        if !self.sends_made.swap(false, Ordering::Relaxed) || !late {
            return;
        }
        match self.signal(submitted, crate::queues::GRAPHICS) {
            Ok(value) => self.sends_at.store(value, Ordering::Release),
            Err(e) => fail(format_args!("the sends to the graphics queue could not be followed by a signal ({e})")),
        }
    }

                                            pub(crate) fn tiles_send(&self, unmaps: bool, send: impl FnOnce(&ID3D12CommandQueue)) {
        if unmaps {
            self.graphics_send(crate::queues::SEND_TILES, |_| false);
        } else {
            self.sends_made.store(true, Ordering::Relaxed);
        }
        crate::submitzones::host(|| send(&self.queues[crate::queues::GRAPHICS]));
    }

                   pub(crate) fn tiles_behind_copies(&self) {
        self.behind_copies(crate::queues::GRAPHICS);
    }

                             pub(crate) fn geometry_tiles_sent(&self) {
        let value = self.tiles_sent.load(Ordering::Relaxed) + 1;
        if let Err(e) = unsafe { self.queues[crate::queues::GRAPHICS].Signal(&self.tiles_fence, value) } {
            fail(format_args!("the tile mappings' fence could not be signalled on the graphics queue ({e})"));
        }
        self.tiles_sent.store(value, Ordering::Relaxed);
    }

                                                 fn copies_behind_tiles(&self) {
        let value = self.tiles_sent.load(Ordering::Relaxed);
        if value <= self.tiles_waited.load(Ordering::Relaxed) {
            return;
        }
        self.tiles_waited.store(value, Ordering::Relaxed);
        if unsafe { self.tiles_fence.GetCompletedValue() } >= value {
            return;
        }
        if let Err(e) = unsafe { self.copy_queue.Wait(&self.tiles_fence, value) } {
            fail(format_args!("the copy queue could not be told to wait for the tile mappings ({e})"));
        }
        crate::pieces::copies_waited();
    }

                             fn title_ordered(&self, queue: usize, after: [u64; 2]) -> u64 {
        let other = after[crate::queues::other(queue)];
        self.ordered[queue].fetch_max(other, Ordering::AcqRel).max(other)
    }

                                            fn graphics_lists(&self, g: &Touch, floor: u64) {
        use crate::queues::{COMPUTE, GRAPHICS};
        let Some((shared, untold)) =
            self.flights(COMPUTE, floor, |flights, waited| across(GRAPHICS, g, flights, waited, floor))
        else {
            return;
        };
        self.order(GRAPHICS, shared, crate::queues::WHY_SHARED);
        if let Some((latest, found)) = untold {
            let waited = self.order(GRAPHICS, latest, crate::queues::WHY_UNTOLD);
            crate::queues::untold_textures(GRAPHICS, found, waited);
        }
    }

                                                                                                        fn compute_lists(&self, c: &Touch, title: u64, floor: u64, setup: bool) {
        use crate::queues::{COMPUTE, GRAPHICS};
        let mut need = (title, crate::queues::WHY_TITLE);
        let mut raise = |value: u64, why: usize| {
            if value > need.0 {
                need = (value, why);
            }
        };
        if setup {
            raise(self.signalled[GRAPHICS].load(Ordering::Acquire), crate::queues::WHY_SETUP);
        }
        raise(self.sends_at.load(Ordering::Acquire), crate::queues::WHY_SEND);
        let mut found = [0; 2];
        if let Some((shared, untold)) = self.flights(GRAPHICS, floor, |flights, waited| across(COMPUTE, c, flights, waited, floor)) {
            raise(shared, crate::queues::WHY_SHARED);
            if let Some((latest, textures)) = untold {
                raise(latest, crate::queues::WHY_UNTOLD);
                found = textures;
            }
        }
        let (value, why) = need;
        let waited = self.order(COMPUTE, value, why) && why == crate::queues::WHY_UNTOLD;
        if found != [0; 2] {
            crate::queues::untold_textures(COMPUTE, found, waited);
        }
    }

                                       fn behind_fetch(&self) {
        let mark = {
            let mut mark = RELAY_FETCH.lock().unwrap_or_else(|e| e.into_inner());
            match mark.as_mut() {
                Some(m) if m.told < m.value => {
                    m.told = m.value;
                    Some((m.fence.clone(), m.value))
                }
                _ => None,
            }
        };
        let Some((fence, value)) = mark else { return };
        if unsafe { fence.GetCompletedValue() } >= value {
            return;
        }
        if let Err(e) = unsafe { self.queues[crate::queues::COMPUTE].Wait(&fence, value) } {
            fail(format_args!("the compute queue could not be told to wait for the relay's fetch ({e})"));
        }
        crate::queues::waited(crate::queues::COMPUTE, crate::queues::WHY_FETCH);
        crate::cardzones::behind(crate::queues::COMPUTE, crate::cardzones::WAIT_FETCH);
    }

                                                 pub(crate) fn execute_late(&self, lists: Vec<crate::list::Detached>, order: Vec<usize>, queue: usize, after: [u64; 2]) {
        if order.is_empty() {
            crate::list::recycle(lists, &order);
            return;
        }
        let _zones = crate::submitzones::enter(crate::submitzones::Place::Join);
        late_threads();
        let sent = {
            let runs: Vec<&HostList> = order.iter().map(|&i| lists[i].host()).collect();
            self.submit(&runs, true, false, queue, after)
        };
        let Some((submitted, sent)) = sent else {
            crate::list::recycle(lists, &order);
            return;
        };
        let most = {
            let mut line = line();
            let Line { line: items, written, by_copy, lists: flying, .. } = &mut *line;
            join_ranges(
                written,
                sent.back
                    .iter()
                    .flat_map(|(_, ranges)| ranges.iter().copied())
                    .chain(sent.backs.iter().copied())
                    .chain(closed_in_line(&sent.closed).map(|(_, a, b)| (a, b))),
            );
            join_copy_ranges(
                by_copy,
                sent.back
                    .iter()
                    .flat_map(|(shadow, ranges)| {
                        let owner = std::sync::Arc::as_ptr(shadow) as usize;
                        ranges.iter().map(move |&(a, b)| (owner, a, b))
                    })
                    .chain(sent.backs.iter().map(|&(a, b)| (0, a, b)))
                    .chain(closed_in_line(&sent.closed)),
            );
            in_air_changed(written, by_copy);
            *flying += order.len();
            items.push(Late::Run(Flight {
                number: sent.number,
                queue: sent.queue,
                fence: sent.fence,
                lists,
                order,
                card: sent.card,
                back: sent.back,
                closed: sent.closed,
                backs: sent.backs,
                touch: sent.touch,
                layers: sent.layers,
                sent_at: sent.sent_at,
            }));
            items.extend(sent.writes.into_iter().map(|(at, what, bytes, mark)| Late::Write(at, what, bytes, mark)));
            *flying >= LATE_MOST
        };
        LATE_STATS[0].fetch_add(1, Ordering::Relaxed);
        RELAY_MOVED.notify_one();
        crate::submitzones::to(crate::submitzones::Place::Most);
        if most {
            relay_wait(WHY_MOST, |line| line.lists < LATE_MOST);
        } else {
            LINE_MOVED.notify_one();
        }
        drop(submitted);
    }

                                  pub(crate) fn run_own(&self, list: &ID3D12GraphicsCommandList, fence: &ID3D12Fence, value: u64) -> windows::core::Result<()> {
        unsafe {
            self.queues[crate::queues::GRAPHICS].ExecuteCommandLists(&[Some(list.cast()?)]);
            self.queues[crate::queues::GRAPHICS].Signal(fence, value)?;
        }
        self.card_sent(crate::queues::GRAPHICS);
        Ok(())
    }

                             fn execute_own(&self, list: &HostList) -> u64 {
        late_threads();
        let Some((submitted, sent)) = self.submit(&[list], true, true, crate::queues::GRAPHICS, [0; 2]) else {
            return 0;
        };
        let number = sent.number;
        {
            let mut line = line();
            let Line { line: items, written, by_copy, lists: flying, .. } = &mut *line;
            join_ranges(
                written,
                sent.back
                    .iter()
                    .flat_map(|(_, ranges)| ranges.iter().copied())
                    .chain(sent.backs.iter().copied())
                    .chain(closed_in_line(&sent.closed).map(|(_, a, b)| (a, b))),
            );
            join_copy_ranges(
                by_copy,
                sent.back
                    .iter()
                    .flat_map(|(shadow, ranges)| {
                        let owner = std::sync::Arc::as_ptr(shadow) as usize;
                        ranges.iter().map(move |&(a, b)| (owner, a, b))
                    })
                    .chain(sent.backs.iter().map(|&(a, b)| (0, a, b)))
                    .chain(closed_in_line(&sent.closed)),
            );
            in_air_changed(written, by_copy);
            *flying += 1;
            items.push(Late::Run(Flight {
                number,
                queue: sent.queue,
                fence: sent.fence,
                lists: Vec::new(),
                order: Vec::new(),
                card: sent.card,
                back: sent.back,
                closed: sent.closed,
                backs: sent.backs,
                touch: sent.touch,
                layers: sent.layers,
                sent_at: sent.sent_at,
            }));
            items.extend(sent.writes.into_iter().map(|(at, what, bytes, mark)| Late::Write(at, what, bytes, mark)));
        }
        LATE_STATS[0].fetch_add(1, Ordering::Relaxed);
        LINE_MOVED.notify_one();
        RELAY_MOVED.notify_one();
        drop(submitted);
        number
    }

                                       fn settle(&self, _submitted: &mut [u64; 2], why: usize) {
        if !late() {
            return;
        }
        let _zone = jaxe_tracy::zone!("settle: every flight landed", "why {why}");
        let _phase = crate::vmcalls::enter(crate::vmcalls::Phase::RelayWait);
        relay_wait(why, |line| line.line.is_empty() && !line.settling);
    }

                             fn submit<'a>(
        &'a self,
        runs: &[&HostList],
        late: bool,
        own: bool,
        queue: usize,
        after: [u64; 2],
    ) -> Option<(std::sync::MutexGuard<'a, [u64; 2]>, Sent)> {
        let queue = if late { queue } else { crate::queues::GRAPHICS };
        #[cfg(feature = "diagnostics")]
        let _fed = crate::heapfeed::Submitting::to(queue);
        let _zones = crate::submitzones::submission();
        #[cfg(feature = "diagnostics")]
        let called = std::time::Instant::now();
        #[cfg(feature = "diagnostics")]
        crate::copystat::submission_begins();
        let _phase = crate::vmcalls::enter(crate::vmcalls::Phase::Begin);
        let mut submitted = self.submitted.lock().unwrap_or_else(|e| e.into_inner());
        #[cfg(feature = "diagnostics")]
        let locked = std::time::Instant::now();
        crate::submitzones::to(crate::submitzones::Place::Plan);
        let was_working = working(true);
        submitting(1, runs.len());
        if late {
            plan_card_order(runs);
        } else {
            PLANNED.with(|p| p.borrow_mut().clear());
        }
        crate::submitzones::to(crate::submitzones::Place::Blocked);
        if !late {
            self.settle(&mut submitted, WHY_SYNC);
        } else if let Some(why) = late_blocked(runs) {
            if why == WHY_READ {
                #[cfg(feature = "diagnostics")]
                let read_settle = ReadSettle::begin(runs);
                relay_wait(why, |line| blocked_by(&line.written, &line.by_copy, runs, false).is_none());
                #[cfg(feature = "diagnostics")]
                read_settle.end();
            } else {
                self.settle(&mut submitted, why);
            }
        }
        crate::submitzones::to(crate::submitzones::Place::Sweep);
        tick();
        let behind = late && flying();
        static SWEPT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        if !behind {
            sweep();
            reclaim_pool_views();
            SWEPT.store(now_ms(), Ordering::Relaxed);
        } else if now_ms() > SWEPT.load(Ordering::Relaxed) + sweep_settle_ms() {
            #[cfg(feature = "diagnostics")]
            let waiting = std::time::Instant::now();
            self.settle(&mut submitted, WHY_SYNC);
            #[cfg(feature = "diagnostics")]
            {
                READ_SETTLES[6].fetch_add(1, Ordering::Relaxed);
                READ_SETTLES[7].fetch_add(waiting.elapsed().as_micros() as u64, Ordering::Relaxed);
            }
            sweep();
            SWEPT.store(now_ms(), Ordering::Relaxed);
        } else {
            crate::pipeline::save_lists_soon();
        }
        crate::submitzones::to(crate::submitzones::Place::Begin);
        let behind = late && flying();
        crate::descriptor::make_waiting();
        crate::slotfree::send();
        let this_submission = STARTED.fetch_add(1, Ordering::AcqRel) + 1;
        if queue == crate::queues::GRAPHICS {
            self.order(crate::queues::GRAPHICS, after[crate::queues::COMPUTE], crate::queues::WHY_TITLE);
        }
        let floor = self.title_ordered(queue, after);
        crate::queues::submitted(queue);
        let setup = runs.iter().any(|r| r.repeat().syncs);
        for r in runs {
            let repeat = r.repeat();
            if repeat.again {
                crate::queues::repeated(queue, repeat.syncs, repeat.worked);
            }
        }
        if setup && queue == crate::queues::GRAPHICS {
            self.order(crate::queues::GRAPHICS, submitted[crate::queues::COMPUTE], crate::queues::WHY_SETUP);
        }
        self.object_send(this_submission);
        crate::shadow::preparing(this_submission);
        let started = std::time::Instant::now();
        #[cfg(feature = "diagnostics")]
        let (lock, before) = ((locked - called).as_micros() as u64, (started - locked).as_micros() as u64);
        #[cfg(feature = "diagnostics")]
        crate::copystat::add(crate::copystat::C::Submissions, 1);
        let mut lists: Vec<Option<ID3D12CommandList>> = Vec::with_capacity(2 * runs.len());
        let mut firsts = Vec::with_capacity(runs.len());
        thread_local! {
            static BATCH_SCRATCH: std::cell::RefCell<Batch> = std::cell::RefCell::new(Batch::default());
        }
        let mut batch = BATCH_SCRATCH.with_borrow_mut(std::mem::take);
        batch.index.clear();
        batch.refreshes.clear();
        let mut settled = std::time::Duration::ZERO;
        crate::submitzones::to(crate::submitzones::Place::AskOnce);
        crate::vmcalls::set(crate::vmcalls::Phase::AskOnce);
        ASK_SCRATCH.with(|ask_cell| {
            let (spans, ranges) = &mut *ask_cell.borrow_mut();
            spans.clear();
            ranges.clear();
            let mut add_span = |shadow: &std::sync::Arc<crate::shadow::Shadow>, a: usize, b: usize| {
                let span = spans.entry(std::sync::Arc::as_ptr(shadow) as usize).or_insert((a, b));
                *span = (span.0.min(a), span.1.max(b));
            };
            for list in runs {
                for step in &list.deferred().copies {
                    if let Step::Refresh(shadow, address, len, _) = step
                        && !shadow.unwatched()
                    {
                        add_span(shadow, *address, *address + *len);
                    }
                }
            }
            PLANNED.with(|p| {
                let p = p.borrow();
                if p.is_empty() {
                    return;
                }
                for planned in p.values() {
                    match planned {
                        Planned::Copy(source, _, src, len, _) => {
                            if !source.unwatched() {
                                add_span(source, *src, *src + *len);
                            }
                        }
                        Planned::Refresh(pieces) => {
                            for (shadow, a, b) in pieces {
                                if !shadow.unwatched() {
                                    add_span(shadow, *a, *b);
                                }
                            }
                        }
                        Planned::Fill(shadow, _, _, _, _, from, to) => {
                            if !shadow.unwatched() {
                                add_span(shadow, *from, *to);
                            }
                        }
                        Planned::Wait(..) => {}
                    }
                }
            });
            ranges.extend(spans.values().copied());
            crate::watch::ask_once(ranges);
            if late && recheck_plan() && late_blocked(runs) == Some(WHY_READ) {
                let settling = std::time::Instant::now();
                {
                    let _phase = crate::vmcalls::enter(crate::vmcalls::Phase::RelayWait);
                    relay_wait(WHY_READ, |line| blocked_by(&line.written, &line.by_copy, runs, false).is_none());
                }
                let waited = settling.elapsed();
                CARD_ORDER[7].fetch_add(waited.as_micros() as u64, Ordering::Relaxed);
                settled += waited;
                crate::watch::ask_once(ranges);
            }
            if behind && stale_under_flights(runs) {
                let settling = std::time::Instant::now();
                self.settle(&mut submitted, WHY_STALE);
                settled += settling.elapsed();
                crate::watch::ask_once(ranges);
            }
        });
        crate::vmcalls::set(crate::vmcalls::Phase::Refresh);
        let mut noted = PreludeNotes::default();
        let mut ends: Vec<usize> = Vec::new();
        let mut groups_of: Vec<usize> = Vec::with_capacity(runs.len());
        let mut waits: Vec<(usize, usize)> = Vec::new();
        for (i, list) in runs.iter().enumerate() {
            crate::submitzones::to(crate::submitzones::Place::Steps);
            waits.clear();
            PLANNED.with(|p| {
                let p = p.borrow();
                if p.is_empty() {
                    return;
                }
                waits.extend(p.values().filter_map(|v| match v {
                    &Planned::Wait(l, a, b) if l == i => Some((a, b)),
                    _ => None,
                }));
            });
            if !waits.is_empty() {
                let met = |line: &Line| waits.iter().any(|&(a, b)| touches(&line.written, a, b));
                if met(&line()) {
                    let waiting = std::time::Instant::now();
                    {
                        let _phase = crate::vmcalls::enter(crate::vmcalls::Phase::RelayWait);
                        relay_wait(WHY_READ, |line| !met(line));
                    }
                    let waited = waiting.elapsed();
                    FILL_LATE[1].fetch_add(1, Ordering::Relaxed);
                    FILL_LATE[2].fetch_add(waited.as_micros() as u64, Ordering::Relaxed);
                    settled += waited;
                }
            }
            PLANNED.with(|p| list.run_deferred(&mut batch, &p.borrow()));
            crate::submitzones::to(crate::submitzones::Place::Preludes);
            firsts.push(lists.len());
            let repeat = list.repeat();
            if repeat.again
                && repeat.syncs
                && let Some(sync) = self.sync_list(this_submission, list.kind)
            {
                lists.push(Some(sync));
            }
            if let Some(prelude) = list.prelude(&mut noted) {
                lists.push(Some(prelude));
            }
            crate::cardzones::layers_before(i, queue);
            if list.released() {
                crate::allocators::skipped();
            } else {
                #[cfg(feature = "diagnostics")]
                if list.untouched() {
                    crate::allocators::sent_untouched();
                }
                list.layouts_submitted();
                lists.push(list.list.cast().ok());
                crate::hudless::submitted(list.take_hudless());
            }
            groups_of.push(ends.len());
            if late && list.ends_at_write() {
                ends.push(lists.len());
            }
        }
        if !own {
            if let Some(behind) = crate::copyback::behind(self, runs, this_submission, &mut noted.moves) {
                lists.push(Some(behind));
            }
        }
        crate::submitzones::to(crate::submitzones::Place::Flush);
        batch.flush();
        BATCH_SCRATCH.with_borrow_mut(|slot| *slot = batch);
        crate::submitzones::to(crate::submitzones::Place::Snapshots);
        crate::watch::ask_once_end();
        crate::vmcalls::set(crate::vmcalls::Phase::Snapshot);
        {
            #[cfg(feature = "diagnostics")]
            let snapshots = std::time::Instant::now();
            crate::shadow::take_snapshots();
            #[cfg(feature = "diagnostics")]
            crate::copystat::add(crate::copystat::C::SnapshotUs, snapshots.elapsed().as_micros() as u64);
        }
        crate::vmcalls::set(crate::vmcalls::Phase::CardBefore);
        let flown = late;
        if flown && self.card_results_low() {
            let settling = std::time::Instant::now();
            self.settle(&mut submitted, WHY_MOST);
            settled += settling.elapsed();
        }
        crate::submitzones::to(crate::submitzones::Place::PiecesSend);
        self.pieces_send(this_submission);
        crate::submitzones::to(crate::submitzones::Place::TextureSend);
        self.texture_send(this_submission);
        if draw_fast() {
            thread_local! {
                static SENT_OBJECTS: std::cell::RefCell<FastSet<usize>> =
                    std::cell::RefCell::new(FastSet::default());
            }
            SENT_OBJECTS.with_borrow_mut(|sent_objects| {
                sent_objects.clear();
                for l in runs.iter() {
                    #[cfg(feature = "diagnostics")]
                    crate::barriers::submitted(l);
                    let used = l.take_open_uses();
                    for object in used.iter().filter(|o| o.in_class()) {
                        if !sent_objects.insert(std::sync::Arc::as_ptr(object) as usize) {
                            continue;
                        }
                        crate::bufobj::lock_event(object);
                        if matches!(crate::shadow::object_written(object), crate::bufobj::Closed::Sent) {
                            crate::bufobj::sent_at_submission(object.len as u64);
                        }
                    }
                    #[cfg(feature = "diagnostics")]
                    if !used.is_empty() {
                        crate::bufobj::submitting(used);
                    }
                }
                sent_objects.clear();
            });
        } else {
            let mut sent_objects = std::collections::HashSet::new();
            for l in runs.iter() {
                #[cfg(feature = "diagnostics")]
                crate::barriers::submitted(l);
                let used = l.take_open_uses();
                for object in used.iter().filter(|o| o.in_class()) {
                    if !sent_objects.insert(std::sync::Arc::as_ptr(object)) {
                        continue;
                    }
                    crate::bufobj::lock_event(object);
                    if matches!(crate::shadow::object_written(object), crate::bufobj::Closed::Sent) {
                        crate::bufobj::sent_at_submission(object.len as u64);
                    }
                }
                #[cfg(feature = "diagnostics")]
                if !used.is_empty() {
                    crate::bufobj::submitting(used);
                }
            }
        }
        #[cfg(feature = "diagnostics")]
        crate::bufobj::check::sweep();
        crate::submitzones::to(crate::submitzones::Place::SmallSend);
        let ts0 = std::time::Instant::now();
        if crate::shadow::owned_sends_waiting() {
            self.small_send(this_submission);
        }
        SMALL_PARTS[0].fetch_add(ts0.elapsed().as_micros() as u64, Ordering::Relaxed);
        let ts1 = std::time::Instant::now();
        if crate::heapfeed::queued() {
            crate::heapfeed::send(self, this_submission);
        }
        SMALL_PARTS[1].fetch_add(ts1.elapsed().as_micros() as u64, Ordering::Relaxed);
        let ts2 = std::time::Instant::now();
        crate::sparse::send(self);
        SMALL_PARTS[2].fetch_add(ts2.elapsed().as_micros() as u64, Ordering::Relaxed);
        crate::submitzones::to(crate::submitzones::Place::CardBefore);
        let card = self.card_before(runs, flown);
        if let Some(check) = card.as_ref().and_then(|c| c.check.clone()) {
            lists.push(Some(check));
        }
        self.sends_signal(&mut submitted, late);
        let prepared = std::time::Instant::now();
        let touch = late.then(|| Box::new(Touch::of(runs, card.as_ref(), &noted, submitted[queue])));
        if let Some(t) = &touch {
            if queue == crate::queues::GRAPHICS {
                self.graphics_lists(t, floor);
            } else {
                self.compute_lists(t, after[crate::queues::GRAPHICS], floor, setup);
            }
        }
        if late {
            crate::submitzones::to(crate::submitzones::Place::Execute);
            let signalled = crate::submitzones::host(|| {
                let _order = (queue == crate::queues::COMPUTE).then(|| {
                    let order = QUEUE_ORDER.lock().unwrap_or_else(|e| e.into_inner());
                    self.behind_fetch();
                    order
                });
                ends.retain(|&end| end < lists.len());
                self.behind_copies(queue);
                self.send_groups(&mut submitted, queue, &lists, &ends)
            });
            self.card_sent(queue);
            crate::submitzones::to(crate::submitzones::Place::After);
            let (marks, fence) = match signalled {
                Ok(sent) => sent,
                Err(e) => fail(format_args!("a submission sent ahead could not be followed by a signal ({e})")),
            };
            let back = declared_writes(runs);
            let closed = closed_ranges(runs);
            let mut backs: Vec<(usize, usize)> = Vec::new();
            for l in runs {
                for &(_, at, [row, rows, pitch]) in &l.deferred().backs {
                    if row > 0 && rows > 0 {
                        let span = rows.saturating_sub(1).saturating_mul(pitch).saturating_add(row);
                        backs.push((at, at.saturating_add(span)));
                    }
                }
            }
            let mut writes = Vec::new();
            for (l, &group) in runs.iter().zip(&groups_of) {
                let mark = marks.get(group).copied().unwrap_or(fence);
                writes.extend(l.deferred().writes.iter().map(|&(at, what, bytes)| (at, what, bytes, mark)));
            }
            SUBMISSION_US[0].fetch_add((prepared - started).saturating_sub(settled).as_micros() as u64, Ordering::Relaxed);
            submitting(0, 0);
            #[cfg(feature = "diagnostics")]
            crate::copystat::submission_ends(lock, before);
            let sent = Sent {
                number: this_submission,
                queue,
                fence,
                card,
                back,
                closed,
                backs,
                writes,
                touch,
                layers: crate::cardzones::layers_sent(runs.len(), queue),
                sent_at: crate::cardzones::sent_at(),
            };
            working(was_working);
            return Some((submitted, sent));
        }
        #[cfg(feature = "diagnostics")]
        let groups: Vec<&[Option<ID3D12CommandList>]> = if timing() {
            firsts
                .iter()
                .zip(firsts.iter().skip(1).chain([&lists.len()]))
                .map(|(&a, &b)| &lists[a..b])
                .collect()
        } else {
            vec![&lists[..]]
        };
        #[cfg(not(feature = "diagnostics"))]
        let groups = [&lists[..]];
        crate::submitzones::to(crate::submitzones::Place::Sync);
        submitting(2, runs.len());
        crate::vmcalls::set(crate::vmcalls::Phase::Card);
        self.behind_copies(crate::queues::GRAPHICS);
        for (i, group) in groups.iter().enumerate() {
            let _zone = jaxe_tracy::zone!("synchronous submission: run and wait");
            let started = std::time::Instant::now();
            unsafe {
                let waited = self.send_lists(&mut submitted, crate::queues::GRAPHICS, group).and_then(|value| {
                    self.card_sent(crate::queues::GRAPHICS);
                    self.fences[crate::queues::GRAPHICS].SetEventOnCompletion(value, self.event)
                });
                match waited {
                    Ok(()) => {
                        working(false);
                        #[cfg(feature = "diagnostics")]
                        let _waiting = crate::submitzones::within(crate::submitzones::Kind::Landings);
                        #[cfg(feature = "diagnostics")]
                        if WaitForSingleObject(self.event, 5000) == windows::Win32::Foundation::WAIT_TIMEOUT {
                            let held = if timing() { &runs[i..=i] } else { &runs[..] };
                            tracing::warn!(lists = held.len(), submission = this_submission, "host submission: not finished after 5 s; its lists follow");
                            for (n, run) in held.iter().enumerate() {
                                let pipelines = run.pipelines.lock().unwrap_or_else(|e| e.into_inner()).clone();
                                let notes = run.notes.lock().unwrap_or_else(|e| e.into_inner());
                                tracing::warn!("  unfinished list {n}: {} commands, pipelines {pipelines:?}", notes.len());
                                for note in notes.iter().take(400) {
                                    tracing::warn!("  unfinished list {n} command: {}", note.0.chars().take(6000).collect::<String>());
                                }
                            }
                            wait_long(self.event, "a host submission");
                            tracing::warn!(ms = started.elapsed().as_millis(), submission = this_submission, "host submission: finished after all");
                        }
                        #[cfg(not(feature = "diagnostics"))]
                        {
                            let _waiting = crate::submitzones::within(crate::submitzones::Kind::Landings);
                            WaitForSingleObject(self.event, INFINITE);
                        }
                        stood(started);
                        working(true);
                    }
                    Err(e) => fail(format_args!("a synchronous submission could not be sent and waited for ({e})")),
                }
            }
            #[cfg(feature = "diagnostics")]
            if timing() {
                let frequency = unsafe { self.queues[crate::queues::GRAPHICS].GetTimestampFrequency() }.unwrap_or(1);
                let mut timed = 0.0;
                for (ms, op) in runs[i].slowest(frequency, usize::MAX) {
                    timed += ms;
                    crate::copystat::command_took(&op, ms);
                }
                use crate::copystat::C;
                let outside = (started.elapsed().as_secs_f64() * 1e3 - timed).max(0.0);
                crate::copystat::add(C::TimedGroups, 1);
                crate::copystat::add(if i == 0 { C::TimedOutsideFirstUs } else { C::TimedOutsideUs }, (outside * 1e3) as u64);
                let notes = runs[i].notes.lock().unwrap_or_else(|e| e.into_inner()).len();
                crate::copystat::add(C::UntimedCommands, notes.saturating_sub(STAMPS as usize - 1) as u64);
            }
            #[cfg(feature = "diagnostics")]
            if timing() && started.elapsed() > std::time::Duration::from_millis(50) {
                let frequency = unsafe { self.queues[crate::queues::GRAPHICS].GetTimestampFrequency() }.unwrap_or(1);
                let commands = runs[i].notes.lock().unwrap_or_else(|e| e.into_inner()).len();
                tracing::debug!(ms = started.elapsed().as_millis(), commands, "host lists: a slow one (timing run)");
                for (ms, op) in runs[i].slowest(frequency, 6) {
                    tracing::debug!("  slow list command, {ms:.1} ms: {op}");
                }
            }
            let _ = (i, started);
        }
        let _ = &firsts;
        crate::cardzones::layers_unread();
        FINISHED.store(this_submission, Ordering::Release);
        let gpu = prepared.elapsed();
        SUBMISSION_US[0].fetch_add((prepared - started).as_micros() as u64, Ordering::Relaxed);
        SUBMISSION_US[1].fetch_add(gpu.as_micros() as u64, Ordering::Relaxed);
        #[cfg(feature = "diagnostics")]
        crate::copystat::card_waited(gpu.as_micros() as u64, || {
            let pipelines: std::collections::BTreeSet<String> = runs
                .iter()
                .flat_map(|l| l.pipelines.lock().unwrap_or_else(|e| e.into_inner()).clone())
                .collect();
            let text = format!("{} lists, pipelines {pipelines:?}", runs.len());
            text.chars().take(1200).collect()
        });
        if gpu > std::time::Duration::from_millis(250) {
            let pipelines: std::collections::BTreeSet<String> = runs
                .iter()
                .flat_map(|l| l.pipelines.lock().unwrap_or_else(|e| e.into_inner()).clone())
                .collect();
            tracing::warn!(ms = gpu.as_millis(), lists = runs.len(), ?pipelines, "host submission: slow, over 250 ms");
        }
        if unsafe { self.device.GetDeviceRemovedReason() }.is_err() {
            for (n, run) in runs.iter().enumerate() {
                let pipelines = run.pipelines.lock().unwrap_or_else(|e| e.into_inner()).clone();
                tracing::error!("the submission at the removal, list {n} of {}: pipelines {pipelines:?}", runs.len());
            }
            fail(format_args!(
                "host GPU device removed after a submission of {} lists{}{}",
                runs.len(),
                self.removal_data(runs),
                last_notes(runs)
            ));
        }
        submitting(3, runs.len());
        crate::vmcalls::set(crate::vmcalls::Phase::Back);
        let copying = std::time::Instant::now();
        if let Some(card) = &card {
            self.card_back(card, &mut submitted, &mut std::collections::HashSet::new());
        }
        let back = declared_writes(runs);
        hand_back(&back);
        if let Some(card) = card {
            self.card_done(card);
        }
        #[cfg(feature = "diagnostics")]
        if !back.is_empty() {
            crate::copystat::add(crate::copystat::C::BackSubmissions, 1);
        }
        #[cfg(feature = "diagnostics")]
        if back.is_empty() && runs.iter().all(|l| l.deferred().writes.is_empty()) {
            use crate::copystat::{C, add};
            add(C::NothingBack, 1);
            add(C::NothingBackUs, gpu.as_micros() as u64);
        }
        COPY_BACK[0].fetch_add(copying.elapsed().as_micros() as u64, Ordering::Relaxed);
        for list in runs {
            read_backs(list);
            for &(at, what, bytes) in &list.deferred().writes {
                what.write(at as *mut u8, bytes);
            }
        }
        self.log_messages();
        submitting(0, 0);
        #[cfg(feature = "diagnostics")]
        crate::copystat::submission_ends(lock, before);
        if crate::host::late() {
            crate::shadow::relay_fetched(*QUEUE_ORDER.lock().unwrap_or_else(|e| e.into_inner()));
        }
        drop(submitted);
        bury(this_submission);
        working(was_working);
        None
    }

                                  fn removal_data(&self, runs: &[&HostList]) -> String {
        let Ok(dred) = self.device.cast::<ID3D12DeviceRemovedExtendedData1>() else {
            return if dred_on() { "; no device-removed data from this D3D12".to_owned() } else { String::new() };
        };
        let mut text = String::new();
        let mut fault_va = None;
        unsafe {
            if let Ok(fault) = dred.GetPageFaultAllocationOutput1()
                && fault.PageFaultVA != 0
            {
                let va = fault.PageFaultVA;
                fault_va = Some(va);
                text.push_str(&format!("; page fault at {va:#x}"));
                for (what, head) in [
                    ("inside", fault.pHeadExistingAllocationNode),
                    ("inside freed", fault.pHeadRecentFreedAllocationNode),
                ] {
                    let mut names = Vec::new();
                    let mut node = head;
                    while let Some(n) = node.as_ref()
                        && names.len() < 8
                    {
                        let name = if n.ObjectNameW.is_null() {
                            "unnamed".to_owned()
                        } else {
                            n.ObjectNameW.to_string().unwrap_or_default()
                        };
                        names.push(format!("{name} (type {})", n.AllocationType.0));
                        node = n.pNext;
                    }
                    if !names.is_empty() {
                        text.push_str(&format!("; {what} {names:?}"));
                    }
                }
                text.push_str(&crate::shadow::near(va));
                text.push_str(&crate::descriptor::host::near_heaps(va));
            }
            let crumbs = match dred.GetAutoBreadcrumbsOutput() {
                Ok(crumbs) => crumbs,
                Err(e) => {
                    text.push_str(&format!("; no breadcrumbs ({e})"));
                    return text;
                }
            };
            let mut progress = Vec::new();
            let mut node = crumbs.pHeadAutoBreadcrumbNode;
            while let Some(p) = node.as_ref() {
                let done = p.pLastBreadcrumbValue.as_ref().copied().unwrap_or(0);
                let ours = p.pCommandList.as_ref().map(|l| l.as_raw());
                let index = runs.iter().position(|r| Some(r.list.as_raw()) == ours);
                progress.push(format!("{done}/{} {index:?}", p.BreadcrumbCount));
                node = p.pNext;
            }
            text.push_str(&format!("; breadcrumbs (done/count, list) {progress:?}"));
            let mut plain = crumbs.pHeadAutoBreadcrumbNode;
            while let Some(p) = plain.as_ref() {
                let done = p.pLastBreadcrumbValue.as_ref().copied().unwrap_or(0);
                if done < p.BreadcrumbCount && !p.pCommandHistory.is_null() {
                    let history =
                        std::slice::from_raw_parts(p.pCommandHistory, p.BreadcrumbCount as usize);
                    text.push_str(&format!(
                        "; a list stopped at command {done} of {} (op {})",
                        p.BreadcrumbCount, history[done as usize].0
                    ));
                    let list = p.pCommandList.as_ref().map(|l| l.as_raw());
                    let run = runs.iter().find(|r| Some(r.list.as_raw()) == list);
                    let markers: Vec<(u32, String)> = run.map_or_else(Vec::new, |r| {
                        let notes = r.notes.lock().unwrap_or_else(|e| e.into_inner());
                        history
                            .iter()
                            .enumerate()
                            .filter(|(_, op)| **op == D3D12_AUTO_BREADCRUMB_OP_SETMARKER)
                            .zip(notes.iter())
                            .map(|((at, _), (note, range))| {
                                let place = fault_va.zip(*range).map(|(va, r)| fault_in(va, r));
                                (at as u32, format!("{note}{}", place.unwrap_or_default()))
                            })
                            .collect()
                    });
                    if done > 0 {
                        text.push_str(&in_flight(history, &markers, done as usize));
                    } else if let Some(r) = run {
                        let pipelines = r.pipelines.lock().unwrap_or_else(|e| e.into_inner());
                        text.push_str(&format!(", its pipelines {pipelines:?}"));
                    }
                }
                plain = p.pNext;
            }
        }
        text
    }

              pub(crate) fn log_messages(&self) -> Option<String> {
        let Some(queue) = &self.messages else {
            return None;
        };
        let mut first_error = None;
        unsafe {
            for i in 0..queue.GetNumStoredMessages() {
                let mut size = 0;
                if queue.GetMessage(i, None, &mut size).is_err() || size == 0 {
                    continue;
                }
                let mut buffer = vec![0u64; size.div_ceil(8)];
                let message = buffer.as_mut_ptr().cast::<D3D12_MESSAGE>();
                if queue.GetMessage(i, Some(message), &mut size).is_ok() {
                    let m = &*message;
                    let text = std::slice::from_raw_parts(m.pDescription, m.DescriptionByteLength);
                    let text = String::from_utf8_lossy(text);
                    let text = text.trim_end_matches('\0');
                    tracing::warn!(id = m.ID.0, severity = m.Severity.0, "D3D12 debug layer: {text}");
                    if m.Severity.0 <= D3D12_MESSAGE_SEVERITY_ERROR.0 && first_error.is_none() {
                        first_error = Some(text.to_owned());
                    }
                }
            }
            queue.ClearStoredMessages();
        }
        first_error
    }

              fn target_views(&self) -> (D3D12_CPU_DESCRIPTOR_HANDLE, D3D12_CPU_DESCRIPTOR_HANDLE) {
        TARGET_VIEWS.with(|views| {
            let views = views.get_or_init(|| {
                let heap = |kind, count| {
                    unsafe {
                        self.device.CreateDescriptorHeap::<ID3D12DescriptorHeap>(&D3D12_DESCRIPTOR_HEAP_DESC {
                            Type: kind,
                            NumDescriptors: count,
                            ..Default::default()
                        })
                    }
                    .unwrap_or_else(|e| fail(format_args!("no heap for a thread's target views ({e})")))
                };
                TargetViews {
                    rtvs: heap(D3D12_DESCRIPTOR_HEAP_TYPE_RTV, TARGET_SLOTS),
                    dsvs: heap(D3D12_DESCRIPTOR_HEAP_TYPE_DSV, 1),
                }
            });
            unsafe { (views.rtvs.GetCPUDescriptorHandleForHeapStart(), views.dsvs.GetCPUDescriptorHandleForHeapStart()) }
        })
    }

                        pub(crate) fn rtv(
        &self,
        slot: u32,
        resource: Option<&ID3D12Resource>,
        desc: Option<&D3D12_RENDER_TARGET_VIEW_DESC>,
    ) -> D3D12_CPU_DESCRIPTOR_HANDLE {
        debug_assert!(slot < TARGET_SLOTS, "render target slot {slot}");
        let slot = slot % TARGET_SLOTS;
        let resource = match (resource, desc) {
            (Some(texture), Some(d))
                if !crate::descriptor::host::in_texture(
                    texture,
                    &crate::descriptor::host::view_words(d),
                    2,
                    true,
                ) =>
            {
                None
            }
            _ => resource,
        };
        unsafe {
            let mut handle = self.target_views().0;
            handle.ptr += (slot * self.rtv_size) as usize;
            self.device
                .CreateRenderTargetView(resource, desc.map(|d| d as *const _), handle);
            handle
        }
    }

                   pub(crate) fn dsv(
        &self,
        resource: &ID3D12Resource,
        desc: Option<&D3D12_DEPTH_STENCIL_VIEW_DESC>,
    ) -> D3D12_CPU_DESCRIPTOR_HANDLE {
        unsafe {
            let handle = self.target_views().1;
            self.device
                .CreateDepthStencilView(resource, desc.map(|d| d as *const _), handle);
            handle
        }
    }
}

impl HostList {
         #[cfg(feature = "diagnostics")]
    fn stamps(&self) -> Option<&(ID3D12QueryHeap, ID3D12Resource)> {
        if !timing() {
            return None;
        }
        self.stamps
            .get_or_init(|| {
                let device = &host()?.device;
                let mut heap: Option<ID3D12QueryHeap> = None;
                let mut back: Option<ID3D12Resource> = None;
                let readback = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_READBACK, ..Default::default() };
                let desc = D3D12_RESOURCE_DESC {
                    Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
                    Width: u64::from(STAMPS) * 8,
                    Height: 1,
                    DepthOrArraySize: 1,
                    MipLevels: 1,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
                    ..Default::default()
                };
                unsafe {
                    device
                        .CreateQueryHeap(
                            &D3D12_QUERY_HEAP_DESC { Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP, Count: STAMPS, NodeMask: 0 },
                            &mut heap,
                        )
                        .ok()?;
                    device
                        .CreateCommittedResource(
                            &readback,
                            D3D12_HEAP_FLAG_NONE,
                            &desc,
                            D3D12_RESOURCE_STATE_COPY_DEST,
                            None,
                            &mut back,
                        )
                        .ok()?;
                }
                crate::hostmem::committed(Pool::Diagnostics, &readback, back.as_ref()?);
                Some((heap?, back?))
            })
            .as_ref()
    }

              #[cfg(feature = "diagnostics")]
    fn slowest(&self, frequency: u64, n: usize) -> Vec<(f64, String)> {
        let notes = self.notes.lock().unwrap_or_else(|e| e.into_inner());
        let (Some((_, back)), count) = (self.stamps(), notes.len().min(STAMPS as usize - 1)) else {
            return Vec::new();
        };
        let mut data = std::ptr::null_mut();
        let range = D3D12_RANGE { Begin: 0, End: (count + 1) * 8 };
        let stamps: Vec<u64> = unsafe {
            if back.Map(0, Some(&range), Some(&mut data)).is_err() {
                return Vec::new();
            }
            let s = std::slice::from_raw_parts(data.cast::<u64>(), count + 1).to_vec();
            back.Unmap(0, None);
            s
        };
        let mut times: Vec<(f64, String)> = (0..count)
            .map(|i| {
                let ticks = stamps[i + 1].saturating_sub(stamps[i]);
                let full = &notes[i].0;
                let mut text: String = full.chars().take(300).collect();
                if text.len() < full.len()
                    && let Some(at) = full.rfind(" {mem ")
                {
                    text.push_str(&full[at..]);
                }
                (ticks as f64 * 1e3 / frequency.max(1) as f64, text)
            })
            .collect();
        times.sort_by(|a, b| b.0.total_cmp(&a.0));
        times.truncate(n);
        times
    }

    pub(crate) fn close(&self) {
        crate::query::close(self);
        self.card_budget_out();
        self.deferred().at_close.run(true);
        self.own_back();
        crate::cardzones::close(self);
        #[cfg(feature = "diagnostics")]
        if let Some((heap, back)) = self.stamps() {
            let count = (self.notes.lock().unwrap_or_else(|e| e.into_inner()).len() as u32).min(STAMPS - 1);
            unsafe {
                self.list.EndQuery(heap, D3D12_QUERY_TYPE_TIMESTAMP, count);
                self.list.ResolveQueryData(heap, D3D12_QUERY_TYPE_TIMESTAMP, 0, count + 1, back, 0);
            }
        }
        if let Err(e) = unsafe { self.list.Close() } {
            fail(format_args!(
                "a host command list did not close ({e}): a command recorded into it was invalid"
            ));
        }
        self.closed_side(LEASE_LIST);
    }

                        pub(crate) fn reset(&self) {
        #[cfg(feature = "diagnostics")]
        let started = std::time::Instant::now();
        self.clear();
        self.open();
        #[cfg(feature = "diagnostics")]
        crate::copystat::add(crate::copystat::C::ResetNs, started.elapsed().as_nanos() as u64);
    }

                   pub(crate) fn open(&self) {
        if let Err(e) = self.open_side(LEASE_LIST, &self.list) {
            fail(format_args!("a host command list did not reset ({e})"));
        }
    }

                             #[allow(dead_code)]
    pub(crate) fn release(&self) {
        self.clear();
        *self.leases.lock().unwrap_or_else(|e| e.into_inner()) = [None, None, None];
    }

              pub(crate) fn release_batched(
        &self,
        chunks_out: &mut ScratchChunks,
        leases_out: &mut Vec<crate::allocators::Lease>,
    ) -> u64 {
        let kept_bytes = self.clear_inner(Some(&mut chunks_out.0));
        let mut leases = self.leases.lock().unwrap_or_else(|e| e.into_inner());
        for slot in leases.iter_mut() {
            if let Some(lease) = slot.take() {
                leases_out.push(lease);
            }
        }
        kept_bytes
    }

                   pub(crate) fn released(&self) -> bool {
        self.leases.lock().unwrap_or_else(|e| e.into_inner())[LEASE_LIST].is_none()
    }

                        fn open_side(&self, side: usize, list: &ID3D12GraphicsCommandList) -> windows::core::Result<()> {
        let mut leases = self.leases.lock().unwrap_or_else(|e| e.into_inner());
        leases[side] = None;
        let lease = crate::submitzones::host(|| crate::allocators::open(self.kind, list))?;
        leases[side] = Some(lease);
        Ok(())
    }

         fn closed_side(&self, side: usize) {
        if let Some(lease) = &self.leases.lock().unwrap_or_else(|e| e.into_inner())[side] {
            lease.closed();
        }
    }

              fn clear(&self) {
        let _ = self.clear_inner(None);
    }

    fn clear_inner(&self, chunks_out: Option<&mut Vec<(Chunk, u64)>>) -> u64 {
        self._alive.used();
        self.id.store(fresh_id(), Ordering::Relaxed);
        {
            let mut deferred = self.deferred();
            deferred.clear();
            for held in &self.held_lately {
                held.store(0, Ordering::Relaxed);
            }
        }
        #[cfg(feature = "diagnostics")]
        crate::texlevels::reset(std::ptr::from_ref(self) as usize);
        crate::query::reset(self);
        self.zones.reset();
        let dirty = self.dirty.swap(0, Ordering::AcqRel);
        if dirty & (1 << 0) != 0 {
            self.named.lock().unwrap_or_else(|e| e.into_inner()).clear();
        }
        if dirty & (1 << 1) != 0 {
            self.entries.lock().unwrap_or_else(|e| e.into_inner()).clear();
        }
        if dirty & (1 << 2) != 0 {
            self.away.lock().unwrap_or_else(|e| e.into_inner()).clear();
        }
        if dirty & (1 << 3) != 0 {
            self.twins.lock().unwrap_or_else(|e| e.into_inner()).clear();
        }
        self.pass_state.store(false, Ordering::Relaxed);
        if dirty & (1 << 4) != 0 {
            self.pipelines.lock().unwrap_or_else(|e| e.into_inner()).clear();
        }
        if dirty & (1 << 5) != 0 {
            self.card_reads.lock().unwrap_or_else(|e| e.into_inner()).clear();
        }
        self.repeat.store(0, Ordering::Relaxed);
        self.hudless.store(0, Ordering::Relaxed);
        if dirty & (1 << 6) != 0
            && let Some(c) = self.card_constants.lock().unwrap_or_else(|e| e.into_inner()).as_mut()
        {
            (c.1, c.2) = (0, false);
        }
        if dirty & (1 << 7) != 0 {
            self.notes.lock().unwrap_or_else(|e| e.into_inner()).clear();
        }
        let mut scratch = self.scratch.lock().unwrap_or_else(|e| e.into_inner());
        (scratch.current, scratch.used) = (0, 0);
        let kept_bytes: u64 = scratch.chunks.iter().map(|c| c.1).sum();
        match chunks_out {
            Some(out) => out.append(&mut scratch.chunks),
            None => give_chunks(std::mem::take(&mut scratch.chunks)),
        }
        kept_bytes
    }

                                                                               #[cfg_attr(feature = "diagnostics", track_caller)]
    pub(crate) fn uses(&self, resource: crate::object::This, copy: &std::sync::Arc<crate::resource::HostTexture>, wanted: u32) -> bool {
        let legal = legal_for(copy.flags(), wanted);
        if copy.rest().is_some() {
            self.own_use(copy, wanted);
        }
        if crate::copyback::writes(legal) {
            self.deferred().wrote.entry(resource as usize).or_insert_with(|| copy.clone());
            #[cfg(feature = "diagnostics")]
            copy.note_list_write();
        }
        let write = wanted & WRITE_STATES != 0;
        let class = use_class(wanted);
        let (before, _new) = {
            self.dirty.fetch_or(1 << 0, Ordering::Relaxed);
            let mut named = self.named.lock().unwrap_or_else(|e| e.into_inner());
            let n = named.entry(std::sync::Arc::as_ptr(copy) as usize).or_insert_with(|| Named::of(copy));
            let before = std::mem::replace(&mut n.last, class);
            if before != class {
                n.seen = 0;
            }
            let new = n.seen & wanted != wanted || wanted == 0 && before != class;
            n.seen |= wanted;
            n.write |= write;
            (before, new)
        };
        #[cfg(feature = "diagnostics")]
        if _new && copy.rest().is_none() {
            const UNORDERED_ACCESS: u32 = 0x8;
            let needed = if wanted == UNORDERED_ACCESS { wanted } else { legal };
            crate::barriers::used(self, resource as usize, needed, std::panic::Location::caller());
        }
        if before == class {
            return false;
        }
        self.uses_changed.fetch_add(1, Ordering::Relaxed);
        if write && before != 0 {
            self.texture_writes.fetch_add(1, Ordering::Relaxed);
        }
        true
    }

                             pub(crate) fn texture_writes(&self) -> u64 {
        self.texture_writes.load(Ordering::Relaxed)
    }

              #[cfg(feature = "diagnostics")]
    pub(crate) fn last_use(&self, copy: &std::sync::Arc<crate::resource::HostTexture>) -> Option<u32> {
        let named = self.named.lock().unwrap_or_else(|e| e.into_inner());
        named.get(&(std::sync::Arc::as_ptr(copy) as usize)).map(|n| n.last).filter(|&last| last != 0)
    }

                   pub(crate) fn uses_key(&self) -> (u64, u64) {
        (self.id(), self.uses_changed.load(Ordering::Relaxed))
    }

                                       pub(crate) fn stated(&self, copy: &std::sync::Arc<crate::resource::HostTexture>, sub: [u32; 6], layout: u32, written: bool) {
        {
            self.dirty.fetch_or((1 << 0) | (1 << 1), Ordering::Relaxed);
            let mut named = self.named.lock().unwrap_or_else(|e| e.into_inner());
            named.entry(std::sync::Arc::as_ptr(copy) as usize).or_insert_with(|| Named::of(copy)).write |= written;
        }
        self.entries.lock().unwrap_or_else(|e| e.into_inner()).push((copy.clone(), sub, layout));
    }

                   fn layouts_submitted(&self) {
        for (copy, sub, layout) in self.entries.lock().unwrap_or_else(|e| e.into_inner()).iter() {
            copy.stated(*sub, *layout);
        }
    }

                             pub(crate) fn layout_now(&self, copy: &std::sync::Arc<crate::resource::HostTexture>) -> Option<u32> {
        if copy.shape() != [1, 1, 1] {
            return None;
        }
        self.layout_of_now(copy, 0)
    }

                   pub(crate) fn layout_of_now(&self, copy: &std::sync::Arc<crate::resource::HostTexture>, subresource: u32) -> Option<u32> {
        let initial = copy.layout_of(subresource)?;
        let shape = copy.shape();
        let entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        let relevant = entries.iter().filter_map(|(held, sub, stated)| std::sync::Arc::ptr_eq(held, copy).then_some((*sub, *stated)));
        crate::barriers::resolve_subresource_layout(shape, initial, relevant, subresource)
    }

                             fn own_use(&self, copy: &std::sync::Arc<crate::resource::HostTexture>, wanted: u32) {
        let Some(rest) = copy.rest() else { return };
        let wanted = legal_for(copy.flags(), wanted);
        let to = if wanted & !rest == 0 { rest } else { wanted };
        let from = {
            self.dirty.fetch_or(1 << 2, Ordering::Relaxed);
            let mut away = self.away.lock().unwrap_or_else(|e| e.into_inner());
            let at = away.iter().position(|(c, _)| std::sync::Arc::ptr_eq(c, copy));
            let from = at.map_or(rest, |at| away[at].1);
            match at {
                _ if from == to => return,
                Some(at) if to == rest => drop(away.swap_remove(at)),
                Some(at) => away[at].1 = to,
                None => away.push((copy.clone(), to)),
            }
            from
        };
        let barrier = transition(&copy.texture, D3D12_RESOURCE_STATES(from as i32), D3D12_RESOURCE_STATES(to as i32));
        unsafe { self.list.ResourceBarrier(&[barrier]) };
    }

              fn own_back(&self) {
        let away = std::mem::take(&mut *self.away.lock().unwrap_or_else(|e| e.into_inner()));
        let barriers: Vec<D3D12_RESOURCE_BARRIER> = away
            .iter()
            .filter_map(|(copy, state)| {
                let rest = copy.rest()?;
                Some(transition(&copy.texture, D3D12_RESOURCE_STATES(*state as i32), D3D12_RESOURCE_STATES(rest as i32)))
            })
            .collect();
        if !barriers.is_empty() {
            unsafe { self.list.ResourceBarrier(&barriers) };
        }
    }

              pub(crate) fn holds_twin(&self, twin: &std::sync::Arc<crate::resource::Twin>) {
        self.dirty.fetch_or(1 << 3, Ordering::Relaxed);
        self.twins.lock().unwrap_or_else(|e| e.into_inner()).entry(std::sync::Arc::as_ptr(twin) as usize).or_insert_with(|| twin.clone());
    }

                                  fn twin_copy(
        &self,
        depth: &std::sync::Arc<crate::resource::HostTexture>,
        twin: &std::sync::Arc<crate::resource::Twin>,
        sub: [u32; 6],
        colour: bool,
    ) -> bool {
        const UNORDERED_ACCESS: u32 = 0x8;
        const COPY_DEST: u32 = 0x400;
        const COPY_SOURCE: u32 = 0x800;
        if twin.through.is_some() && sub != crate::barriers::WHOLE {
            #[cfg(feature = "diagnostics")]
            crate::barriers::stats::add(crate::barriers::stats::TWINS_NOT, 1);
            static SAID: std::sync::Once = std::sync::Once::new();
            SAID.call_once(|| {
                tracing::warn!(
                    ?sub,
                    "title barriers: one takes a range of a depth texture with a stencil plane into or out of \
                     unordered access; the planes' twins are copied whole, and this one is not (said once; counted)"
                );
            });
            return false;
        }
        self.holds_twin(twin);
        if !colour {
            self.dirty.fetch_or(1 << 0, Ordering::Relaxed);
            let mut named = self.named.lock().unwrap_or_else(|e| e.into_inner());
            named.entry(std::sync::Arc::as_ptr(depth) as usize).or_insert_with(|| Named::of(depth)).write = true;
        }
        crate::cardzones::own(self, "layer: depth textures and their twins");
        self.own_use(&twin.colour, if colour { COPY_DEST } else { COPY_SOURCE });
        record_twin_copy(&self.list, depth, twin, sub, colour);
        self.own_use(&twin.colour, UNORDERED_ACCESS);
        true
    }

                   pub(crate) fn twin_in(
        &self,
        depth: &std::sync::Arc<crate::resource::HostTexture>,
        twin: &std::sync::Arc<crate::resource::Twin>,
        sub: [u32; 6],
    ) {
        if self.twin_copy(depth, twin, sub, true) {
            #[cfg(feature = "diagnostics")]
            crate::barriers::stats::add(crate::barriers::stats::TWINS_IN, 1);
        }
    }

                                            pub(crate) fn twin_out(
        &self,
        depth: &std::sync::Arc<crate::resource::HostTexture>,
        twin: &std::sync::Arc<crate::resource::Twin>,
        sub: [u32; 6],
    ) {
        const UNORDERED_ACCESS: u32 = 0x8;
        const PIXEL_SHADER_RESOURCE: u32 = 0x80;
        if !self.twin_copy(depth, twin, sub, false) {
            return;
        }
        #[cfg(feature = "diagnostics")]
        crate::barriers::stats::add(crate::barriers::stats::TWINS_OUT, 1);
        let Some(plane) = &twin.plane else { return };
        crate::query::outside(self, || {
            let [write, back] = crate::barriers::depth_written(depth);
            crate::barriers::record_textures(&self.list, &[write]);
            self.own_use(plane, PIXEL_SHADER_RESOURCE);
            record_plane_pass(&self.list, &depth.texture, &plane.texture);
            self.own_use(plane, UNORDERED_ACCESS);
            crate::barriers::record_textures(&self.list, &[back]);
        });
        self.pass_state.store(true, Ordering::Relaxed);
    }

                        pub(crate) fn pass_state_left(&self) -> bool {
        self.pass_state.load(Ordering::Relaxed) && self.pass_state.swap(false, Ordering::Relaxed)
    }

                   fn prelude(&self, noted: &mut PreludeNotes) -> Option<ID3D12CommandList> {
        let _zone = jaxe_tracy::zone!("list prelude");
        let fills = std::mem::take(&mut *self.card_fills.lock().unwrap_or_else(|e| e.into_inner()));
        noted.read.extend(fills.iter().map(|(_, _, shadow, _, _)| std::sync::Arc::as_ptr(shadow) as usize));
        if fills.is_empty() {
            return None;
        }
        let Some(list) = self.prelude.get_or_init(|| host().and_then(|h| h.prelude_list(self.kind))).as_ref() else {
            fail(format_args!("no host list for a prelude"));
        };
        let recorded = unsafe {
            self.open_side(LEASE_PRELUDE, list).and_then(|()| {
                crate::cardzones::layer(list, false, "layer: preludes");
                FILL_LATE[5].fetch_add(1, Ordering::Relaxed);
                list.ResourceBarrier(&[D3D12_RESOURCE_BARRIER {
                    Type: D3D12_RESOURCE_BARRIER_TYPE_UAV,
                    ..Default::default()
                }]);
                let mut chunks: Vec<&ID3D12Resource> = Vec::new();
                for (chunk, at, shadow, from, len) in &fills {
                    list.CopyBufferRegion(chunk, *at, &shadow.buffer, *from, *len);
                    if !chunks.iter().any(|c| c.as_raw() == chunk.as_raw()) {
                        chunks.push(chunk);
                    }
                }
                let read: Vec<D3D12_RESOURCE_BARRIER> = chunks
                    .iter()
                    .map(|c| transition(c, D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_GENERIC_READ))
                    .collect();
                list.ResourceBarrier(&read);
                crate::cardzones::layer_close(list);
                list.Close()
            })
        };
        if let Err(e) = recorded {
            fail(format_args!("a host prelude did not record ({e})"));
        }
        self.closed_side(LEASE_PRELUDE);
        drop(fills);
        list.cast().ok()
    }

                        #[cfg(feature = "diagnostics")]
    pub(crate) fn note_op(&self, what: impl FnOnce() -> String) {
        self.note(what, None);
    }

              #[cfg(feature = "diagnostics")]
    pub(crate) fn note_read(&self, what: impl FnOnce() -> String, range: (u64, u64)) {
        self.note(what, Some(range));
    }

    #[cfg(feature = "diagnostics")]
    fn note(&self, what: impl FnOnce() -> String, range: Option<(u64, u64)>) {
        if !dred_on() {
            crate::capture::op(std::ptr::from_ref(self) as usize, what);
            return;
        }
        {
            let started = std::time::Instant::now();
            let at = self.notes.lock().unwrap_or_else(|e| e.into_inner()).len() as u32;
            if let Some((heap, _)) = self.stamps() && at < STAMPS - 1 {
                unsafe { self.list.EndQuery(heap, D3D12_QUERY_TYPE_TIMESTAMP, at) };
            }
            let what = what();
            crate::capture::op(std::ptr::from_ref(self) as usize, || what.clone());
            self.marker(what, range);
            crate::copystat::add(crate::copystat::C::NoteNs, started.elapsed().as_nanos() as u64);
        }
    }

                                  #[cfg(not(feature = "diagnostics"))]
    pub(crate) fn note_program(&self, what: impl FnOnce() -> String) {
        if dred_on() {
            self.marker(what(), None);
        }
    }

                   fn marker(&self, what: String, range: Option<(u64, u64)>) {
        let text: Vec<u16> = what.encode_utf16().chain([0]).collect();
        const UNICODE: u32 = 0;
        unsafe {
            self.list.SetMarker(UNICODE, Some(text.as_ptr().cast()), 2 * text.len() as u32)
        };
        self.dirty.fetch_or(1 << 7, Ordering::Relaxed);
        self.notes
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push((what, range));
    }

         pub(crate) fn mark(&self, repeat: Repeat) {
        let bits = u8::from(repeat.syncs) | (u8::from(repeat.again) << 1) | (u8::from(repeat.worked) << 2);
        self.repeat.store(bits, Ordering::Relaxed);
    }

         fn repeat(&self) -> Repeat {
        let bits = self.repeat.load(Ordering::Relaxed);
        Repeat { syncs: bits & 1 != 0, again: bits & 2 != 0, worked: bits & 4 != 0 }
    }

              pub(crate) fn mark_hudless(&self, id: u64) {
        self.hudless.store(id, Ordering::Relaxed);
    }

         pub(crate) fn hudless(&self) -> u64 {
        self.hudless.load(Ordering::Relaxed)
    }

         pub(crate) fn take_hudless(&self) -> u64 {
        self.hudless.swap(0, Ordering::Relaxed)
    }

                        pub(crate) fn untouched(&self) -> bool {
        {
            let deferred = self.deferred();
            if !(deferred.copies.is_empty()
                && deferred.uploads.is_empty()
                && deferred.kept.is_empty()
                && deferred.copies_held.is_empty()
                && deferred.held.is_empty()
                && deferred.textures.is_empty()
                && deferred.writes.is_empty()
                && deferred.backs.is_empty()
                && deferred.at_close.is_empty())
            {
                return false;
            }
        }
        self.named.lock().unwrap_or_else(|e| e.into_inner()).is_empty()
    }

         pub(crate) fn used_pipeline(&self, name: &str) {
        self.dirty.fetch_or(1 << 4, Ordering::Relaxed);
        let mut pipelines = self.pipelines.lock().unwrap_or_else(|e| e.into_inner());
        if !pipelines.contains(name) {
            pipelines.insert(name.to_owned());
        }
    }

    fn deferred(&self) -> std::sync::MutexGuard<'_, Deferred> {
        self.deferred.lock().unwrap_or_else(|e| e.into_inner())
    }

                                       pub(crate) fn defer_copy(&self, dst: *mut u8, src: *const u8, len: usize, from: StepFrom) {
        let mut deferred = self.deferred();
        deferred
            .copies
            .push(Step::Copy(dst as usize, src as usize, len, from));
        deferred.refreshed.clear();
        self.refresh_epoch.fetch_add(1, Ordering::Relaxed);
    }

                                                                     pub(crate) fn card_constants(&self, shadow: &crate::shadow::Shadow, address: u64, len: u64) -> Option<u64> {
        let (buffer, at) = self.card_constants_at(shadow, address, len)?;
        Some(unsafe { buffer.GetGPUVirtualAddress() } + at)
    }

                   pub(crate) fn card_constants_at(
        &self,
        shadow: &crate::shadow::Shadow,
        address: u64,
        len: u64,
    ) -> Option<(ID3D12Resource, u64)> {
        const SIZE: u64 = 1 << 20;
        let host = host()?;
        let offset = shadow.offset_in(address)?;
        if len == 0 || shadow.left(address) < len {
            return None;
        }
        let room = len.next_multiple_of(256);
        self.dirty.fetch_or(1 << 6, Ordering::Relaxed);
        let mut c = self.card_constants.lock().unwrap_or_else(|e| e.into_inner());
        if c.is_none() {
            let buffer = host.uav_buffer(Pool::Bind, SIZE)?;
            name(&buffer, || "list constants on the card".into());
            *c = Some((buffer, 0, false));
        }
        let (buffer, used, readable) = c.as_mut()?;
        let buffer: &ID3D12Resource = buffer;
        if *used + room > SIZE {
            return None;
        }
        let at = *used;
        *used += room;
        let constants = D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER
            | D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE
            | D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE;
        unsafe {
            let mut before = [D3D12_RESOURCE_BARRIER {
                Type: D3D12_RESOURCE_BARRIER_TYPE_UAV,
                ..Default::default()
            }, D3D12_RESOURCE_BARRIER::default()];
            let before_len = if *readable {
                before[1] = transition(buffer, constants, D3D12_RESOURCE_STATE_COPY_DEST);
                2
            } else {
                1
            };
            self.list.ResourceBarrier(&before[..before_len]);
            self.list.CopyBufferRegion(buffer, at, &shadow.buffer, offset, len);
            self.list.ResourceBarrier(&[transition(buffer, D3D12_RESOURCE_STATE_COPY_DEST, constants)]);
            *readable = true;
            self.dirty.fetch_or(1 << 5, Ordering::Relaxed);
            self.card_reads.lock().unwrap_or_else(|e| e.into_inner()).push((
                std::ptr::from_ref(shadow) as usize,
                address as usize,
                (address + len) as usize,
            ));
            Some((buffer.clone(), at))
        }
    }

                        fn copy_on_card(
        &self,
        source: &std::sync::Arc<crate::shadow::Shadow>,
        dest: &std::sync::Arc<crate::shadow::Shadow>,
        dst: usize,
        src: usize,
        len: usize,
        batch: &mut Batch,
    ) {
        let (Some(from), Some(to)) = (source.offset_in(src as u64), dest.offset_in(dst as u64)) else {
            return;
        };
        batch.add(source, src, len, Ask::sized(Who::Fill, len as u64));
        batch.add(dest, dst, len, Ask::sized(Who::Fill, len as u64));
        batch.flush_one(dest);
        {
            let _phase = crate::vmcalls::enter(crate::vmcalls::Phase::Declare);
            dest.writing(dst, len);
        }
        self.card_declared.lock().unwrap_or_else(|e| e.into_inner()).push((dest.clone(), dst, len));
        CARD_COPIES.with(|c| {
            c.borrow_mut().push(CardCopy {
                src: source.clone(),
                from,
                dst: dest.clone(),
                to,
                len: len as u64,
            })
        });
    }

              fn fill_chunk(&self, dst: usize, len: usize) -> Option<(ID3D12Resource, u64)> {
        let s = self.scratch.lock().unwrap_or_else(|e| e.into_inner());
        s.chunks
            .iter()
            .find(|(c, size)| c.card && c.data <= dst && dst + len <= c.data + *size as usize)
            .map(|(c, _)| (c.buffer.clone(), (dst - c.data) as u64))
    }

                             pub(crate) fn defer_fill(&self, dst: *mut u8, src: *const u8, len: usize, from: StepFrom) {
        let src = crate::pieces::readable(src as u64, len as u64, crate::pieces::Reader::Fill) as *const u8;
        let mut deferred = self.deferred();
        if deferred.at_close.hold(dst as usize, src as usize, len, from) {
            return;
        }
        deferred.copies.push(Step::Fill(dst as usize, src as usize, len, from));
    }

                   #[cfg(feature = "diagnostics")]
    pub(crate) fn heap_constants(&self, address: u64, size: u32, pipeline: usize) {
        self.deferred().heap_constants.note(address, size, pipeline);
    }

              #[cfg(feature = "diagnostics")]
    pub(crate) fn fed_read(&self, address: u64, len: u64, ask: crate::askwhy::Ask) {
        self.deferred().fed_reads.note(address, len, ask);
    }

                   pub(crate) fn defer_refresh(
        &self,
        shadow: &std::sync::Arc<crate::shadow::Shadow>,
        address: usize,
        len: usize,
        ask: Ask,
    ) {
        let mut deferred = self.deferred();
        let key = (std::sync::Arc::as_ptr(shadow) as usize, address, len);
        if deferred.refreshed.insert(key) {
            deferred
                .copies
                .push(Step::Refresh(shadow.clone(), address, len, ask));
        }
    }

                        pub(crate) fn defer_exact(
        &self,
        shadow: &std::sync::Arc<crate::shadow::Shadow>,
        address: usize,
        len: usize,
        ask: Ask,
    ) {
        let mut deferred = self.deferred();
        let key = (std::sync::Arc::as_ptr(shadow) as usize, address, len | 1 << 63);
        if deferred.refreshed.insert(key) {
            deferred.copies.push(Step::Exact(shadow.clone(), address, len, ask));
        }
    }

              pub(crate) fn defer_gpu_write(
        &self,
        shadow: &std::sync::Arc<crate::shadow::Shadow>,
        address: usize,
        len: usize,
    ) {
        let mut deferred = self.deferred();
        let idx = deferred.copies.len();
        deferred.copies.push(Step::GpuWrite(shadow.clone(), address, len));
        deferred.gpu_writes.push(idx);
    }

                        pub(crate) fn defer_read_back(&self, buffer: ID3D12Resource, dst: *mut u8, [row, rows, pitch]: [usize; 3]) {
        self.deferred().backs.push((buffer, dst as usize, [row, rows, pitch]));
    }

              pub(crate) fn wrote(&self) -> Vec<(usize, std::sync::Arc<crate::resource::HostTexture>)> {
        self.deferred().wrote.iter().map(|(&k, c)| (k, c.clone())).collect()
    }

                        pub(crate) fn record_behind(&self, record: impl FnOnce(&ID3D12GraphicsCommandList)) -> Option<ID3D12CommandList> {
        let list = self.behind.get_or_init(|| host().and_then(|h| h.prelude_list(self.kind))).as_ref()?;
        let recorded = unsafe {
            self.open_side(LEASE_BEHIND, list).and_then(|()| {
                crate::cardzones::layer(list, false, "layer: copies back behind the lists");
                record(list);
                crate::cardzones::layer_close(list);
                list.Close()
            })
        };
        if let Err(e) = recorded {
            fail(format_args!("a host list of texture copies back did not record ({e})"));
        }
        self.closed_side(LEASE_BEHIND);
        list.cast().ok()
    }

                   pub(crate) fn defer_texture_backs(&self, backs: Vec<crate::copyback::Back>) {
        self.deferred().texture_backs.extend(backs);
    }

                   pub(crate) fn note_readback(&self, shadow: &std::sync::Arc<crate::shadow::Shadow>, address: usize, len: usize) {
        let end = address.saturating_add(len);
        if address == end {
            return;
        }
        let mut d = self.deferred();
        match d.readbacks.iter_mut().find(|writes| std::sync::Arc::ptr_eq(&writes.shadow, shadow)) {
            Some(writes) => writes.insert(address, end),
            None => {
                d.readbacks.push(crate::copyback::readbacks::Writes {
                    shadow: shadow.clone(),
                    ranges: vec![(address, end)],
                });
            }
        }
    }

              pub(crate) fn readback_writes(&self) -> Vec<crate::copyback::readbacks::Writes> {
        self.deferred().readbacks.clone()
    }

              pub(crate) fn defer_readback_backs(&self, backs: Vec<crate::copyback::readbacks::Back>) {
        self.deferred().readback_backs.extend(backs);
    }

    #[cfg(test)]
    pub(crate) fn land_readbacks_for_test(&self) {
        read_backs(self);
    }

         pub(crate) fn defer_write(&self, dst: *mut u8, what: crate::queue::Written, bytes: usize) {
        self.deferred().writes.push((dst as usize, what, bytes));
    }

                   pub(crate) fn end_at_write(&self) {
        self.deferred().ends_at_write = true;
    }

         pub(crate) fn ends_at_write(&self) -> bool {
        self.deferred().ends_at_write
    }

                        pub(crate) fn upload_at(&self, host: &Host, size: u64) -> Option<(ID3D12Resource, u64, *mut u8)> {
        if size <= SCRATCH_CHUNK
            && let Some((buffer, offset, _, data)) = self.scratch_view(size)
        {
            return Some((buffer.to_owned(), offset, data));
        }
        let (buffer, data) = host.upload_buffer(Pool::Upload, size)?;
        name(&buffer, || format!("list upload {size:#x}"));
        self.deferred().hold_upload(buffer.clone(), size);
        Some((buffer, 0, data))
    }

              pub(crate) fn scratch(&self, len: u64) -> Option<(u64, *mut u8)> {
        self.scratch_at(len, false).map(|(_, gpu, data)| (gpu, data))
    }

                                                           #[allow(clippy::type_complexity)]
    pub(crate) fn scratch_view(&self, len: u64) -> Option<(windows::core::InterfaceRef<'_, ID3D12Resource>, u64, u64, *mut u8)> {
        let (place, gpu, data) = self.scratch_at(len, true)?;
        let (buffer, offset) = place?;
        Some((buffer, offset, gpu, data))
    }

              #[allow(clippy::type_complexity)]
    fn scratch_at(&self, len: u64, place: bool) -> Option<(Option<(windows::core::InterfaceRef<'_, ID3D12Resource>, u64)>, u64, *mut u8)> {
        let lent = |buffer: &ID3D12Resource| unsafe {
            windows::core::InterfaceRef::from_raw(std::ptr::NonNull::new_unchecked(buffer.as_raw()))
        };
        let host = host()?;
        let mut s = self.scratch.lock().unwrap_or_else(|e| e.into_inner());
        let len = len.max(1).next_multiple_of(256);
        if len > SCRATCH_CHUNK {
            let (buffer, data) = scratch_buffer(host, len)?;
            name(&buffer, || format!("list scratch {len:#x}"));
            let gpu = unsafe { buffer.GetGPUVirtualAddress() };
            let place = place.then(|| (lent(&buffer), 0));
            self.deferred().hold_upload(buffer, len);
            return Some((place, gpu, data));
        }
        while s.current < s.chunks.len() && s.used + len > s.chunks[s.current].1 {
            (s.current, s.used) = (s.current + 1, 0);
        }
        if s.current == s.chunks.len() {
            let size = if s.chunks.is_empty() && len <= SCRATCH_FIRST {
                SCRATCH_FIRST
            } else {
                SCRATCH_CHUNK
            };
            let chunk = take_chunk(host, size)?;
            s.chunks.push((chunk, size));
            s.used = 0;
        }
        let (data, gpu) = (s.chunks[s.current].0.data, s.chunks[s.current].0.gpu);
        let at = s.used;
        s.used += len;
        let place = place.then(|| (lent(&s.chunks[s.current].0.buffer), at));
        Some((place, gpu + at, (data + at as usize) as *mut u8))
    }

              #[allow(dead_code)]
    pub(crate) fn scratch_kept(&self) -> u64 {
        let scratch = self.scratch.lock().unwrap_or_else(|e| e.into_inner());
        scratch.chunks.iter().map(|c| c.1).sum()
    }

              pub(crate) fn budget(&self) -> Option<u64> {
        let (buffer, data) = self
            .budget
            .get_or_init(|| {
                let (b, d) = host()?.shared_buffer(Pool::Bind, 256)?;
                Some((b, d as usize))
            })
            .as_ref()?;
        let card = self.card_budget.get_or_init(|| self.make_card_budget()).as_ref();
        let mut deferred = self.deferred();
        if !deferred.budget_zeroed {
            deferred.budget_zeroed = true;
            let at = *data;
            deferred.copies.push(Step::Host(Box::new(move || unsafe {
                let words = at as *mut u32;
                let (largest, all) = (words.add(1).read_volatile(), words.add(2).read_volatile());
                MESH_GROUPS[0].fetch_max(u64::from(largest), Ordering::Relaxed);
                MESH_GROUPS[1].fetch_add(u64::from(all), Ordering::Relaxed);
                let spent = u64::from(words.read_volatile());
                BUDGET_SPENT[0].fetch_max(spent, Ordering::Relaxed);
                if spent >= 1 << 29 {
                    BUDGET_SPENT[1].fetch_add(1, Ordering::Relaxed);
                }
                for (k, note) in CLAMP_NOTES.iter().enumerate() {
                    note.fetch_add(u64::from(words.add(5 + k).read_volatile()), Ordering::Relaxed);
                }
                #[cfg(feature = "diagnostics")]
                {
                    let asked = &crate::indirect::EXEMPT_ASKED;
                    asked[0].fetch_add(u64::from(words.add(7).read_volatile()), Ordering::Relaxed);
                    asked[1].fetch_max(u64::from(words.add(8).read_volatile()), Ordering::Relaxed);
                    asked[2].fetch_max(u64::from(words.add(9).read_volatile()), Ordering::Relaxed);
                }
                for k in 0..10 {
                    words.add(k).write_volatile(0);
                }
            })));
            drop(deferred);
            if let Some(card) = card {
                self.zero_card_budget(card);
            }
        }
        Some(unsafe { card.unwrap_or(buffer).GetGPUVirtualAddress() })
    }

                        fn make_card_budget(&self) -> Option<ID3D12Resource> {
        if !draw_fast() {
            self.list.cast::<ID3D12GraphicsCommandList2>().ok()?;
        }
        let buffer = host()?.uav_buffer(Pool::Bind, 256)?;
        name(&buffer, || "indirect budget".to_owned());
        Some(buffer)
    }

                   fn zero_card_budget(&self, card: &ID3D12Resource) {
        let at = unsafe { card.GetGPUVirtualAddress() };
        let zeros = [0u64, 4, 8, 12, 16, 20, 24, 28, 32, 36].map(|offset| D3D12_WRITEBUFFERIMMEDIATE_PARAMETER {
            Dest: at + offset,
            Value: 0,
        });
        if draw_fast() {
            unsafe {
                self.list.ResourceBarrier(&[transition(
                    card,
                    D3D12_RESOURCE_STATE_COMMON,
                    D3D12_RESOURCE_STATE_COPY_DEST,
                )]);
                self.list7.WriteBufferImmediate(zeros.len() as u32, zeros.as_ptr(), None);
                self.list.ResourceBarrier(&[transition(
                    card,
                    D3D12_RESOURCE_STATE_COPY_DEST,
                    D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
                )]);
            }
            return;
        }
        let Ok(list2) = self.list.cast::<ID3D12GraphicsCommandList2>() else {
            return;
        };
        unsafe {
            self.list.ResourceBarrier(&[transition(
                card,
                D3D12_RESOURCE_STATE_COMMON,
                D3D12_RESOURCE_STATE_COPY_DEST,
            )]);
            list2.WriteBufferImmediate(zeros.len() as u32, zeros.as_ptr(), None);
            self.list.ResourceBarrier(&[transition(
                card,
                D3D12_RESOURCE_STATE_COPY_DEST,
                D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
            )]);
        }
    }

                   fn card_budget_out(&self) {
        if !self.deferred().budget_zeroed {
            return;
        }
        let (Some(Some(card)), Some(Some((mapped, _)))) =
            (self.card_budget.get(), self.budget.get())
        else {
            return;
        };
        unsafe {
            self.list.ResourceBarrier(&[transition(
                card,
                D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
                D3D12_RESOURCE_STATE_COPY_SOURCE,
            )]);
            self.list.CopyBufferRegion(mapped, 0, card, 0, 40);
            self.list.ResourceBarrier(&[transition(
                card,
                D3D12_RESOURCE_STATE_COPY_SOURCE,
                D3D12_RESOURCE_STATE_COMMON,
            )]);
        }
    }

                        pub(crate) fn indirect_scratch(&self, size: u64) -> Option<ID3D12Resource> {
        let needed = size.max(64 << 10);
        let mut slot = self.indirect_args.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((buffer, cap)) = &*slot
            && *cap >= needed
        {
            return Some(buffer.clone());
        }
        let prev = slot.as_ref().map_or(0, |(_, cap)| *cap);
        let alloc = prev
            .saturating_mul(2)
            .max(needed)
            .next_multiple_of(64 << 10);
        let host = host()?;
        let buffer = crate::heaps::buffer(
            &host.device,
            crate::heaps::Kind::Card,
            Pool::Bind,
            alloc,
            D3D12_RESOURCE_STATE_COMMON,
            D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
        )
        .or_else(|| host.uav_buffer(Pool::Bind, alloc))?;
        name(&buffer, || format!("indirect arguments {alloc:#x}"));
        let old = slot.replace((buffer.clone(), alloc));
        drop(slot);
        if let Some((old_buf, _)) = old {
            self.keep(&old_buf);
        }
        Some(buffer)
    }

                                       pub(crate) fn indirect_slot(&self, size: u64) -> Option<(ID3D12Resource, u64)> {
        let at = self.deferred().indirect_used;
        let buffer = self.indirect_scratch(at.checked_add(size)?)?;
        self.deferred().indirect_used = at + size;
        Some((buffer, at))
    }

                   pub(crate) fn note_open_use(&self, object: &std::sync::Arc<crate::bufobj::Object>) -> bool {
        let mut d = self.deferred();
        if d.open_uses.iter().any(|o| std::sync::Arc::ptr_eq(o, object)) {
            return false;
        }
        d.open_uses.push(object.clone());
        drop(d);
        #[cfg(feature = "diagnostics")]
        crate::bufobj::used_open(object);
        true
    }

                   #[cfg(feature = "diagnostics")]
    pub(crate) fn noted_open_use(&self, object: &std::sync::Arc<crate::bufobj::Object>) -> bool {
        self.deferred().open_uses.iter().any(|o| std::sync::Arc::ptr_eq(o, object))
    }

              pub(crate) fn take_open_uses(&self) -> Vec<std::sync::Arc<crate::bufobj::Object>> {
        std::mem::take(&mut self.deferred().open_uses)
    }

                   pub(crate) fn refresh_key(&self) -> (u64, u64) {
        (self.id(), self.refresh_epoch.load(Ordering::Relaxed))
    }

                   #[cfg(feature = "diagnostics")]
    pub(crate) fn refresh_asked(&self, shadow: &std::sync::Arc<crate::shadow::Shadow>, address: usize, len: usize) -> bool {
        self.deferred().refreshed.contains(&(std::sync::Arc::as_ptr(shadow) as usize, address, len))
    }

                                            pub(crate) fn hold_copy(&self, shadow: &std::sync::Arc<crate::shadow::Shadow>) -> bool {
        let copy = std::sync::Arc::as_ptr(shadow) as usize;
        let lately = &self.held_lately[(copy >> 6) % HELD_LATELY];
        let first = if lately.load(Ordering::Relaxed) == copy {
            false
        } else {
            let mut deferred = self.deferred();
            let first = match deferred.copies_held.entry(copy) {
                std::collections::hash_map::Entry::Vacant(v) => {
                    v.insert(shadow.clone());
                    true
                }
                std::collections::hash_map::Entry::Occupied(_) => false,
            };
            lately.store(copy, Ordering::Relaxed);
            first
        };
        #[cfg(feature = "diagnostics")]
        {
            use crate::descriptor::host::drawstat;
            drawstat::add(if first { drawstat::COPIES_HELD } else { drawstat::COPIES_HELD_AGAIN }, 1);
        }
        first
    }

         #[cfg(feature = "diagnostics")]
    pub(crate) fn holds_copy(&self, shadow: &std::sync::Arc<crate::shadow::Shadow>) -> bool {
        self.deferred().copies_held.contains_key(&(std::sync::Arc::as_ptr(shadow) as usize))
    }

         pub(crate) fn keep(&self, object: &impl Interface) {
        let mut deferred = self.deferred();
        if deferred.kept_ids.insert(object.as_raw() as usize)
            && let Ok(object) = object.cast::<windows::core::IUnknown>()
        {
            deferred.kept.push(object);
        }
    }

              pub(crate) fn keep_pair(&self, first: &impl Interface, second: &impl Interface) {
        let mut deferred = self.deferred();
        if deferred.kept_ids.insert(first.as_raw() as usize)
            && let Ok(object) = first.cast::<windows::core::IUnknown>()
        {
            deferred.kept.push(object);
        }
        if deferred.kept_ids.insert(second.as_raw() as usize)
            && let Ok(object) = second.cast::<windows::core::IUnknown>()
        {
            deferred.kept.push(object);
        }
    }

    #[cfg(test)]
    pub(crate) fn kept_for_test(&self, object: &impl Interface) -> bool {
        self.deferred().kept_ids.contains(&(object.as_raw() as usize))
    }

                   pub(crate) fn first(&self, id: usize) -> bool {
        self.deferred().kept_ids.insert(id)
    }

              pub(crate) fn hold(&self, thing: Box<dyn std::any::Any + Send>) {
        self.deferred().held.push(thing);
    }

         pub(crate) fn queries(&self) -> &crate::query::OnList {
        &self.queries
    }

         pub(crate) fn id(&self) -> u64 {
        self.id.load(Ordering::Relaxed)
    }

         #[cfg(feature = "diagnostics")]
    pub(crate) fn barrier_marks(&self) -> std::sync::MutexGuard<'_, crate::barriers::Marks> {
        self.barrier_marks.lock().unwrap_or_else(|e| e.into_inner())
    }

              pub(crate) fn first_use(&self, key: usize) -> bool {
        self.deferred().textures.insert(key)
    }

              pub(crate) fn defer(&self, work: impl Fn() + Send + 'static) {
        let mut deferred = self.deferred();
        deferred.copies.push(Step::Run(Box::new(work)));
        deferred.refreshed.clear();
        self.refresh_epoch.fetch_add(1, Ordering::Relaxed);
    }

         pub(crate) fn defer_host(&self, work: impl Fn() + Send + 'static) {
        self.deferred().copies.push(Step::Host(Box::new(work)));
    }

                   pub(crate) fn defer_host_read(&self, src: *const u8, len: usize, work: impl Fn() + Send + 'static) {
        self.deferred()
            .copies
            .push(Step::HostRead(src as usize, len, Box::new(work)));
    }

                   fn run_deferred(&self, batch: &mut Batch, planned: &FastMap<usize, Planned>) {
        #[cfg(feature = "diagnostics")]
        use crate::copystat::{C, add};
        let _zone = jaxe_tracy::zone!("steps of a list");
        #[cfg(feature = "diagnostics")]
        crate::texlevels::submitted(std::ptr::from_ref(self) as usize, started());
        {
            let mut deferred = self.deferred();
            deferred.at_close.run(false);
            #[cfg(feature = "diagnostics")]
            deferred.at_close.check();
            #[cfg(feature = "diagnostics")]
            deferred.heap_constants.take();
            #[cfg(feature = "diagnostics")]
            deferred.fed_reads.check();
        }
        #[cfg(feature = "diagnostics")]
        crate::passrec::submitted(self);
        self.card_declared.lock().unwrap_or_else(|e| e.into_inner()).clear();
        self.card_closed.lock().unwrap_or_else(|e| e.into_inner()).clear();
        for step in &self.deferred().copies {
            let _zone = if jaxe_tracy::fine() {
                use jaxe_tracy::location as at;
                jaxe_tracy::Zone::at(match step {
                    Step::Copy(..) => at!("step: title buffer copy"),
                    Step::Fill(..) => at!("step: fill of upload memory"),
                    Step::Refresh(..) => at!("step: refresh"),
                    Step::Exact(..) => at!("step: exact refresh"),
                    Step::Run(_) => at!("step: work that may write title memory"),
                    Step::Host(_) | Step::HostRead(..) => at!("step: host work"),
                    Step::GpuWrite(..) => at!("step: shader writes declared"),
                })
            } else {
                jaxe_tracy::Zone::off()
            };
            let started = matches!(step, Step::Copy(..) | Step::Fill(..) | Step::Run(_) | Step::Host(_) | Step::HostRead(..))
                .then(std::time::Instant::now);
            let since = || started.map_or(0, |s| s.elapsed().as_micros() as u64);
            let copied = match step {
                &Step::Copy(dst, src, len, made) => {
                    #[cfg(feature = "diagnostics")]
                    {
                        add(C::Copies, 1);
                        add(C::CopyBytes, len as u64);
                    }
                    #[cfg(not(feature = "diagnostics"))]
                    let _ = made;
                    if let Some((source, dest, extra)) = (!planned.is_empty()).then(|| match planned.get(&(step as *const Step as usize)) {
                        Some(Planned::Copy(a, b, _, _, extra)) => Some((a.clone(), b.clone(), extra.clone())),
                        _ => None,
                    }).flatten() {
                        self.copy_on_card(&source, &dest, dst, src, len, batch);
                        CARD_ORDER[0].fetch_add(1, Ordering::Relaxed);
                        CARD_ORDER[1].fetch_add(len as u64, Ordering::Relaxed);
                        for (other, a, b) in &extra {
                            self.copy_on_card(&source, other, *a, src + (a - dst), b - a, batch);
                            CARD_ORDER[8].fetch_add(1, Ordering::Relaxed);
                        }
                        #[cfg(feature = "diagnostics")]
                        crate::safecopy::count_step(made, crate::safecopy::how::CARD, len);
                        continue;
                    }
                    batch.title_written();
                    let _phase = crate::vmcalls::enter(crate::vmcalls::Phase::Steps);
                    let read = crate::safecopy::step();
                    copy_mapped(dst as *mut u8, src as *const u8, len, true);
                    #[cfg(feature = "diagnostics")]
                    crate::safecopy::count_step(made, read.how(), len);
                    drop(read);
                    crate::watch::wrote(dst, len);
                    len
                }
                &Step::Fill(dst, src, len, made) => {
                    #[cfg(feature = "diagnostics")]
                    {
                        add(C::Copies, 1);
                        add(C::CopyBytes, len as u64);
                    }
                    #[cfg(not(feature = "diagnostics"))]
                    let _ = made;
                    if let Some((shadow, chunk, at, from)) = (!planned.is_empty()).then(|| match planned.get(&(step as *const Step as usize)) {
                        Some(Planned::Fill(shadow, chunk, at, from, ..)) => Some((shadow.clone(), chunk.clone(), *at, *from)),
                        _ => None,
                    }).flatten() {
                        batch.add(&shadow, src, len, Ask::sized(Who::Fill, len as u64));
                        self.card_fills.lock().unwrap_or_else(|e| e.into_inner()).push((chunk, at, shadow, from, len as u64));
                        FILL_LATE[0].fetch_add(1, Ordering::Relaxed);
                        FILL_LATE[4].fetch_add(len as u64, Ordering::Relaxed);
                        #[cfg(feature = "diagnostics")]
                        crate::safecopy::count_step(made, crate::safecopy::how::CARD, len);
                        continue;
                    }
                    let _phase = crate::vmcalls::enter(crate::vmcalls::Phase::Steps);
                    let read = crate::safecopy::step();
                    copy_mapped(dst as *mut u8, src as *const u8, len, false);
                    #[cfg(feature = "diagnostics")]
                    crate::safecopy::count_step(made, read.how(), len);
                    drop(read);
                    len
                }
                Step::Refresh(shadow, address, len, ask) => {
                    #[cfg(feature = "diagnostics")]
                    {
                        add(C::Refreshes, 1);
                        add(C::RefreshBytes, *len as u64);
                    }
                    if !planned.is_empty()
                        && let Some(Planned::Refresh(pieces)) = planned.get(&(step as *const Step as usize))
                    {
                        for (source, a, b) in pieces {
                            if let (Some(from), Some(to)) = (source.offset_in(*a as u64), shadow.offset_in(*a as u64)) {
                                {
                                    let _phase = crate::vmcalls::enter(crate::vmcalls::Phase::Declare);
                                    shadow.closing(*a, b - a);
                                }
                                self.card_closed.lock().unwrap_or_else(|e| e.into_inner()).push((
                                    shadow.clone(),
                                    *a,
                                    b - a,
                                    source.clone(),
                                ));
                                CARD_COPIES.with(|c| {
                                    c.borrow_mut().push(CardCopy {
                                        src: source.clone(),
                                        from,
                                        dst: shadow.clone(),
                                        to,
                                        len: (b - a) as u64,
                                    })
                                });
                                CARD_ORDER[4].fetch_add((b - a) as u64, Ordering::Relaxed);
                            }
                        }
                        CARD_ORDER[3].fetch_add(1, Ordering::Relaxed);
                        if !shadow.carded() {
                            CARD_ORDER[9].fetch_add(1, Ordering::Relaxed);
                        }
                    }
                    batch.add(shadow, *address, *len, *ask);
                    continue;
                }
                Step::Exact(shadow, address, len, ask) => {
                    #[cfg(feature = "diagnostics")]
                    {
                        add(C::Refreshes, 1);
                        add(C::RefreshBytes, *len as u64);
                    }
                    batch.add_exact(shadow, *address, *len, *ask);
                    continue;
                }
                Step::Run(work) | Step::Host(work) | Step::HostRead(_, _, work) => {
                    if matches!(step, Step::Run(_)) {
                        batch.title_written();
                    }
                    let phase = crate::vmcalls::enter(crate::vmcalls::Phase::Steps);
                    work();
                    drop(phase);
                    if matches!(step, Step::Run(_)) {
                        crate::watch::ask_once_end();
                    }
                    #[cfg(feature = "diagnostics")]
                    {
                        add(C::Runs, 1);
                        add(C::RunUs, since());
                    }
                    continue;
                }
                Step::GpuWrite(shadow, address, len) => {
                    if batch.has(shadow) {
                        let _phase = crate::vmcalls::enter(crate::vmcalls::Phase::RefreshOne);
                        batch.flush_one(shadow);
                    }
                    #[cfg(feature = "diagnostics")]
                    let snapshot = std::time::Instant::now();
                    let _phase = crate::vmcalls::enter(crate::vmcalls::Phase::Declare);
                    shadow.writing(*address, *len);
                    #[cfg(feature = "diagnostics")]
                    {
                        add(C::GpuWrites, 1);
                        add(C::SnapshotUs, snapshot.elapsed().as_micros() as u64);
                    }
                    continue;
                }
            };
            PREPARING[0].fetch_add(since(), Ordering::Relaxed);
            PREPARING[1].fetch_add(copied as u64, Ordering::Relaxed);
        }
    }
}

            const WIDE_FROM: usize = 4;

    static WIDE_REFRESH: [std::sync::atomic::AtomicU64; 6] = [const { std::sync::atomic::AtomicU64::new(0) }; 6];

        #[derive(Default)]
struct Batch {
    refreshes: Vec<Gathered>,
                        index: FastMap<usize, usize>,
}

 struct Gathered {
    shadow: std::sync::Arc<crate::shadow::Shadow>,
              from: usize,
    to: usize,
         exact: Vec<(usize, usize)>,
              #[cfg(feature = "diagnostics")]
    members: Vec<(usize, usize, Ask)>,
    #[cfg(feature = "diagnostics")]
    exact_members: Vec<(usize, usize, Ask)>,
}

impl Batch {
         fn entry(&mut self, shadow: &std::sync::Arc<crate::shadow::Shadow>) -> &mut Gathered {
        let key = std::sync::Arc::as_ptr(shadow) as usize;
        let at = match self.index.get(&key) {
            Some(&at) => at,
            None => {
                self.index.insert(key, self.refreshes.len());
                self.refreshes.push(Gathered {
                    shadow: shadow.clone(),
                    from: usize::MAX,
                    to: 0,
                    exact: Vec::new(),
                    #[cfg(feature = "diagnostics")]
                    members: Vec::new(),
                    #[cfg(feature = "diagnostics")]
                    exact_members: Vec::new(),
                });
                self.refreshes.len() - 1
            }
        };
        &mut self.refreshes[at]
    }

    fn add(&mut self, shadow: &std::sync::Arc<crate::shadow::Shadow>, address: usize, len: usize, ask: Ask) {
        let end = address + len;
        let r = self.entry(shadow);
        (r.from, r.to) = (r.from.min(address), r.to.max(end));
        #[cfg(feature = "diagnostics")]
        if crate::askwhy::on() {
            r.members.push((address, len, ask));
        }
        #[cfg(not(feature = "diagnostics"))]
        let _ = ask;
    }

              fn add_exact(&mut self, shadow: &std::sync::Arc<crate::shadow::Shadow>, address: usize, len: usize, ask: Ask) {
        let r = self.entry(shadow);
        r.exact.push((address, address + len));
        #[cfg(feature = "diagnostics")]
        if crate::askwhy::on() {
            r.exact_members.push((address, len, ask));
        }
        #[cfg(not(feature = "diagnostics"))]
        let _ = ask;
    }

         fn has(&self, shadow: &std::sync::Arc<crate::shadow::Shadow>) -> bool {
        self.index.contains_key(&(std::sync::Arc::as_ptr(shadow) as usize))
    }

              fn flush_one(&mut self, shadow: &std::sync::Arc<crate::shadow::Shadow>) {
        let Some(at) = self.index.remove(&(std::sync::Arc::as_ptr(shadow) as usize)) else {
            return;
        };
        let gathered = self.refreshes.swap_remove(at);
        if let Some(moved) = self.refreshes.get(at) {
            self.index.insert(std::sync::Arc::as_ptr(&moved.shadow) as usize, at);
        }
        Self::update(gathered);
    }

         fn update(gathered: Gathered) {
        let Gathered { shadow, from, to, .. } = &gathered;
        if from <= to {
            #[cfg(feature = "diagnostics")]
            let why = !gathered.members.is_empty();
            #[cfg(feature = "diagnostics")]
            if why {
                crate::askwhy::begin();
            }
            let started = std::time::Instant::now();
            let copied = shadow.update(*from, to - from);
            let us = started.elapsed().as_micros() as u64;
            #[cfg(feature = "diagnostics")]
            if why {
                crate::askwhy::end(shadow, *from, *to, &gathered.members, crate::askwhy::Unit::Update);
            }
            #[cfg(feature = "diagnostics")]
            crate::copystat::range(*from, to - from, us, 0);
            PREPARING[0].fetch_add(us, Ordering::Relaxed);
            PREPARING[1].fetch_add(copied as u64, Ordering::Relaxed);
        }
        if !gathered.exact.is_empty() {
            let started = std::time::Instant::now();
            let (ranges, copied, busy) = shadow.take_exact(&gathered.exact);
            let us = started.elapsed().as_micros() as u64;
            #[cfg(feature = "diagnostics")]
            crate::rootsize::taken_exact(ranges, copied as u64, busy as u64, us);
            #[cfg(not(feature = "diagnostics"))]
            let _ = (ranges, busy);
            #[cfg(feature = "diagnostics")]
            if !gathered.exact_members.is_empty() {
                let low = gathered.exact.iter().map(|r| r.0).min().unwrap_or(0);
                let high = gathered.exact.iter().map(|r| r.1).max().unwrap_or(0);
                crate::askwhy::end(shadow, low, high, &gathered.exact_members, crate::askwhy::Unit::Exact);
            }
            PREPARING[0].fetch_add(us, Ordering::Relaxed);
            PREPARING[1].fetch_add(copied as u64, Ordering::Relaxed);
        }
    }

              fn title_written(&mut self) {
        self.flush();
    }

    fn flush(&mut self) {
        let _zone = jaxe_tracy::zone!("flush: refreshes");
        self.index.clear();
        let _phase = crate::vmcalls::enter(if self.refreshes.len() >= WIDE_FROM {
            crate::vmcalls::Phase::RefreshWide
        } else {
            crate::vmcalls::Phase::RefreshSmall
        });
        let ahead = self.refreshes.len() > 1;
        if ahead {
            let started = std::time::Instant::now();
            let ranges: Vec<(usize, usize)> = self
                .refreshes
                .iter()
                .filter(|r| r.from <= r.to && !r.shadow.unwatched())
                .map(|r| (r.from, r.to))
                .collect();
            crate::watch::ask_ahead(&ranges);
            PREPARING[0].fetch_add(started.elapsed().as_micros() as u64, Ordering::Relaxed);
        }
        let total_bytes: usize = self
            .refreshes
            .iter()
            .map(|r| {
                r.to.saturating_sub(r.from)
                    + r.exact.iter().map(|&(a, b)| b.saturating_sub(a)).sum::<usize>()
            })
            .sum();
        if self.refreshes.len() >= WIDE_FROM && (total_bytes >= (256 << 10) || self.refreshes.len() >= 16) {
            let started = std::time::Instant::now();
            let before = PREPARING[0].load(Ordering::Relaxed);
            let me = std::thread::current().id();
            let times = std::sync::Arc::new([const { std::sync::atomic::AtomicU64::new(0) }; 3]);
            let n = self.refreshes.len() as u64;
            let jobs: Vec<Box<dyn FnOnce() + Send>> = self
                .refreshes
                .drain(..)
                .map(|gathered| {
                    let times = times.clone();
                    Box::new(move || {
                        let at = std::time::Instant::now();
                        Self::update(gathered);
                        let us = at.elapsed().as_micros() as u64;
                        times[0].fetch_add(us, Ordering::Relaxed);
                        times[1].fetch_max(us, Ordering::Relaxed);
                        if std::thread::current().id() == me {
                            times[2].fetch_add(us, Ordering::Relaxed);
                        }
                    }) as Box<dyn FnOnce() + Send>
                })
                .collect();
            crate::shadow::wide_run(jobs);
            let wall = started.elapsed().as_micros() as u64;
            for (i, v) in [1, wall, n, times[0].load(Ordering::Relaxed), times[1].load(Ordering::Relaxed), times[2].load(Ordering::Relaxed)]
                .into_iter()
                .enumerate()
            {
                WIDE_REFRESH[i].fetch_add(v, Ordering::Relaxed);
            }
            let summed = PREPARING[0].load(Ordering::Relaxed).saturating_sub(before);
            PREPARING[0].fetch_sub(summed.saturating_sub(started.elapsed().as_micros() as u64), Ordering::Relaxed);
        } else {
            for gathered in self.refreshes.drain(..) {
                Self::update(gathered);
            }
        }
        if ahead {
            crate::watch::ask_ahead_done();
        }
    }
}

         #[track_caller]
pub(crate) fn copy_mapped(dst: *mut u8, src: *const u8, len: usize, title_dst: bool) {
    let _zone = jaxe_tracy::zone_fine!("copy of title memory");
    if title_dst && (crate::pieces::holds(dst as u64, len as u64) || crate::pieces::holds(src as u64, len as u64)) {
        crate::pieces::refused(crate::pieces::Refused::TitleCopy, dst as u64, len as u64);
        return;
    }
    #[cfg(feature = "diagnostics")]
    if title_dst {
        crate::pieces::ours(dst as usize, len, crate::pieces::Ours::TitleCopy);
    }
    if crate::regions::touches_taken(src as usize, len) {
        crate::regions::stale_read(src as usize, len, std::panic::Location::caller());
    }
    if len == 0 {
        return;
    }
    #[cfg(feature = "diagnostics")]
    crate::regions::read_any(src as usize, len);
    #[cfg(feature = "diagnostics")]
    if title_dst {
        crate::regions::into(dst as usize, len);
    }
    let _written = title_dst.then(|| {
        crate::bufobj::layer_writes(dst as usize, len);
        crate::watch::writing(dst as usize, len)
    });
    #[cfg(feature = "diagnostics")]
    let moved = std::time::Instant::now();
    let whole = read_to(src, dst, len, !title_dst);
    #[cfg(feature = "diagnostics")]
    crate::copystat::add(crate::copystat::C::MoveUs, moved.elapsed().as_micros() as u64);
    if whole {
        return;
    }
    if title_dst && !crate::texture::committed(dst, len) {
        return;
    }
    #[cfg(feature = "diagnostics")]
    crate::copystat::add(crate::copystat::C::Fallbacks, 1);
    #[cfg(feature = "diagnostics")]
    let sparse = std::time::Instant::now();
    if !title_dst && len >= 64 << 10 {
        read_sparse(src, dst, len);
    } else {
        read_pieces(src, dst, len, !title_dst);
    }
    #[cfg(feature = "diagnostics")]
    crate::copystat::add(crate::copystat::C::SparseUs, sparse.elapsed().as_micros() as u64);
}

  fn read_sparse(src: *const u8, dst: *mut u8, len: usize) {
    let _zone = jaxe_tracy::zone!("read around unmapped pages");
    use windows_sys::Win32::System::Memory::{
        MEM_COMMIT, MEMORY_BASIC_INFORMATION, PAGE_NOACCESS, VirtualQuery,
    };
    let mut offset = 0;
    while offset < len {
        let at = src.wrapping_add(offset);
        let to = dst.wrapping_add(offset);
        let remaining = len - offset;
        let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        let size = unsafe { VirtualQuery(at.cast(), &mut info, size_of_val(&info)) };
        let n = (info.BaseAddress as usize).saturating_add(info.RegionSize)
            .saturating_sub(at as usize).min(remaining);
        if size != size_of_val(&info) || n == 0 {
            read_pieces(at, to, remaining, true);
            break;
        }
        #[cfg(feature = "diagnostics")]
        if info.State == MEM_COMMIT && info.Protect & windows_sys::Win32::System::Memory::PAGE_GUARD != 0 {
            static SAID: Mutex<Vec<usize>> = Mutex::new(Vec::new());
            let mut said = SAID.lock().unwrap_or_else(|e| e.into_inner());
            if said.len() < 64 && !said.contains(&(info.AllocationBase as usize)) {
                said.push(info.AllocationBase as usize);
                tracing::debug!(
                    copy = format_args!("{:#x}+{:#x}", src as usize, len),
                    region = format_args!("{:#x}+{:#x}", info.BaseAddress as usize, info.RegionSize),
                    allocation = format_args!("{:#x}", info.AllocationBase as usize),
                    "title memory copies: a copy spans a guard page, read as zeros (said once per region, the first 64)"
                );
            }
        }
        let guard = info.Protect & windows_sys::Win32::System::Memory::PAGE_GUARD != 0;
        if info.State != MEM_COMMIT || info.Protect == PAGE_NOACCESS || guard {
            #[cfg(feature = "diagnostics")]
            crate::copystat::add(crate::copystat::C::Unmapped, n as u64);
            unsafe { to.write_bytes(0, n) };
        } else if !read(at, to, n) {
            read_pieces(at, to, n, true);
        }
        offset += n;
    }
}

fn read_pieces(src: *const u8, dst: *mut u8, len: usize, in_place: bool) {
    for_pieces(src as usize, len, 64 << 10, |at, n| {
        let to = dst.wrapping_add(at - src as usize);
        if !read_to(at as *const u8, to, n, in_place) {
            for_pieces(at, n, 4 << 10, |at, n| {
                let to = dst.wrapping_add(at - src as usize);
                if !read_to(at as *const u8, to, n, in_place) {
                    #[cfg(feature = "diagnostics")]
                    crate::copystat::add(crate::copystat::C::Unmapped, n as u64);
                    unsafe { to.write_bytes(0, n) };
                }
            });
        }
    });
}

 fn flights_of(line: &Line) -> Vec<&Flight> {
    line.line
        .iter()
        .filter_map(|l| match l {
            Late::Run(flight) => Some(flight),
            _ => None,
        })
        .collect()
}

        fn say_flights(flights: &[&Flight], what: &str, noted: usize, error: bool) {
    macro_rules! say {
        ($($t:tt)*) => {
            if error { tracing::error!($($t)*) } else { tracing::warn!($($t)*) }
        };
    }
    let numbers: Vec<u64> = flights.iter().map(|f| f.number).collect();
    say!("{what}: {} flights, oldest first (the order they land in): submissions {numbers:?}", flights.len());
    for (i, f) in flights.iter().enumerate() {
        #[cfg(not(feature = "diagnostics"))]
        let _ = (i, noted);
        for (k, &n) in f.order.iter().enumerate() {
            let Some(list) = f.lists.get(n).map(crate::list::Detached::host) else { continue };
            let pipelines = list.pipelines.lock().unwrap_or_else(|e| e.into_inner()).clone();
            #[cfg(feature = "diagnostics")]
            let notes = list.notes.lock().unwrap_or_else(|e| e.into_inner());
            #[cfg(feature = "diagnostics")]
            let count = format!("{} commands noted, ", notes.len());
            #[cfg(not(feature = "diagnostics"))]
            let count = "";
            say!(
                "{what}, submission {} ({} queue, fence {}), list {n} ({} of {} as they run): {count}pipelines {pipelines:?}",
                f.number,
                crate::queues::name(f.queue),
                f.fence,
                k + 1,
                f.order.len()
            );
            #[cfg(feature = "diagnostics")]
            if i < noted {
                for note in notes.iter().take(400) {
                    say!("{what}, submission {}, list {n} command: {}", f.number, note.0.chars().take(6000).collect::<String>());
                }
            }
        }
    }
}

     #[cfg(feature = "diagnostics")]
fn unfinished_flights() {
    let line = line();
    let flights = flights_of(&line);
    if flights.is_empty() {
        tracing::warn!("unfinished: no flight in the line");
        return;
    }
    say_flights(&flights, "unfinished", 1, false);
}

     #[cfg(feature = "diagnostics")]
fn wait_long(event: HANDLE, what: &str) {
    loop {
        if unsafe { WaitForSingleObject(event, 1000) } != windows::Win32::Foundation::WAIT_TIMEOUT {
            return;
        }
        if let Some(host) = host()
            && unsafe { host.device.GetDeviceRemovedReason() }.is_err()
        {
            fail(format_args!("host GPU device removed while {what} waited for the card"));
        }
    }
}

      fn wait_card(event: HANDLE, what: &'static str) {
    let _noted = crate::stall::doing(crate::stall::Doing::CardWait, 0);
    #[cfg(feature = "diagnostics")]
    {
        let started = std::time::Instant::now();
        if unsafe { WaitForSingleObject(event, 10_000) } != windows::Win32::Foundation::WAIT_TIMEOUT {
            return;
        }
        tracing::warn!(what, "card wait: not ended after 10 s");
        let hang_said = host().is_some_and(|host| say_hang(host, what));
        unfinished_flights();
        wait_long(event, what);
        let ms = started.elapsed().as_millis() as u64;
        tracing::warn!(what, ms, "card wait: ended after all");
        if hang_said {
            say_answered(what, ms);
        }
    }
    #[cfg(not(feature = "diagnostics"))]
    {
        let started = std::time::Instant::now();
        let mut said = false;
        let mut hang_said = false;
        loop {
            if unsafe { WaitForSingleObject(event, 1000) } != windows::Win32::Foundation::WAIT_TIMEOUT {
                if said {
                    let ms = started.elapsed().as_millis() as u64;
                    tracing::warn!(what, ms, "card wait: ended after all");
                    if hang_said {
                        say_answered(what, ms);
                    }
                }
                return;
            }
            let Some(host) = host() else {
                continue;
            };
            if !said && started.elapsed() >= std::time::Duration::from_secs(10) {
                said = true;
                let done = host.fences.each_ref().map(|f| unsafe { f.GetCompletedValue() });
                let sent = [host.signalled[0].load(Ordering::Acquire), host.signalled[1].load(Ordering::Acquire)];
                tracing::warn!(
                    what,
                    graphics_done = done[0],
                    compute_done = done[1],
                    graphics_signalled = sent[0],
                    compute_signalled = sent[1],
                    "card wait: not ended after 10 s"
                );
                hang_said = say_hang(host, what);
            }
            if unsafe { host.device.GetDeviceRemovedReason() }.is_err() {
                fail(format_args!("host GPU device removed while {what} waited for the card"));
            }
        }
    }
}

  #[track_caller]
pub(crate) fn read_into(src: *const u8, dst: &mut [u8]) -> bool {
    if crate::regions::touches_taken(src as usize, dst.len()) {
        crate::regions::stale_read(src as usize, dst.len(), std::panic::Location::caller());
    }
    read_title(src, dst)
}

   pub(crate) fn read_title(src: *const u8, dst: &mut [u8]) -> bool {
    #[cfg(feature = "diagnostics")]
    crate::regions::read_any(src as usize, dst.len());
    read(src, dst.as_mut_ptr(), dst.len())
}

  fn read(src: *const u8, dst: *mut u8, len: usize) -> bool {
    read_to(src, dst, len, true)
}

  fn read_to(src: *const u8, dst: *mut u8, len: usize, in_place: bool) -> bool {
    use windows_sys::Win32::System::Diagnostics::Debug::ReadProcessMemory;
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    if in_place && crate::safecopy::read(src, dst, len) {
        return true;
    }
    if !in_place {
        crate::safecopy::not_in_place(0, len);
        crate::safecopy::step_read(crate::safecopy::how::TITLE_DST);
    }
    let mut done = 0;
    crate::vmcalls::timed(
        || unsafe { ReadProcessMemory(GetCurrentProcess(), src.cast(), dst.cast(), len, &mut done) },
        |_| crate::vmcalls::Vm::Read,
    ) != 0
}

#[link(name = "ntdll", kind = "raw-dylib")]
unsafe extern "system" {
                   fn NtWriteVirtualMemory(
        process: *mut std::ffi::c_void,
        base: *mut std::ffi::c_void,
        buffer: *const std::ffi::c_void,
        size: usize,
        written: *mut usize,
    ) -> i32;
}

 pub(crate) fn on_wine() -> bool {
    static WINE: OnceLock<bool> = OnceLock::new();
    *WINE.get_or_init(|| {
        use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};
        unsafe {
            let ntdll = GetModuleHandleA(c"ntdll.dll".as_ptr().cast());
            !ntdll.is_null() && GetProcAddress(ntdll, c"wine_get_version".as_ptr().cast()).is_some()
        }
    })
}

  pub(crate) fn write_mapped(dst: *mut u8, src: *const u8, len: usize) {
    use windows_sys::Win32::System::Diagnostics::Debug::ReadProcessMemory;
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let wine = on_wine();
    let write = |at: usize, n: usize| {
        let from = src.wrapping_add(at - dst as usize);
        let mut done = 0;
        if wine {
            return unsafe {
                ReadProcessMemory(GetCurrentProcess(), from.cast(), at as _, n, &mut done) != 0
            };
        }
        unsafe { NtWriteVirtualMemory(GetCurrentProcess(), at as _, from.cast(), n, &mut done) >= 0 }
    };
    let write = |at: usize, n: usize| crate::vmcalls::timed(|| write(at, n), |_| crate::vmcalls::Vm::Write);
    if len == 0 || write(dst as usize, len) {
        return;
    }
    for_pieces(dst as usize, len, 64 << 10, |at, n| {
        if !write(at, n) {
            for_pieces(at, n, 4 << 10, |at, n| {
                if !write(at, n) {
                    crate::shadow::race(7, || format!("our write into title memory at {at:#x}+{n:#x} failed"));
                }
            });
        }
    });
}

  fn for_pieces(start: usize, len: usize, step: usize, mut f: impl FnMut(usize, usize)) {
    let end = start + len;
    let mut at = start;
    while at < end {
        let next = ((at / step + 1) * step).min(end);
        f(at, next - at);
        at = next;
    }
}

impl Host {
                   #[track_caller]
    pub(crate) fn read_back_buffer(&self, pool: Pool, size: u64) -> Option<ID3D12Resource> {
        if let Some(buffer) = crate::heaps::buffer(
            &self.device,
            crate::heaps::Kind::ReadBack,
            pool,
            size,
            D3D12_RESOURCE_STATE_COPY_DEST,
            D3D12_RESOURCE_FLAG_NONE,
        ) {
            note_buffer("read-back", &buffer, size);
            return Some(buffer);
        }
        crate::made::at("read-back buffer", size);
        let heap = D3D12_HEAP_PROPERTIES {
            Type: D3D12_HEAP_TYPE_READBACK,
            ..Default::default()
        };
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: size.max(1),
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            ..Default::default()
        };
        let mut buffer: Option<ID3D12Resource> = None;
        let made = unsafe {
            self.device.CreateCommittedResource(
                &heap,
                D3D12_HEAP_FLAG_NONE,
                &desc,
                D3D12_RESOURCE_STATE_COPY_DEST,
                None,
                &mut buffer,
            )
        };
        match made {
            Ok(()) => buffer.inspect(|b| {
                crate::hostmem::committed(pool, &heap, b);
                crate::residency::set_resource(&self.device, b, crate::residency::Priority::Low);
                note_buffer("read-back", b, size);
            }),
            Err(e) => {
                tracing::warn!(error = %e, size, "host buffers: no read-back buffer");
                None
            }
        }
    }

              #[track_caller]
    pub(crate) fn upload_buffer(&self, pool: Pool, size: u64) -> Option<(ID3D12Resource, *mut u8)> {
        MADE[0].fetch_add(1, Ordering::Relaxed);
        MADE[1].fetch_add(size, Ordering::Relaxed);
        if let Some(buffer) = crate::heaps::buffer(
            &self.device,
            crate::heaps::Kind::Upload,
            pool,
            size,
            D3D12_RESOURCE_STATE_GENERIC_READ,
            D3D12_RESOURCE_FLAG_NONE,
        ) {
            let mut data = std::ptr::null_mut();
            if unsafe { buffer.Map(0, None, Some(&mut data)) }.is_ok() {
                note_buffer("upload", &buffer, size);
                return Some((buffer, data.cast()));
            }
        }
        crate::made::at("upload buffer", size);
        let heap = D3D12_HEAP_PROPERTIES {
            Type: D3D12_HEAP_TYPE_UPLOAD,
            ..Default::default()
        };
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: size.max(1),
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            ..Default::default()
        };
        let mut buffer: Option<ID3D12Resource> = None;
        let mut data = std::ptr::null_mut();
        let made = unsafe {
            self.device
                .CreateCommittedResource(
                    &heap,
                    D3D12_HEAP_FLAG_NONE,
                    &desc,
                    D3D12_RESOURCE_STATE_GENERIC_READ,
                    None,
                    &mut buffer,
                )
                .and_then(|()| {
                    let b = buffer.as_ref().ok_or_else(windows::core::Error::empty)?;
                    b.Map(0, None, Some(&mut data))
                })
        };
        match made {
            Ok(()) => Some((
                buffer.inspect(|b| {
                    crate::hostmem::committed(pool, &heap, b);
                    crate::residency::set_resource(&self.device, b, crate::residency::Priority::Low);
                    note_buffer("upload", b, size);
                })?,
                data.cast(),
            )),
            Err(e) => {
                tracing::warn!(error = %e, size, "host buffers: no upload buffer");
                None
            }
        }
    }
}

  pub(crate) fn swap_format(format: DXGI_FORMAT) -> Option<DXGI_FORMAT> {
    Some(match format.0 {
        27..=32 => DXGI_FORMAT_R8G8B8A8_UNORM,
        87 | 90 | 91 => DXGI_FORMAT_B8G8R8A8_UNORM,
        23..=25 => DXGI_FORMAT_R10G10B10A2_UNORM,
        9..=14 => DXGI_FORMAT_R16G16B16A16_FLOAT,
        _ => return None,
    })
}

const BUFFERS: u32 = 3;

      static TEARING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

  fn swap_chain_flags() -> DXGI_SWAP_CHAIN_FLAG {
    if TEARING.load(Ordering::Relaxed) { DXGI_SWAP_CHAIN_FLAG_ALLOW_TEARING } else { DXGI_SWAP_CHAIN_FLAG(0) }
}

 pub(crate) fn present_flags() -> DXGI_PRESENT {
    if TEARING.load(Ordering::Relaxed) { DXGI_PRESENT_ALLOW_TEARING } else { DXGI_PRESENT(0) }
}

struct Presenter {
    swap_chain: IDXGISwapChain3,
    width: u32,
    height: u32,
    format: DXGI_FORMAT,
    copy: HostList,
                   ahead: Vec<(HostList, u64)>,
    hwnd: HWND,
    meter: Meter,
         follow: crate::hdr::Follow,
}

     struct Plots {
    at: Option<std::time::Instant>,
    last: [u64; PLOTTED],
}

 const PLOTTED: usize = 17;
const TAKEN_EACH_SECOND: [usize; 7] = [2, 4, 5, 6, 7, 8, 9];
#[cfg(feature = "diagnostics")]
const TAKEN_BY_LINES: [usize; 7] = [10, 11, 12, 13, 14, 15, 16];

impl Plots {
    fn new() -> Plots {
        Plots { at: None, last: Plots::read() }
    }

    fn read() -> [u64; PLOTTED] {
        let mut v = [0; PLOTTED];
        if !jaxe_tracy::ON {
            return v;
        }
        v[0] = crate::draw::drawn();
        v[1] = crate::draw::dispatched();
        v[2] = crate::draw::dropped_now();
        v[3] = STARTED.load(Ordering::Relaxed);
        v[4] = SUBMISSION_US[0].load(Ordering::Relaxed);
        v[5] = SUBMISSION_US[1].load(Ordering::Relaxed);
        for i in 0..2 {
            v[6 + i] = PREPARING[i].load(Ordering::Relaxed);
        }
        v[8] = COPY_BACK[0].load(Ordering::Relaxed);
        v[9] = COPY_BACK[1].load(Ordering::Relaxed);
        #[cfg(feature = "diagnostics")]
        {
            use crate::copystat::{C, count};
            for (i, c) in [C::Copies, C::CopyBytes, C::Refreshes, C::RefreshBytes, C::RecordCalls, C::RecordNs, C::WatchUs]
                .into_iter()
                .enumerate()
            {
                v[10 + i] = count(c);
            }
        }
        v
    }

         fn frame(&mut self) {
        if !jaxe_tracy::ON {
            return;
        }
        let now = Plots::read();
        let d: [f64; PLOTTED] = std::array::from_fn(|i| now[i].saturating_sub(self.last[i]) as f64);
        self.last = now;
        let at = std::time::Instant::now();
        if let Some(before) = self.at.replace(at) {
            jaxe_tracy::plot!("frame ms", (at - before).as_secs_f64() * 1e3);
        }
        jaxe_tracy::plot!("draws", d[0]);
        jaxe_tracy::plot!("dispatches", d[1]);
        jaxe_tracy::plot!("draws dropped", d[2]);
        jaxe_tracy::plot!("pipelines being made", crate::pipeline::making() as f64);
        jaxe_tracy::plot!("submissions", d[3]);
        jaxe_tracy::plot!("submissions: preparing ms", d[4] / 1e3);
        jaxe_tracy::plot!("submissions: waiting for the card ms", d[5] / 1e3);
        jaxe_tracy::plot!("copies ms", d[6] / 1e3);
        jaxe_tracy::plot!("copies MB", d[7] / 1e6);
        jaxe_tracy::plot!("copying back ms", d[8] / 1e3);
        jaxe_tracy::plot!("copying back MB", d[9] / 1e6);
        #[cfg(feature = "diagnostics")]
        {
            jaxe_tracy::plot!("title copies", d[10]);
            jaxe_tracy::plot!("title copies MB", d[11] / 1e6);
            jaxe_tracy::plot!("refreshes", d[12]);
            jaxe_tracy::plot!("refreshes MB", d[13] / 1e6);
            jaxe_tracy::plot!("list calls", d[14]);
            jaxe_tracy::plot!("list calls ms", d[15] / 1e6);
            jaxe_tracy::plot!("write-watch askings ms", d[16] / 1e3);
        }
    }

         fn taken(&mut self, which: &[usize]) {
        for &i in which {
            self.last[i] = 0;
        }
    }
}

  struct Meter {
    since: std::time::Instant,
    frames: u32,
    #[cfg(feature = "diagnostics")]
    copy_stats_frames: u64,
    drawn: u64,
    logged: std::time::Instant,
                   presented: Option<std::time::Instant>,
    intervals: Vec<u32>,
    plots: Plots,
}

impl Meter {
    fn new() -> Self {
        let now = std::time::Instant::now();
        Meter {
            since: now,
            frames: 0,
            #[cfg(feature = "diagnostics")]
            copy_stats_frames: 0,
            drawn: crate::draw::drawn(),
            logged: now,
            presented: None,
            intervals: Vec::new(),
            plots: Plots::new(),
        }
    }

                                  fn intervals_line(&mut self) {
        let mut times = std::mem::take(&mut self.intervals);
        if times.len() >= 2 {
            let mut steps: Vec<u32> = times.windows(2).map(|w| w[0].abs_diff(w[1])).collect();
            times.sort_unstable();
            steps.sort_unstable();
            let at = |sorted: &[u32], share: f64| {
                f64::from(sorted[((sorted.len() - 1) as f64 * share).round() as usize]) / 1e3
            };
            tracing::info!(
                "times between presents over {} frames: shortest {:.1} ms, median {:.1}, 95th percentile {:.1}, 99th \
                 {:.1}, longest {:.1}; change from one to the next: median {:.1} ms, 95th percentile {:.1}, largest {:.1}",
                times.len(),
                at(&times, 0.0),
                at(&times, 0.5),
                at(&times, 0.95),
                at(&times, 0.99),
                at(&times, 1.0),
                at(&steps, 0.5),
                at(&steps, 0.95),
                at(&steps, 1.0),
            );
        }
        times.clear();
        self.intervals = times;
    }

         fn frame(&mut self, hwnd: HWND) {
        let now = std::time::Instant::now();
        if let Some(before) = self.presented.replace(now) {
            let us = (now - before).as_micros().min(u128::from(u32::MAX)) as u32;
            self.intervals.push(us);
            crate::perflog::presented(us);
            crate::benchmark::presented(us, crate::draw::drawn());
        }
        #[cfg(feature = "diagnostics")]
        tracing::trace!(target: "jaxe_gpu::frame", token = crate::frame::current(), "present: counted");
        #[cfg(feature = "diagnostics")]
        crate::copystat::presented();
        self.frames += 1;
        #[cfg(feature = "diagnostics")]
        {
            self.copy_stats_frames += 1;
        }
        self.plots.frame();
        crate::overlay::perf::frame();
        crate::cardzones::frame();
        let elapsed = self.since.elapsed();
        if elapsed < std::time::Duration::from_secs(1) {
            return;
        }
        let drawn = crate::draw::drawn();
        let frames = f64::from(self.frames);
        let prof_elapsed_us = elapsed.as_micros() as u64;
        static PROF_FRAMES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        static PROF_US: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        PROF_FRAMES.fetch_add(self.frames, Ordering::Relaxed);
        PROF_US.fetch_add(prof_elapsed_us, Ordering::Relaxed);
        let fps = frames / elapsed.as_secs_f64();
        let ms = elapsed.as_secs_f64() * 1000.0 / frames;
        let draws = (drawn - self.drawn) as f64 / frames;
        (self.since, self.frames, self.drawn) = (std::time::Instant::now(), 0, drawn);
        let [cpu, gpu] = [0, 1].map(|i| {
            SUBMISSION_US[i].swap(0, Ordering::Relaxed) as f64 / 1000.0 / frames
        });
        let [copy_ms, copy_mb] = [0, 1].map(|i| {
            let scale = if i % 2 == 0 { 1e3 } else { 1e6 };
            PREPARING[i].swap(0, Ordering::Relaxed) as f64 / scale / frames
        });
        let [back_ms, back_mb] = [0, 1].map(|i| {
            COPY_BACK[i].swap(0, Ordering::Relaxed) as f64 / [1e3, 1e6][i] / frames
        });
        let dropped = crate::draw::take_dropped() as f64 / frames;
        self.plots.taken(&TAKEN_EACH_SECOND);
        let indirect = crate::list::take_indirect() as f64 / frames;
        let mesh_largest = MESH_GROUPS[0].swap(0, Ordering::Relaxed);
        let mesh_groups = MESH_GROUPS[1].swap(0, Ordering::Relaxed) as f64 / frames;
        let [spent, full] = [0, 1].map(|i| BUDGET_SPENT[i].swap(0, Ordering::Relaxed));
        tracing::debug!(
            "indirect mesh dispatches: the largest group count asked for {mesh_largest} (run: at most 65535), {mesh_groups:.0} groups asked per frame \
             by records clamped for their own draw (alone or replayed); the most of a list's indirect budget one run spent {:.2}%, \
             {full} runs spent all of it (their later records ran empty)",
            spent as f64 * 100.0 / f64::from(1u32 << 27),
        );
        {
            let n = CLAMP_NOTES.each_ref().map(|c| c.swap(0, Ordering::Relaxed) as f64 / frames);
            tracing::debug!(
                "indirect records the clamp bounded per frame: for their own execution {:.1}, the counts of {:.2} of them \
                 changed (bounds or budget)",
                n[1],
                n[0],
            );
        }
        {
            let m = |i: usize| crate::shadow::MAPPED[i].load(Ordering::Relaxed);
            let c = |i: usize| SCRATCH_ON_CARD[i].load(Ordering::Relaxed);
            tracing::debug!(
                "buffers in the card's memory that the CPU maps (GPU upload heaps), since the start: windows outside buffers \
                 {} MB alive ({} made, {} left in the PC's memory for room), {} declarations of \
                 shader writes to them (the CPU reads those over the bus); list scratch {} chunks {} MB",
                m(0) >> 20,
                m(1),
                m(2),
                m(3),
                c(0),
                c(1) >> 20
            );
            let r = crate::shadow::MAPPED_READ.each_ref().map(|r| r.swap(0, Ordering::Relaxed) as f64 / 1e6 / frames);
            tracing::debug!(
                "  read by the CPU from copies mapped in the card's memory (write-combined, over the bus; each megabyte \
                 costs some tens of milliseconds), MB per frame: snapshots of declared ranges {:.3}, the compare after \
                 the card {:.3}, the landing's merges {:.3}, diagnostics {:.3}",
                r[0],
                r[1],
                r[3],
                r[4],
            );
        }
        {
            let r = crate::shadow::RACE.each_ref().map(|r| r.swap(0, Ordering::Relaxed));
            tracing::debug!(
                "  shader-written bytes at risk since the last line (each kind warned the first 8 times): declared ranges \
                 released while a flight in the air still declared them {} (diagnostics builds), released twice by one \
                 landing {}, snapshots given back with parts not yet taken {}, compares or merges that \
                 found no snapshot {}, merges left with title memory not there {}; snapshot parts taken {}; \
                 4 KiB pieces of our writes into title memory that failed {}",
                r[0],
                r[1],
                r[2],
                r[4],
                r[5],
                r[6],
                r[7],
            );
        }
        late_line(frames);
        #[cfg(feature = "diagnostics")]
        crate::queues::line(frames);
        #[cfg(feature = "diagnostics")]
        crate::safecopy::steps_line(frames);
        #[cfg(feature = "diagnostics")]
        crate::fillclose::line(frames);
        #[cfg(feature = "diagnostics")]
        crate::constcheck::line(frames);
        #[cfg(feature = "diagnostics")]
        crate::passrec::line(frames);
        #[cfg(feature = "diagnostics")]
        crate::descriptor::host::drawstat::line(frames);
        #[cfg(feature = "diagnostics")]
        crate::descriptor::stage::line(frames);
        #[cfg(feature = "diagnostics")]
        crate::list::dispatch_x_line(frames);
        #[cfg(feature = "diagnostics")]
        crate::skinstat::line(frames);
        #[cfg(feature = "diagnostics")]
        crate::nullviews::line(frames);
        crate::overlay::perf::second(card_clock_line(frames, ms), copy_mb);
        crate::hostmem::second();
        crate::heapfeed::line(frames);
        copy_line(frames);
        presents_ahead_line();
        crate::shadow::back_line(frames);
        {
            let [passes, pieces, compares] = [0, 1, 2].map(|i| CARD_PASSES[i].swap(0, Ordering::Relaxed) as f64 / frames);
            if passes + compares > 0.0 {
                tracing::debug!(
                    "our passes over copies in the card's memory per frame: {passes:.0} hash passes over {pieces:.0} pieces after \
                     ranges were sent up, {compares:.0} compare passes"
                );
            }
        }
        {
            #[cfg(feature = "diagnostics")]
            crate::texture::unfed_line(frames);
            let [changes, waiting, under_way] = [0, 1, 2].map(|i| {
                crate::watch::REMAPS[i].swap(0, Ordering::Relaxed) as f64 / [1.0, 1e3, 1e3][i] / frames
            });
            if changes > 0.0 {
                let [maps, mapped, unmaps, unmapped, cuts, again, faults, late, section, place, singly, joined] =
                    crate::watch::VIEW_CALLS.each_ref().map(|c| c.swap(0, Ordering::Relaxed) as f64 / frames);
                tracing::debug!(
                    "changes of title memory's mapping per frame: {changes:.0}, {waiting:.1} ms of them waiting for reads in place, \
                     {under_way:.1} ms under way (each holds the bytes it changes); views mapped {maps:.1} showing {mapped:.1} \
                     pages, taken away {unmaps:.1} showing {unmapped:.1} pages, of them {cuts:.1} for a part only ({again:.1} \
                     pages mapped again) and {joined:.1} to be mapped again as part of a longer view; views that \
                     ended short of the pages asked for: {section:.1} at a page of another section, {place:.1} at a page not at the next place of the section, {singly:.1} pages \
                     mapped one by one over placeholders that would not join; title threads' faults in such a gap: \
                     {faults:.2} waited out, {late:.2} that found the address mapped again; views alive now {}",
                    crate::watch::VIEWS_ALIVE.load(Ordering::Relaxed)
                );
            }
            crate::pager::line(frames);
            crate::mips::line(frames);
            crate::slotfree::line(frames);
            #[cfg(feature = "diagnostics")]
            crate::shows::line();
            #[cfg(feature = "diagnostics")]
            crate::tableslots::line(frames);
        }
        let picked = crate::draw::HEAP_BUFFER_PASSES.swap(0, Ordering::Relaxed) as f64 / frames;
        let picked_ms =
            crate::draw::HEAP_BUFFER_MICROS.swap(0, Ordering::Relaxed) as f64 / 1e3 / frames;
        let [picked_views, picked_copies] =
            [0, 1].map(|i| crate::draw::HEAP_PASS_VIEWS[i].swap(0, Ordering::Relaxed) as f64 / frames);
        let [twin_to_depth, twin_to_colour] =
            [2, 3].map(|i| crate::resource::TWINS[i].swap(0, Ordering::Relaxed) as f64 / frames);
        let planes = crate::resource::PLANES[0].swap(0, Ordering::Relaxed) as f64 / frames;
        let card = crate::shadow::card_stats();
        #[cfg(feature = "diagnostics")]
        let slow = crate::watch::slow_asks();
        #[cfg(feature = "diagnostics")]
        let drops = crate::pipeline::take_drops();
        crate::perflog::second(&crate::perflog::Second {
            fps,
            ms,
            preparing: cpu,
            gpu_wait: gpu,
            copy_ms,
            copy_mb,
            back_ms,
            back_mb,
            draws,
            dropped,
            indirect,
        });
        if self.logged.elapsed() >= std::time::Duration::from_secs(5) {
            self.logged = std::time::Instant::now();
            self.intervals_line();
            crate::reflex::line();
            #[cfg(feature = "diagnostics")]
            crate::descriptor::makings_line();
            #[cfg(feature = "diagnostics")]
            tracing::debug!(
                "write-watch askings of a millisecond or more: {:.1} a frame, {:.1} ms a frame; the longest asking {:.1} ms",
                slow[0] as f64 / frames,
                slow[1] as f64 / 1e3 / frames,
                slow[2] as f64 / 1e3
            );
            {
                use crate::shadow::SMALL;
                let taken: [f64; 2] = std::array::from_fn(|i| SMALL[1 + i].swap(0, Ordering::Relaxed) as f64 / frames);
                let merge: [f64; 4] =
                    std::array::from_fn(|i| crate::shadow::MERGE_SETTLES[i].swap(0, Ordering::Relaxed) as f64 / frames);
                tracing::debug!(
                    "small title buffers' copies (under the least size of a copy in the card's memory) alive: {} in the \
                     PC's memory; per frame: {:.0} asked for in the card's memory, {:.0} in the PC's memory only; \
                     settles asked by the merge of title bytes under flights' writes, per frame, by why: not \
                     write-watched {:.2}, the journal could not say {:.2}, no snapshot {:.2}, too many changed runs for \
                     copies in the card's memory {:.2}",
                    SMALL[0].load(Ordering::Relaxed),
                    taken[0],
                    taken[1],
                    merge[0],
                    merge[1],
                    merge[2],
                    merge[3],
                );
            }
            {
                let per_frame = |i: usize| card[i] as f64 / frames;
                tracing::debug!(
                    "host copies in the card's memory: {} copies {} MB, their bytes from before {} MB; per frame: \
                     {:.1} MB sent up in {:.0} ranges, {:.0} pieces compared on the card, {:.0} of them fetched \
                     ({:.1} MB) with {:.1} more waits for the card ({:.1} ms)",
                    card[7],
                    card[8] >> 20,
                    card[9] >> 20,
                    per_frame(0) / 1e6,
                    per_frame(1),
                    per_frame(2),
                    per_frame(3),
                    per_frame(4) / 1e6,
                    per_frame(5),
                    per_frame(6) / 1e3
                );
            }
            crate::made::log(frames);
            crate::allocators::log(frames);
            {
                let why = [0, 1, 2, 3, 4].map(|i| crate::draw::HEAP_PASS_WHY[i].swap(0, Ordering::Relaxed) as f64 / frames);
                let freed = [0, 1].map(|i| crate::descriptor::host::FREED_SLOTS[i].swap(0, Ordering::Relaxed) as f64 / frames);
                #[cfg(feature = "diagnostics")]
                let sweep = {
                    let found = [0, 1, 2, 3, 4].map(|i| crate::draw::HEAP_SWEEP_FOUND[i].load(Ordering::Relaxed));
                    format!(
                        "{:.0} as the sweep's share; slots the sweep found changed that none of those had named, so far: {} \
                         whose view had ended, {} whose memory has no copy any more, {} with a copy where there was none, {} \
                         with another copy, {} reading another range of the same copy",
                        why[4], found[0], found[1], found[2], found[3], found[4],
                    )
                };
                #[cfg(not(feature = "diagnostics"))]
                let sweep = "no sweep in this build";
                tracing::debug!(
                    "buffer views picked by index, looked at per frame by what named them: {:.0} written, {:.0} whose \
                     view a release ended, {:.0} whose memory's host copies changed, {:.0} in a pass over all of them, \
                     {sweep}; view slots the title freed per frame: {:.0}, {:.0} of them holding a buffer view (named as \
                     written)",
                    why[0],
                    why[1],
                    why[2],
                    why[3],
                    freed[0],
                    freed[1],
                );
            }
            tracing::debug!(
                "heap buffer views picked by index per frame: {picked:.1} passes, {picked_ms:.1} ms, {picked_views:.0} \
                 buffer views looked at, {picked_copies:.0} host copies refreshed; texture slots written so far: {placed} \
                 placed, {objects} of objects; buffer views left null as the host would refuse them, so far: {refused}",
                placed = crate::descriptor::host::PLACED_TEXTURE_SLOTS.load(Ordering::Relaxed),
                objects = crate::descriptor::host::OBJECT_TEXTURE_SLOTS.load(Ordering::Relaxed),
                refused = crate::descriptor::host::REFUSED_VIEWS.load(Ordering::Relaxed),
            );
            tracing::debug!(
                "depth textures with unordered access, so far: {du0} made, bound as depth {du1} times, cleared as depth \
                 {du2} times, unordered views refused {du3} times; depth twins: {} alive, {} depth textures left without \
                 one; per frame: twin copies {twin_to_depth:.1} into depth textures and {twin_to_colour:.1} into twins, \
                 depth planes drawn from their twins {planes:.1}; depth planes not given back to a twin, so far: {}",
                crate::resource::TWINS[0].load(Ordering::Relaxed),
                crate::resource::TWINS[1].load(Ordering::Relaxed),
                crate::resource::PLANES[1].load(Ordering::Relaxed),
                du0 = crate::resource::DEPTH_UNORDERED[0].load(Ordering::Relaxed),
                du1 = crate::resource::DEPTH_UNORDERED[1].load(Ordering::Relaxed),
                du2 = crate::resource::DEPTH_UNORDERED[2].load(Ordering::Relaxed),
                du3 = crate::resource::DEPTH_UNORDERED[3].load(Ordering::Relaxed),
            );
            tracing::info!(
                "{fps:.1} fps, {ms:.1} ms/frame ({cpu:.1} ms preparing: copies {copy_ms:.1} ms {copy_mb:.1} MB; {gpu:.1} ms \
                 on the GPU; {back_ms:.1} ms copying back {back_mb:.1} MB), {draws:.0} draws/frame; dropped per frame: \
                 {dropped:.0} without a host pipeline ({making} being made), {indirect:.0} indirect executions",
                making = crate::pipeline::making(),
            );
            {
                static PREV_TSC: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
                let tsc_now = {
                    #[cfg(target_arch = "x86_64")]
                    unsafe {
                        std::arch::x86_64::_rdtsc()
                    }
                    #[cfg(not(target_arch = "x86_64"))]
                    0u64
                };
                let prev_tsc = PREV_TSC.swap(tsc_now, Ordering::Relaxed);
                let prof_frames = f64::from(PROF_FRAMES.swap(0, Ordering::Relaxed).max(1));
                let prof_us = PROF_US.swap(0, Ordering::Relaxed) as f64;
                let tsc_per_us = if prev_tsc != 0 && prof_us > 1000.0 && tsc_now > prev_tsc {
                    (tsc_now - prev_tsc) as f64 / prof_us
                } else {
                    3500.0
                };
                let (rec_lock_tsc, rec_body_tsc, rec_calls) = crate::list::take_state_profile();
                let p = crate::submitzones::take_profile();
                let pf = |idx: usize| p[idx] as f64 / 1000.0 / prof_frames;
                let rec_lock_ms = rec_lock_tsc as f64 / tsc_per_us / 1000.0 / prof_frames;
                let rec_body_ms = rec_body_tsc as f64 / tsc_per_us / 1000.0 / prof_frames;
                let rec_calls_f = rec_calls as f64 / prof_frames;
                tracing::info!(
                    "cpu profile ms/frame: rec {rec_body_ms:.1} (lock {rec_lock_ms:.2}, {rec_calls_f:.0} calls) | \
                     sub lock {:.2} blocked/sweep {:.1} ask {:.1} steps {:.1} preludes {:.1} flush {:.1} \
                     snap {:.2} pieces {:.2} tex {:.2} small {:.2} card {:.2} exec {:.1} after/sync {:.1} | \
                     queue {:.1} join/most {:.1} land {:.1} present {:.1} wait/sig {:.1} frame_wait {:.1}",
                    pf(0),
                    pf(1) + pf(2) + pf(3) + pf(4),
                    pf(5),
                    pf(6),
                    pf(7),
                    pf(8),
                    pf(9),
                    pf(10),
                    pf(11),
                    pf(12),
                    pf(13),
                    pf(14),
                    pf(15) + pf(16),
                    pf(17),
                    pf(18) + pf(19),
                    pf(20),
                    pf(22),
                    pf(23) + pf(24),
                    pf(25),
                );
                let sp = [0, 1, 2].map(|i| SMALL_PARTS[i].swap(0, Ordering::Relaxed) as f64 / 1000.0 / prof_frames);
                let tp = [0, 1, 2, 3].map(|i| TEX_PARTS[i].swap(0, Ordering::Relaxed) as f64 / 1000.0 / prof_frames);
                let lp = crate::list::take_land_profile().map(|v| v as f64 / 1000.0 / prof_frames);
                let rp = crate::draw::take_rec_profile().map(|v| v as f64 / tsc_per_us / 1000.0 / prof_frames);
                tracing::info!(
                    "cpu profile2 ms/frame: small(owned {:.2} heap {:.2} sparse {:.2}) | \
                     tex(mips {:.2} take {:.2} drain {:.2} slots {:.2}) | \
                     land(clear {:.2} uploads {:.2} rel {:.2} other {:.2}) | \
                     rec(bind {:.1} tables {:.1} in_tgt {:.1} set_tgt {:.1})",
                    sp[0], sp[1], sp[2],
                    tp[0], tp[1], tp[2], tp[3],
                    lp[0], lp[1], lp[2], lp[3],
                    rp[0], rp[1], rp[2], rp[3],
                );
                let hs = crate::heapfeed::take_send_profile();
                let cs = [0, 1, 2, 3, 4, 5, 6, 7, 8].map(|i| COPY_STATS[i].swap(0, Ordering::Relaxed));
                let ms = [0, 1, 2, 3, 4, 5, 6].map(|i| MIPS_STATS[i].swap(0, Ordering::Relaxed));
                let dd = crate::draw::take_draw_diag();
                let to_ms = |tsc: u64| tsc as f64 / tsc_per_us / 1000.0 / prof_frames;
                tracing::info!(
                    "cpu profile3 /frame: heapfeed(calls {:.1} q {:.0} {:.2}MB lock {:.2}ms) | \
                     copy(calls {:.1}/one {:.1} in {:.0}->kept {:.0} runs {:.1} MB {:.2} runs {:.2}ms rec {:.2}ms exec {:.2}ms) | \
                     mips(ops {:.1} new {:.1} bar {:.1} find {:.2}ms rec {:.2}ms exec {:.2}ms post {:.2}ms) | \
                     bind_sub(hdr {:.1} user {:.1} roots {:.1} samp {:.1}) | \
                     stage_sub(s_bld {:.1} s_wrk {:.1} misc {:.1}) | \
                     rec_sub(stand {:.1} viewed {:.1} put {:.1} rest {:.1})",
                    hs[0] as f64 / prof_frames,
                    hs[1] as f64 / prof_frames,
                    hs[2] as f64 / (1024.0 * 1024.0) / prof_frames,
                    hs[3] as f64 / 1000.0 / prof_frames,
                    cs[0] as f64 / prof_frames,
                    cs[1] as f64 / prof_frames,
                    cs[2] as f64 / prof_frames,
                    cs[3] as f64 / prof_frames,
                    cs[4] as f64 / prof_frames,
                    cs[8] as f64 / (1024.0 * 1024.0) / prof_frames,
                    cs[5] as f64 / 1000.0 / prof_frames,
                    cs[6] as f64 / 1000.0 / prof_frames,
                    cs[7] as f64 / 1000.0 / prof_frames,
                    ms[0] as f64 / prof_frames,
                    ms[1] as f64 / prof_frames,
                    ms[2] as f64 / prof_frames,
                    ms[3] as f64 / 1000.0 / prof_frames,
                    ms[4] as f64 / 1000.0 / prof_frames,
                    ms[5] as f64 / 1000.0 / prof_frames,
                    ms[6] as f64 / 1000.0 / prof_frames,
                    to_ms(dd[0]),
                    to_ms(dd[1]),
                    to_ms(dd[2]),
                    to_ms(dd[3]),
                    to_ms(dd[4]),
                    to_ms(dd[5]),
                    to_ms(dd[6]),
                    to_ms(dd[7]),
                    to_ms(dd[8]),
                    to_ms(dd[9]),
                    to_ms(dd[10]),
                );
            }
            crate::cardzones::report();
            crate::shadow::memory_line();
            if let Some(report) = ON_EVERY_REPORT.get() {
                report();
            }
            #[cfg(feature = "diagnostics")]
            {
                crate::copystat::log(std::mem::take(&mut self.copy_stats_frames) as f64);
                let reports = ON_REPORT.lock().unwrap_or_else(|e| e.into_inner()).clone();
                for report in reports {
                    report();
                }
                self.plots.taken(&TAKEN_BY_LINES);
                for (why, n) in drops.iter().take(40) {
                    tracing::debug!(
                        "draws dropped without a host pipeline: {:.1} a frame, {why}",
                        *n as f64 / frames
                    );
                }
            }
        }
        crate::game_identity::refresh(hwnd);
    }
}

impl Host {
                                                                pub(crate) fn present(
        &self,
        shown: &crate::resource::HostTexture,
        over: &[std::sync::Arc<crate::resource::HostTexture>],
        spaces: [u32; 2],
        frame: u64,
    ) -> Option<bool> {
        let _zone = jaxe_tracy::zone!("present: copy and Present");
        let desc = unsafe { shown.texture.GetDesc() };
        let Some(viewed) = swap_format(desc.Format) else {
            tracing::warn!(format = desc.Format.0, "present: a picture of this format cannot be presented");
            return None;
        };
        let told_hdr = crate::hdr::display_info().is_some();
        let base_space = crate::hdr::plane_space(spaces[0], desc.Format, told_hdr);
        let mut base = (shown, desc.Format, viewed, desc.Width as u32, desc.Height, base_space);
        let mut over: Vec<(
            &crate::resource::HostTexture,
            DXGI_FORMAT,
            DXGI_FORMAT,
            u32,
            u32,
            crate::hdr::Space,
        )> = over
            .iter()
            .enumerate()
            .filter_map(|(i, plane)| {
                let of = unsafe { plane.texture.GetDesc() };
                let Some(viewed) = swap_format(of.Format) else {
                    static ONCE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
                    if !ONCE.swap(true, Ordering::Relaxed) {
                        tracing::warn!(format = of.Format.0, "present: a plane of this format is not shown (said once)");
                    }
                    return None;
                };
                let word = spaces.get(i + 1).copied().unwrap_or(crate::hdr::UNKNOWN_SPACE);
                let space = crate::hdr::plane_space(word, of.Format, told_hdr);
                Some((&**plane, of.Format, viewed, of.Width as u32, of.Height, space))
            })
            .collect();
        if told_hdr {
            static SAID: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
            if !SAID.swap(true, Ordering::Relaxed) {
                tracing::info!(
                    planes = 1 + over.len(),
                    base_space = ?base.5,
                    base_format = desc.Format.0,
                    over_spaces = ?over.iter().map(|plane| plane.5).collect::<Vec<_>>(),
                    over_formats = ?over.iter().map(|plane| plane.1.0).collect::<Vec<_>>(),
                    "HDR: the title presents these planes and colour spaces"
                );
            }
        }
        if told_hdr {
            let mut all = Vec::with_capacity(1 + over.len());
            all.push(base);
            all.extend(over.drain(..));
            let base_at = all
                .iter()
                .position(|plane| crate::hdr::is_hdr_plane(plane.5))
                .unwrap_or(0);
            if base_at != 0 {
                static SAID: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
                if !SAID.swap(true, Ordering::Relaxed) {
                    tracing::info!(
                        planes = all.len(),
                        base = base_at,
                        base_space = ?all[base_at].5,
                        base_format = all[base_at].1.0,
                        first_space = ?all[0].5,
                        first_format = all[0].1.0,
                        "HDR: the title's HDR plane is the base; the planes before it go over it"
                    );
                }
            }
            base = all.remove(base_at);
            over = all;
        }
        if told_hdr && over.len() > 1 {
            static SAID: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
            if !SAID.swap(true, Ordering::Relaxed) {
                tracing::debug!(
                    planes = over.len() + 1,
                    "present: HDR compositing reads the base and the first plane over it only"
                );
            }
        }
        let own = (base.3, base.4);
        let (width, height) = over.iter().fold(own, |(w, h), plane| (w.max(plane.3), h.max(plane.4)));
        let hdr_planes = crate::hdr::is_hdr_plane(base.5)
            || over.iter().any(|plane| crate::hdr::is_hdr_plane(plane.5));
        let format = if told_hdr {
            DXGI_FORMAT_R10G10B10A2_UNORM
        } else {
            match swap_format(base.1) {
                Some(format) => format,
                None => {
                    tracing::warn!(format = (base.1).0, "present: a picture of this format cannot be presented");
                    return None;
                }
            }
        };
        if !over.is_empty() {
            static ONCE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
            if !ONCE.swap(true, Ordering::Relaxed) {
                tracing::debug!(
                    first = ?own,
                    over = ?over.iter().map(|plane| (plane.3, plane.4)).collect::<Vec<_>>(),
                    picture = ?(width, height),
                    frame,
                    "present: the title presents more than one plane; the later ones are blended over the first"
                );
            }
        }
        let mut presenter = self.presenter.lock().unwrap_or_else(|e| e.into_inner());
        if presenter.is_none() {
            *presenter = match self.presenter(width, height, format) {
                Ok(p) => Some(p),
                Err(e) => {
                    tracing::warn!(error = %e, "swap chain: not made");
                    return None;
                }
            };
        }
        let p = presenter.as_mut()?;
        if (p.width, p.height, p.format) != (width, height, format) {
            settle_now(WHY_SYNC);
            crate::dlssfg::before_resize();
            let resized = unsafe {
                p.swap_chain
                    .ResizeBuffers(BUFFERS, width, height, format, swap_chain_flags())
            };
            match resized {
                Ok(()) => {
                    (p.width, p.height, p.format) = (width, height, format);
                    match p.follow.current() {
                        Some((hdr10, display)) => {
                            crate::hdr::set_swap_chain(&p.swap_chain, hdr10, format, Some(display));
                        }
                        None => crate::hdr::apply_swap_chain(&p.swap_chain, format),
                    }
                    tracing::info!(
                        width,
                        height,
                        format = format.0,
                        frame,
                        "swap chain: buffers made again for another size or format"
                    );
                    self.log_video_memory("right after the swap chain's buffers were made again");
                }
                Err(e) => {
                    tracing::warn!(error = %e, width, height, "swap chain: not resized");
                    return None;
                }
            }
        }
        if let Some((hdr10, display)) = p.follow.check(p.hwnd)
            && told_hdr
        {
            settle_now(WHY_SYNC);
            crate::hdr::set_swap_chain(&p.swap_chain, hdr10, p.format, Some(display));
        }
        let out = if crate::hdr::hdr_active() {
            Some(crate::hdr::Out::Pq)
        } else if told_hdr && hdr_planes {
            Some(crate::hdr::Out::Sdr)
        } else {
            None
        };
        let composed = match out {
            Some(crate::hdr::Out::Pq) => {
                !over.is_empty()
                    || !crate::hdr::passthrough(base.5, base.1)
                    || crate::planes::exposure_active()
            }
            Some(crate::hdr::Out::Sdr) => true,
            None => false,
        };
        let whole = !composed
            && base.2 == format
            && own == (width, height)
            && !crate::planes::exposure_active()
            && crate::planes::aspect_viewport([width, height]).is_none();
        let read_now = crate::capture::wanted(frame) || crate::capture::listed(frame);
        let laid: Vec<crate::dlssfg::Over> = over.iter().map(|plane| (plane.0, plane.2, plane.5)).collect();
        let plain = read_now || out == Some(crate::hdr::Out::Sdr);
        if crate::dlssfg::present(
            self,
            &p.swap_chain,
            base.0,
            base.2,
            base.5,
            out,
            &laid,
            [own.0, own.1],
            [width, height],
            format,
            plain,
        ) {
            p.meter.frame(p.hwnd);
            return Some(false);
        }
        unsafe {
            let index = p.swap_chain.GetCurrentBackBufferIndex();
            let Ok(back) = p.swap_chain.GetBuffer::<ID3D12Resource>(index) else {
                return None;
            };
            let mut air = 0;
            let slot = if late() && !read_now {
                let finished = FINISHED.load(Ordering::Acquire);
                air = p.ahead.iter().filter(|(_, flown)| *flown > finished).count() as u64;
                p.ahead.iter().position(|(_, flown)| *flown <= finished).or_else(|| {
                    let list = self.new_list().ok()?;
                    list.close();
                    p.ahead.push((list, 0));
                    Some(p.ahead.len() - 1)
                })
            } else {
                None
            };
            let copy = match slot {
                Some(i) => &p.ahead[i].0,
                None => &p.copy,
            };
            copy.reset();
            let list = &copy.list;
            crate::cardzones::layer(list, false, "layer: the present's copy");
            let reads = if whole { crate::barriers::ACCESS_COPY_SOURCE } else { crate::barriers::ACCESS_SHADER_RESOURCE };
            let (mut read, mut unread) = crate::barriers::bracket(base.0, reads);
            for plane in &over {
                let (there, from) = crate::barriers::bracket(plane.0, crate::barriers::ACCESS_SHADER_RESOURCE);
                read.extend(there);
                unread.extend(from);
            }
            crate::barriers::record_textures(list, &read);
            let exact: Vec<[crate::barriers::Texture; 2]> = if whole && crate::xefg::presents() {
                base.0
                    .layouts()
                    .into_iter()
                    .filter(|&(_, layout)| {
                        layout != crate::barriers::LAYOUT_COPY_SOURCE
                            && crate::barriers::holds(layout, crate::barriers::ACCESS_COPY_SOURCE)
                    })
                    .map(|(sub, layout)| {
                        crate::barriers::around(&base.0.texture, sub, layout, crate::barriers::ACCESS_COPY_SOURCE)
                    })
                    .collect()
            } else {
                Vec::new()
            };
            if !exact.is_empty() {
                let to_copy_source: Vec<_> = exact.iter().map(|b| b[0]).collect();
                crate::barriers::record_textures(list, &to_copy_source);
                unread.extend(exact.into_iter().map(|b| b[1]));
            }
            if whole {
                if let Some(inputs) = crate::xefg::tag(list, &base.0.texture, D3D12_RESOURCE_STATE_COPY_SOURCE, [width, height]) {
                    copy.hold(Box::new(inputs));
                }
            } else if !crate::xefg::on() {
                if let Some(inputs) = crate::xefg::tag(list, &base.0.texture, D3D12_RESOURCE_STATES(0x40 | 0x80), [own.0, own.1]) {
                    copy.hold(Box::new(inputs));
                }
            }
            let drawn = !whole || !over.is_empty();
            let mut state = D3D12_RESOURCE_STATE_PRESENT;
            let to = |state: &mut D3D12_RESOURCE_STATES, next: D3D12_RESOURCE_STATES| {
                list.ResourceBarrier(&[transition(&back, *state, next)]);
                *state = next;
            };
            if whole {
                to(&mut state, D3D12_RESOURCE_STATE_COPY_DEST);
                list.CopyResource(&back, &base.0.texture);
            }
            if drawn {
                to(&mut state, D3D12_RESOURCE_STATE_RENDER_TARGET);
                if composed {
                    let out = out.expect("a composed frame has an output");
                    let overlay = over.first().map(|plane| (&plane.0.texture, plane.2, plane.5));
                    crate::planes::record_hdr(
                        self,
                        list,
                        &back,
                        [width, height],
                        format,
                        (&base.0.texture, base.2, base.5),
                        overlay,
                        out,
                    );
                    if crate::xefg::on() && out == crate::hdr::Out::Pq {
                        if let Some(hudless) = crate::xefg::hudless_like(&self.device, &back) {
                            let direct = base.5 == crate::hdr::Space::Pq2020
                                && base.2 == format
                                && own == (width, height);
                            if direct {
                                list.ResourceBarrier(&[transition(
                                    &hudless,
                                    crate::xefg::HUDLESS_REST,
                                    D3D12_RESOURCE_STATE_COPY_DEST,
                                )]);
                                list.CopyResource(&hudless, &base.0.texture);
                                list.ResourceBarrier(&[transition(
                                    &hudless,
                                    D3D12_RESOURCE_STATE_COPY_DEST,
                                    crate::xefg::HUDLESS_REST,
                                )]);
                            } else {
                                list.ResourceBarrier(&[transition(
                                    &hudless,
                                    crate::xefg::HUDLESS_REST,
                                    D3D12_RESOURCE_STATE_RENDER_TARGET,
                                )]);
                                crate::planes::record_hdr_whole(
                                    self,
                                    list,
                                    &hudless,
                                    [width, height],
                                    format,
                                    (&base.0.texture, base.2, base.5),
                                    None,
                                    crate::hdr::Out::Pq,
                                );
                                list.ResourceBarrier(&[transition(
                                    &hudless,
                                    D3D12_RESOURCE_STATE_RENDER_TARGET,
                                    crate::xefg::HUDLESS_REST,
                                )]);
                            }
                            if let Some(inputs) = crate::xefg::tag(list, &hudless, crate::xefg::HUDLESS_REST, [width, height]) {
                                copy.hold(Box::new(inputs));
                            }
                        }
                    }
                } else {
                    if !whole {
                        crate::planes::record(self, list, &back, [width, height], format, &base.0.texture, base.2, false);
                        if crate::xefg::on() {
                            match crate::xefg::hudless_like(&self.device, &back) {
                                Some(hudless) => {
                                    to(&mut state, D3D12_RESOURCE_STATE_COPY_SOURCE);
                                    list.ResourceBarrier(&[transition(&hudless, crate::xefg::HUDLESS_REST, D3D12_RESOURCE_STATE_COPY_DEST)]);
                                    list.CopyResource(&hudless, &back);
                                    list.ResourceBarrier(&[transition(&hudless, D3D12_RESOURCE_STATE_COPY_DEST, crate::xefg::HUDLESS_REST)]);
                                    if let Some(inputs) = crate::xefg::tag(list, &hudless, crate::xefg::HUDLESS_REST, [width, height]) {
                                        copy.hold(Box::new(inputs));
                                    }
                                    to(&mut state, D3D12_RESOURCE_STATE_RENDER_TARGET);
                                }
                                None => {
                                    if let Some(inputs) = crate::xefg::tag(list, &base.0.texture, D3D12_RESOURCE_STATES(0x40 | 0x80), [own.0, own.1]) {
                                        copy.hold(Box::new(inputs));
                                    }
                                }
                            }
                        }
                    }
                    for plane in &over {
                        crate::planes::record(self, list, &back, [width, height], format, &plane.0.texture, plane.2, true);
                    }
                }
            }
            let capture = crate::capture::wanted(frame)
                .then(|| {
                    if drawn {
                        to(&mut state, D3D12_RESOURCE_STATE_COPY_SOURCE);
                        crate::capture::read_back(&self.device, list, &back)
                    } else {
                        crate::capture::read_back(&self.device, list, &base.0.texture)
                    }
                })
                .flatten();
            let show_overlay = crate::overlay::shown();
            if show_overlay && state != D3D12_RESOURCE_STATE_COPY_DEST {
                to(&mut state, D3D12_RESOURCE_STATE_COPY_DEST);
            }
            let overlay =
                if show_overlay { crate::overlay::record(self, list, &back, format, width, height) } else { None };
            let shot = crate::screenshot::take()
                .then(|| {
                    if state != D3D12_RESOURCE_STATE_COPY_SOURCE {
                        to(&mut state, D3D12_RESOURCE_STATE_COPY_SOURCE);
                    }
                    crate::screenshot::record(&self.device, list, &back)
                })
                .flatten();
            #[cfg(feature = "diagnostics")]
            let probe = if slot.is_some() { None } else { crate::capture::probe(&self.device, list, &base.0.texture) };
            #[cfg(feature = "diagnostics")]
            let rows = crate::passrec::rows(list, &base.0.texture, frame);
            crate::barriers::record_textures(list, &unread);
            if state != D3D12_RESOURCE_STATE_PRESENT {
                to(&mut state, D3D12_RESOURCE_STATE_PRESENT);
            }
            crate::cardzones::layer_close(list);
            copy.close();
            let flown = match slot {
                Some(i) => {
                    let flown = self.execute_own(copy);
                    p.ahead[i].1 = flown;
                    flown
                }
                None => {
                    self.execute(&[copy]);
                    0
                }
            };
            #[cfg(feature = "diagnostics")]
            crate::passrec::rows_sent(rows, flown);
            if let Some(panel) = overlay {
                retire(panel);
            }
            if let Some(shot) = shot {
                if flown != 0 {
                    retire(shot.arm());
                } else {
                    shot.finish();
                }
            }
            if let Some((buffer, footprint)) = capture {
                crate::capture::save_read_back(frame, &buffer, &footprint);
            }
            {
                let _zone = jaxe_tracy::zone!("swap chain Present");
                let called = std::time::Instant::now();
                crate::xefg::before_present();
                presented(p.swap_chain.Present(0, present_flags()));
                crate::xefg::after_present();
                if flown != 0 {
                    present_ahead(flown, air, called.elapsed());
                }
            }
            p.meter.frame(p.hwnd);
            #[cfg(feature = "diagnostics")]
            return Some(probe.is_some_and(|b| crate::capture::black(&b)));
            #[cfg(not(feature = "diagnostics"))]
            Some(false)
        }
    }

    fn presenter(
        &self,
        width: u32,
        height: u32,
        format: DXGI_FORMAT,
    ) -> windows::core::Result<Presenter> {
        let hwnd = match noted_title_window().or_else(title_window) {
            Some(hwnd) => hwnd,
            None => window(width, height)?,
        };
        self.log_video_memory("right before the swap chain is made");
        unsafe {
            let factory: IDXGIFactory2 = CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0))?;
            let mut tearing = windows::core::BOOL(0);
            let asked = factory.cast::<IDXGIFactory5>().and_then(|f| {
                f.CheckFeatureSupport(
                    DXGI_FEATURE_PRESENT_ALLOW_TEARING,
                    std::ptr::from_mut(&mut tearing).cast(),
                    std::mem::size_of::<windows::core::BOOL>() as u32,
                )
            });
            let no_tearing = std::env::var("JAXE_NO_TEARING")
                .ok()
                .is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "on" | "true"));
            TEARING.store(!no_tearing && asked.is_ok() && tearing.as_bool(), Ordering::Relaxed);
            let desc = DXGI_SWAP_CHAIN_DESC1 {
                Width: width,
                Height: height,
                Format: format,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                BufferCount: BUFFERS,
                SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
                Flags: swap_chain_flags().0 as u32,
                ..Default::default()
            };
            let swap_chain = match crate::xefg::swap_chain(&factory, &self.device, &self.queues[crate::queues::GRAPHICS], hwnd, &desc) {
                Some(chain) => chain,
                None => factory
                    .CreateSwapChainForHwnd(&self.queues[crate::queues::GRAPHICS], hwnd, &desc, None, None)?
                    .cast::<IDXGISwapChain3>()?,
            };
            crate::hdr::apply_swap_chain(&swap_chain, format);
            let associated = swap_chain
                .GetParent::<IDXGIFactory1>()
                .and_then(|parent| parent.MakeWindowAssociation(hwnd, DXGI_MWA_NO_ALT_ENTER));
            if let Err(e) = associated {
                tracing::warn!(error = %e, "window: DXGI still handles Alt+Enter (its full-screen state shows nothing)");
            }
            SHOWN_IN.store(hwnd.0 as usize, Ordering::Release);
            let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
                Some(hwnd),
                crate::display_awake::WM_APP_DISPLAY_AWAKE,
                windows::Win32::Foundation::WPARAM(0),
                windows::Win32::Foundation::LPARAM(0),
            );
            let display_mode = std::env::var("JAXE_DISPLAY_MODE")
                .unwrap_or_default()
                .trim()
                .to_ascii_lowercase();
            match display_mode.as_str() {
                "borderless" | "borderless-fullscreen" | "borderless_fullscreen" | "fullscreen" | "exclusive" => {
                    let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
                        Some(hwnd),
                        WM_APP_BORDERLESS,
                        windows::Win32::Foundation::WPARAM(0),
                        windows::Win32::Foundation::LPARAM(0),
                    );
                    tracing::info!(
                        mode = %display_mode,
                        "display mode: borderless fullscreen queued on window thread"
                    );
                }
                _ => {}
            }
            let copy = self.new_list()?;
            copy.close();
            tracing::info!(
                width,
                height,
                format = format.0,
                tearing = TEARING.load(Ordering::Relaxed),
                "swap chain: presenting to a window"
            );
            self.log_video_memory("right after the swap chain is made");
            Ok(Presenter {
                swap_chain,
                width,
                height,
                format,
                copy,
                ahead: Vec::new(),
                hwnd,
                meter: Meter::new(),
                follow: crate::hdr::Follow::new(),
            })
        }
    }
}

 static TITLE_WINDOW: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

   pub fn note_title_window(hwnd: *mut std::ffi::c_void) {
    TITLE_WINDOW.store(hwnd as usize, Ordering::Release);
    crate::game_identity::created(HWND(hwnd));
}

   fn noted_title_window() -> Option<HWND> {
    let hwnd = HWND(TITLE_WINDOW.load(Ordering::Acquire) as *mut _);
    if hwnd.0.is_null() {
        return None;
    }
    unsafe {
        if !IsWindow(Some(hwnd)).as_bool() {
            return None;
        }
        if !IsWindowVisible(hwnd).as_bool() {
            let _ = ShowWindowAsync(hwnd, SW_SHOW);
        }
    }
    Some(hwnd)
}

  fn title_window() -> Option<HWND> {
    extern "system" fn visit(hwnd: HWND, found: LPARAM) -> windows::core::BOOL {
        let mut process = 0;
        unsafe {
            GetWindowThreadProcessId(hwnd, Some(&mut process));
            if process == windows::Win32::System::Threading::GetCurrentProcessId()
                && IsWindowVisible(hwnd).as_bool()
            {
                *(found.0 as *mut Option<HWND>) = Some(hwnd);
                return false.into();
            }
        }
        true.into()
    }
    let mut found: Option<HWND> = None;
    let _ = unsafe { EnumWindows(Some(visit), LPARAM(&raw mut found as isize)) };
    found
}

 static SHOWN_IN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

 pub(crate) fn shown_client_size() -> Option<[u32; 2]> {
    let hwnd = HWND(SHOWN_IN.load(Ordering::Acquire) as *mut _);
    if hwnd.0.is_null() {
        return None;
    }
    let mut rc = RECT::default();
    if unsafe { GetClientRect(hwnd, &mut rc) }.is_err() {
        return None;
    }
    let w = (rc.right - rc.left).max(0) as u32;
    let h = (rc.bottom - rc.top).max(0) as u32;
    (w > 0 && h > 0).then_some([w, h])
}

     pub(crate) fn shown_dpi() -> Option<(u32, u32)> {
    use windows::Win32::Foundation::RECT;
    use windows::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONEAREST, MonitorFromWindow};
    use windows::Win32::UI::WindowsAndMessaging::GetClientRect;
    #[link(name = "user32")]
    unsafe extern "system" {
        fn SetThreadDpiAwarenessContext(context: isize) -> isize;
    }
    #[link(name = "shcore")]
    unsafe extern "system" {
        fn GetDpiForMonitor(monitor: *mut std::ffi::c_void, kind: u32, x: *mut u32, y: *mut u32) -> i32;
    }
         const PER_MONITOR: isize = -4;
         const EFFECTIVE: u32 = 0;
    let hwnd = HWND(SHOWN_IN.load(Ordering::Acquire) as *mut _);
    if hwnd.0.is_null() {
        return None;
    }
    unsafe {
        let was = SetThreadDpiAwarenessContext(PER_MONITOR);
        let (mut x, mut y) = (0u32, 0u32);
        let asked = GetDpiForMonitor(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST).0, EFFECTIVE, &mut x, &mut y);
        let mut client = RECT::default();
        let sized = GetClientRect(hwnd, &mut client);
        if was != 0 {
            SetThreadDpiAwarenessContext(was);
        }
        (asked >= 0 && y > 0 && sized.is_ok() && client.bottom > client.top).then(|| (y, (client.bottom - client.top) as u32))
    }
}

   pub(crate) fn presented(result: windows::core::HRESULT) {
    crate::overlay::perf::presented();
    if result.0 == 0 {
        return;
    }
    static SAID: Mutex<Vec<i32>> = Mutex::new(Vec::new());
    let mut said = SAID.lock().unwrap_or_else(|e| e.into_inner());
    if !said.contains(&result.0) {
        said.push(result.0);
        tracing::warn!(
            result = format_args!("{:#010x}", result.0 as u32),
            message = %result.message(),
            "swap chain: Present did not plainly succeed (said once per result)"
        );
    }
}

      pub(crate) const TEXTURE_READ: u32 = 0x20 | 0x40 | 0x80;

   pub(crate) fn use_class(state: u32) -> u32 {
    if state & WRITE_STATES != 0 { state } else { TEXTURE_READ }
}

   pub(crate) fn legal_for(flags: u32, state: u32) -> u32 {
    const FORBIDDEN: [(u32, bool, u32); 4] = [
        (0x1, false, 0x4),
        (0x4, false, 0x8),
        (0x2, false, 0x10 | 0x20),
        (0x8, true, 0x40 | 0x80),
    ];
    FORBIDDEN
        .iter()
        .filter(|&&(flag, deny, _)| (flags & flag != 0) == deny)
        .fold(state, |s, &(_, _, bits)| s & !bits)
}

impl Host {
                        pub(crate) fn video_memory(&self) -> Option<[u64; 4]> {
        let adapter = self.adapter.as_ref()?;
        let mut own = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
        let mut shared = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
        unsafe {
            adapter
                .QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut own)
                .ok()?;
            adapter
                .QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_NON_LOCAL, &mut shared)
                .ok()?;
        }
        static LAST: [std::sync::atomic::AtomicU64; 3] = [const { std::sync::atomic::AtomicU64::new(0) }; 3];
        let now = [own.Budget, own.CurrentUsage, shared.CurrentUsage];
        let last = [0, 1, 2].map(|i| LAST[i].swap(now[i], Ordering::Relaxed));
        if last[0] != 0 && last[0].abs_diff(own.Budget) >= (256u64 << 20) {
            tracing::debug!(
                "card memory: the system changed its budget from {} MB to {} MB (frame {}); at the last look {} MB of \
                 the card's and {} MB of the PC's shared memory were in use",
                last[0] >> 20,
                own.Budget >> 20,
                crate::frame::current(),
                last[1] >> 20,
                last[2] >> 20
            );
            self.log_video_memory("right after that change");
        }
        Some([own.Budget, own.CurrentUsage, shared.Budget, shared.CurrentUsage])
    }

         pub(crate) fn adapter_name(&self) -> String {
        self.adapter
            .as_ref()
            .and_then(|a| unsafe { a.GetDesc1() }.ok())
            .map(|d| {
                let end = d.Description.iter().position(|&c| c == 0).unwrap_or(d.Description.len());
                String::from_utf16_lossy(&d.Description[..end]).trim().to_owned()
            })
            .unwrap_or_default()
    }

         pub(crate) fn adapter_memory(&self) -> u64 {
        self.adapter.as_ref().and_then(|a| unsafe { a.GetDesc1() }.ok()).map_or(0, |d| d.DedicatedVideoMemory as u64)
    }

         pub(crate) fn adapter_ids(&self) -> Option<(u32, u32)> {
        self.adapter
            .as_ref()
            .and_then(|a| unsafe { a.GetDesc1() }.ok())
            .map(|d| (d.VendorId, d.DeviceId))
    }

         pub(crate) fn is_amd(&self) -> bool {
        self.adapter
            .as_ref()
            .and_then(|a| unsafe { a.GetDesc1() }.ok())
            .is_some_and(|d| d.VendorId == 0x1002)
    }

                        pub(crate) fn video_memory_groups(&self) -> Option<[[u64; 4]; 2]> {
        let adapter = self.adapter.as_ref()?;
        let mut own = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
        let mut shared = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
        unsafe {
            adapter
                .QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut own)
                .ok()?;
            adapter
                .QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_NON_LOCAL, &mut shared)
                .ok()?;
        }
        let all = |m: &DXGI_QUERY_VIDEO_MEMORY_INFO| {
            [m.Budget, m.CurrentUsage, m.AvailableForReservation, m.CurrentReservation]
        };
        Some([all(&own), all(&shared)])
    }

         pub(crate) fn log_video_memory(&self, when: &str) {
        let Some([own, shared]) = self.video_memory_groups() else {
            return;
        };
        tracing::debug!(
            "video memory as the system counts it, {}: the card's own: budget {} MB, in use {} MB, {} MB could still be \
             reserved, {} MB reserved; the PC's shared with the card: budget {} MB, in use {} MB, {} MB could still be \
             reserved, {} MB reserved",
            when,
            own[0] >> 20,
            own[1] >> 20,
            own[2] >> 20,
            own[3] >> 20,
            shared[0] >> 20,
            shared[1] >> 20,
            shared[2] >> 20,
            shared[3] >> 20
        );
    }

                                       #[track_caller]
    pub(crate) fn shared_scratch(&self, pool: Pool, size: u64) -> Option<(ID3D12Resource, *mut u8)> {
        if let Some(buffer) = crate::heaps::buffer(
            &self.device,
            crate::heaps::Kind::Shared,
            pool,
            size,
            D3D12_RESOURCE_STATE_COMMON,
            D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
        ) {
            let mut data = std::ptr::null_mut();
            if unsafe { buffer.Map(0, None, Some(&mut data)) }.is_ok() {
                return Some((buffer, data.cast()));
            }
        }
        self.shared_buffer(pool, size)
    }

              #[track_caller]
    pub(crate) fn shared_buffer(&self, pool: Pool, size: u64) -> Option<(ID3D12Resource, *mut u8)> {
        crate::made::at("shared buffer", size);
        MADE[2].fetch_add(1, Ordering::Relaxed);
        MADE[3].fetch_add(size, Ordering::Relaxed);
        let heap = D3D12_HEAP_PROPERTIES {
            Type: D3D12_HEAP_TYPE_CUSTOM,
            CPUPageProperty: D3D12_CPU_PAGE_PROPERTY_WRITE_BACK,
            MemoryPoolPreference: D3D12_MEMORY_POOL_L0,
            ..Default::default()
        };
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: size.max(1),
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
            ..Default::default()
        };
        let mut buffer: Option<ID3D12Resource> = None;
        let mut data = std::ptr::null_mut();
        let made = unsafe {
            self.device
                .CreateCommittedResource(
                    &heap,
                    D3D12_HEAP_FLAG_NONE,
                    &desc,
                    D3D12_RESOURCE_STATE_COMMON,
                    None,
                    &mut buffer,
                )
                .and_then(|()| {
                    let b = buffer.as_ref().ok_or_else(windows::core::Error::empty)?;
                    b.Map(0, None, Some(&mut data))
                })
        };
        match made {
            Ok(()) => Some((
                buffer.inspect(|b| {
                    crate::hostmem::committed(pool, &heap, b);
                    crate::residency::set_resource(&self.device, b, crate::residency::Priority::Low);
                    note_buffer("shared", b, size);
                })?,
                data.cast(),
            )),
            Err(e) => {
                tracing::warn!(error = %e, size, "host buffers: no shared buffer");
                None
            }
        }
    }

                        pub(crate) fn card_mapped_buffer(&self, pool: Pool, size: u64) -> Option<(ID3D12Resource, *mut u8)> {
        self.card_mapped_buffer_as(pool, size, false)
    }

                        pub(crate) fn gpu_upload_supported(&self) -> bool {
        static SUPPORTED: OnceLock<bool> = OnceLock::new();
        *SUPPORTED.get_or_init(|| {
            let mut options = D3D12_FEATURE_DATA_D3D12_OPTIONS16::default();
            let asked = unsafe {
                self.device.CheckFeatureSupport(
                    D3D12_FEATURE_D3D12_OPTIONS16,
                    (&raw mut options).cast(),
                    size_of_val(&options) as u32,
                )
            };
            asked.is_ok() && options.GPUUploadHeapSupported.as_bool()
        })
    }

    pub(crate) fn card_mapped_buffer_as(
        &self,
        pool: Pool,
        size: u64,
        uav: bool,
    ) -> Option<(ID3D12Resource, *mut u8)> {
        if !self.gpu_upload_supported() {
            return None;
        }
        let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_GPU_UPLOAD, ..Default::default() };
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: size.max(1),
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            Flags: if uav { D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS } else { D3D12_RESOURCE_FLAG_NONE },
            ..Default::default()
        };
        let mut buffer: Option<ID3D12Resource> = None;
        let mut data = std::ptr::null_mut();
        let made = unsafe {
            self.device
                .CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, D3D12_RESOURCE_STATE_COMMON, None, &mut buffer)
                .and_then(|()| {
                    let b = buffer.as_ref().ok_or_else(windows::core::Error::empty)?;
                    b.Map(0, None, Some(&mut data))
                })
        };
        match made {
            Ok(()) => Some((
                buffer.inspect(|b| {
                    crate::hostmem::committed(pool, &heap, b);
                    crate::residency::set_resource(&self.device, b, crate::residency::Priority::Elevated);
                    note_buffer("mapped in the card's memory", b, size);
                })?,
                data.cast(),
            )),
            Err(e) => {
                tracing::warn!(error = %e, size, "host buffers: no buffer in the card's memory that the CPU maps");
                None
            }
        }
    }

                   #[track_caller]
    pub(crate) fn uav_buffer(&self, pool: Pool, size: u64) -> Option<ID3D12Resource> {
        crate::made::at("card buffer", size);
        MADE[4].fetch_add(1, Ordering::Relaxed);
        MADE[5].fetch_add(size, Ordering::Relaxed);
        let heap = D3D12_HEAP_PROPERTIES {
            Type: D3D12_HEAP_TYPE_DEFAULT,
            ..Default::default()
        };
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: size.max(1),
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
            ..Default::default()
        };
        let mut buffer: Option<ID3D12Resource> = None;
        let made = unsafe {
            self.device.CreateCommittedResource(
                &heap,
                D3D12_HEAP_FLAG_NONE,
                &desc,
                D3D12_RESOURCE_STATE_COMMON,
                None,
                &mut buffer,
            )
        };
        match made {
            Ok(()) => buffer.inspect(|b| {
                crate::hostmem::committed(pool, &heap, b);
                crate::residency::set_resource(&self.device, b, crate::residency::Priority::Elevated);
                note_buffer("unordered access", b, size);
            }),
            Err(e) => {
                tracing::warn!(error = %e, size, "host buffers: no unordered-access buffer");
                None
            }
        }
    }

                                       #[track_caller]
    pub(crate) fn buffer_heap(&self, pool: Pool, bytes: u64) -> Option<ID3D12Heap> {
        crate::made::at("card heap", bytes);
        MADE[4].fetch_add(1, Ordering::Relaxed);
        MADE[5].fetch_add(bytes, Ordering::Relaxed);
        let desc = D3D12_HEAP_DESC {
            SizeInBytes: bytes.max(1),
            Properties: D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() },
            Alignment: 0,
            Flags: D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS,
        };
        let mut heap: Option<ID3D12Heap> = None;
        let made = unsafe { self.device.CreateHeap(&desc, &mut heap) };
        match made.as_ref().ok().and(heap) {
            Some(heap) => {
                crate::hostmem::heap(pool, &heap);
                crate::residency::set_heap(&self.device, &heap, crate::residency::Priority::Elevated);
                Some(heap)
            }
            None => {
                tracing::warn!(error = ?made.err(), bytes, "host buffers: no heap in the card's memory for buffers");
                None
            }
        }
    }

    pub(crate) fn owned_title_buffer(
        &self,
        size: u64,
        placement: Option<(&ID3D12Heap, u64)>,
    ) -> Option<ID3D12Resource> {
        let device = self.device.cast::<ID3D12Device10>().ok()?;
        let desc = D3D12_RESOURCE_DESC1 {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: size.max(1),
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
            ..Default::default()
        };
        let mut buffer: Option<ID3D12Resource> = None;
        let made = unsafe {
            if let Some((heap, offset)) = placement {
                device.CreatePlacedResource2(heap, offset, &desc, D3D12_BARRIER_LAYOUT_UNDEFINED, None, None, &mut buffer)
            } else {
                crate::made::at("card buffer", size);
                MADE[4].fetch_add(1, Ordering::Relaxed);
                MADE[5].fetch_add(size, Ordering::Relaxed);
                let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
                device.CreateCommittedResource3(
                    &heap,
                    D3D12_HEAP_FLAG_NONE,
                    &desc,
                    D3D12_BARRIER_LAYOUT_UNDEFINED,
                    None,
                    None,
                    None,
                    &mut buffer,
                ).map(|()| {
                    if let Some(buffer) = &buffer {
                        crate::hostmem::committed(Pool::Copies, &heap, buffer);
                        note_buffer("unordered access", buffer, size);
                    }
                })
            }
        };
        match made {
            Ok(()) => buffer,
            Err(error) => {
                tracing::warn!(%error, size, placed = placement.is_some(), "host buffers: no GPU-owned title buffer");
                None
            }
        }
    }

                                       #[track_caller]
    pub(crate) fn uav_buffer_in_heap(&self, pool: Pool, size: u64) -> Option<(ID3D12Resource, ID3D12Heap)> {
        self.uav_buffer_in_heap_of(pool, size, D3D12_HEAP_TYPE_DEFAULT)
    }

              #[track_caller]
    pub(crate) fn uav_buffer_in_heap_of(
        &self,
        pool: Pool,
        size: u64,
        heap_type: D3D12_HEAP_TYPE,
    ) -> Option<(ID3D12Resource, ID3D12Heap)> {
        crate::made::at("card buffer", size);
        MADE[4].fetch_add(1, Ordering::Relaxed);
        MADE[5].fetch_add(size, Ordering::Relaxed);
        let desc = D3D12_HEAP_DESC {
            SizeInBytes: size.max(1),
            Properties: D3D12_HEAP_PROPERTIES {
                Type: heap_type,
                ..Default::default()
            },
            Alignment: 0,
            Flags: D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS,
        };
        let mut heap: Option<ID3D12Heap> = None;
        let made = unsafe { self.device.CreateHeap(&desc, &mut heap) };
        let heap = match made.ok().and(heap) {
            Some(heap) => heap,
            None => {
                tracing::warn!(size, "host buffers: no heap in the card's memory for an unordered-access buffer");
                return None;
            }
        };
        crate::hostmem::heap(pool, &heap);
        crate::residency::set_heap(&self.device, &heap, crate::residency::Priority::Elevated);
        let buffer = self.uav_buffer_from(&heap, 0, size)?;
        note_buffer("unordered access, over a heap of its own", &buffer, size);
        Some((buffer, heap))
    }

                        pub(crate) fn uav_buffer_from(&self, heap: &ID3D12Heap, from: u64, size: u64) -> Option<ID3D12Resource> {
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: size.max(1),
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
            ..Default::default()
        };
        let mut buffer: Option<ID3D12Resource> = None;
        let made =
            unsafe { self.device.CreatePlacedResource(heap, from, &desc, D3D12_RESOURCE_STATE_COMMON, None, &mut buffer) };
        match made {
            Ok(()) => buffer,
            Err(e) => {
                tracing::warn!(error = %e, from, size, "host buffers: no unordered-access buffer placed in its heap");
                None
            }
        }
    }
}

   fn last_notes(runs: &[&HostList]) -> String {
    let mut text = String::new();
    for (i, r) in runs.iter().enumerate() {
        let notes = r.notes.lock().unwrap_or_else(|e| e.into_inner());
        for (n, _) in notes.iter().rev().take(6).rev() {
            text.push_str(&format!("; list {i} of {}, of its {}: {n}", runs.len(), notes.len()));
        }
    }
    text
}

  fn fault_in(va: u64, (start, bytes): (u64, u64)) -> String {
    let end = start + bytes;
    if va < start {
        format!(" (fault {:#x} below its source)", start - va)
    } else if va < end {
        format!(" (fault at source +{:#x})", va - start)
    } else {
        format!(" (fault {:#x} past its source's end)", va - end)
    }
}

          fn in_flight(history: &[D3D12_AUTO_BREADCRUMB_OP], markers: &[(u32, String)], done: usize) -> String {
    let barrier = |op: &D3D12_AUTO_BREADCRUMB_OP| *op == D3D12_AUTO_BREADCRUMB_OP_RESOURCEBARRIER || *op == D3D12_AUTO_BREADCRUMB_OP_BARRIER;
    let done = done.min(history.len());
    let on_barrier = history.get(done).is_some_and(barrier);
    let (mut before, mut after) = (done, done);
    if on_barrier {
        while before > 0 && barrier(&history[before - 1]) {
            before -= 1;
        }
        after = done + 1;
        while history.get(after).is_some_and(barrier) {
            after += 1;
        }
    }
    let from = history[..before].iter().rposition(barrier).map_or(0, |b| b + 1);
    let to = history[after..]
        .iter()
        .position(barrier)
        .map_or(history.len(), |b| (after + b).max((done + 1).min(history.len())));
    let mut text = format!(", commands {from}..{to} between its barriers:");
    let mut shown = 0;
    for i in from.max(before.saturating_sub(4))..to {
        let op = history[i];
        if op == D3D12_AUTO_BREADCRUMB_OP_SETMARKER || (barrier(&op) && i != done) || shown == 12 {
            continue;
        }
        shown += 1;
        let marker = i
            .checked_sub(1)
            .filter(|&m| history[m] == D3D12_AUTO_BREADCRUMB_OP_SETMARKER)
            .and_then(|m| markers.iter().find(|(at, _)| *at as usize == m))
            .map_or("no marker", |(_, s)| s.as_str());
        text.push_str(&format!("; command {i} (op {}): {marker}", op.0));
    }
    text
}

#[cfg(test)]
mod in_flight_tests {
    use super::*;

    const MARK: D3D12_AUTO_BREADCRUMB_OP = D3D12_AUTO_BREADCRUMB_OP_SETMARKER;
    const DRAW: D3D12_AUTO_BREADCRUMB_OP = D3D12_AUTO_BREADCRUMB_OP_DRAWINSTANCED;
    const NEW: D3D12_AUTO_BREADCRUMB_OP = D3D12_AUTO_BREADCRUMB_OP_BARRIER;

    #[test]
    fn an_enhanced_barrier_ends_the_window_and_a_stop_at_one_shows_both_sides() {
        let history = [MARK, DRAW, NEW, MARK, DRAW, NEW, MARK, DRAW];
        let markers = vec![(0, "aaaa".to_owned()), (3, "bbbb".to_owned()), (6, "cccc".to_owned())];
        let text = in_flight(&history, &markers, 4);
        assert!(text.starts_with(", commands 3..5 between its barriers:"), "{text}");
        assert!(!text.contains("aaaa") && !text.contains("cccc"), "{text}");
        let text = in_flight(&history, &markers, 2);
        assert!(text.starts_with(", commands 0..5 between its barriers:"), "{text}");
        assert!(text.contains("aaaa") && text.contains("bbbb"), "{text}");
        assert!(in_flight(&history[..2], &markers, 2).starts_with(", commands 0..2 between its barriers:"));
    }
}

pub(crate) fn transition(
    resource: &ID3D12Resource,
    before: D3D12_RESOURCE_STATES,
    after: D3D12_RESOURCE_STATES,
) -> D3D12_RESOURCE_BARRIER {
    D3D12_RESOURCE_BARRIER {
        Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
        Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
        Anonymous: D3D12_RESOURCE_BARRIER_0 {
            Transition: std::mem::ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER {
                pResource: unsafe { std::mem::transmute_copy(resource) },
                Subresource: D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
                StateBefore: before,
                StateAfter: after,
            }),
        },
    }
}

 fn window(width: u32, height: u32) -> windows::core::Result<HWND> {
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("jaxe-window".into())
        .spawn(move || {
            let made = make_window(width, height);
            let ok = made.is_ok();
            let _ = sender.send(made.map(|h| h.0 as usize));
            if ok {
                pump();
            }
        })
        .map_err(|_| windows::core::Error::empty())?;
    let hwnd = receiver
        .recv()
        .map_err(|_| windows::core::Error::empty())??;
    Ok(HWND(hwnd as *mut _))
}

 static ON_CLOSE: OnceLock<fn()> = OnceLock::new();

 pub fn set_on_close(close: fn()) {
    let _ = ON_CLOSE.set(close);
}

 static CURSOR_WANTED: OnceLock<fn() -> bool> = OnceLock::new();

 pub fn set_cursor_wanted(wanted: fn() -> bool) {
    let _ = CURSOR_WANTED.set(wanted);
}

extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if alt_enter(hwnd.0, message, wparam.0, lparam.0) {
        return LRESULT(0);
    }
    const HTCLIENT: isize = 1;
    if message == WM_SETCURSOR && (lparam.0 & 0xffff) == HTCLIENT
        && let Some(wanted) = CURSOR_WANTED.get()
        && !wanted()
    {
        unsafe {
            let _ = SetCursor(None);
        }
        return LRESULT(1);
    }
    const SC_CLOSE: usize = 0xF060;
    if message == WM_CLOSE || (message == WM_SYSCOMMAND && wparam.0 & 0xFFF0 == SC_CLOSE) || message == WM_DESTROY {
        if let Some(close) = ON_CLOSE.get() {
            unsafe {
                let _ = windows::Win32::UI::WindowsAndMessaging::ShowWindow(hwnd, windows::Win32::UI::WindowsAndMessaging::SW_HIDE);
            }
            close();
            return LRESULT(0);
        }
    }
    unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
}

          const WM_APP_BORDERLESS: u32 = 0x8000 + 0x4C;

pub fn alt_enter(hwnd: *mut std::ffi::c_void, message: u32, wparam: usize, lparam: isize) -> bool {
    if crate::display_awake::on_window_message(hwnd, message, wparam, SHOWN_IN.load(Ordering::Acquire)) {
        return true;
    }
    if message == WM_APP_BORDERLESS {
        if WINDOWED.lock().unwrap_or_else(|e| e.into_inner()).is_none() {
            switch_borderless(HWND(hwnd));
        }
        return true;
    }
    if hwnd as usize != 0 && hwnd as usize == SHOWN_IN.load(Ordering::Acquire) && !SWITCHING.load(Ordering::Relaxed) {
        let asked = BORDERLESS_ASKED.load(Ordering::Relaxed);
        if asked != 0 && (asked == 2) != BORDERLESS_NOW.load(Ordering::Relaxed) {
            switch_borderless(HWND(hwnd));
        }
    }
    const ALT: isize = 1 << 29;
    const REPEAT: isize = 1 << 30;
    const VK_RETURN: usize = 0x0D;
    let enter = match message {
        WM_SYSKEYDOWN => wparam == VK_RETURN,
        WM_SYSCHAR => wparam == usize::from(b'\r'),
        _ => false,
    };
    if !enter || lparam & ALT == 0 || hwnd as usize != SHOWN_IN.load(Ordering::Acquire) {
        return false;
    }
    if message == WM_SYSKEYDOWN && lparam & REPEAT == 0 {
        switch_borderless(HWND(hwnd));
        let now = BORDERLESS_NOW.load(Ordering::Relaxed);
        if BORDERLESS_ASKED.load(Ordering::Relaxed) != 0 {
            BORDERLESS_ASKED.store(if now { 2 } else { 1 }, Ordering::Relaxed);
        }
    }
    true
}

 static BORDERLESS_NOW: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
  static BORDERLESS_ASKED: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
 static SWITCHING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

  pub fn ask_borderless(on: Option<bool>) {
    BORDERLESS_ASKED.store(match on { None => 0, Some(false) => 1, Some(true) => 2 }, Ordering::Relaxed);
    let shown = SHOWN_IN.load(Ordering::Acquire);
    if shown != 0 {
        let _ = unsafe { PostMessageW(Some(HWND(shown as *mut _)), WM_NULL, WPARAM(0), LPARAM(0)) };
    }
}

 pub fn borderless_status() -> String {
    let key = if BORDERLESS_NOW.load(Ordering::Relaxed) { "status.borderless_on" } else { "status.borderless_off" };
    jaxe_core::i18n::text(key).to_owned()
}

 struct Windowed {
    hwnd: usize,
    style: isize,
    ex_style: isize,
    placement: WINDOWPLACEMENT,
}

unsafe impl Send for Windowed {}

static WINDOWED: Mutex<Option<Windowed>> = Mutex::new(None);

   struct Switched;
impl Drop for Switched {
    fn drop(&mut self) {
        SWITCHING.store(false, Ordering::Relaxed);
    }
}

fn switch_borderless(hwnd: HWND) {
    use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow};
    SWITCHING.store(true, Ordering::Relaxed);
    let _done = Switched;
    let was = WINDOWED.lock().unwrap_or_else(|e| e.into_inner()).take();
    unsafe {
        if let Some(was) = was.filter(|w| w.hwnd == hwnd.0 as usize) {
            SetWindowLongPtrW(hwnd, GWL_STYLE, was.style);
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, was.ex_style);
            let _ = SetWindowPlacement(hwnd, &was.placement);
            let _ = SetWindowPos(
                hwnd,
                None,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOOWNERZORDER | SWP_FRAMECHANGED,
            );
            mark_fullscreen(hwnd, false);
            BORDERLESS_NOW.store(false, Ordering::Relaxed);
            tracing::debug!("Alt+Enter: the window is back as it was");
            return;
        }
        let mut placement = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
        let mut monitor = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        if GetWindowPlacement(hwnd, &mut placement).is_err()
            || !GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut monitor).as_bool()
        {
            tracing::warn!("Alt+Enter: the window's place or its monitor is not known; the window stays as it is");
            return;
        }
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
        let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let frame = WS_OVERLAPPEDWINDOW.0 as isize;
        let edges = (WS_EX_DLGMODALFRAME | WS_EX_WINDOWEDGE | WS_EX_CLIENTEDGE | WS_EX_STATICEDGE).0 as isize;
        SetWindowLongPtrW(hwnd, GWL_STYLE, style & !frame);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex_style & !edges);
        let m = monitor.rcMonitor;
        let short = std::env::var("JAXE_BORDERLESS_SHORT")
            .ok()
            .is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "on" | "true"));
        let borderless_h = if short { (m.bottom - m.top).saturating_sub(1) } else { m.bottom - m.top };
        let _ = SetWindowPos(
            hwnd,
            Some(HWND_TOP),
            m.left,
            m.top,
            m.right - m.left,
            borderless_h,
            SWP_NOOWNERZORDER | SWP_FRAMECHANGED,
        );
        *WINDOWED.lock().unwrap_or_else(|e| e.into_inner()) =
            Some(Windowed { hwnd: hwnd.0 as usize, style, ex_style, placement });
        mark_fullscreen(hwnd, true);
        BORDERLESS_NOW.store(true, Ordering::Relaxed);
        tracing::debug!(
            left = m.left,
            top = m.top,
            width = m.right - m.left,
            height = m.bottom - m.top,
            "Alt+Enter: the window covers its monitor, without a frame"
        );
    }
}

    fn mark_fullscreen(hwnd: HWND, on: bool) {
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
    };
    use windows::Win32::UI::Shell::{ITaskbarList2, TaskbarList};
    unsafe {
        let started = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let marked = CoCreateInstance::<_, ITaskbarList2>(&TaskbarList, None, CLSCTX_INPROC_SERVER)
            .and_then(|taskbar| taskbar.HrInit().and_then(|()| taskbar.MarkFullscreenWindow(hwnd, on)));
        if let Err(e) = marked {
            tracing::warn!(error = %e, on, "window: the taskbar was not told the window is full-screen");
        }
        if started {
            CoUninitialize();
        }
    }
}

fn make_window(width: u32, height: u32) -> windows::core::Result<HWND> {
    const CLASS: PCWSTR = w!("jaxe");
    unsafe {
        let instance = GetModuleHandleW(None)?;
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(window_proc),
            hInstance: instance.into(),
            lpszClassName: CLASS,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            hIcon: crate::game_identity::icons().0,
            hIconSm: crate::game_identity::icons().1,
            ..Default::default()
        };
        RegisterClassExW(&class);
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: width as i32,
            bottom: height as i32,
        };
        AdjustWindowRect(&mut rect, WS_OVERLAPPEDWINDOW, false)?;
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            CLASS,
            crate::game_identity::TITLE,
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            rect.right - rect.left,
            rect.bottom - rect.top,
            None,
            None,
            Some(instance.into()),
            None,
        )
    }
}

fn pump() {
    let mut message = MSG::default();
    unsafe {
        while GetMessageW(&mut message, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    crate::display_awake::clear_for_thread();
}

#[cfg(test)]
mod copy_runs_tests {
    use super::*;

    #[test]
    fn flat_spans_merge_cover_and_meet() {
        let mut s = Spans::default();
        s.add(10, 20);
        s.add(30, 40);
        assert!(s.covers(10, 20));
        assert!(s.covers(12, 18));
        assert!(!s.covers(15, 25));
        assert!(!s.meets(20, 30));
        assert!(s.meets(19, 30));
        assert!(s.meets(20, 31));
        s.add(20, 30);
        let mut expected = std::collections::BTreeMap::new();
        expected.insert(10u64, 40u64);
        assert_eq!(s.0, expected);
        assert!(s.covers(10, 40));
    }

    #[test]
    fn copy_runs_into_subsumes_and_splits_overlaps() {
        let mut sc = CopyRunsScratch::default();
        let copies = [(1usize, 0u64, 100u64), (1, 20, 20), (1, 50, 10), (1, 20, 20)];
        copy_runs_into(&copies, true, &mut sc);
        assert_eq!(sc.run_bounds.len(), 2);
        assert_eq!(&sc.runs_data[sc.run_bounds[0].0..sc.run_bounds[0].1], &[0]);
        assert_eq!(&sc.runs_data[sc.run_bounds[1].0..sc.run_bounds[1].1], &[2, 3]);
    }

    #[test]
    fn copy_runs_into_multi_dest_and_touching() {
        let mut sc = CopyRunsScratch::default();
        let copies = [(1usize, 0u64, 10u64), (2, 0, 10), (1, 10, 10), (2, 5, 10), (1, 0, 0)];
        copy_runs_into(&copies, false, &mut sc);
        assert_eq!(sc.run_bounds.len(), 2);
        assert_eq!(&sc.runs_data[sc.run_bounds[0].0..sc.run_bounds[0].1], &[0, 1, 2]);
        assert_eq!(&sc.runs_data[sc.run_bounds[1].0..sc.run_bounds[1].1], &[3]);
    }
}
