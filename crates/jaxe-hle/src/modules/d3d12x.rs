  use std::ffi::c_void;

use jaxe_gpu::device;
use jaxe_gpu::object::{HRESULT, Iid, Object};

use crate::{HleExport, HleModule};

  extern "system" fn create_device(
    adapter: *const c_void,
    parameters: *const u32,
    iid: *const Iid,
    out: *mut *const Object,
) -> HRESULT {
    jaxe_gpu::resource::use_allocator(super::xmem::XMemAlloc, super::xmem::XMemFree);
    jaxe_gpu::on_failure(host_gpu_failed);
    jaxe_gpu::on_hang(host_gpu_hung);
    device::create(adapter, parameters, iid, out)
}

     fn host_gpu_hung(what: &str) {
    jaxe_loader::log_crash(&format!("jaxe: host GPU {what}"));
}

  fn host_gpu_failed(what: &str) -> ! {
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, TerminateProcess};
    super::gameinput::shutdown();
    jaxe_loader::log_crash(&format!("jaxe: host GPU failure: {what}"));
    const DXGI_ERROR_DEVICE_REMOVED: u32 = 0x887A_0005;
    unsafe { TerminateProcess(GetCurrentProcess(), DXGI_ERROR_DEVICE_REMOVED) };
    unreachable!("the process has ended")
}

   pub fn use_shader_cache(dir: std::path::PathBuf) {
    jaxe_gpu::pipeline::use_pipeline_cache(dir.with_file_name("pipelines"));
    jaxe_gpu::shader_cache::use_shader_cache(dir);
}

pub use jaxe_gpu::pipeline::{precompile, save_pipeline_cache, stacks_at_stall, wait_until_all_made};
  pub use jaxe_gpu::shader_replace;

  pub fn feed_watchdog_at(at: usize) {
    jaxe_gpu::pipeline::feed_watchdog_at(at);
}

pub(crate) fn module() -> HleModule {
    HleModule {
        name: "d3d12x",
        dlls: &["d3d12_xs.dll"],
        exports: vec![
            HleExport {
                name: "D3D12ConfigureVirtualMemoryX",
                address: device::configure_virtual_memory as *const () as usize,
            },
            HleExport {
                name: "D3D12XboxCreateDevice",
                address: create_device as *const () as usize,
            },
            HleExport {
                name: "D3D12SerializeRootSignature",
                address: jaxe_gpu::root::serialize as *const () as usize,
            },
            HleExport {
                name: "D3D12SerializeVersionedRootSignature",
                address: jaxe_gpu::root::serialize_versioned as *const () as usize,
            },
            HleExport {
                name: "D3D12CreateRootSignatureDeserializer",
                address: jaxe_gpu::root::create_deserializer as *const () as usize,
            },
            HleExport {
                name: "IID_ID3D12Device",
                address: (&raw const device::IID) as usize,
            },
        ],
    }
}
