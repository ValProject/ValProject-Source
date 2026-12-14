                     use std::ffi::c_void;
use std::sync::OnceLock;

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT;
use windows::core::{GUID, HRESULT, IUnknown, Interface};

 const DEVICE15: GUID = GUID::from_u128(0x76cff76f_1e9b_4450_8cdc_34f1af788e5b);
 const OPTIONS22: D3D12_FEATURE = D3D12_FEATURE(65);
 const BYTE_OFFSET: D3D12_SRV_DIMENSION = D3D12_SRV_DIMENSION(12);
  const LIMIT: u64 = 0xFFFF_FFC0;

 #[repr(C)]
struct Desc {
    format: DXGI_FORMAT,
    dimension: D3D12_SRV_DIMENSION,
    mapping: u32,
    offset: u64,
    size: u64,
    stride: u32,
    flags: D3D12_BUFFER_SRV_FLAGS,
}
const _: () = assert!(size_of::<Desc>() == size_of::<D3D12_SHADER_RESOURCE_VIEW_DESC>());

type TryCreate =
    unsafe extern "system" fn(*mut c_void, *mut c_void, *const Desc, D3D12_CPU_DESCRIPTOR_HANDLE) -> HRESULT;

 struct ByOffset {
    device: IUnknown,
    create: TryCreate,
}
unsafe impl Send for ByOffset {}
unsafe impl Sync for ByOffset {}

 fn by_offset(device: &ID3D12Device) -> Option<&'static ByOffset> {
    static BY_OFFSET: OnceLock<Option<ByOffset>> = OnceLock::new();
    BY_OFFSET
        .get_or_init(|| {
            let mut options = [0i32; 4];
            let asked =
                unsafe { device.CheckFeatureSupport(OPTIONS22, options.as_mut_ptr().cast(), size_of_val(&options) as u32) };
            let supported = asked.is_ok() && options[1] != 0;
            let mut raw: *mut c_void = std::ptr::null_mut();
            let device15 = unsafe { device.query(&DEVICE15, &mut raw) }
                .ok()
                .ok()
                .filter(|()| !raw.is_null())
                .map(|()| unsafe { IUnknown::from_raw(raw) });
            tracing::info!(
                device15 = device15.is_some(),
                asked = ?asked.as_ref().err(),
                supported,
                "buffer views by byte offset (ID3D12Device15, D3D12_OPTIONS22): without them a view ending past a \
                 buffer's first 4 GiB is refused by Microsoft's runtime, which removes the device"
            );
            let device = device15.filter(|_| supported)?;
            let index = size_of::<ID3D12Device14_Vtbl>() / size_of::<usize>() + 2;
            let create = unsafe { *(*device.as_raw().cast::<*const TryCreate>()).add(index) };
            Some(ByOffset { device, create })
        })
        .as_ref()
}

 fn element_view_end(first: u64, count: u32, element: u64) -> u64 {
    first
        .saturating_add(u64::from(count))
        .saturating_mul(element)
}

   fn null_buffer_srv_desc(desc: &D3D12_SHADER_RESOURCE_VIEW_DESC) -> D3D12_SHADER_RESOURCE_VIEW_DESC {
    let view = unsafe { desc.Anonymous.Buffer };
    D3D12_SHADER_RESOURCE_VIEW_DESC {
        Format: desc.Format,
        ViewDimension: D3D12_SRV_DIMENSION_BUFFER,
        Shader4ComponentMapping: desc.Shader4ComponentMapping,
        Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
            Buffer: D3D12_BUFFER_SRV {
                FirstElement: 0,
                NumElements: 1,
                StructureByteStride: view.StructureByteStride,
                Flags: view.Flags,
            },
        },
    }
}

  fn byte_offset_desc(desc: &D3D12_SHADER_RESOURCE_VIEW_DESC, element: u64) -> Option<Desc> {
    let view = unsafe { desc.Anonymous.Buffer };
    let offset = view.FirstElement.checked_mul(element)?;
    let size = u64::from(view.NumElements).checked_mul(element)?;
    offset.checked_add(size)?;
    Some(Desc {
        format: desc.Format,
        dimension: BYTE_OFFSET,
        mapping: desc.Shader4ComponentMapping,
        offset,
        size,
        stride: view.StructureByteStride,
        flags: view.Flags,
    })
}

     pub(crate) fn srv(
    device: &ID3D12Device,
    buffer: &ID3D12Resource,
    desc: &D3D12_SHADER_RESOURCE_VIEW_DESC,
    element: u64,
    at: D3D12_CPU_DESCRIPTOR_HANDLE,
) {
    let Some(by_offset) = by_offset(device).filter(|_| element > 0) else {
        let view = unsafe { desc.Anonymous.Buffer };
        let end = element_view_end(view.FirstElement, view.NumElements, element);
        if element > 0 && end > LIMIT {
            static SAID: std::sync::Once = std::sync::Once::new();
            SAID.call_once(|| {
                tracing::warn!(
                    end = format_args!("{end:#x}"),
                    first = view.FirstElement,
                    count = view.NumElements,
                    element,
                    "buffer view by element ending past 4 GiB (no byte offset views on this device): made null (said once)"
                );
            });
            let null_desc = null_buffer_srv_desc(desc);
            unsafe { device.CreateShaderResourceView(None, Some(&null_desc), at) };
            crate::shows::wrote(at, None, "as a null buffer view");
            return;
        }
        unsafe { device.CreateShaderResourceView(buffer, Some(desc), at) };
        crate::shows::wrote(at, Some(buffer), "as a buffer view");
        return;
    };
    let Some(by_bytes) = byte_offset_desc(desc, element) else {
        let view = unsafe { desc.Anonymous.Buffer };
        static SAID: std::sync::Once = std::sync::Once::new();
        SAID.call_once(|| {
            tracing::warn!(
                first = view.FirstElement,
                count = view.NumElements,
                element,
                "buffer view by byte offset: byte range overflows u64, made null (said once)"
            );
        });
        let null_desc = null_buffer_srv_desc(desc);
        unsafe { device.CreateShaderResourceView(None, Some(&null_desc), at) };
        crate::shows::wrote(at, None, "as a null buffer view");
        return;
    };
    let made = unsafe { (by_offset.create)(by_offset.device.as_raw(), buffer.as_raw(), &by_bytes, at) };
    if made.is_ok() {
        crate::shows::wrote(at, Some(buffer), "as a buffer view");
    }
    if made.is_err() {
        static SAID: std::sync::Once = std::sync::Once::new();
        SAID.call_once(|| {
            tracing::warn!(
                error = %windows::core::Error::from(made),
                format = desc.Format.0,
                offset = format_args!("{:#x}", by_bytes.offset),
                size = format_args!("{:#x}", by_bytes.size),
                stride = by_bytes.stride,
                flags = by_bytes.flags.0,
                "buffer view by byte offset: refused, its slot is left as it was"
            );
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Graphics::Dxgi::Common::{
        DXGI_FORMAT_R32_TYPELESS, DXGI_FORMAT_R32G32B32A32_FLOAT, DXGI_FORMAT_UNKNOWN,
    };

    fn make_buffer_srv_desc(
        format: DXGI_FORMAT,
        mapping: u32,
        first: u64,
        count: u32,
        stride: u32,
        flags: D3D12_BUFFER_SRV_FLAGS,
    ) -> D3D12_SHADER_RESOURCE_VIEW_DESC {
        D3D12_SHADER_RESOURCE_VIEW_DESC {
            Format: format,
            ViewDimension: D3D12_SRV_DIMENSION_BUFFER,
            Shader4ComponentMapping: mapping,
            Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                Buffer: D3D12_BUFFER_SRV {
                    FirstElement: first,
                    NumElements: count,
                    StructureByteStride: stride,
                    Flags: flags,
                },
            },
        }
    }

    #[test]
    fn element_view_end_respects_limit_boundary() {
        assert_eq!(element_view_end(0, 0x3FFF_FFF0, 4), LIMIT);
        assert_eq!(element_view_end(0, 0x3FFF_FFF1, 4), 0xFFFF_FFC4);
        assert!(element_view_end(0, 0x3FFF_FFF1, 4) > LIMIT);
        assert_eq!(element_view_end(0x3FFF_FFF0, 1, 4), 0xFFFF_FFC4);
        assert!(element_view_end(0x3FFF_FFF0, 1, 4) > LIMIT);
        assert_eq!(element_view_end(0x0FFF_FFFC, 0, 16), LIMIT);
        assert_eq!(element_view_end(0x0FFF_FFFC, 1, 16), 0xFFFF_FFD0);
        assert!(element_view_end(0x0FFF_FFFC, 1, 16) > LIMIT);
        assert_eq!(element_view_end(100, 50, 0), 0);
    }

    #[test]
    fn element_view_end_saturates_instead_of_wrapping() {
        let end = element_view_end(u64::MAX - 2, 4, 4);
        assert_eq!(end, u64::MAX);
        assert!(end > LIMIT);

        let mul_overflow = element_view_end(u64::MAX / 2, 0, 4);
        assert_eq!(mul_overflow, u64::MAX);
        assert!(mul_overflow > LIMIT);
    }

    #[test]
    fn null_buffer_srv_desc_sanitizes_range_and_preserves_kind() {
        let cases = [
            make_buffer_srv_desc(
                DXGI_FORMAT_R32_TYPELESS,
                D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                0x4000_0000,
                1024,
                0,
                D3D12_BUFFER_SRV_FLAG_RAW,
            ),
            make_buffer_srv_desc(
                DXGI_FORMAT_R32G32B32A32_FLOAT,
                0x0053,
                0x1000_0000,
                512,
                0,
                D3D12_BUFFER_SRV_FLAG_NONE,
            ),
            make_buffer_srv_desc(
                DXGI_FORMAT_UNKNOWN,
                D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                0x0400_0000,
                256,
                64,
                D3D12_BUFFER_SRV_FLAG_NONE,
            ),
        ];

        for orig in cases {
            let orig_view = unsafe { orig.Anonymous.Buffer };
            let null = null_buffer_srv_desc(&orig);
            let null_view = unsafe { null.Anonymous.Buffer };
            assert_eq!(null.Format, orig.Format);
            assert_eq!(null.ViewDimension, D3D12_SRV_DIMENSION_BUFFER);
            assert_eq!(null.Shader4ComponentMapping, orig.Shader4ComponentMapping);
            assert_eq!(null_view.FirstElement, 0);
            assert_eq!(null_view.NumElements, 1);
            assert_eq!(null_view.StructureByteStride, orig_view.StructureByteStride);
            assert_eq!(null_view.Flags, orig_view.Flags);
        }

        let mut non_buffer = make_buffer_srv_desc(
            DXGI_FORMAT_R32_TYPELESS,
            D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
            0x4000_0000,
            64,
            0,
            D3D12_BUFFER_SRV_FLAG_RAW,
        );
        non_buffer.ViewDimension = D3D12_SRV_DIMENSION_UNKNOWN;
        assert_eq!(
            null_buffer_srv_desc(&non_buffer).ViewDimension,
            D3D12_SRV_DIMENSION_BUFFER
        );
    }

    #[test]
    fn byte_offset_desc_checks_overflow() {
        let normal = make_buffer_srv_desc(
            DXGI_FORMAT_UNKNOWN,
            D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
            10,
            20,
            64,
            D3D12_BUFFER_SRV_FLAG_NONE,
        );
        let built = byte_offset_desc(&normal, 64).expect("normal byte offset fits in u64");
        assert_eq!(built.format, DXGI_FORMAT_UNKNOWN);
        assert_eq!(built.dimension, BYTE_OFFSET);
        assert_eq!(built.mapping, D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING);
        assert_eq!(built.offset, 640);
        assert_eq!(built.size, 1280);
        assert_eq!(built.stride, 64);
        assert_eq!(built.flags, D3D12_BUFFER_SRV_FLAG_NONE);

        let first_overflow = make_buffer_srv_desc(
            DXGI_FORMAT_R32_TYPELESS,
            D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
            u64::MAX / 4 + 1,
            1,
            0,
            D3D12_BUFFER_SRV_FLAG_RAW,
        );
        assert!(byte_offset_desc(&first_overflow, 4).is_none());

        let count_overflow = make_buffer_srv_desc(
            DXGI_FORMAT_UNKNOWN,
            D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
            0,
            2,
            0,
            D3D12_BUFFER_SRV_FLAG_NONE,
        );
        assert!(byte_offset_desc(&count_overflow, u64::MAX / 2 + 1).is_none());

        let range_overflow = make_buffer_srv_desc(
            DXGI_FORMAT_R32_TYPELESS,
            D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
            u64::MAX / 4,
            2,
            0,
            D3D12_BUFFER_SRV_FLAG_RAW,
        );
        assert!(byte_offset_desc(&range_overflow, 4).is_none());
    }
}
