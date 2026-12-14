        #![allow(non_snake_case)]
#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::collections::VecDeque;
use std::ffi::c_void;
use std::ops::Deref;
use std::ptr::NonNull;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Condvar, LazyLock, Mutex, MutexGuard, PoisonError};
use std::thread::ThreadId;
use std::time::{Duration, Instant};

use super::xasync::{E_INVALIDARG, E_NOTIMPL};
use super::xgameruntime::{HRESULT, S_OK};
use crate::{HleExport, HleModule};

pub mod mnk;
pub mod mouse;
mod haptics;
mod native_mouse;
mod playstation;
mod ps5_trigger;
mod script;
mod sdl;
mod stats;
#[cfg(any(windows, test))]
mod touchpad;

 pub fn playstation_pad_present() -> bool {
    playstation::present()
}

  #[allow(dead_code)]
pub(crate) fn playstation_touchpad_map_enabled() -> bool {
    playstation::touchpad_map_enabled()
}

  pub fn stop_playstation_rumble() -> bool {
    #[cfg(windows)]
    {
        playstation::stop_rumble()
    }
    #[cfg(not(windows))]
    {
        false
    }
}

    pub fn install_dualsense_triggers() {
    #[cfg(windows)]
    {
        playstation::install_hook();
        haptics::install();
        install_console_ctrl_handler();
    }
}

  #[allow(dead_code)]
pub fn set_dualsense_lightbar(spec: Option<&str>) {
    playstation::set_live_lightbar(spec);
}

  #[allow(dead_code)]
pub fn set_dualsense_haptics(mode: &str) -> bool {
    #[cfg(windows)]
    {
        haptics::set_live_mode(mode)
    }
    #[cfg(not(windows))]
    {
        let _ = mode;
        false
    }
}

 #[allow(dead_code)]
pub fn dualsense_haptics_live() -> bool {
    #[cfg(windows)]
    {
        haptics::is_hooked()
    }
    #[cfg(not(windows))]
    {
        false
    }
}

 #[allow(dead_code)]
pub fn set_dualsense_haptics_gain_db(db: f32) {
    haptics::set_gain_db(db);
}

  #[allow(dead_code)]
pub fn set_dualsense_trigger_intensity(spec: &str) {
    playstation::set_live_trigger_intensity(spec);
}

   pub fn shutdown() {
    #[cfg(windows)]
    {
        haptics::stop();
        playstation::stop_rumble();
        host::stop_xinput_rumble();
    }
}

#[cfg(windows)]
fn install_console_ctrl_handler() {
    static INSTALLED: std::sync::Once = std::sync::Once::new();
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetConsoleCtrlHandler(
            handler: Option<unsafe extern "system" fn(u32) -> i32>,
            add: i32,
        ) -> i32;
    }
    unsafe extern "system" fn on_ctrl(ctrl_type: u32) -> i32 {
        if ctrl_type <= 2 {
            shutdown();
        }
        0  
    }
    INSTALLED.call_once(|| {
        unsafe {
            SetConsoleCtrlHandler(Some(on_ctrl), 1);
        }
    });
}

pub use mnk::{printed_letters, prompt_keys, prompt_keys_driving, want_key_prompts};
pub use native_mouse::{
    MapDragStep, adjust_mouse_sensitivity, apply_effective_capture, cached_radial_wheel_active,
    has_pending_menu_hover, is_map_dragging, is_ui_map_button_held, map_drag_invert,
    map_drag_sensitivity, map_mouse_cursor_active, menu_mouse_enabled, mouse_captured,
    mouse_invert_y, mouse_sensitivity, native_mouse_enabled, native_mouse_hooks_wanted,
    on_client_lbutton_down, on_lbutton_up, on_mbutton_up, on_mouse_wheel, on_raw_input,
    on_rbutton_up, on_ui_mbutton_down, on_ui_mouse_move, on_ui_mouse_wheel, on_ui_rbutton_down,
    on_ui_xbutton_down, on_ui_xbutton_up, on_window_unfocused, refresh_cursor_clip,
    refresh_ui_cursor, register_raw_mouse, right_stick_mouse_active, set_map_mouse_cursor_active,
    take_map_cursor_if_moved, take_map_drag_step, take_map_zoom_wheel_delta,
    take_menu_hover_cursor_if_moved, take_mouse_delta_for_block, toggle_user_mouse_capture,
    ui_cursor_norm,
};

pub fn monotonic_us() -> u64 {
    now()
}

 pub const DEVICE_DISCONNECTED: HRESULT = 0x838A_0001_u32 as i32;
pub const DEVICE_NOT_FOUND: HRESULT = 0x838A_0002_u32 as i32;
pub const READING_NOT_FOUND: HRESULT = 0x838A_0003_u32 as i32;
pub const REFERENCE_TOO_OLD: HRESULT = 0x838A_0004_u32 as i32;
const E_NOINTERFACE: HRESULT = 0x8000_4002_u32 as i32;

 const KEYBOARD_KIND: u32 = 0x10;
const GAMEPAD_KIND: u32 = 0x4_0000;
 const STATUS_CONNECTED: u32 = 0x3;
const ASYNC_ENUMERATION: u32 = 1;

 const MENU: u32 = 0x1;
const VIEW: u32 = 0x2;
const A: u32 = 0x4;
const B: u32 = 0x8;
const X: u32 = 0x10;
const Y: u32 = 0x20;
const UP: u32 = 0x40;
const DOWN: u32 = 0x80;
const LEFT: u32 = 0x100;
const RIGHT: u32 = 0x200;
const LEFT_SHOULDER: u32 = 0x400;
const RIGHT_SHOULDER: u32 = 0x800;
const LEFT_STICK: u32 = 0x1000;
const RIGHT_STICK: u32 = 0x2000;

 const PADS: usize = 4;
const FALLBACK: usize = PADS;
const KEYBOARD: usize = PADS + 1;
const DEVICES: usize = PADS + 2;

 const HISTORY: usize = 32;
const POLL: Duration = Duration::from_millis(8);

  const FALLBACK_BUTTONS: [(u8, u32); 14] = [
    (0x1B, MENU),  
    (0x09, VIEW),  
    (0x0D, A),     
    (0x08, B),     
    (b'X', X),
    (b'Y', Y),
    (0x26, UP),  
    (0x28, DOWN),
    (0x25, LEFT),
    (0x27, RIGHT),
    (b'Q', LEFT_SHOULDER),
    (b'E', RIGHT_SHOULDER),
    (b'F', LEFT_STICK),
    (b'H', RIGHT_STICK),
];

 #[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct PadState {
    buttons: u32,
    left_trigger: f32,
    right_trigger: f32,
    left_x: f32,
    left_y: f32,
    right_x: f32,
    right_y: f32,
}

impl PadState {
         fn pressed(&self) -> bool {
        self.buttons != 0
            || [self.left_trigger, self.right_trigger, self.left_x, self.left_y, self.right_x, self.right_y]
                .iter()
                .any(|v| v.abs() > 0.25)
    }
}

  static HOST_PAD_USED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
  static HOST_PACKETS: [AtomicU64; PADS] = [const { AtomicU64::new(0) }; PADS];
   static HOST_PACKET_STEPS: [AtomicU64; PADS] = [const { AtomicU64::new(0) }; PADS];

    #[derive(Default)]
struct Packets {
         packet: [Option<u32>; PADS],
              down: [u32; PADS],
}

impl Packets {
              fn read(&mut self, slot: usize, packet: u32, down: u32, pad: &PadState) {
        let steps = self.packet[slot].map_or(0, |before| packet.wrapping_sub(before));
        if self.packet[slot] != Some(packet) {
            self.packet[slot] = Some(packet);
            HOST_PACKETS[slot].fetch_add(1, Ordering::Relaxed);
            HOST_PACKET_STEPS[slot].fetch_add(u64::from(steps), Ordering::Relaxed);
        }
        if down != self.down[slot] {
            tracing::debug!(
                "input edge: host slot {slot} buttons {:#06x} -> {:#06x}, triggers down (left, right) {:?} -> {:?}, \
                 packet number up {steps}",
                self.down[slot] & 0xffff,
                down & 0xffff,
                (self.down[slot] >> 16 & 1, self.down[slot] >> 17 & 1),
                (down >> 16 & 1, down >> 17 & 1),
            );
            self.down[slot] = down;
        }
        if !HOST_PAD_USED.load(Ordering::Relaxed) && pad.pressed() {
            HOST_PAD_USED.store(true, Ordering::Relaxed);
            tracing::debug!(slot, "input: a host pad is in use, the keyboard no longer presses the pads");
        }
    }

         fn gone(&mut self, slot: usize) {
        self.packet[slot] = None;
    }
}

 #[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct KeyState {
    scan_code: u32,
    code_point: u32,
    virtual_key: u8,
    dead_key: bool,
}

const _: () = assert!(size_of::<KeyState>() == 12 && size_of::<PadState>() == 28);

 trait Source: Send {
         fn pad(&mut self, slot: usize) -> Option<PadState>;
         fn keys(&mut self) -> Vec<KeyState>;
                   fn rumbler(&self) -> Rumbler;
}

type Rumbler = Box<dyn FnMut(usize, u16, u16) + Send>;

fn fallback(keys: &[KeyState]) -> PadState {
    if mouse::mnk_enabled() {
        return mouse::mnk_pad(keys);
    }
    let on = |vk: u8| {
        if keys.iter().any(|k| k.virtual_key == vk) {
            1.0
        } else {
            0.0
        }
    };
    PadState {
        buttons: FALLBACK_BUTTONS
            .iter()
            .filter(|(vk, _)| on(*vk) != 0.0)
            .fold(0, |all, (_, bit)| all | bit),
        left_trigger: on(b'Z'),
        right_trigger: on(b'C'),
        left_x: on(b'D') - on(b'A'),
        left_y: on(b'W') - on(b'S'),
        right_x: on(b'L') - on(b'J'),
        right_y: on(b'I') - on(b'K'),
    }
}

  fn joined(pads: [Option<PadState>; PADS]) -> [Option<PadState>; PADS] {
    if pads.iter().flatten().count() < 2 {
        return pads;
    }
    let reach = |x: f32, y: f32| x * x + y * y;
    let mut all = PadState::default();
    for pad in pads.iter().flatten() {
        all.buttons |= pad.buttons;
        all.left_trigger = all.left_trigger.max(pad.left_trigger);
        all.right_trigger = all.right_trigger.max(pad.right_trigger);
        if reach(pad.left_x, pad.left_y) > reach(all.left_x, all.left_y) {
            (all.left_x, all.left_y) = (pad.left_x, pad.left_y);
        }
        if reach(pad.right_x, pad.right_y) > reach(all.right_x, all.right_y) {
            (all.right_x, all.right_y) = (pad.right_x, pad.right_y);
        }
    }
    let mut out = [None; PADS];
    out[0] = Some(all);
    out
}

  fn with_keys(pad: PadState, keys: &PadState) -> PadState {
    let or = |pad: f32, key: f32| if key != 0.0 { key } else { pad };
    PadState {
        buttons: pad.buttons | keys.buttons,
        left_trigger: or(pad.left_trigger, keys.left_trigger),
        right_trigger: or(pad.right_trigger, keys.right_trigger),
        left_x: or(pad.left_x, keys.left_x),
        left_y: or(pad.left_y, keys.left_y),
        right_x: or(pad.right_x, keys.right_x),
        right_y: or(pad.right_y, keys.right_y),
    }
}

    fn perf_key(mut keys: Vec<KeyState>) -> Vec<KeyState> {
    const F9: u8 = 0x78;
    const TWO: u8 = b'2';
    static HELD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    static TWO_HELD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    static SWALLOW_TWO: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    let held = keys.iter().any(|k| k.virtual_key == F9);
    if HELD.swap(held, Ordering::Relaxed) != held && held {
        if keys.iter().any(|k| matches!(k.virtual_key, 0x11 | 0xA2 | 0xA3)) {
            jaxe_gpu::perflog::mark();
        } else {
            jaxe_gpu::overlay::perf::toggle();
        }
    }
    let shift = keys.iter().any(|k| matches!(k.virtual_key, 0x10 | 0xA0 | 0xA1));
    let two = keys.iter().any(|k| k.virtual_key == TWO);
    let was_two = TWO_HELD.swap(two, Ordering::Relaxed);
    if !two {
        SWALLOW_TWO.store(false, Ordering::Relaxed);
    } else if shift && !was_two && !mnk::capturing_rebind() {
        jaxe_gpu::screenshot::request();
        SWALLOW_TWO.store(true, Ordering::Relaxed);
    }
    let swallow_two = SWALLOW_TWO.load(Ordering::Relaxed);
    keys.retain(|k| k.virtual_key != F9 && !(swallow_two && k.virtual_key == TWO));
    keys
}

    #[cfg(feature = "diagnostics")]
fn record_keys(mut keys: Vec<KeyState>) -> Vec<KeyState> {
    const KEYS: [u8; 2] = [0x76, 0x77];
    static HELD: [std::sync::atomic::AtomicBool; 2] = [const { std::sync::atomic::AtomicBool::new(false) }; 2];
    let taken = [true, jaxe_gpu::passrec::on()];
    for (i, key) in KEYS.into_iter().enumerate() {
        if !taken[i] {
            continue;
        }
        let held = keys.iter().any(|k| k.virtual_key == key);
        if HELD[i].swap(held, Ordering::Relaxed) != held && held {
            if i == 0 {
                jaxe_gpu::capture::key();
            } else {
                jaxe_gpu::passrec::key();
            }
        }
    }
    keys.retain(|k| !KEYS.iter().zip(taken).any(|(&key, taken)| taken && k.virtual_key == key));
    keys
}

   fn menu_input(pads: [Option<PadState>; PADS], keys: Vec<KeyState>) -> ([Option<PadState>; PADS], Vec<KeyState>) {
    use crate::settings as menu;
    const KEYS: [(u8, u32); 10] = [
        (0x79, menu::TOGGLE),
        (0x26, menu::UP),
        (0x28, menu::DOWN),
        (0x25, menu::LEFT),
        (0x27, menu::RIGHT),
        (0x0D, menu::CONFIRM),
        (0x1B, menu::BACK),
        (0x09, menu::NEXT_PAGE),
        (0x21, menu::PREV_PAGE),
        (0x22, menu::NEXT_PAGE),
    ];
    const BUTTONS: [(u32, u32); 8] = [
        (UP, menu::UP),
        (DOWN, menu::DOWN),
        (LEFT, menu::LEFT),
        (RIGHT, menu::RIGHT),
        (A, menu::CONFIRM),
        (B, menu::BACK),
        (LEFT_SHOULDER, menu::PREV_PAGE),
        (RIGHT_SHOULDER, menu::NEXT_PAGE),
    ];
    let mut held = KEYS
        .iter()
        .filter(|(vk, _)| keys.iter().any(|k| k.virtual_key == *vk))
        .fold(0, |all, (_, action)| all | action);
    for pad in pads.iter().flatten() {
        const CHORD_VIEW_MENU: u32 = VIEW | MENU;
        const CHORD_BUMPERS_VIEW: u32 = LEFT_SHOULDER | RIGHT_SHOULDER | VIEW;
        if (pad.buttons & CHORD_VIEW_MENU) == CHORD_VIEW_MENU
            || (pad.buttons & CHORD_BUMPERS_VIEW) == CHORD_BUMPERS_VIEW
        {
            held |= menu::TOGGLE;
        }
        held |= BUTTONS.iter().filter(|(bit, _)| pad.buttons & bit != 0).fold(0, |all, (_, action)| all | action);
        for (on, action) in [(pad.left_y > 0.5, menu::UP), (pad.left_y < -0.5, menu::DOWN), (pad.left_x < -0.5, menu::LEFT), (pad.left_x > 0.5, menu::RIGHT)] {
            if on {
                held |= action;
            }
        }
    }
    let raw_vks: Vec<u8> = keys.iter().map(|k| k.virtual_key).collect();
    let anything = !keys.is_empty() || pads.iter().flatten().any(PadState::pressed);
    if menu::input_with_keys(held, anything, &raw_vks) {
        (pads.map(|p| p.map(|_| PadState::default())), Vec::new())
    } else {
        (pads, keys)
    }
}

    fn held_at_menu((pads, keys): ([Option<PadState>; PADS], Vec<KeyState>)) -> ([Option<PadState>; PADS], Vec<KeyState>) {
    if jaxe_gpu::pipeline::holding_input() {
        (pads.map(|p| p.map(|_| PadState::default())), Vec::new())
    } else {
        (pads, keys)
    }
}

#[repr(C)]
struct Table<const N: usize>([*const (); N]);
unsafe impl<const N: usize> Sync for Table<N> {}

 #[repr(C)]
pub struct Object {
    vtable: &'static Table<22>,
    hub: *const Hub,
}

#[repr(C)]
pub struct Device {
    vtable: &'static Table<21>,
    hub: *const Hub,
    index: usize,
    info: DeviceInfo,
}

  #[repr(C)]
#[derive(Default)]
#[allow(dead_code)]  
struct DeviceInfo {
    size: u32,
    vendor: u16,
    product: u16,
    revision: u16,
    interface: u8,
    collection: u8,
    usage: [u16; 2],
    versions: [u16; 8],
    id: [u8; 32],
    root_id: [u8; 32],
    family: i32,
    capabilities: u32,
    supported_input: u32,
    rumble_motors: u32,
         rest: [u64; 26],
}

const _: () = assert!(std::mem::offset_of!(DeviceInfo, id) == 0x20);

fn kind(index: usize) -> u32 {
    if index == KEYBOARD {
        KEYBOARD_KIND
    } else {
        GAMEPAD_KIND
    }
}

impl Device {
    fn new(index: usize) -> Device {
        let mut id = [0; 32];
        id[..4].copy_from_slice(b"jaxe");
        id[31] = index as u8 + 1;
        let info = DeviceInfo {
            size: size_of::<DeviceInfo>() as u32,
            id,
            root_id: id,
            supported_input: kind(index),
            rumble_motors: if index < PADS {
                if playstation::hooks_enabled() { 0xF } else { 0x3 }
            } else {
                0
            },
            ..Default::default()
        };
        Device {
            vtable: &DEVICE,
            hub: std::ptr::null(),
            index,
            info,
        }
    }

    fn hub(&self) -> &'static Hub {
        unsafe { &*self.hub }
    }
}

#[derive(PartialEq)]
enum Value {
    Pad(PadState),
    Keys(Vec<KeyState>),
}

#[repr(C)]
pub struct Reading {
    vtable: &'static Table<25>,
    refs: AtomicU32,
    device: *const Device,
    sequence: u64,
    timestamp: u64,
    value: Value,
}

impl Reading {
    fn kind(&self) -> u32 {
        match self.value {
            Value::Pad(_) => GAMEPAD_KIND,
            Value::Keys(_) => KEYBOARD_KIND,
        }
    }
}

 struct Ref(NonNull<Reading>);

impl Ref {
    fn new(reading: Reading) -> Ref {
        Ref(NonNull::from(Box::leak(Box::new(reading))))
    }

         fn share(&self) -> *const Reading {
        reading_add_ref(self.0.as_ptr());
        self.0.as_ptr()
    }
}

impl Deref for Ref {
    type Target = Reading;
    fn deref(&self) -> &Reading {
        unsafe { self.0.as_ref() }
    }
}

impl Drop for Ref {
    fn drop(&mut self) {
        reading_release(self.0.as_ptr());
    }
}

type DeviceCallback = extern "system" fn(u64, *mut c_void, *const Device, u64, u32, u32);

#[derive(Clone, Copy)]
struct Registration {
    token: u64,
         device: usize,
    kind: u32,
    status: u32,
    context: usize,
    callback: DeviceCallback,
}

impl Registration {
    fn matches(&self, devices: &[Device; DEVICES], index: usize) -> bool {
        kind(index) & self.kind != 0
            && (self.device == 0 || self.device == &devices[index] as *const Device as usize)
    }

    fn event(&self, device: usize, timestamp: u64, current: u32, previous: u32) -> Event {
        Event {
            registration: *self,
            device,
            timestamp,
            current,
            previous,
        }
    }
}

struct Event {
    registration: Registration,
    device: usize,
    timestamp: u64,
    current: u32,
    previous: u32,
}

#[derive(Default)]
struct Slot {
    connected: bool,
    sequence: u64,
    history: VecDeque<Ref>,
}

struct State {
    slots: [Slot; DEVICES],
    callbacks: Vec<Registration>,
         pending: Vec<Event>,
         running: Vec<(u64, ThreadId)>,
}

pub struct Hub {
    object: Object,
    devices: [Device; DEVICES],
              source: Mutex<Box<dyn Source>>,
         rumbler: Mutex<Rumbler>,
                   rumble: [AtomicU64; PADS],
    state: Mutex<State>,
         returned: Condvar,
}

fn lock<T: ?Sized>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

unsafe impl Send for Hub {}
unsafe impl Sync for Hub {}

static START: LazyLock<Instant> = LazyLock::new(Instant::now);

 fn now() -> u64 {
    START.elapsed().as_micros() as u64
}

impl Hub {
    fn new(source: Box<dyn Source>) -> &'static Hub {
        let hub = Box::into_raw(Box::new(Hub {
            object: Object {
                vtable: &INPUT,
                hub: std::ptr::null(),
            },
            devices: std::array::from_fn(Device::new),
            rumbler: Mutex::new(source.rumbler()),
            rumble: [const { AtomicU64::new(0) }; PADS],
            source: Mutex::new(source),
            state: Mutex::new(State {
                slots: Default::default(),
                callbacks: Vec::new(),
                pending: Vec::new(),
                running: Vec::new(),
            }),
            returned: Condvar::new(),
        }));
        unsafe {
            (*hub).object.hub = hub;
            for device in &mut (*hub).devices {
                device.hub = hub;
            }
            &*hub
        }
    }

         fn start(source: Box<dyn Source>) -> &'static Hub {
        let hub = Hub::new(source);
        jaxe_gpu::on_every_report(stats::report);
        jaxe_gpu::queue::on_present(stats::presented);
        hub.poll();
        std::thread::spawn(move || {
            jaxe_tracy::thread_name("gameinput: poll");
            super::placement::title_thread();
            loop {
                std::thread::sleep(POLL);
                hub.poll();
            }
        });
        std::thread::spawn(move || {
            jaxe_tracy::thread_name("gameinput: rumble");
            loop {
                std::thread::sleep(POLL);
                hub.rumble();
            }
        });
        hub
    }

              fn rumble(&self) {
        for (slot, wanted) in self.rumble.iter().enumerate() {
            let wanted = wanted.swap(0, Ordering::Relaxed);
            if wanted & RUMBLE_SET != 0 {
                (lock(&self.rumbler))(slot, (wanted >> 16) as u16, wanted as u16);
            }
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        lock(&self.state)
    }

         fn poll(&self) {
        stats::poll_begins();
        let (pads, keys) = {
            let asked = Instant::now();
            let mut source = lock(&self.source);
            let wait = asked.elapsed();
            let mut pads: [_; PADS] = std::array::from_fn(|slot| source.pad(slot));
            let all_buttons = pads.iter().flatten().fold(0u32, |b, p| b | p.buttons);
            let held_by_trainer = menu_share::exchange(all_buttons);
            if held_by_trainer != 0 {
                for pad in pads.iter_mut().flatten() {
                    pad.buttons &= !held_by_trainer;
                }
            }
            let typed = Instant::now();
            let keys = source.keys();
            stats::poll_host(wait, typed.elapsed());
            (pads, keys)
        };
        #[cfg(feature = "diagnostics")]
        let keys = record_keys(keys);
        let (pads, keys) = held_at_menu(menu_input(pads, perf_key(keys)));
        let pads = joined(pads);
        let mut overlay = native_mouse::sample_overlay(&pads, &keys);
        if jaxe_gpu::pipeline::holding_input() {
            overlay.pad = PadState::default();
            overlay.lt_override = None;
            overlay.rt_override = None;
        }
        let events = self.state().poll(&self.devices, pads, keys, overlay);
        stats::polled();
        self.deliver(events);
    }

                   fn deliver(&self, events: Vec<Event>) {
        let me = std::thread::current().id();
        for e in events {
            let r = e.registration;
            {
                let mut state = self.state();
                if !state.callbacks.iter().any(|c| c.token == r.token) {
                    continue;
                }
                state.running.push((r.token, me));
            }
            (r.callback)(
                r.token,
                r.context as *mut c_void,
                &self.devices[e.device],
                e.timestamp,
                e.current,
                e.previous,
            );
            let mut state = self.state();
            if let Some(i) = state.running.iter().position(|&x| x == (r.token, me)) {
                state.running.swap_remove(i);
            }
            self.returned.notify_all();
        }
    }

    fn index(&self, device: *const Device) -> Option<usize> {
        self.devices.iter().position(|d| std::ptr::eq(d, device))
    }
}

impl State {
    fn poll(
        &mut self,
        devices: &[Device; DEVICES],
        pads: [Option<PadState>; PADS],
        keys: Vec<KeyState>,
        overlay: native_mouse::PadOverlay,
    ) -> Vec<Event> {
        let now = now();
        let mut events = std::mem::take(&mut self.pending);
        let any_pad = pads.iter().any(Option::is_some);
        let mnk_active = mnk::enabled() || native_mouse::native_mouse_enabled();
        let typed = if crate::settings::menu_open() || jaxe_gpu::pipeline::holding_input() {
            PadState::default()
        } else if mnk_active {
            native_mouse::fallback_for_seat(&keys, overlay.seat, overlay.cinematic)
        } else if HOST_PAD_USED.load(Ordering::Relaxed) {
            PadState::default()
        } else {
            fallback(&keys)
        };
        crate::mousehook::watch_store_page();
        let confirm = crate::mousehook::confirm_wanted();
        crate::firstperson::camera(native_mouse::camera_key_held(&keys));
        let confirm_filter = |mut pad: PadState| {
            if confirm {
                pad.buttons |= A;
            }
            pad
        };
        let mut first_merged = false;
        for (slot, pad) in pads.into_iter().enumerate() {
            let pad = pad.map(|p| {
                if mnk_active {
                    if !first_merged {
                        first_merged = true;
                        native_mouse::apply_trigger_overrides(
                            native_mouse::merged(native_mouse::merged(p, typed), overlay.pad),
                            overlay.lt_override,
                            overlay.rt_override,
                        )
                    } else {
                        p
                    }
                } else {
                    with_keys(p, &typed)
                }
            });
            let pad = pad.map(confirm_filter);
            self.update(devices, slot, pad.map(Value::Pad), now, &mut events);
        }
        let fallback = (!any_pad).then(|| {
            Value::Pad(confirm_filter(if mnk_active {
                native_mouse::apply_trigger_overrides(
                    native_mouse::merged(typed, overlay.pad),
                    overlay.lt_override,
                    overlay.rt_override,
                )
            } else {
                typed
            }))
        });
        self.update(devices, FALLBACK, fallback, now, &mut events);
        static LAST_PAD: AtomicU64 = AtomicU64::new(0);
        static LAST_KEY: AtomicU64 = AtomicU64::new(0);
        let pad_pressed = pads.iter().flatten().any(PadState::pressed);
        let keyboard = keyboard_value(mouse::controls_mode(), any_pad, pad_pressed, now, keys, &LAST_PAD, &LAST_KEY);
        self.update(devices, KEYBOARD, keyboard, now, &mut events);
        events
    }

              fn update(
        &mut self,
        devices: &[Device; DEVICES],
        index: usize,
        value: Option<Value>,
        now: u64,
        events: &mut Vec<Event>,
    ) {
        let slot = &mut self.slots[index];
        let was = slot.connected;
        slot.connected = value.is_some();
        if let Some(value) = value
            && (!was || slot.history.back().is_none_or(|r| r.value != value))
        {
            slot.sequence += 1;
            if let Value::Pad(pad) = &value {
                stats::changed(index, slot.sequence, now, pad);
            }
            if slot.history.len() == HISTORY {
                slot.history.pop_front();
            }
            slot.history.push_back(Ref::new(Reading {
                vtable: &READING,
                refs: AtomicU32::new(1),
                device: &devices[index],
                sequence: slot.sequence,
                timestamp: now,
                value,
            }));
        }
        if was != slot.connected {
            tracing::debug!(device = index, connected = !was, "input device: connection changed");
            let (current, previous) = if was {
                (0, STATUS_CONNECTED)
            } else {
                (STATUS_CONNECTED, 0)
            };
            events.extend(
                self.callbacks
                    .iter()
                    .filter(|r| r.matches(devices, index) && r.status & STATUS_CONNECTED != 0)
                    .map(|r| r.event(index, now, current, previous)),
            );
        }
    }
}

  fn host() -> Box<dyn Source> {
    match sdl::start() {
        Ok(sdl) => sdl,
        Err(why) => {
            tracing::warn!("host pads: from XInput, which sees no DualShock 4 or DualSense: {why}");
            Box::new(host::Host::default())
        }
    }
}

static HUB: LazyLock<&'static Hub> = LazyLock::new(|| Hub::start(script::wrap(host())));

type This = *const Object;
type Out = *mut *const c_void;

 pub extern "system" fn GameInputCreate(out: *mut This) -> HRESULT {
    tracing::debug!("GameInputCreate: called");
    if out.is_null() {
        return E_INVALIDARG;
    }
    unsafe { out.write(&HUB.object) };
    S_OK
}

fn hub(this: This) -> &'static Hub {
    unsafe { &*(*this).hub }
}

 fn fail(out: Out, hr: HRESULT) -> HRESULT {
    if !out.is_null() {
        unsafe { out.write(std::ptr::null()) };
    }
    hr
}

 fn hand(out: Out, reading: Option<&Ref>) -> HRESULT {
    match reading {
        _ if out.is_null() => E_INVALIDARG,
        Some(reading) => {
            unsafe { out.write(reading.share().cast()) };
            S_OK
        }
        None => fail(out, READING_NOT_FOUND),
    }
}

extern "system" fn no_interface(_: *const c_void, _iid: *const c_void, out: Out) -> HRESULT {
    tracing::warn!("input: QueryInterface not implemented");
    fail(out, E_NOINTERFACE)
}
 extern "system" fn add_ref(_: *const c_void) -> u32 {
    1
}

extern "system" fn timestamp(_: This) -> u64 {
    stats::timestamp();
    now()
}

extern "system" fn current_reading(
    this: This,
    kind: u32,
    device: *const Device,
    out: Out,
) -> HRESULT {
    let hub = hub(this);
    stats::call(stats::Call::Current, hub.index(device));
    let state = hub.state();
    let newest = |i: usize| {
        state.slots[i]
            .history
            .back()
            .filter(|r| r.kind() & kind != 0)
    };
    let found = if device.is_null() {
        (0..DEVICES)
            .filter(|&i| state.slots[i].connected)
            .filter_map(newest)
            .max_by_key(|r| r.timestamp)
    } else {
        match hub.index(device) {
            None => return fail(out, E_INVALIDARG),
            Some(i) if !state.slots[i].connected => return fail(out, DEVICE_DISCONNECTED),
            Some(i) => newest(i),
        }
    };
    tracing::trace!(
        kind = format_args!("{kind:#x}"),
        device = ?hub.index(device),
        sequence = found.map(|r| r.sequence),
        "input: current reading"
    );
    counted(&state, hub.index(device), found, true);
    hand(out, found)
}

 fn counted(state: &State, device: Option<usize>, found: Option<&Ref>, current: bool) {
    match found {
        Some(r) if matches!(r.value, Value::Pad(_)) => {
            let index = unsafe { (*r.device).index };
            let newest = state.slots[index].sequence;
            stats::pad_reading(index, r.sequence, r.timestamp, newest, current);
        }
        Some(_) => {}
        None => stats::failed(device, false),
    }
}

 fn relative(
    this: This,
    reference: *const Reading,
    kind: u32,
    device: *const Device,
    out: Out,
    forward: bool,
) -> HRESULT {
    if reference.is_null() {
        return fail(out, E_INVALIDARG);
    }
    let hub = hub(this);
    let reference = unsafe { &*reference };
    let call = if forward {
        stats::Call::Next
    } else {
        stats::Call::Previous
    };
    stats::call(call, hub.index(reference.device));
    let Some(index) = hub.index(reference.device) else {
        return fail(out, E_INVALIDARG);
    };
    if !device.is_null() && !std::ptr::eq(device, reference.device) {
        return fail(out, E_INVALIDARG);
    }
    let state = hub.state();
    let history = &state.slots[index].history;
    if history
        .front()
        .is_none_or(|oldest| reference.sequence < oldest.sequence)
    {
        stats::failed(Some(index), true);
        return fail(out, REFERENCE_TOO_OLD);
    }
    let wanted = |r: &&Ref| r.kind() & kind != 0;
    let found = if forward {
        history
            .iter()
            .filter(|r| r.sequence > reference.sequence)
            .find(wanted)
    } else {
        history
            .iter()
            .rev()
            .filter(|r| r.sequence < reference.sequence)
            .find(wanted)
    };
    counted(&state, Some(index), found, false);
    hand(out, found)
}
extern "system" fn next_reading(
    this: This,
    reference: *const Reading,
    kind: u32,
    device: *const Device,
    out: Out,
) -> HRESULT {
    relative(this, reference, kind, device, out, true)
}
extern "system" fn previous_reading(
    this: This,
    reference: *const Reading,
    kind: u32,
    device: *const Device,
    out: Out,
) -> HRESULT {
    relative(this, reference, kind, device, out, false)
}
 extern "system" fn temporal_reading(
    this: This,
    time: u64,
    device: *const Device,
    out: Out,
) -> HRESULT {
    let hub = hub(this);
    stats::call(stats::Call::Temporal, hub.index(device));
    let Some(index) = hub.index(device) else {
        return fail(out, E_INVALIDARG);
    };
    let state = hub.state();
    let history = &state.slots[index].history;
    let found = history.iter().rev().find(|r| r.timestamp <= time);
    counted(&state, Some(index), found, false);
    hand(out, found)
}

static NEXT_TOKEN: AtomicU64 = AtomicU64::new(1);

fn token(out: *mut u64) -> HRESULT {
    if !out.is_null() {
        unsafe { out.write(NEXT_TOKEN.fetch_add(1, Ordering::Relaxed)) };
    }
    S_OK
}

extern "system" fn register_reading(
    _: This,
    _device: *const c_void,
    _kind: u32,
    _threshold: f32,
    _context: *mut c_void,
    _callback: *const c_void,
    out: *mut u64,
) -> HRESULT {
    tracing::warn!("input: reading callbacks are never called");
    token(out)
}

    extern "system" fn register_device(
    this: This,
    device: *const Device,
    kind: u32,
    status: u32,
    enumeration: u32,
    context: *mut c_void,
    callback: Option<DeviceCallback>,
    out: *mut u64,
) -> HRESULT {
    let Some(callback) = callback else {
        return E_INVALIDARG;
    };
    let hub = hub(this);
    let registration = Registration {
        token: NEXT_TOKEN.fetch_add(1, Ordering::Relaxed),
        device: device as usize,
        kind,
        status,
        context: context as usize,
        callback,
    };
    let mut found = Vec::new();
    {
        let mut state = hub.state();
        if enumeration != 0 && status & STATUS_CONNECTED != 0 {
            let now = now();
            found = (0..DEVICES)
                .filter(|&i| state.slots[i].connected && registration.matches(&hub.devices, i))
                .map(|i| registration.event(i, now, STATUS_CONNECTED, 0))
                .collect();
        }
        tracing::debug!(
            kind = format_args!("{kind:#x}"),
            enumeration,
            devices = found.len(),
            "input: device callback registered"
        );
        state.callbacks.push(registration);
        if enumeration == ASYNC_ENUMERATION {
            state.pending.append(&mut found);
        }
    }
    if !out.is_null() {
        unsafe { out.write(registration.token) };
    }
    hub.deliver(found);
    S_OK
}
 extern "system" fn register_other(
    _: This,
    _device: *const c_void,
    _context: *mut c_void,
    _callback: *const c_void,
    out: *mut u64,
) -> HRESULT {
    token(out)
}

fn forget(this: This, token: u64) {
    let mut state = hub(this).state();
    state.callbacks.retain(|r| r.token != token);
    state.pending.retain(|e| e.registration.token != token);
}
extern "system" fn stop_callback(this: This, token: u64) {
    forget(this, token);
}
   extern "system" fn unregister_callback(this: This, token: u64, timeout: u64) -> bool {
    forget(this, token);
    let hub = hub(this);
    let me = std::thread::current().id();
    let deadline = Instant::now().checked_add(Duration::from_micros(timeout));
    let mut state = hub.state();
    loop {
        let running = state.running.iter().filter(|r| r.0 == token);
        if running.clone().any(|r| r.1 == me) {
            return false;
        }
        if running.count() == 0 {
            return true;
        }
        state = match deadline {
            None => hub.returned.wait(state).unwrap_or_else(PoisonError::into_inner),
            Some(deadline) => {
                let Some(left) = deadline.checked_duration_since(Instant::now()) else {
                    return false;
                };
                let waited = hub.returned.wait_timeout(state, left);
                waited.unwrap_or_else(PoisonError::into_inner).0
            }
        };
    }
}

 extern "system" fn create_dispatcher(_: This, out: Out) -> HRESULT {
    tracing::warn!("input: dispatcher not implemented");
    fail(out, E_NOTIMPL)
}
extern "system" fn create_aggregate(_: This, _kind: u32, out: Out) -> HRESULT {
    tracing::warn!("input: aggregate device not implemented");
    fail(out, E_NOTIMPL)
}
extern "system" fn find_by_id(this: This, id: *const [u8; 32], out: Out) -> HRESULT {
    if id.is_null() || out.is_null() {
        return fail(out, E_INVALIDARG);
    }
    let id = unsafe { &*id };
    match hub(this).devices.iter().find(|d| d.info.id == *id) {
        Some(device) => {
            unsafe { out.write((device as *const Device).cast()) };
            S_OK
        }
        None => fail(out, DEVICE_NOT_FOUND),
    }
}
  extern "system" fn find_device(_: This, _value: *const c_void, out: Out) -> HRESULT {
    fail(out, DEVICE_NOT_FOUND)
}
extern "system" fn enable_oem_device(
    _: This,
    _vendor: u16,
    _product: u16,
    _interface: u8,
    _collection: u8,
) -> HRESULT {
    S_OK
}
extern "system" fn set_focus_policy(_: This, _policy: u32) {}

static INPUT: Table<22> = Table([
    no_interface as *const (),         
    add_ref as *const (),              
    add_ref as *const (),              
    timestamp as *const (),            
    current_reading as *const (),      
    next_reading as *const (),         
    previous_reading as *const (),     
    temporal_reading as *const (),     
    register_reading as *const (),     
    register_device as *const (),      
    register_other as *const (),       
    register_other as *const (),       
    stop_callback as *const (),        
    unregister_callback as *const (),  
    create_dispatcher as *const (),    
    create_aggregate as *const (),     
    find_by_id as *const (),           
    find_device as *const (),          
    find_device as *const (),          
    find_device as *const (),          
    enable_oem_device as *const (),    
    set_focus_policy as *const (),     
]);

extern "system" fn device_info(this: *const Device) -> *const DeviceInfo {
    unsafe { &(*this).info }
}
extern "system" fn device_status(this: *const Device) -> u32 {
    let device = unsafe { &*this };
    if device.hub().state().slots[device.index].connected {
        STATUS_CONNECTED
    } else {
        0
    }
}
extern "system" fn set_rumble(this: *const Device, params: *const [f32; 4]) {
    let device = unsafe { &*this };
    if device.index >= PADS {
        return;
    }
    let [low, high, left_trigger, right_trigger] = if params.is_null() {
        [0.0; 4]
    } else {
        unsafe { *params }
    };
    if playstation::enabled() {
        playstation::set_levels(left_trigger, right_trigger);
    }
    let speed = |level: f32| (level.clamp(0.0, 1.0) * f32::from(u16::MAX)) as u16;
    let asked = Instant::now();
    let wanted = RUMBLE_SET | u64::from(speed(low)) << 16 | u64::from(speed(high));
    device.hub().rumble[device.index].store(wanted, Ordering::Relaxed);
    stats::rumble(asked.elapsed());
}

const RUMBLE_SET: u64 = 1 << 32;
extern "system" fn unsupported<const SLOT: usize>(_: *const c_void) -> HRESULT {
    tracing::warn!(
        slot = format_args!("{SLOT:#x}"),
        "input device: method not implemented"
    );
    E_NOTIMPL
}

static DEVICE: Table<21> = Table([
    no_interface as *const (),         
    add_ref as *const (),              
    add_ref as *const (),              
    device_info as *const (),          
    device_status as *const (),        
    unsupported::<0x28> as *const (),  
    unsupported::<0x30> as *const (),  
    unsupported::<0x38> as *const (),  
    unsupported::<0x40> as *const (),  
    unsupported::<0x48> as *const (),  
    set_rumble as *const (),           
    unsupported::<0x58> as *const (),  
    unsupported::<0x60> as *const (),  
    unsupported::<0x68> as *const (),  
    unsupported::<0x70> as *const (),  
    unsupported::<0x78> as *const (),  
    unsupported::<0x80> as *const (),  
    unsupported::<0x88> as *const (),  
    unsupported::<0x90> as *const (),  
    unsupported::<0x98> as *const (),  
    unsupported::<0xa0> as *const (),  
]);

fn reading<'a>(this: *const Reading) -> &'a Reading {
    unsafe { &*this }
}
extern "system" fn reading_add_ref(this: *const Reading) -> u32 {
    reading(this).refs.fetch_add(1, Ordering::Relaxed) + 1
}
extern "system" fn reading_release(this: *const Reading) -> u32 {
    let left = reading(this).refs.fetch_sub(1, Ordering::AcqRel) - 1;
    if left == 0 {
        drop(unsafe { Box::from_raw(this.cast_mut()) });
    }
    left
}
extern "system" fn input_kind(this: *const Reading) -> u32 {
    reading(this).kind()
}
extern "system" fn sequence_number(this: *const Reading, kind: u32) -> u64 {
    let reading = reading(this);
    if reading.kind() & kind != 0 {
        reading.sequence
    } else {
        0
    }
}
extern "system" fn reading_timestamp(this: *const Reading) -> u64 {
    reading(this).timestamp
}
extern "system" fn reading_device(this: *const Reading, out: *mut *const Device) {
    if !out.is_null() {
        unsafe { out.write(reading(this).device) };
    }
}
extern "system" fn key_count(this: *const Reading) -> u32 {
    match &reading(this).value {
        Value::Keys(keys) => keys.len() as u32,
        Value::Pad(_) => 0,
    }
}
extern "system" fn key_state(this: *const Reading, count: u32, out: *mut KeyState) -> u32 {
    let Value::Keys(keys) = &reading(this).value else {
        return 0;
    };
    if out.is_null() {
        return 0;
    }
    let n = keys.len().min(count as usize);
    unsafe { std::ptr::copy_nonoverlapping(keys.as_ptr(), out, n) };
    n as u32
}
extern "system" fn gamepad_state(this: *const Reading, out: *mut PadState) -> bool {
    let r = reading(this);
    match &r.value {
        Value::Pad(state) if !out.is_null() => {
            native_mouse::note_pad_delivered(r.timestamp);
            unsafe { out.write(*state) };
            true
        }
        _ => false,
    }
}
 extern "system" fn nothing(_: *const c_void) -> usize {
    0
}

static READING: Table<25> = Table([
    no_interface as *const (),       
    reading_add_ref as *const (),    
    reading_release as *const (),    
    input_kind as *const (),         
    sequence_number as *const (),    
    reading_timestamp as *const (),  
    reading_device as *const (),     
    nothing as *const (),            
    nothing as *const (),            
    nothing as *const (),            
    nothing as *const (),            
    nothing as *const (),            
    nothing as *const (),            
    nothing as *const (),            
    key_count as *const (),          
    key_state as *const (),          
    nothing as *const (),            
    nothing as *const (),            
    nothing as *const (),            
    nothing as *const (),            
    nothing as *const (),            
    nothing as *const (),            
    gamepad_state as *const (),      
    nothing as *const (),            
    nothing as *const (),            
]);

pub(crate) fn module() -> HleModule {
    HleModule {
        name: "gameinput",
        dlls: &["gameinput.dll"],
        exports: vec![HleExport {
            name: "#1",
            address: GameInputCreate as *const () as usize,
        }],
    }
}

 mod host {
    use std::time::{Duration, Instant};

    use windows_sys::Win32::System::Threading::GetCurrentProcessId;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, MAPVK_VK_TO_VSC_EX, MapVirtualKeyW,
    };
    use windows_sys::Win32::UI::Input::XboxController::{
        XINPUT_GAMEPAD, XINPUT_GAMEPAD_A, XINPUT_GAMEPAD_B, XINPUT_GAMEPAD_BACK,
        XINPUT_GAMEPAD_DPAD_DOWN, XINPUT_GAMEPAD_DPAD_LEFT, XINPUT_GAMEPAD_DPAD_RIGHT,
        XINPUT_GAMEPAD_DPAD_UP, XINPUT_GAMEPAD_LEFT_SHOULDER, XINPUT_GAMEPAD_LEFT_THUMB,
        XINPUT_GAMEPAD_RIGHT_SHOULDER, XINPUT_GAMEPAD_RIGHT_THUMB, XINPUT_GAMEPAD_START,
        XINPUT_GAMEPAD_X, XINPUT_GAMEPAD_Y, XINPUT_STATE, XINPUT_VIBRATION, XInputGetState,
        XInputSetState,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowThreadProcessId,
    };

    use super::*;

                   const EMPTY_SLOT_RECHECK: Duration = Duration::from_secs(1);
         static CONNECTED: [std::sync::atomic::AtomicBool; PADS] = [const { std::sync::atomic::AtomicBool::new(false) }; PADS];
         const TRIGGER_DOWN: u8 = 128;

         fn empty_slots() {
        for (slot, connected) in CONNECTED.iter().enumerate() {
            if connected.load(Ordering::Relaxed) {
                continue;
            }
            let mut state = XINPUT_STATE::default();
            let asked = Instant::now();
            let found = unsafe { XInputGetState(slot as u32, &mut state) } == 0;
            stats::get_state(asked.elapsed(), false);
            connected.store(found, Ordering::Relaxed);
        }
    }

    const BUTTONS: [(u16, u32); 14] = [
        (XINPUT_GAMEPAD_START, MENU),
        (XINPUT_GAMEPAD_BACK, VIEW),
        (XINPUT_GAMEPAD_A, A),
        (XINPUT_GAMEPAD_B, B),
        (XINPUT_GAMEPAD_X, X),
        (XINPUT_GAMEPAD_Y, Y),
        (XINPUT_GAMEPAD_DPAD_UP, UP),
        (XINPUT_GAMEPAD_DPAD_DOWN, DOWN),
        (XINPUT_GAMEPAD_DPAD_LEFT, LEFT),
        (XINPUT_GAMEPAD_DPAD_RIGHT, RIGHT),
        (XINPUT_GAMEPAD_LEFT_SHOULDER, LEFT_SHOULDER),
        (XINPUT_GAMEPAD_RIGHT_SHOULDER, RIGHT_SHOULDER),
        (XINPUT_GAMEPAD_LEFT_THUMB, LEFT_STICK),
        (XINPUT_GAMEPAD_RIGHT_THUMB, RIGHT_STICK),
    ];

         pub(super) fn convert(pad: &XINPUT_GAMEPAD) -> PadState {
        let stick = |v: i16| (f32::from(v) / 32767.0).max(-1.0);
        PadState {
            buttons: BUTTONS
                .iter()
                .filter(|(host, _)| pad.wButtons & host != 0)
                .fold(0, |all, (_, bit)| all | bit),
            left_trigger: f32::from(pad.bLeftTrigger) / 255.0,
            right_trigger: f32::from(pad.bRightTrigger) / 255.0,
            left_x: stick(pad.sThumbLX),
            left_y: stick(pad.sThumbLY),
            right_x: stick(pad.sThumbRX),
            right_y: stick(pad.sThumbRY),
        }
    }

         pub(super) fn xinput_buttons(buttons: u32) -> u16 {
        BUTTONS.iter().filter(|(_, bit)| buttons & bit != 0).fold(0, |all, (host, _)| all | host)
    }

         static PS_SLOT_IDS: [AtomicU64; PADS] = [const { AtomicU64::new(u64::MAX) }; PADS];

    #[derive(Default)]
    pub(super) struct Host {
        packets: Packets,
        ps_cache: Vec<(u64, PadState)>,
    }

    impl Source for Host {
        fn pad(&mut self, slot: usize) -> Option<PadState> {
            static EMPTY: std::sync::Once = std::sync::Once::new();
            EMPTY.call_once(|| {
                empty_slots();
                std::thread::spawn(|| {
                    jaxe_tracy::thread_name("gameinput: empty slots");
                    loop {
                        std::thread::sleep(EMPTY_SLOT_RECHECK);
                        empty_slots();
                    }
                });
            });
            if slot == 0 {
                if super::playstation::mode() == super::playstation::Mode::Off {
                    self.ps_cache.clear();
                } else {
                    super::playstation::pads_into(&mut self.ps_cache);
                }
            }
            if CONNECTED[slot].load(Ordering::Relaxed) {
                let mut state = XINPUT_STATE::default();
                let asked = Instant::now();
                let failed = unsafe { XInputGetState(slot as u32, &mut state) } != 0;
                stats::get_state(asked.elapsed(), !failed);
                if !failed {
                    PS_SLOT_IDS[slot].store(u64::MAX, Ordering::Relaxed);
                    let down = u32::from(state.Gamepad.wButtons)
                        | (u32::from(state.Gamepad.bLeftTrigger >= TRIGGER_DOWN) << 16)
                        | (u32::from(state.Gamepad.bRightTrigger >= TRIGGER_DOWN) << 17);
                    let pad = convert(&state.Gamepad);
                    self.packets.read(slot, state.dwPacketNumber, down, &pad);
                    return Some(pad);
                }
                CONNECTED[slot].store(false, Ordering::Relaxed);
                self.packets.gone(slot);
            }
            let empty_before = (0..slot)
                .filter(|&i| !CONNECTED[i].load(Ordering::Relaxed))
                .count();
            if let Some(&(ps_id, ps_pad)) = self.ps_cache.get(empty_before) {
                PS_SLOT_IDS[slot].store(ps_id, Ordering::Relaxed);
                return Some(ps_pad);
            }
            PS_SLOT_IDS[slot].store(u64::MAX, Ordering::Relaxed);
            None
        }

        fn keys(&mut self) -> Vec<KeyState> {
            keys()
        }

        fn rumbler(&self) -> Rumbler {
            Box::new(|slot, low, high| {
                let ps_id = PS_SLOT_IDS[slot].load(Ordering::Relaxed);
                if ps_id != u64::MAX {
                    super::playstation::rumble(ps_id, low, high);
                    return;
                }
                let speeds = XINPUT_VIBRATION {
                    wLeftMotorSpeed: low,
                    wRightMotorSpeed: high,
                };
                let asked = Instant::now();
                unsafe { XInputSetState(slot as u32, &speeds) };
                stats::set_state(asked.elapsed());
            })
        }
    }

              pub(super) fn stop_xinput_rumble() {
        let zero = XINPUT_VIBRATION {
            wLeftMotorSpeed: 0,
            wRightMotorSpeed: 0,
        };
        for (slot, connected) in CONNECTED.iter().enumerate() {
            if connected.swap(false, Ordering::AcqRel) {
                unsafe { XInputSetState(slot as u32, &zero) };
            }
        }
    }

         pub(super) fn keys() -> Vec<KeyState> {
        let mut down = Vec::new();
        if focused() {
            let held: Vec<u8> = (0x08..=0xFE_u8)
                .filter(|vk| !(0x10..=0x12).contains(vk) && !down.contains(vk))
                .filter(|&vk| unsafe { GetAsyncKeyState(i32::from(vk)) } < 0)
                .collect();
            down.extend(held);
        }
        down.into_iter()
            .map(|vk| KeyState {
                scan_code: unsafe { MapVirtualKeyW(u32::from(vk), MAPVK_VK_TO_VSC_EX) },
                virtual_key: vk,
                ..Default::default()
            })
            .collect()
    }

         fn focused() -> bool {
        let mut process = 0;
        unsafe {
            GetWindowThreadProcessId(GetForegroundWindow(), &mut process);
            process == GetCurrentProcessId()
        }
    }

}

       mod menu_share {
    use super::{A, B, DOWN, LEFT, LEFT_SHOULDER, RIGHT, RIGHT_SHOULDER, UP};
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::{LazyLock, Mutex};
    use std::time::{Duration, Instant};

         pub const ADDRESS: usize = 0x5A52_4F58_0000;
    const MAGIC: u32 = 0x5A52_4F58;
    const MENU_BUTTONS: u32 = UP | DOWN | LEFT | RIGHT | A | B | LEFT_SHOULDER | RIGHT_SHOULDER;

    #[repr(C)]
    struct Page {
        magic: AtomicU32,
        version: AtomicU32,
        buttons: AtomicU32,
        menu_open: AtomicU32,
        heartbeat: AtomicU32,
    }

    static PAGE: LazyLock<Option<&'static Page>> =
        LazyLock::new(|| if super::super::trainer() { map() } else { None });
    static BEAT: Mutex<(u32, Option<Instant>)> = Mutex::new((0, None));

    #[cfg(windows)]
    fn map() -> Option<&'static Page> {
        use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RESERVE, PAGE_READWRITE, VirtualAlloc};
        let at = unsafe { VirtualAlloc(ADDRESS as *const _, 4096, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE) };
        if at as usize != ADDRESS {
            tracing::info!("trainer menu page not mapped (address taken)");
            return None;
        }
        let page = unsafe { &*(at as *const Page) };
        page.version.store(1, Ordering::Relaxed);
        page.magic.store(MAGIC, Ordering::Release);
        tracing::info!("trainer menu page mapped (JAXE_TRAINER=1)");
        Some(page)
    }

    #[cfg(not(windows))]
    fn map() -> Option<&'static Page> {
        None
    }

         pub fn exchange(buttons: u32) -> u32 {
        let Some(page) = *PAGE else { return 0 };
        page.buttons.store(buttons, Ordering::Release);
        if page.menu_open.load(Ordering::Acquire) != 1 {
            return 0;
        }
        let beat = page.heartbeat.load(Ordering::Acquire);
        let mut last = BEAT.lock().unwrap_or_else(|e| e.into_inner());
        let now = Instant::now();
        if last.0 != beat || last.1.is_none() {
            *last = (beat, Some(now));
        }
        if last.1.is_some_and(|t| now.duration_since(t) > Duration::from_secs(1)) {
            return 0;
        }
        MENU_BUTTONS
    }
}

 fn keyboard_value(
    mode: mouse::ControlsMode,
    any_pad: bool,
    pad_pressed: bool,
    now: u64,
    keys: Vec<KeyState>,
    last_pad: &AtomicU64,
    last_key: &AtomicU64,
) -> Option<Value> {
    if pad_pressed {
        last_pad.store(now, Ordering::Relaxed);
    }
    if !keys.is_empty() {
        last_key.store(now, Ordering::Relaxed);
    }
    match mode {
        mouse::ControlsMode::Pad => None,
        mouse::ControlsMode::Mnk => Some(Value::Keys(keys)),
        mouse::ControlsMode::Auto => {
            let pad_in_use = any_pad && last_pad.load(Ordering::Relaxed) > last_key.load(Ordering::Relaxed);
            (!pad_in_use).then_some(Value::Keys(keys))
        }
    }
}

#[cfg(test)]
mod keyboard_value_tests {
    use super::*;

    fn key_a() -> KeyState {
        KeyState { scan_code: 0x1E, code_point: b'a' as u32, virtual_key: b'A', dead_key: false }
    }

    #[test]
    fn pad_mode_never_connects_keyboard() {
        let lp = AtomicU64::new(0);
        let lk = AtomicU64::new(0);
        assert!(keyboard_value(mouse::ControlsMode::Pad, true, false, 10, vec![key_a()], &lp, &lk).is_none());
    }

    #[test]
    fn camera_key_works_with_controller_only() {
        if std::env::var_os("JAXE_TEST_CAMERA_CHILD").is_none() {
            let dir = std::env::temp_dir().join(format!("jaxe-camera-test-{}", std::process::id()));
            std::fs::create_dir(&dir).unwrap();
            let bindings = dir.join("bindings.ini");
            std::fs::write(&bindings, mnk::Bindings::default().to_ini()).unwrap();
            let test = format!("{}::camera_key_works_with_controller_only", module_path!().split_once("::").unwrap().1);
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", &test, "--nocapture"])
                .env("JAXE_TEST_CAMERA_CHILD", "1")
                .env("JAXE_CONTROLS", "pad")
                .env("JAXE_MNK", "0")
                .env("JAXE_NATIVE_MOUSE", "0")
                .env("JAXE_MNK_BINDINGS", &bindings)
                .env_remove("JAXE_VIEW_MODE_TEST")
                .output();
            std::fs::remove_file(bindings).unwrap();
            std::fs::remove_dir(dir).unwrap();
            let output = output.unwrap();
            assert!(output.status.success(), "{}\n{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
            return;
        }
        assert!(mouse::controls_mode() == mouse::ControlsMode::Pad);
        assert!(!mnk::enabled());
        assert!(!native_mouse::native_mouse_enabled());
        let devices = std::array::from_fn(Device::new);
        let mut state = State { slots: Default::default(), callbacks: Vec::new(), pending: Vec::new(), running: Vec::new() };
        let mut pads = [None; PADS];
        pads[0] = Some(PadState { buttons: VIEW, ..Default::default() });
        let mut mode = 0u32;
        unsafe { crate::firstperson::selecting(&mut mode) };
        let camera = || vec![KeyState { scan_code: 0x2F, virtual_key: b'V', ..Default::default() }];
        for expected in [1, 2, 0] {
            state.poll(&devices, pads, camera(), native_mouse::PadOverlay::default());
            unsafe { crate::firstperson::selecting(&mut mode) };
            assert_eq!(mode, expected);
            assert!(!state.slots[KEYBOARD].connected);
            assert!(state.slots[0].connected);
            let Value::Pad(pad) = &state.slots[0].history.back().unwrap().value else { panic!("expected a pad") };
            assert_eq!(pad.buttons, VIEW);
            state.poll(&devices, pads, Vec::new(), native_mouse::PadOverlay::default());
        }
    }

    #[test]
    fn mnk_mode_keeps_keyboard_even_when_pad_pressed() {
        let lp = AtomicU64::new(0);
        let lk = AtomicU64::new(0);
        assert!(keyboard_value(mouse::ControlsMode::Mnk, true, true, 10, Vec::new(), &lp, &lk).is_some());
        assert!(keyboard_value(mouse::ControlsMode::Mnk, true, true, 20, vec![key_a()], &lp, &lk).is_some());
    }

    #[test]
    fn auto_mode_withholds_keyboard_while_pad_active_and_reconnects_on_key() {
        let lp = AtomicU64::new(0);
        let lk = AtomicU64::new(0);
        assert!(keyboard_value(mouse::ControlsMode::Auto, true, false, 10, Vec::new(), &lp, &lk).is_some());
        assert!(keyboard_value(mouse::ControlsMode::Auto, true, true, 20, Vec::new(), &lp, &lk).is_none());
        assert!(keyboard_value(mouse::ControlsMode::Auto, true, false, 30, Vec::new(), &lp, &lk).is_none());
        assert!(keyboard_value(mouse::ControlsMode::Auto, true, false, 40, vec![key_a()], &lp, &lk).is_some());
        assert!(keyboard_value(mouse::ControlsMode::Auto, true, false, 50, Vec::new(), &lp, &lk).is_some());
        assert!(keyboard_value(mouse::ControlsMode::Auto, true, true, 60, Vec::new(), &lp, &lk).is_none());
    }
}
