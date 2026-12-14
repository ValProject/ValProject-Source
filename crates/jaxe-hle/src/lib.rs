            #[cfg(test)]
macro_rules! assert_layout {
    ($t:ty, $size:expr, { $($field:ident: $offset:expr),* $(,)? }) => {{
        assert_eq!(::core::mem::size_of::<$t>(), $size, "size of {}", stringify!($t));
        $(
            assert_eq!(
                ::core::mem::offset_of!($t, $field),
                $offset,
                "{}.{}",
                stringify!($t),
                stringify!($field)
            );
        )*
    }};
}

pub mod coopui;
pub mod firstperson;
mod host;
pub mod modules;
pub mod iconswap;
pub mod joinwake;
pub mod mapmouse;
pub mod mousehook;
mod registry;
pub mod rainrange;
pub mod runtime;
pub mod screenfx;
pub mod settings;
pub mod switch;

pub use host::HostPolicy;
pub use registry::{HleExport, HleModule, registry};
pub use jaxe_gpu::bvh;
pub use jaxe_gpu::cardmem;
pub use jaxe_gpu::cardzones;
pub use jaxe_gpu::dlss;
pub use jaxe_gpu::dlssfg;
pub use jaxe_gpu::ffx;
pub use jaxe_gpu::fsr;
pub use jaxe_gpu::xess;
pub use jaxe_gpu::sharpen;
pub use jaxe_gpu::console;
pub use jaxe_gpu::copyback;
pub use jaxe_gpu::descriptor::translate_as_host;
pub use jaxe_gpu::reflex;
pub use jaxe_gpu::antilag;
pub use jaxe_gpu::{set_cursor_wanted, set_on_close};
pub use modules::xmem::{alias_pool_pages, reserve_low_bank};
pub use jaxe_gpu::title_wc_heap;
pub use jaxe_gpu::wcdemand;
pub use jaxe_gpu::descriptor::view_slot_freed;
pub use jaxe_gpu::descriptor::view_slot_freeing;
pub use jaxe_gpu::heapfeed;
pub use jaxe_gpu::mips;
pub use jaxe_gpu::slotfree;
#[cfg(feature = "diagnostics")]
pub use jaxe_gpu::tableslots;
pub use jaxe_gpu::rootsize;
pub use jaxe_gpu::pager;
pub use jaxe_gpu::pieces;
pub use jaxe_gpu::streamed;
pub use jaxe_gpu::tablefill;
pub use jaxe_gpu::texevents;
pub use jaxe_gpu::wcheap;

use jaxe_loader::{ImportResolver, Provenance, Resolution};
use jaxe_pe::ImportSymbol;

 #[derive(Debug, Default)]
pub struct HleResolver {
    pub host: HostPolicy,
}

impl HleResolver {
    pub fn new(host: HostPolicy) -> Self {
        HleResolver { host }
    }

         pub fn classify(&self, dll: &str, symbol: &ImportSymbol) -> Option<Provenance> {
        match self.resolve(dll, symbol) {
            Resolution::Found { provenance, .. } => Some(provenance),
            Resolution::Missing => None,
        }
    }
}

impl ImportResolver for HleResolver {
    fn resolve(&self, dll: &str, symbol: &ImportSymbol) -> Resolution {
        if let Some(address) = registry::lookup(dll, &symbol.to_string()) {
            return Resolution::Found {
                address,
                provenance: Provenance::Hle,
            };
        }
        match self.host.resolve(dll, symbol) {
            Some(address) => Resolution::Found {
                address,
                provenance: Provenance::Host,
            },
            None => Resolution::Missing,
        }
    }
}
