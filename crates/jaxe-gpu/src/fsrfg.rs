                          use std::ffi::c_void;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use windows::Win32::Graphics::Direct3D12::{ID3D12GraphicsCommandList, ID3D12Resource};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT, DXGI_FORMAT_R16G16B16A16_FLOAT};
use windows::core::Interface;

use crate::ffx::{self, Header, OK, Resource};

 const MOTION_VECTORS_AT_OUTPUT: u32 = 1 << 1;
const MOTION_VECTORS_JITTERED: u32 = 1 << 2;
const DEPTH_INVERTED: u32 = 1 << 3;
const HIGH_DYNAMIC_RANGE: u32 = 1 << 5;

 const NO_SWAP_CHAIN: u32 = 1 << 3;

  const HEADERS_VERSION: u32 = (4 << 22) | 2;

 const TRANSFER_SRGB: u32 = 0;
const TRANSFER_PQ: u32 = 1;
const TRANSFER_SCRGB: u32 = 2;

 #[repr(C)]
struct CreateDesc {
    header: Header,
    flags: u32,
    display: [u32; 2],
    max_render: [u32; 2],
    format: u32,
}

 #[repr(C)]
struct CreateVersion {
    header: Header,
    version: u32,
}

 #[repr(C)]
struct OverrideVersion {
    header: Header,
    id: u64,
}

 static LIVE_PIN: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

 pub fn pin_version(version: Option<&str>) {
    *LIVE_PIN.lock().unwrap_or_else(|e| e.into_inner()) = version.map(str::to_owned);
}

   fn pinned_version() -> Option<(u64, String)> {
    static PINNED: std::sync::OnceLock<Option<(u64, String)>> = std::sync::OnceLock::new();
    if let Some(asked) = LIVE_PIN.lock().unwrap_or_else(|e| e.into_inner()).clone() {
        let found = ffx::versions(ffx::CREATE_FRAMEGENERATION).into_iter().find(|(_, name)| name.contains(asked.as_str()));
        if found.is_some() {
            return found;
        }
    }
    PINNED
        .get_or_init(|| {
            let asked = std::env::var("JAXE_FSR_FG_VERSION").ok()?.trim().to_owned();
            if asked.is_empty() || asked.eq_ignore_ascii_case("default") {
                return None;
            }
            let offered = ffx::versions(ffx::CREATE_FRAMEGENERATION);
            let found = offered.iter().find(|(_, name)| name.contains(asked.as_str())).cloned();
            match &found {
                Some((_, name)) => tracing::info!(asked, version = %name, "FSR frame generation: version pinned by JAXE_FSR_FG_VERSION"),
                None => tracing::warn!(
                    asked,
                    offered = ?offered.iter().map(|(_, n)| n.as_str()).collect::<Vec<_>>(),
                    "FSR frame generation: JAXE_FSR_FG_VERSION names no version the card offers; the newest is taken"
                ),
            }
            found
        })
        .clone()
}

 #[repr(C)]
struct Configure {
    header: Header,
    swap_chain: *mut c_void,
    present_callback: *const c_void,
    present_callback_context: *mut c_void,
    generation_callback: *const c_void,
    generation_callback_context: *mut c_void,
    enabled: bool,
    allow_async: bool,
    hudless: Resource,
    flags: u32,
    only_generated: bool,
    rect: [i32; 4],
    frame: u64,
}

 #[repr(C)]
struct Prepare {
    header: Header,
    frame: u64,
    flags: u32,
    list: *mut c_void,
    render: [u32; 2],
    jitter: [f32; 2],
    vectors_scale: [f32; 2],
    frame_ms: f32,
    reset: bool,
    near: f32,
    far: f32,
    fov: f32,
    meters: f32,
    depth: Resource,
    vectors: Resource,
    position: [f32; 3],
    up: [f32; 3],
    right: [f32; 3],
    forward: [f32; 3],
}

 #[repr(C)]
struct Generate {
    header: Header,
    list: *mut c_void,
    picture: Resource,
    outputs: [Resource; 4],
    count: u32,
    reset: bool,
    transfer: u32,
    luminance: [f32; 2],
    rect: [i32; 4],
    frame: u64,
}

 #[repr(C)]
#[derive(Default)]
struct MemoryUsage {
    total: u64,
    aliasable: u64,
}

#[repr(C)]
struct MemoryQuery {
    header: Header,
    usage: *mut MemoryUsage,
}

const _: () = {
    assert!(std::mem::size_of::<Resource>() == 48);
    assert!(std::mem::size_of::<CreateDesc>() == 40);
    assert!(std::mem::size_of::<Configure>() == 144);
    assert!(std::mem::size_of::<Prepare>() == 232);
    assert!(std::mem::size_of::<Generate>() == 312);
};

  pub(crate) fn flags(
    depth_inverted: bool,
    vectors_jittered: bool,
    vectors_at_output: bool,
    picture: DXGI_FORMAT,
    hdr10: bool,
) -> u32 {
    let mut flags = 0;
    for (on, flag) in [
        (depth_inverted, DEPTH_INVERTED),
        (vectors_jittered, MOTION_VECTORS_JITTERED),
        (vectors_at_output, MOTION_VECTORS_AT_OUTPUT),
        (hdr(picture) || hdr10, HIGH_DYNAMIC_RANGE),
    ] {
        if on {
            flags |= flag;
        }
    }
    flags
}

  fn hdr(picture: DXGI_FORMAT) -> bool {
    picture == DXGI_FORMAT_R16G16B16A16_FLOAT
}

 pub(crate) struct Context {
    handle: ffx::Context,
         next: AtomicU64,
         pub(crate) provider: String,
         pub(crate) memory: u64,
}

unsafe impl Send for Context {}
unsafe impl Sync for Context {}

impl Drop for Context {
    fn drop(&mut self) {
        let Some(api) = ffx::api() else { return };
        let result = unsafe { (api.destroy)(&mut self.handle, std::ptr::null()) };
        if result != OK {
            tracing::warn!(result, "FSR frame generation: the context could not be destroyed");
        }
    }
}

 pub(crate) struct Frame<'a> {
         pub swap_chain: *mut c_void,
              pub depth: &'a ID3D12Resource,
    pub vectors: &'a ID3D12Resource,
              pub picture: &'a ID3D12Resource,
    pub output: &'a ID3D12Resource,
    pub size: [u32; 2],
    pub format: DXGI_FORMAT,
    pub render: [u32; 2],
                   pub jitter: [f32; 2],
    pub vectors_scale: [f32; 2],
    pub planes: [f32; 2],
    pub fov: f32,
    pub frame_ms: f32,
    pub reset: bool,
         pub position: [f32; 3],
    pub up: [f32; 3],
    pub right: [f32; 3],
    pub forward: [f32; 3],
              pub hudless: Option<&'a ID3D12Resource>,
         pub hdr10: bool,
}

impl Context {
              pub(crate) fn make(size: [u32; 2], format: DXGI_FORMAT, render: [u32; 2], flags: u32) -> Result<Context, String> {
        let api = ffx::api().ok_or("no FidelityFX runtime")?;
        let create = |pin: Option<u64>| -> Result<(u32, ffx::Context), String> {
            let mut backend = ffx::backend().ok_or("no host device")?;
            let mut over = OverrideVersion { header: Header { kind: ffx::OVERRIDE_VERSION, next: &mut backend.header }, id: pin.unwrap_or(0) };
            let after: *mut Header = if pin.is_some() { &mut over.header } else { &mut backend.header };
            let mut version = CreateVersion { header: Header { kind: ffx::CREATE_FRAMEGENERATION_VERSION, next: after }, version: HEADERS_VERSION };
            let mut desc = CreateDesc {
                header: Header { kind: ffx::CREATE_FRAMEGENERATION, next: &mut version.header },
                flags,
                display: size,
                max_render: render,
                format: ffx::surface_format(format),
            };
            let mut handle: ffx::Context = std::ptr::null_mut();
            let result = unsafe { (api.create)(&mut handle, &mut desc.header, std::ptr::null()) };
            Ok((result, handle))
        };
        let pinned = pinned_version();
        let (mut result, mut handle) = create(pinned.as_ref().map(|(id, _)| *id))?;
        if pinned.is_some() && (result != OK || handle.is_null()) {
            tracing::warn!(result, "FSR frame generation: the pinned version was refused; made with the newest instead");
            (result, handle) = create(None)?;
        }
        if result != OK || handle.is_null() {
            return Err(format!("the context could not be made (FidelityFX {result})"));
        }
        let provider = ffx::provider(&mut handle).unwrap_or_else(|| "?".to_owned());
        let mut usage = MemoryUsage::default();
        let mut query = MemoryQuery { header: Header::new(ffx::QUERY_FRAMEGENERATION_GPU_MEMORY_USAGE), usage: &mut usage };
        let memory = if unsafe { (api.query)(&mut handle, &mut query.header) } == OK { usage.total } else { 0 };
        Ok(Context { handle, next: AtomicU64::new(0), provider, memory })
    }

              pub(crate) fn generate(&self, list: &ID3D12GraphicsCommandList, f: &Frame) -> Result<(), String> {
        let api = ffx::api().ok_or("no FidelityFX runtime")?;
        let frame = self.next.fetch_add(1, Relaxed);
        let rect = [0, 0, f.size[0] as i32, f.size[1] as i32];
        let mut handle = self.handle;
        let configure = Configure {
            header: Header::new(ffx::CONFIGURE_FRAMEGENERATION),
            swap_chain: f.swap_chain,
            present_callback: std::ptr::null(),
            present_callback_context: std::ptr::null_mut(),
            generation_callback: std::ptr::null(),
            generation_callback_context: std::ptr::null_mut(),
            enabled: true,
            allow_async: false,
            hudless: f.hudless.map_or(Resource::NONE, |t| ffx::resource(t, ffx::STATE_COMPUTE_READ)),
            flags: NO_SWAP_CHAIN,
            only_generated: false,
            rect,
            frame,
        };
        let result = unsafe { (api.configure)(&mut handle, &configure.header) };
        if result != OK {
            return Err(format!("configuring returned FidelityFX {result}"));
        }
        let prepare = Prepare {
            header: Header::new(ffx::DISPATCH_FRAMEGENERATION_PREPARE_V2),
            frame,
            flags: NO_SWAP_CHAIN,
            list: list.as_raw(),
            render: f.render,
            jitter: f.jitter,
            vectors_scale: f.vectors_scale.map(|v| if v == 0.0 { 1.0 } else { v }),
            frame_ms: f.frame_ms,
            reset: f.reset,
            near: f.planes[0],
            far: f.planes[1],
            fov: f.fov,
            meters: 0.0,
            depth: ffx::resource(f.depth, ffx::STATE_COMPUTE_READ),
            vectors: ffx::resource(f.vectors, ffx::STATE_COMPUTE_READ),
            position: f.position,
            up: f.up,
            right: f.right,
            forward: f.forward,
        };
        let result = unsafe { (api.dispatch)(&mut handle, &prepare.header) };
        if result != OK {
            return Err(format!("the preparation returned FidelityFX {result}"));
        }
        let mut outputs = [Resource::NONE; 4];
        outputs[0] = ffx::resource(f.output, ffx::STATE_UNORDERED_ACCESS);
        let (transfer, luminance) = if f.hdr10 {
            (TRANSFER_PQ, [0.0, 10_000.0])
        } else if hdr(f.format) {
            (TRANSFER_SCRGB, [0.0, 80.0])
        } else {
            (TRANSFER_SRGB, [0.0, 0.0])
        };
        let generate = Generate {
            header: Header::new(ffx::DISPATCH_FRAMEGENERATION),
            list: list.as_raw(),
            picture: ffx::resource(f.picture, ffx::STATE_COMPUTE_READ),
            outputs,
            count: 1,
            reset: f.reset,
            transfer,
            luminance,
            rect,
            frame,
        };
        let result = unsafe { (api.dispatch)(&mut handle, &generate.header) };
        if result != OK {
            return Err(format!("the generation returned FidelityFX {result}"));
        }
        Ok(())
    }
}
