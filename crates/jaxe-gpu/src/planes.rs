                     use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};

use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;

const SOURCE: &str = r#"
Texture2D<float4> plane : register(t0);
Texture2D<float4> overlay_plane : register(t1);
SamplerState stretch : register(s0);
cbuffer Params : register(b0) {
    float exposure_mul;
    float paper_white_nits;
    uint flags;          // bit 0: compose two planes in linear light
    uint base_space;     // hdr::Space codes
    uint over_space;
    uint over_on;
    uint out_kind;       // hdr::Out codes
    uint reserved;
};
struct Corner {
    float4 at : SV_Position;
    float2 uv : TEXCOORD0;
};
Corner corner(uint i : SV_VertexID) {
    Corner c;
    c.uv = float2(float(i & 1), float(i >> 1)) * 2.0;
    c.at = float4(c.uv.x * 2.0 - 1.0, 1.0 - c.uv.y * 2.0, 0.0, 1.0);
    return c;
}
// ST 2084 (PQ) and the Rec.709 <-> Rec.2020 matrices, as the standard and
// the primaries define them.
static const float m1 = 2610.0 / 16384.0;
static const float m2 = 2523.0 / 4096.0 * 128.0;
static const float c1 = 3424.0 / 4096.0;
static const float c2 = 2413.0 / 4096.0 * 32.0;
static const float c3 = 2392.0 / 4096.0 * 32.0;
static const float3x3 p709_to_p2020 = float3x3(
    0.6274039, 0.3292830, 0.0433131,
    0.0690973, 0.9195404, 0.0113623,
    0.0163914, 0.0880133, 0.8955953);
static const float3x3 p2020_to_p709 = float3x3(
    1.6604910, -0.5876411, -0.0728499,
    -0.1245505, 1.1328999, -0.0083494,
    -0.0181508, -0.1005789, 1.1187297);
static const float sdr_knee = 0.75;
float3 pq_to_linear(float3 pq) {
    float3 p = pow(max(pq, 0.0), 1.0 / m2);
    return pow(max(p - c1, 0.0) / max(c2 - c3 * p, 1e-6), 1.0 / m1) * 10000.0;
}
float3 linear_to_pq(float3 nits) {
    float3 p = pow(saturate(nits / 10000.0), m1);
    return pow((c1 + c2 * p) / (1.0 + c3 * p), m2);
}
// One colour of a plane as linear light in Rec.2020, in nits.
float3 decode_plane(float3 c, uint space) {
    c = any(isnan(c)) ? float3(0.0, 0.0, 0.0) : c;
    float3 nits;
    if (space == 1u) {
        // scRGB keeps wide-gamut colour in negative channels until the
        // matrix has run.
        nits = max(mul(p709_to_p2020, c * 80.0), 0.0);
    } else {
        c = max(c, 0.0);
        if (space == 2u) {
            nits = pq_to_linear(c);
        } else if (space == 3u) {
            nits = mul(p709_to_p2020, c * paper_white_nits);
        } else {
            nits = mul(p709_to_p2020, pow(c, 2.2) * paper_white_nits);
        }
    }
    return nits;
}
// One colour of a plane as the output takes it. For HDR10 that is its light
// in Rec.2020 nits. For SDR the same light goes back to Rec.709 with 1.0 =
// paper white; only a plane decoded from HDR light gets the shoulder, so an
// SDR interface keeps its exact colours.
float3 light(float3 c, uint space) {
    float3 nits = decode_plane(c, space);
    float3 x = nits;
    if (out_kind == 2u) {
        x = max(mul(p2020_to_p709, nits) / max(paper_white_nits, 1.0), 0.0);
        if (space == 1u || space == 2u) {
            x = min(x, sdr_knee) + (1.0 - sdr_knee) * (1.0 - exp(-max(x - sdr_knee, 0.0) / (1.0 - sdr_knee)));
        }
    }
    return x;
}
float4 texel(Corner c) : SV_Target {
    float4 col = plane.Sample(stretch, c.uv);
    // flags & 1: the HDR composer, both planes blended in linear light and
    // written as PQ (HDR10) or gamma 2.2 (the way down to SDR).
    if ((flags & 1u) != 0u) {
        // Already PQ in and out, no overlay: the values stand as they are.
        if (over_on == 0u && base_space == 2u && out_kind == 1u && exposure_mul == 1.0) {
            return col;
        }
        float4 over = over_on != 0u ? overlay_plane.Sample(stretch, c.uv) : float4(0.0, 0.0, 0.0, 0.0);
        float a = saturate(over.a);
        // An opaque interface hides the scene: only its own light is needed.
        if (over_on != 0u && a >= 1.0 && out_kind == 1u) {
            return float4(linear_to_pq(light(over.rgb, over_space)), 1.0);
        }
        float3 over_light = float3(0.0, 0.0, 0.0);
        if (over_on != 0u) {
            if (over_space == 1u || over_space == 3u) {
                // Linear light is homogeneous: the premultiplied value
                // decodes as it is, additive pixels included.
                over_light = light(over.rgb, over_space);
            } else {
                // A gamma curve over a premultiplied value darkens edges:
                // decode the straight colour and scale, then add whatever
                // colour is beyond what the alpha covers.
                float3 covered = saturate(over.rgb / max(a, 1e-4));
                float3 extra = max(over.rgb - covered * a, 0.0);
                over_light = light(covered, over_space) * a + light(extra, over_space);
            }
        }
        float3 scene_light = light(col.rgb, base_space) * exposure_mul;
        float3 sum = over_light + scene_light * (1.0 - a);
        if (out_kind == 2u) {
            return float4(pow(saturate(sum), 1.0 / 2.2), 1.0);
        }
        return float4(linear_to_pq(sum), 1.0);
    }
    // The plain SDR path: one plane over the back buffer, as before.
    if (exposure_mul != 1.0) {
        float3 lin = pow(max(col.rgb, 0.0), 2.2) * exposure_mul;
        col.rgb = pow(saturate(lin), 1.0 / 2.2);
    }
    return col;
}
"#;

 static EXPOSURE_EV: AtomicU32 = AtomicU32::new(0);

 pub fn ask_exposure(ev: f64) {
    let clamped = if ev.is_finite() { (ev as f32).clamp(-2.0, 2.0) } else { 0.0 };
    EXPOSURE_EV.store(clamped.to_bits(), Ordering::Relaxed);
}

 pub fn exposure_ev() -> f32 {
    f32::from_bits(EXPOSURE_EV.load(Ordering::Relaxed))
}

 pub(crate) fn exposure_active() -> bool {
    exposure_ev().abs() > 1e-4
}

 pub fn exposure_status() -> String {
    let ev = exposure_ev();
    if ev.abs() <= 1e-4 {
        String::new()
    } else {
        let sign_ev = format!("{ev:+.2}");
        let mul = format!("{:.2}", ev.exp2());
        jaxe_core::i18n::format("status.exposure_active", &[&sign_ev, &mul])
    }
}

  const VIEWS: u32 = 64;

   struct Pass {
    views: ID3D12DescriptorHeap,
    cpu: usize,
    gpu: u64,
    step: u32,
    next: AtomicU32,
    root: ID3D12RootSignature,
    made: Mutex<Vec<(i32, bool, Option<ID3D12PipelineState>)>>,
}

unsafe impl Send for Pass {}
unsafe impl Sync for Pass {}

fn pass(device: &ID3D12Device) -> Option<&'static Pass> {
    static PASS: OnceLock<Option<Pass>> = OnceLock::new();
    PASS.get_or_init(|| match Pass::new(device) {
        Ok(pass) => Some(pass),
        Err(e) => {
            tracing::warn!(error = %e, "present planes: nothing to draw them with, only the first is shown, if it has the window's size");
            None
        }
    })
    .as_ref()
}

impl Pass {
    fn new(device: &ID3D12Device) -> windows::core::Result<Pass> {
        let kind = D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV;
        let range = D3D12_DESCRIPTOR_RANGE {
            RangeType: D3D12_DESCRIPTOR_RANGE_TYPE_SRV,
            NumDescriptors: 2,
            BaseShaderRegister: 0,
            RegisterSpace: 0,
            OffsetInDescriptorsFromTableStart: D3D12_DESCRIPTOR_RANGE_OFFSET_APPEND,
        };
        let params = [
            D3D12_ROOT_PARAMETER {
                ParameterType: D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE,
                Anonymous: D3D12_ROOT_PARAMETER_0 {
                    DescriptorTable: D3D12_ROOT_DESCRIPTOR_TABLE { NumDescriptorRanges: 1, pDescriptorRanges: &range },
                },
                ShaderVisibility: D3D12_SHADER_VISIBILITY_PIXEL,
            },
            D3D12_ROOT_PARAMETER {
                ParameterType: D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS,
                Anonymous: D3D12_ROOT_PARAMETER_0 {
                    Constants: D3D12_ROOT_CONSTANTS {
                        ShaderRegister: 0,
                        RegisterSpace: 0,
                        Num32BitValues: 8,
                    },
                },
                ShaderVisibility: D3D12_SHADER_VISIBILITY_PIXEL,
            },
        ];
        let sampler = D3D12_STATIC_SAMPLER_DESC {
            Filter: D3D12_FILTER_MIN_MAG_MIP_LINEAR,
            AddressU: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            AddressV: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            AddressW: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            ComparisonFunc: D3D12_COMPARISON_FUNC_NEVER,
            MaxLOD: f32::MAX,
            ShaderRegister: 0,
            RegisterSpace: 0,
            ShaderVisibility: D3D12_SHADER_VISIBILITY_PIXEL,
            ..Default::default()
        };
        let desc = D3D12_ROOT_SIGNATURE_DESC {
            NumParameters: params.len() as u32,
            pParameters: params.as_ptr(),
            NumStaticSamplers: 1,
            pStaticSamplers: &sampler,
            Flags: D3D12_ROOT_SIGNATURE_FLAG_NONE,
        };
        unsafe {
            let mut blob: Option<windows::Win32::Graphics::Direct3D::ID3DBlob> = None;
            D3D12SerializeRootSignature(&desc, D3D_ROOT_SIGNATURE_VERSION_1, &mut blob, None)?;
            let blob = blob.ok_or_else(windows::core::Error::empty)?;
            let bytes = std::slice::from_raw_parts(blob.GetBufferPointer().cast::<u8>(), blob.GetBufferSize());
            let root: ID3D12RootSignature = device.CreateRootSignature(0, bytes)?;
            let views: ID3D12DescriptorHeap = device.CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                Type: kind,
                NumDescriptors: VIEWS,
                Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                NodeMask: 0,
            })?;
            Ok(Pass {
                cpu: views.GetCPUDescriptorHandleForHeapStart().ptr,
                gpu: views.GetGPUDescriptorHandleForHeapStart().ptr,
                step: device.GetDescriptorHandleIncrementSize(kind),
                views,
                next: AtomicU32::new(0),
                root,
                made: Mutex::default(),
            })
        }
    }

              fn pipeline(&self, device: &ID3D12Device, format: DXGI_FORMAT, blend: bool) -> Option<ID3D12PipelineState> {
        let mut made = self.made.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((_, _, pipeline)) = made.iter().find(|m| (m.0, m.1) == (format.0, blend)) {
            return pipeline.clone();
        }
        let pipeline = match self.make(device, format, blend) {
            Ok(pipeline) => Some(pipeline),
            Err(e) => {
                tracing::warn!(error = %e, format = format.0, blend, "present planes: no pipeline to draw one, it is not shown");
                None
            }
        };
        made.push((format.0, blend, pipeline.clone()));
        pipeline
    }

    fn make(&self, device: &ID3D12Device, format: DXGI_FORMAT, blend: bool) -> windows::core::Result<ID3D12PipelineState> {
        use windows::core::s;
        let vs = crate::host::compile(SOURCE, s!("corner"), s!("vs_5_1"))?;
        let ps = crate::host::compile(SOURCE, s!("texel"), s!("ps_5_1"))?;
        let code = |bytes: &[u8]| D3D12_SHADER_BYTECODE { pShaderBytecode: bytes.as_ptr().cast(), BytecodeLength: bytes.len() };
        let mut blending = D3D12_BLEND_DESC::default();
        blending.RenderTarget[0] = D3D12_RENDER_TARGET_BLEND_DESC {
            BlendEnable: blend.into(),
            SrcBlend: D3D12_BLEND_ONE,
            DestBlend: D3D12_BLEND_INV_SRC_ALPHA,
            BlendOp: D3D12_BLEND_OP_ADD,
            SrcBlendAlpha: D3D12_BLEND_ONE,
            DestBlendAlpha: D3D12_BLEND_INV_SRC_ALPHA,
            BlendOpAlpha: D3D12_BLEND_OP_ADD,
            LogicOp: D3D12_LOGIC_OP_NOOP,
            RenderTargetWriteMask: D3D12_COLOR_WRITE_ENABLE_ALL.0 as u8,
            ..Default::default()
        };
        let mut targets = [DXGI_FORMAT_UNKNOWN; 8];
        targets[0] = format;
        unsafe {
            let desc = D3D12_GRAPHICS_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::transmute_copy(&self.root),
                VS: code(&vs[..]),
                PS: code(&ps[..]),
                BlendState: blending,
                SampleMask: u32::MAX,
                RasterizerState: D3D12_RASTERIZER_DESC {
                    FillMode: D3D12_FILL_MODE_SOLID,
                    CullMode: D3D12_CULL_MODE_NONE,
                    DepthClipEnable: true.into(),
                    ..Default::default()
                },
                PrimitiveTopologyType: D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE,
                NumRenderTargets: 1,
                RTVFormats: targets,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                ..Default::default()
            };
            device.CreateGraphicsPipelineState(&desc)
        }
    }
}

           fn aspect_viewport_for(buf: [u32; 2], win: [u32; 2]) -> Option<D3D12_VIEWPORT> {
    if buf[0] == 0 || buf[1] == 0 || win[0] == 0 || win[1] == 0 {
        return None;
    }
    let buf_ar = buf[0] as f32 / buf[1] as f32;
    let win_ar = win[0] as f32 / win[1] as f32;
    if (win_ar - buf_ar).abs() / buf_ar < 0.01 {
        return None;
    }
    let (bw, bh) = (buf[0] as f32, buf[1] as f32);
    let (x, y, w, h) = if win_ar < buf_ar {
        let h = bh * (win_ar / buf_ar);
        (0.0, (bh - h) * 0.5, bw, h)
    } else {
        let w = bw * (buf_ar / win_ar);
        ((bw - w) * 0.5, 0.0, w, bh)
    };
    Some(D3D12_VIEWPORT {
        TopLeftX: x,
        TopLeftY: y,
        Width: w,
        Height: h,
        MinDepth: 0.0,
        MaxDepth: 1.0,
    })
}

pub(crate) fn aspect_viewport(buf: [u32; 2]) -> Option<D3D12_VIEWPORT> {
    static STRETCH: OnceLock<bool> = OnceLock::new();
    if *STRETCH.get_or_init(|| std::env::var("JAXE_STRETCH").is_ok_and(|v| v.trim() == "1")) {
        return None;
    }
    let win = crate::host::shown_client_size()?;
    aspect_viewport_for(buf, win)
}

  fn draw(
    host: &crate::host::Host,
    list: &ID3D12GraphicsCommandList,
    back: &ID3D12Resource,
    size: [u32; 2],
    format: DXGI_FORMAT,
    base: (&ID3D12Resource, DXGI_FORMAT),
    overlay: Option<(&ID3D12Resource, DXGI_FORMAT)>,
    blend: bool,
    fit_window: bool,
    constants: [u32; 8],
) -> bool {
    let Some(pass) = pass(&host.device) else { return false };
    let Some(pipeline) = pass.pipeline(&host.device, format, blend) else { return false };
    let slot = pass.next.fetch_add(2, Ordering::Relaxed) % (VIEWS - 1);
    let view = |format: DXGI_FORMAT| D3D12_SHADER_RESOURCE_VIEW_DESC {
        Format: format,
        ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
        Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
        Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
            Texture2D: D3D12_TEX2D_SRV { MostDetailedMip: 0, MipLevels: 1, ..Default::default() },
        },
    };
    let (second, second_view) = overlay.map_or((base.0, base.1), |(resource, viewed)| (resource, viewed));
    let cpu = D3D12_CPU_DESCRIPTOR_HANDLE { ptr: pass.cpu + (slot * pass.step) as usize };
    let cpu_over = D3D12_CPU_DESCRIPTOR_HANDLE { ptr: cpu.ptr + pass.step as usize };
    let gpu = D3D12_GPU_DESCRIPTOR_HANDLE { ptr: pass.gpu + u64::from(slot * pass.step) };
    let target = host.rtv(0, Some(back), None);
    unsafe {
        host.device.CreateShaderResourceView(base.0, Some(&view(base.1)), cpu);
        crate::shows::wrote(cpu, Some(base.0), "as a pass's view of a plane");
        host.device.CreateShaderResourceView(second, Some(&view(second_view)), cpu_over);
        crate::shows::wrote(cpu_over, Some(second), "as a pass's view of a plane");
        list.SetDescriptorHeaps(&[Some(pass.views.clone())]);
        list.SetGraphicsRootSignature(&pass.root);
        list.SetPipelineState(&pipeline);
        list.SetGraphicsRootDescriptorTable(0, gpu);
        list.SetGraphicsRoot32BitConstants(1, constants.len() as u32, constants.as_ptr().cast(), 0);
        let full = D3D12_VIEWPORT {
            TopLeftX: 0.0,
            TopLeftY: 0.0,
            Width: size[0] as f32,
            Height: size[1] as f32,
            MinDepth: 0.0,
            MaxDepth: 1.0,
        };
        let fitted = fit_window.then(|| aspect_viewport(size)).flatten();
        let vp = fitted.unwrap_or(full);
        if !blend && fitted.is_some() {
            list.ClearRenderTargetView(target, &[0.0, 0.0, 0.0, 1.0], None);
        }
        list.OMSetRenderTargets(1, Some(&target), false, None);
        list.RSSetViewports(&[vp]);
        list.RSSetScissorRects(&[RECT { left: 0, top: 0, right: size[0] as i32, bottom: size[1] as i32 }]);
        list.IASetPrimitiveTopology(windows::Win32::Graphics::Direct3D::D3D_PRIMITIVE_TOPOLOGY(4));
        list.DrawInstanced(3, 1, 0, 0);
    }
    true
}

  pub(crate) fn record(
    host: &crate::host::Host,
    list: &ID3D12GraphicsCommandList,
    back: &ID3D12Resource,
    size: [u32; 2],
    format: DXGI_FORMAT,
    plane: &ID3D12Resource,
    viewed: DXGI_FORMAT,
    blend: bool,
) -> bool {
    let exposure_mul = if blend { 1.0f32 } else { exposure_ev().exp2() };
    let constants = [exposure_mul.to_bits(), crate::hdr::paper_white().to_bits(), 0, 0, 0, 0, 0, 0];
    draw(host, list, back, size, format, (plane, viewed), None, blend, true, constants)
}

fn hdr_constants(
    base: crate::hdr::Space,
    overlay: Option<crate::hdr::Space>,
    out: crate::hdr::Out,
) -> [u32; 8] {
    [
        exposure_ev().exp2().to_bits(),
        crate::hdr::paper_white().to_bits(),
        1,  
        base as u32,
        overlay.map_or(0, |space| space as u32),
        u32::from(overlay.is_some()),
        out as u32,
        0,
    ]
}

    pub(crate) fn record_hdr(
    host: &crate::host::Host,
    list: &ID3D12GraphicsCommandList,
    back: &ID3D12Resource,
    size: [u32; 2],
    format: DXGI_FORMAT,
    base: (&ID3D12Resource, DXGI_FORMAT, crate::hdr::Space),
    overlay: Option<(&ID3D12Resource, DXGI_FORMAT, crate::hdr::Space)>,
    out: crate::hdr::Out,
) -> bool {
    let constants = hdr_constants(base.2, overlay.map(|(_, _, space)| space), out);
    let overlay = overlay.map(|(resource, viewed, _)| (resource, viewed));
    draw(host, list, back, size, format, (base.0, base.1), overlay, false, true, constants)
}

  pub(crate) fn record_hdr_whole(
    host: &crate::host::Host,
    list: &ID3D12GraphicsCommandList,
    back: &ID3D12Resource,
    size: [u32; 2],
    format: DXGI_FORMAT,
    base: (&ID3D12Resource, DXGI_FORMAT, crate::hdr::Space),
    overlay: Option<(&ID3D12Resource, DXGI_FORMAT, crate::hdr::Space)>,
    out: crate::hdr::Out,
) -> bool {
    let constants = hdr_constants(base.2, overlay.map(|(_, _, space)| space), out);
    let overlay = overlay.map(|(resource, viewed, _)| (resource, viewed));
    draw(host, list, back, size, format, (base.0, base.1), overlay, false, false, constants)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aspect_viewport_matches_16_9_and_letterboxes_16_10_and_21_9() {
        assert!(aspect_viewport_for([3840, 2160], [1920, 1080]).is_none());
        assert!(aspect_viewport_for([3840, 2160], [2560, 1440]).is_none());
        let vp = aspect_viewport_for([3840, 2160], [1920, 1200]).unwrap();
        assert_eq!(vp.TopLeftX, 0.0);
        assert!((vp.Height - 1944.0).abs() < 0.5);
        assert!((vp.TopLeftY - 108.0).abs() < 0.5);
        let uw = aspect_viewport_for([3840, 2160], [3440, 1440]).unwrap();
        assert_eq!(uw.TopLeftY, 0.0);
        assert!((uw.Width - 2857.67).abs() < 1.0);
    }
}
