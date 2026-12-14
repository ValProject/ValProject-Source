      pub mod bvh;
pub mod dxbc;
pub mod dxil;
pub mod emit;
pub mod gfx10;
pub mod io;
pub mod ir;
mod key_sources;
pub mod native;
pub mod resource;
pub mod spill;
pub mod structure;

pub use dxbc::{Container, FourCC, Part};
pub use dxil::{DxilProgram, ShaderKind, XboxExtras};
pub use native::{
    HwStage, NativeProgram, ResourceType, RootParam, RootType, UsedResource, native_programs,
};

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ShaderError {
    #[error("not a DXBC container")]
    NotDxbc,
    #[error("malformed shader: {0}")]
    Malformed(&'static str),
    #[error("GFX10 code at {offset:#x}: {reason}")]
    Isa { offset: usize, reason: &'static str },
         #[error("GFX10 code at {offset:#x}: {what} is not supported")]
    Unsupported { offset: usize, what: &'static str },
}

            pub fn sources() -> &'static [&'static str] {
    static SOURCES: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
    SOURCES.get_or_init(|| OWN_SOURCES.iter().map(|&(path, text)| key_sources::keyed(path, text)).collect())
}

 const OWN_SOURCES: &[(&str, &str)] = &[
    ("bvh.rs", include_str!("bvh.rs")),
    ("dxbc.rs", include_str!("dxbc.rs")),
    ("dxil.rs", include_str!("dxil.rs")),
    ("emit/alike.rs", include_str!("emit/alike.rs")),
    ("emit/bitcode.rs", include_str!("emit/bitcode.rs")),
    ("emit/bitcode/opt.rs", include_str!("emit/bitcode/opt.rs")),
    ("emit/bitcode/pairs.rs", include_str!("emit/bitcode/pairs.rs")),
    ("emit/by_hash.rs", include_str!("emit/by_hash.rs")),
    ("emit/container.rs", include_str!("emit/container.rs")),
    ("emit/counted.rs", include_str!("emit/counted.rs")),
    ("emit/halves.rs", include_str!("emit/halves.rs")),
    ("emit/host.rs", include_str!("emit/host.rs")),
    ("emit/intersect.rs", include_str!("emit/intersect.rs")),
    ("emit/lower.rs", include_str!("emit/lower.rs")),
    ("emit/made.rs", include_str!("emit/made.rs")),
    ("emit/mod.rs", include_str!("emit/mod.rs")),
    ("emit/own_bits.rs", include_str!("emit/own_bits.rs")),
    ("emit/rect.rs", include_str!("emit/rect.rs")),
    ("emit/rayquery.rs", include_str!("emit/rayquery.rs")),
    ("emit/sampler.rs", include_str!("emit/sampler.rs")),
    ("emit/shader.rs", include_str!("emit/shader.rs")),
    ("emit/sites.rs", include_str!("emit/sites.rs")),
    ("emit/threading.rs", include_str!("emit/threading.rs")),
    ("emit/validator.rs", include_str!("emit/validator.rs")),
    ("emit/wave.rs", include_str!("emit/wave.rs")),
    ("gfx10/fields.rs", include_str!("gfx10/fields.rs")),
    ("gfx10/mod.rs", include_str!("gfx10/mod.rs")),
    ("gfx10/opcodes.rs", include_str!("gfx10/opcodes.rs")),
    ("gfx10/sp3.rs", include_str!("gfx10/sp3.rs")),
    ("io.rs", include_str!("io.rs")),
    ("ir.rs", include_str!("ir.rs")),
    ("lib.rs", include_str!("lib.rs")),
    ("native.rs", include_str!("native.rs")),
    ("resource.rs", include_str!("resource.rs")),
    ("spill.rs", include_str!("spill.rs")),
    ("structure.rs", include_str!("structure.rs")),
];

  pub const SWITCHES: &[&str] = &[
    "JAXE_BVH_FENCES",
    "JAXE_HEAP_FIRST_LANE",
    "JAXE_HEAP_NONUNIFORM",
    "JAXE_HOST_WAVE",
    "JAXE_JOIN_EDGES",
    "JAXE_LOOP_EXIT",
    "JAXE_LOOP_REPORT",
    "JAXE_MESH_COUNTS",
    "JAXE_MESH_EDGE_FLAGS",
    "JAXE_SHADER_LOOP_LIMIT",
    "JAXE_SHADER_OPT",
];
