               mod submitzones;
mod prof;
pub mod framewaits;
#[cfg(feature = "aftermath")]
mod aftermath;
mod allocators;
mod askwhy;
mod texheap;
mod barriers;
mod byteviews;
mod pix;
mod made;
mod heaps;
mod sparse;
pub mod cardmem;
mod hostmem;
mod poolheap;
mod ownedslab;
mod copyheaps;
pub mod heapfeed;
 #[cfg(feature = "diagnostics")]
mod passes;
pub mod pager;
pub mod pieces;
pub mod perflog;
mod benchmark;
 pub mod mips;
 mod minmax_watch;
mod bufobj;
 pub mod slotfree;
 mod shows;
 #[cfg(feature = "diagnostics")]
pub mod tableslots;
pub mod bvh;
pub mod dlss;
pub mod dlssfg;
pub mod ffx;
pub mod fsr;
pub mod xess;
pub mod antilag;
mod xefg;
mod fsrfg;
pub mod capture;
pub mod console;
pub mod copyback;
#[cfg(feature = "diagnostics")]
mod constcheck;
#[cfg(feature = "diagnostics")]
pub mod passrec;
#[cfg(feature = "diagnostics")]
mod copystat;
pub mod descriptor;
pub mod device;
mod display_awake;
mod draw;
mod perf_flags;
pub mod dxgi;
pub mod fence;
pub mod frame;
mod finals;
pub mod cardzones;
mod fillclose;
mod formatviews;
mod halves;
pub mod hdr;
pub(crate) mod hudless;
mod host;
mod game_identity;
pub use host::{note_title_window, set_cursor_wanted, set_on_close};
mod indirect;
pub mod list;
#[cfg(feature = "diagnostics")]
mod loopreport;
pub mod object;
pub mod overlay;
pub mod pipeline;
mod primitive;
pub mod query;
pub mod queue;
mod queues;
pub mod reflex;
pub mod regions;
pub mod resource;
pub mod root;
pub mod rootsize;
mod residency;
mod rt;
mod nodof;
mod sampler;
pub mod screenshot;
pub mod shader_cache;
pub mod shader_replace;
pub mod sharpen;
mod memory;
pub mod memory_saver;
mod shadow;
mod safecopy;
mod staging;
#[cfg(feature = "diagnostics")]
mod nullviews;
#[cfg(feature = "diagnostics")]
mod skinstat;
pub mod signature;
pub mod texevents;
#[cfg(feature = "diagnostics")]
mod pickwatch;
#[cfg(feature = "diagnostics")]
mod texlevels;
mod texture;
mod titleviews;
pub mod planes;
mod stall;
pub mod streamed;
pub mod tablefill;
mod vmcalls;
mod watch;
pub mod wcheap;
pub mod wcdemand;
#[cfg(feature = "diagnostics")]
mod writers;

pub use host::{alt_enter, ask_borderless, borderless_status, on_every_report, on_failure, on_frame_thread, on_hang, on_report};
pub use hostmem::title_wc_heap;
pub use titleviews::title_memory_view;
   pub fn mapping_call<T>(unmap: bool, f: impl FnOnce() -> T) -> T {
    let _zone = if unmap {
        jaxe_tracy::zone!("title memory: unmap a view")
    } else {
        jaxe_tracy::zone!("title memory: map a view")
    };
    vmcalls::timed(f, |_| if unmap { vmcalls::Vm::Unmap } else { vmcalls::Vm::Map })
}
  #[derive(Clone, Copy)]
pub enum MappingCall {
              Split,
}
   pub fn mapping_call_of<T>(kind: MappingCall, f: impl FnOnce() -> T, ok: impl FnOnce(&T) -> bool) -> T {
    let _zone = match kind {
        MappingCall::Split => jaxe_tracy::zone!("title memory: split a placeholder"),
    };
    vmcalls::timed(f, |r| match kind {
        MappingCall::Split if ok(r) => vmcalls::Vm::Split,
        MappingCall::Split => vmcalls::Vm::SplitFailed,
    })
}
     pub fn mapping_note(what: usize, n: u64) {
    #[cfg(feature = "diagnostics")]
    vmcalls::mapping_note(what, n);
    #[cfg(not(feature = "diagnostics"))]
    let _ = (what, n);
}
 #[derive(Clone, Copy)]
pub enum MappingOrigin {
              Scatter,
              Title { at: usize, image: usize },
}
  pub fn mapping_change(origin: MappingOrigin, map: bool, pages: u64) {
    #[cfg(feature = "diagnostics")]
    vmcalls::mapping_change(origin, map, pages);
    #[cfg(not(feature = "diagnostics"))]
    let _ = (origin, map, pages);
}
pub use watch::{
    ViewShort, kernel_write_begins, kernel_wrote, title_memory_reading, title_memory_remapped,
    title_memory_remapping,
    title_memory_view_again, title_memory_view_call, title_memory_view_cut, title_memory_view_short,
};
