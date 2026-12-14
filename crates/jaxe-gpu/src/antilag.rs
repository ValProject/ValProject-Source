     use std::ffi::c_void;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering::Relaxed};

use windows::core::{GUID, HRESULT, Interface};

 const IID_ANTI_LAG: GUID = GUID::from_u128(0x44085fbe_e839_40c5_bf38_0ebc5ab4d0a6);

 #[repr(C)]
struct ApiDataV1 {
    size: u32,
    version: u32,
         mode: u32,
    control: *const u8,
    control_len: u32,
    max_fps: u32,
}
const _: () = assert!(size_of::<ApiDataV1>() == 32);

 #[repr(C)]
struct Vtbl {
    _query: usize,
    _add_ref: usize,
    _release: usize,
    update: unsafe extern "system" fn(this: *mut c_void, data: *mut c_void) -> HRESULT,
}

struct Api(*mut c_void);
unsafe impl Send for Api {}
unsafe impl Sync for Api {}

impl Api {
    fn update(&self, data: *mut c_void) -> HRESULT {
        unsafe {
            let vtbl = *(self.0 as *const *const Vtbl);
            ((*vtbl).update)(self.0, data)
        }
    }
}

  static ASKED: AtomicU8 = AtomicU8::new(0);

 pub fn ask(on: Option<bool>) {
    ASKED.store(
        match on {
            None => 0,
            Some(false) => 1,
            Some(true) => 2,
        },
        Relaxed,
    );
}

 fn wanted() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    match ASKED.load(Relaxed) {
        1 => false,
        2 => true,
        _ => *ON.get_or_init(|| std::env::var_os("JAXE_ANTILAG2").is_some_and(|v| v == "1")),
    }
}

  static DRIVER_OFF: AtomicBool = AtomicBool::new(false);

 static API: OnceLock<Option<Api>> = OnceLock::new();

 fn api() -> Option<&'static Api> {
    API.get_or_init(|| {
        let device = crate::host::host().map(|h| h.device.clone())?;
        let made = create(&device);
        match &made {
            Ok(_) => tracing::info!("Anti-Lag 2 on (settings or JAXE_ANTILAG2=1)"),
            Err(why) => tracing::warn!("Anti-Lag 2 asked for, but not there: {why}"),
        }
        made.ok()
    })
    .as_ref()
}

fn create(device: &windows::Win32::Graphics::Direct3D12::ID3D12Device) -> Result<Api, String> {
    use windows::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};
    use windows::core::s;
    type Create = unsafe extern "system" fn(outer: *mut c_void, riid: *const GUID, out: *mut *mut c_void) -> HRESULT;
    let module = unsafe { GetModuleHandleA(s!("amdxc64.dll")) }.map_err(|_| "no amdxc64.dll (not an AMD driver)".to_owned())?;
    let proc = unsafe { GetProcAddress(module, s!("AmdExtD3DCreateInterface")) }
        .ok_or("the driver has no AmdExtD3DCreateInterface")?;
    let create: Create = unsafe { std::mem::transmute(proc) };
    let mut out = std::ptr::null_mut();
    let hr = unsafe { create(device.as_raw(), &IID_ANTI_LAG, &mut out) };
    if hr.is_err() || out.is_null() {
        return Err(format!("the driver gave no Anti-Lag 2 interface ({hr:?})"));
    }
    let api = Api(out);
    let mut data = ApiDataV1 { size: 32, version: 1, mode: 1, control: std::ptr::null(), control_len: 0, max_fps: 0 };
    let hr = api.update((&raw mut data).cast());
    if hr.is_err() {
        return Err(format!("the driver refused Anti-Lag 2 ({hr:?})"));
    }
    Ok(api)
}

   fn fg_active() -> bool {
    crate::xefg::on()
}

 #[repr(C)]
struct ApiDataV2 {
    size: u32,
    version: u32,
    flags: u32,
    frame_index: u64,
    reserved: [u64; 19],
}
const _: () = assert!(size_of::<ApiDataV2>() == 176);

 const FG_FRAME_TYPE: u32 = 1 << 2;
const INTERPOLATED: u32 = 1 << 3;
const END_OF_FRAME: u32 = 1 << 5;

   fn signals() -> u32 {
    static WHICH: OnceLock<u32> = OnceLock::new();
    *WHICH.get_or_init(|| match std::env::var("JAXE_AL2_FG").unwrap_or_default().trim() {
        "type" => FG_FRAME_TYPE | INTERPOLATED,
        "both" => FG_FRAME_TYPE | INTERPOLATED | END_OF_FRAME,
        "none" => 0,
        _ => END_OF_FRAME,
    })
}

fn signal(flags: u32) {
    if !wanted() || fg_active() || flags & signals() == 0 {
        return;
    }
    if let Some(api) = api() {
        let mut data = ApiDataV2 { size: 176, version: 2, flags, frame_index: 0, reserved: [0; 19] };
        let _ = api.update((&raw mut data).cast());
    }
}

 pub(crate) fn end_of_rendering() {
    signal(END_OF_FRAME);
}

  pub(crate) fn frame_type(interpolated: bool) {
    signal(FG_FRAME_TYPE | if interpolated { INTERPOLATED } else { 0 });
}

 pub fn state() -> (bool, bool, u64) {
    status()
}

 pub(crate) fn status() -> (bool, bool, u64) {
    let want = wanted() && !fg_active();
    (want, want && api().is_some(), UPDATES.load(std::sync::atomic::Ordering::Relaxed))
}

 static UPDATES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static PAUSED_FOR_FG: AtomicBool = AtomicBool::new(false);

 pub fn frame_start() {
    if !wanted() {
        if let Some(api) = API.get().and_then(Option::as_ref)
            && !DRIVER_OFF.swap(true, Relaxed)
        {
            let mut data = ApiDataV1 { size: 32, version: 1, mode: 2, control: std::ptr::null(), control_len: 0, max_fps: 0 };
            let _ = api.update((&raw mut data).cast());
            tracing::info!("Anti-Lag 2 off (settings)");
        }
        return;
    }
    if let Some(api) = api() {
        if DRIVER_OFF.swap(false, Relaxed) {
            PAUSED_FOR_FG.store(false, Relaxed);
            let mut data = ApiDataV1 { size: 32, version: 1, mode: 1, control: std::ptr::null(), control_len: 0, max_fps: 0 };
            let _ = api.update((&raw mut data).cast());
            tracing::info!("Anti-Lag 2 on again (settings)");
        }
        if fg_active() {
            if !PAUSED_FOR_FG.swap(true, Relaxed) {
                let mut data = ApiDataV1 { size: 32, version: 1, mode: 2, control: std::ptr::null(), control_len: 0, max_fps: 0 };
                let _ = api.update((&raw mut data).cast());
            }
            return;
        }
        if PAUSED_FOR_FG.swap(false, Relaxed) {
            let mut data = ApiDataV1 { size: 32, version: 1, mode: 1, control: std::ptr::null(), control_len: 0, max_fps: 0 };
            let _ = api.update((&raw mut data).cast());
        }
        if api.update(std::ptr::null_mut()).is_ok() {
            UPDATES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
    }
}
