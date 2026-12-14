                       use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};

use windows::core::Interface;

use crate::ffx::{self, Header};
use crate::object::This;

 #[repr(C)]
#[derive(Clone, Copy)]
struct CreateUpscale {
    header: Header,
    flags: u32,
    max_render: [u32; 2],
    max_upscale: [u32; 2],
    message: Option<Message>,
}

  #[repr(C)]
struct UpscaleVersion {
    header: Header,
    version: u32,
}

 type Message = unsafe extern "C" fn(kind: u32, text: *const u16);

  #[repr(C)]
#[derive(Clone, Copy)]
struct DispatchUpscale {
    header: Header,
    command_list: *mut c_void,
              resources: [ffx::Resource; 7],
    jitter: [f32; 2],
    vectors_scale: [f32; 2],
    render: [u32; 2],
    upscale: [u32; 2],
    sharpen: u8,
    sharpness: f32,
    frame_ms: f32,
    pre_exposure: f32,
    reset: u8,
    planes: [f32; 2],
    fov: f32,
    meters: f32,
    flags: u32,
}

const _: () = {
    assert!(std::mem::size_of::<ffx::Resource>() == 0x30);
    assert!(std::mem::size_of::<CreateUpscale>() == 0x30);
    assert!(std::mem::offset_of!(DispatchUpscale, jitter) == 0x168);
    assert!(std::mem::offset_of!(DispatchUpscale, sharpness) == 0x18C);
    assert!(std::mem::offset_of!(DispatchUpscale, reset) == 0x198);
    assert!(std::mem::size_of::<DispatchUpscale>() == 0x1B0);
};

const OUTPUT: usize = 6;
  const REQUIRED: [usize; 3] = [0, 1, 2];

 const DISPLAY_RESOLUTION_MV: u32 = 1 << 1;
const MV_JITTERED: u32 = 1 << 2;
const DEPTH_INVERTED: u32 = 1 << 3;

 static PREPARED: OnceLock<Result<String, String>> = OnceLock::new();

   pub fn prepare() -> Result<String, String> {
    PREPARED
        .get_or_init(|| {
            let line = ffx::prepare()?;
            if ffx::versions(ffx::CREATE_UPSCALE).is_empty() {
                return Err(format!("the FidelityFX runtime offers no upscaler on this device ({line})"));
            }
            Ok(line)
        })
        .clone()
}

 pub fn ready() -> bool {
    PREPARED.get().is_some_and(Result::is_ok)
}

 static RUNNING: Mutex<Option<String>> = Mutex::new(None);

   static ASKED_VERSION: Mutex<Option<String>> = Mutex::new(None);
static ASKED_VERSION_KEY: AtomicU32 = AtomicU32::new(0);

 pub fn ask_version(version: Option<&str>) {
    let version = version.map(str::trim).filter(|v| !v.is_empty());
    let key = version.map_or(0, |v| v.chars().filter_map(|c| c.to_digit(10)).take(3).fold(0, |n, d| n * 10 + d));
    *ASKED_VERSION.lock().unwrap_or_else(|e| e.into_inner()) = version.map(str::to_owned);
    ASKED_VERSION_KEY.store(key, Relaxed);
}

 pub(crate) fn asked_version_key() -> u32 {
    ASKED_VERSION_KEY.load(Relaxed)
}

  pub fn version() -> Option<String> {
    let running = RUNNING.lock().unwrap_or_else(|e| e.into_inner()).clone();
    running.or_else(|| if ready() { ffx::versions(ffx::CREATE_UPSCALE).into_iter().next().map(|v| v.1) } else { None })
}

    struct Runtime {
         context: Mutex<ffx::Context>,
}

unsafe impl Send for Runtime {}
unsafe impl Sync for Runtime {}

impl Drop for Runtime {
    fn drop(&mut self) {
        let Some(api) = ffx::api() else { return };
        let context = self.context.get_mut().unwrap_or_else(|e| e.into_inner());
        let result = unsafe { (api.destroy)(context, std::ptr::null()) };
        if result != ffx::OK {
            tracing::warn!(result, "FSR: a context could not be destroyed");
        }
        DESTROYED.fetch_add(1, Relaxed);
    }
}

 pub(crate) struct Context {
    runtime: Option<Arc<Runtime>>,
}

 static CREATED: AtomicU64 = AtomicU64::new(0);
static DESTROYED: AtomicU64 = AtomicU64::new(0);
static REFUSED: AtomicU64 = AtomicU64::new(0);
  static EVALUATED: AtomicU64 = AtomicU64::new(0);
static FAILED: AtomicU64 = AtomicU64::new(0);
static SKIPPED: AtomicU64 = AtomicU64::new(0);

 unsafe extern "C" fn message(kind: u32, text: *const u16) {
    static SAID: AtomicU64 = AtomicU64::new(0);
    if text.is_null() || SAID.fetch_add(1, Relaxed) >= 50 {
        return;
    }
    let mut len = 0;
    while unsafe { text.add(len).read() } != 0 {
        len += 1;
    }
    let text = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(text, len) });
    let kind = if kind == 0 { "error" } else { "warning" };
    tracing::warn!(kind, "FSR: the runtime says: {}", text.trim_end());
}

  fn title_version(desc: *const u8) -> Option<u32> {
    let mut next = unsafe { desc.cast::<Header>().read_unaligned() }.next;
    for _ in 0..8 {
        if next.is_null() {
            return None;
        }
        let header = unsafe { next.read_unaligned() };
        if header.kind == ffx::CREATE_UPSCALE_VERSION {
            return Some(unsafe { next.cast::<UpscaleVersion>().read_unaligned() }.version);
        }
        next = header.next;
    }
    None
}

     pub(crate) fn create(desc: *const u8) -> (Context, u32) {
    let _zone = jaxe_tracy::zone!("upscaler: FSR context");
    let title = unsafe { desc.cast::<CreateUpscale>().read_unaligned() };
    let refused = |why: &str, result: u32| {
        REFUSED.fetch_add(1, Relaxed);
        tracing::error!(
            result,
            "FSR: the title's upscaler context was not made: {why}; its dispatches record nothing and the output keeps \
             what it had"
        );
        (Context { runtime: None }, if result == ffx::OK { ffx::ERROR } else { result })
    };
    let Some(api) = ffx::api() else { return refused("no FidelityFX runtime", ffx::ERROR) };
    let Some(mut backend) = ffx::backend() else { return refused("no host device", ffx::ERROR) };
    let version = title_version(desc);
    let mut version_desc = UpscaleVersion { header: Header::new(ffx::CREATE_UPSCALE_VERSION), version: version.unwrap_or(0) };
    let asked = ASKED_VERSION.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let mut override_desc = asked
        .or_else(|| std::env::var("JAXE_FSR_VERSION").ok())
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .and_then(|want| {
            ffx::versions(ffx::CREATE_UPSCALE)
                .into_iter()
                .find(|(_, name)| name == &want || name.starts_with(&format!("{want}.")))
                .map(|(id, name)| {
                    tracing::info!(requested = %want, selected = %name, id = format_args!("{id:#x}"), "FSR: overriding upscaler version (settings or JAXE_FSR_VERSION)");
                    ffx::OverrideVersion {
                        header: Header::new(ffx::OVERRIDE_VERSION),
                        version_id: id,
                    }
                })
        });
    if version.is_some() {
        if let Some(ref mut ov) = override_desc {
            version_desc.header.next = &mut ov.header;
        }
        backend.header.next = &mut version_desc.header;
    } else if let Some(ref mut ov) = override_desc {
        backend.header.next = &mut ov.header;
    }
    let mut create = CreateUpscale {
        header: Header { kind: ffx::CREATE_UPSCALE, next: &mut backend.header },
        flags: title.flags,
        max_render: title.max_render,
        max_upscale: title.max_upscale,
        message: Some(message as Message),
    };
    let mut context: ffx::Context = std::ptr::null_mut();
    let memory = |when| {
        if let Some(host) = crate::host::host() {
            host.log_video_memory(when);
        }
    };
    memory("right before the FSR context is made");
    let result = unsafe { (api.create)(&mut context, &mut create.header, std::ptr::null()) };
    memory("right after the FSR context is made");
    if result != ffx::OK || context.is_null() {
        return refused("the runtime refused it", result);
    }
    CREATED.fetch_add(1, Relaxed);
    let running = ffx::provider(&mut context);
    tracing::info!(
        flags = format_args!("{:#x}", title.flags),
        max_render = format_args!("{}x{}", title.max_render[0], title.max_render[1]),
        max_upscale = format_args!("{}x{}", title.max_upscale[0], title.max_upscale[1]),
        headers = version.map_or("none".to_owned(), |v| format!("{}.{}.{}", v >> 22, (v >> 12) & 0x3FF, v & 0xFFF)),
        runs = running.as_deref().unwrap_or("?"),
        "FSR: the title's upscaler context made"
    );
    *RUNNING.lock().unwrap_or_else(|e| e.into_inner()) = running;
    (Context { runtime: Some(Arc::new(Runtime { context: Mutex::new(context) })) }, ffx::OK)
}

     pub(crate) fn query(ctx: &Context, desc: *mut u8) -> Option<u32> {
    let runtime = ctx.runtime.as_ref()?;
    let api = ffx::api()?;
    let kind = unsafe { desc.cast::<Header>().read_unaligned() }.kind;
    let size = match kind {
        ffx::QUERY_UPSCALE_JITTER_PHASE_COUNT => 0x20,
        ffx::QUERY_UPSCALE_JITTER_OFFSET => 0x28,
        ffx::QUERY_UPSCALE_GPU_MEMORY => 0x18,
        _ => return None,
    };
    let mut copy = [0u64; 5];
    unsafe { std::ptr::copy_nonoverlapping(desc.cast_const(), copy.as_mut_ptr().cast::<u8>(), size) };
    copy[1] = 0;
    let mut context = runtime.context.lock().unwrap_or_else(|e| e.into_inner());
    Some(unsafe { (api.query)(&mut *context, copy.as_mut_ptr().cast()) })
}

  fn legacy_state(state: u32) -> u32 {
    const MAP: [(u32, u32); 9] = [
        (ffx::STATE_UNORDERED_ACCESS, 0x8),
        (ffx::STATE_COMPUTE_READ, 0x40),
        (1 << 3, 0x80),    
        (1 << 4, 0x800),   
        (1 << 5, 0x400),   
        (1 << 6, 0x200),   
        (1 << 8, 0x4),     
        (1 << 9, 0x10),    
        (1 << 0, 0),       
    ];
    MAP.iter().filter(|(bit, _)| state & bit != 0).fold(0, |s, (_, legacy)| s | legacy)
}

fn once_failed(what: &str, result: u32) {
    FAILED.fetch_add(1, Relaxed);
    static SAID: AtomicBool = AtomicBool::new(false);
    if !SAID.swap(true, Relaxed) {
        tracing::error!(
            what,
            result,
            "FSR: a call failed; the title's upscaled picture is not written (said once; counted)"
        );
    }
}

     pub(crate) fn dispatch(ctx: &Context, ctx_flags: u32, desc: *const u8, title_list: This) -> u32 {
    let _zone = jaxe_tracy::zone!("upscaler: FSR dispatch");
    let title = unsafe { desc.cast::<DispatchUpscale>().read_unaligned() };
    let Some(api) = ffx::api() else { return ffx::ERROR };
    let Some(runtime) = ctx.runtime.clone() else {
        SKIPPED.fetch_add(1, Relaxed);
        return ffx::ERROR;
    };
    let mut code = ffx::ERROR;
    let mut ran = false;
    crate::list::with_state(title_list, |list, state| {
        ran = true;
        let named = title.resources.map(|r| r.resource as This);
        let needs = |i: usize| if i == OUTPUT { ffx::STATE_UNORDERED_ACCESS } else { ffx::STATE_COMPUTE_READ };
        let moved: Vec<(usize, u32, u32)> = (0..7)
            .filter(|&i| !named[i].is_null() && crate::resource::host_side(named[i]).is_some())
            .filter(|&i| title.resources[i].state & needs(i) == 0)
            .map(|i| (i, legacy_state(title.resources[i].state), legacy_state(needs(i))))
            .collect();
        for &(i, from, to) in &moved {
            crate::barriers::title_transition(list, named[i] as usize, u32::MAX, from, to);
        }
        let host: Vec<_> = (0..7)
            .map(|i| match i {
                OUTPUT => crate::dlss::output_resource(list, named[i]),
                _ => crate::dlss::input_resource(list, named[i]),
            })
            .collect();
        let missing: Vec<usize> = REQUIRED.into_iter().chain([OUTPUT]).filter(|&i| host[i].is_none()).collect();
        let mut result = None;
        if missing.is_empty() {
            let mut d = title;
            d.header.next = std::ptr::null_mut();
            d.command_list = list.list.as_raw();
            for (i, resource) in d.resources.iter_mut().enumerate() {
                let stated = if moved.iter().any(|m| m.0 == i) { needs(i) } else { title.resources[i].state };
                *resource = match host[i] {
                    Some(h) => ffx::resource(h, stated),
                    None => ffx::Resource::NONE,
                };
            }
            let sharpness = crate::sharpen::strength();
            d.sharpen = u8::from(sharpness > 0.0);
            d.sharpness = sharpness;
            let mut context = runtime.context.lock().unwrap_or_else(|e| e.into_inner());
            result = Some(unsafe { (api.dispatch)(&mut *context, &d.header) });
        } else {
            SKIPPED.fetch_add(1, Relaxed);
            static SAID: AtomicBool = AtomicBool::new(false);
            if !SAID.swap(true, Relaxed) {
                tracing::warn!(
                    missing = ?missing,
                    "FSR: a dispatch recorded nothing; a resource the title named (by its place: colour 0, depth 1, \
                     motion vectors 2, output 6) has no host copy, and the output keeps what it had (said once; counted)"
                );
            }
        }
        for &(i, from, to) in &moved {
            crate::barriers::title_transition(list, named[i] as usize, u32::MAX, to, from);
        }
        let Some(result) = result else { return };
        state.after_foreign(list);
        list.hold(Box::new(runtime.clone()));
        if result != ffx::OK {
            once_failed("dispatching", result);
            return;
        }
        EVALUATED.fetch_add(1, Relaxed);
        code = ffx::OK;
        crate::dlssfg::dispatched(
            list,
            title_list,
            &crate::dlssfg::Dispatched {
                depth: named[1],
                vectors: named[2],
                render: title.render,
                upscale: title.upscale,
                vectors_scale: title.vectors_scale,
                jitter: title.jitter,
                reset: title.reset != 0,
                planes: title.planes,
                fov: title.fov,
                depth_inverted: ctx_flags & DEPTH_INVERTED != 0,
                vectors_jittered: ctx_flags & MV_JITTERED != 0,
                vectors_at_output: ctx_flags & DISPLAY_RESOLUTION_MV != 0,
            },
        );
    });
    if !ran {
        SKIPPED.fetch_add(1, Relaxed);
    }
    code
}

 #[cfg(feature = "diagnostics")]
pub(crate) fn report(frames: f64) -> String {
    let per = |v: &AtomicU64| v.swap(0, Relaxed) as f64 / frames;
    format!(
        "FSR {:.2} dispatched, {:.2} failed, {:.2} with nothing recorded (no host list, resource or context); since \
         the start {} contexts made, {} destroyed, {} refused",
        per(&EVALUATED),
        per(&FAILED),
        per(&SKIPPED),
        CREATED.load(Relaxed),
        DESTROYED.load(Relaxed),
        REFUSED.load(Relaxed),
    )
}
