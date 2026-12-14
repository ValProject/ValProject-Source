               use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020, DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709,
    DXGI_FORMAT, DXGI_FORMAT_R10G10B10A2_UNORM,
};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, DXGI_HDR_METADATA_HDR10, DXGI_HDR_METADATA_TYPE_HDR10, DXGI_OUTPUT_DESC1,
    IDXGIFactory1, IDXGIOutput6, IDXGISwapChain3, IDXGISwapChain4,
};
use windows::Win32::Graphics::Gdi::{HMONITOR, MONITOR_DEFAULTTONEAREST, MonitorFromWindow};
use windows::core::Interface;

static HDR_ACTIVE: AtomicBool = AtomicBool::new(false);

  pub const UNKNOWN_SPACE: u32 = u32::MAX;

 #[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u32)]
pub enum Space {
         Gamma22 = 0,
         Linear709 = 1,
         Pq2020 = 2,
              LinearPaper = 3,
}

 #[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u32)]
pub enum Out {
         Pq = 1,
              Sdr = 2,
}

 #[derive(Clone, Copy, PartialEq, Debug)]
pub struct Display {
    pub min_nits: f32,
    pub max_nits: f32,
    pub max_full_frame_nits: f32,
}

impl Display {
    fn from_nits([min_nits, max_nits, max_full_frame_nits]: [f32; 3]) -> Display {
        Display { min_nits, max_nits, max_full_frame_nits }
    }
}

 pub fn hdr_enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("JAXE_HDR").is_ok_and(|v| asked_on(&v)))
}

  fn asked_on(value: &str) -> bool {
    value.trim() == "1"
}

 pub fn hdr_active() -> bool {
    HDR_ACTIVE.load(Ordering::Relaxed)
}

 pub fn paper_white() -> f32 {
    static NITS: OnceLock<f32> = OnceLock::new();
    *NITS.get_or_init(|| {
        std::env::var("JAXE_HDR_PAPER_WHITE")
            .ok()
            .and_then(|s| s.trim().parse::<f32>().ok())
            .filter(|v| v.is_finite())
            .unwrap_or(150.0)
            .clamp(80.0, 500.0)
    })
}

fn output_desc() -> Option<DXGI_OUTPUT_DESC1> {
    let factory: IDXGIFactory1 = unsafe { CreateDXGIFactory1().ok()? };
    let found = outputs(&factory);
    if let Some(desc) = found
        .iter()
        .filter(|desc| desc.ColorSpace == DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020)
        .max_by(|a, b| a.MaxLuminance.total_cmp(&b.MaxLuminance))
        .cloned()
    {
        return Some(desc);
    }
    found.into_iter().next()
}

  pub fn display_info() -> Option<[f32; 3]> {
    static INFO: OnceLock<Option<[f32; 3]>> = OnceLock::new();
    *INFO.get_or_init(|| {
        if !hdr_enabled() {
            return None;
        }
        let Some(d) = output_desc() else {
            tracing::warn!("HDR: could not query DXGI output; falling back to SDR");
            return None;
        };
        tracing::info!(
            color_space = d.ColorSpace.0,
            min_nits = d.MinLuminance,
            max_nits = d.MaxLuminance,
            max_full_nits = d.MaxFullFrameLuminance,
            "HDR display output queried via DXGI"
        );
        if d.ColorSpace != DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020 {
            tracing::warn!(
                color_space = d.ColorSpace.0,
                "HDR: Windows display is not in HDR mode; falling back to SDR"
            );
            return None;
        }
        let override_max = std::env::var("JAXE_HDR_MAX_NITS")
            .ok()
            .and_then(|v| v.trim().parse::<f32>().ok())
            .map(|n| n.clamp(200.0, 10_000.0));
        let min = if d.MinLuminance > 0.0 && d.MinLuminance.is_finite() {
            d.MinLuminance
        } else {
            0.001
        };
        let mut max = if d.MaxLuminance > 100.0 && d.MaxLuminance.is_finite() {
            d.MaxLuminance
        } else {
            1000.0
        };
        let mut max_full = if d.MaxFullFrameLuminance > 100.0 && d.MaxFullFrameLuminance.is_finite() {
            d.MaxFullFrameLuminance
        } else {
            max
        };
        if let Some(m) = override_max {
            max = m;
            max_full = max_full.min(m);
        }
        Some([min, max, max_full])
    })
}

  fn start_display() -> Option<Display> {
    display_info().map(Display::from_nits)
}

 pub fn title_hdr() -> bool {
    start_display().is_some()
}

fn luminances(desc: &DXGI_OUTPUT_DESC1) -> Display {
    let max = if desc.MaxLuminance.is_finite() && desc.MaxLuminance > 0.0 {
        desc.MaxLuminance
    } else {
        1000.0
    };
    let min = if desc.MinLuminance.is_finite() {
        desc.MinLuminance.clamp(0.0, max)
    } else {
        0.0
    };
    let full = if desc.MaxFullFrameLuminance.is_finite() {
        desc.MaxFullFrameLuminance.clamp(0.0, max)
    } else {
        0.0
    };
    Display { min_nits: min, max_nits: max, max_full_frame_nits: full }
}

fn outputs(factory: &IDXGIFactory1) -> Vec<DXGI_OUTPUT_DESC1> {
    let mut found = Vec::new();
    let mut adapter_index = 0;
    while let Ok(adapter) = unsafe { factory.EnumAdapters1(adapter_index) } {
        adapter_index += 1;
        let mut output_index = 0;
        while let Ok(output) = unsafe { adapter.EnumOutputs(output_index) } {
            output_index += 1;
            let Ok(output6) = output.cast::<IDXGIOutput6>() else { continue };
            if let Ok(desc) = unsafe { output6.GetDesc1() } {
                found.push(desc);
            }
        }
    }
    found
}

  fn output_for_monitor(factory: &IDXGIFactory1, monitor: HMONITOR) -> Option<DXGI_OUTPUT_DESC1> {
    let found = outputs(factory);
    let pick = found
        .iter()
        .position(|desc| !monitor.0.is_null() && desc.Monitor == monitor)
        .or_else(|| {
            found.iter().position(|desc| {
                let r = desc.DesktopCoordinates;
                r.left <= 0 && 0 < r.right && r.top <= 0 && 0 < r.bottom
            })
        })
        .or_else(|| (!found.is_empty()).then_some(0))?;
    found.into_iter().nth(pick)
}

 const FOLLOW_EVERY: u32 = 32;

   pub struct Follow {
    factory: Option<IDXGIFactory1>,
    monitor: Option<HMONITOR>,
    presents: u32,
    state: Option<(bool, Display)>,
    said_restart: bool,
}

impl Follow {
    pub fn new() -> Follow {
        Follow { factory: None, monitor: None, presents: 0, state: None, said_restart: false }
    }

         pub fn current(&self) -> Option<(bool, Display)> {
        self.state
    }

              pub fn check(&mut self, hwnd: HWND) -> Option<(bool, Display)> {
        let due = self.presents % FOLLOW_EVERY == 0;
        self.presents = self.presents.wrapping_add(1);
        if !due || hwnd.0.is_null() {
            return None;
        }
        let monitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
        if self.monitor == Some(monitor) {
            return None;
        }
        if self.factory.as_ref().is_none_or(|factory| !unsafe { factory.IsCurrent() }.as_bool()) {
            self.factory = unsafe { CreateDXGIFactory1().ok() };
        }
        let factory = self.factory.as_ref()?;
        let desc = output_for_monitor(factory, monitor)?;
        self.monitor = Some(monitor);
        let hdr10 = desc.ColorSpace == DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020;
        let shown = luminances(&desc);
        if !title_hdr() && hdr10 && !self.said_restart {
            self.said_restart = true;
            tracing::info!("HDR: this display reports HDR10 now, but the title was told SDR at the start; start again for HDR");
        }
        let changed = self.state != Some((hdr10, shown));
        self.state = Some((hdr10, shown));
        if changed {
            tracing::info!(
                hdr10,
                min_nits = shown.min_nits,
                max_nits = shown.max_nits,
                max_full_nits = shown.max_full_frame_nits,
                "HDR: the window's display"
            );
        }
        changed.then_some((hdr10, shown))
    }
}

        pub fn plane_space(colour_space: u32, format: DXGI_FORMAT, told_hdr: bool) -> Space {
    match colour_space {
        12 | 14 => Space::Pq2020,
        1 => Space::Linear709,
        0 | 2 => {
            if told_hdr && matches!(format.0, 9 | 10 | 23..=26) {
                static ONCE: std::sync::Once = std::sync::Once::new();
                ONCE.call_once(|| {
                    tracing::warn!(
                        format = format.0,
                        colour_space,
                        "HDR: the title was told HDR and presents this plane as SDR; read as it says"
                    );
                });
            }
            Space::Gamma22
        }
        _ => match format.0 {
            9 | 10 | 26 => Space::Linear709,
            23..=25 if told_hdr => Space::Pq2020,
            _ => Space::Gamma22,
        },
    }
}

   pub fn scene_second(base: Space, over: Space) -> bool {
    matches!(over, Space::Pq2020 | Space::Linear709)
        && matches!(base, Space::Gamma22 | Space::LinearPaper)
}

 pub fn passthrough(space: Space, format: DXGI_FORMAT) -> bool {
    space == Space::Pq2020 && matches!(format.0, 23..=25)
}

 pub fn is_hdr_plane(space: Space) -> bool {
    matches!(space, Space::Pq2020 | Space::Linear709)
}

 pub fn pq_encode_nits(nits: f32) -> f32 {
    const M1: f32 = 2610.0 / 16384.0;
    const M2: f32 = 2523.0 / 4096.0 * 128.0;
    const C1: f32 = 3424.0 / 4096.0;
    const C2: f32 = 2413.0 / 4096.0 * 32.0;
    const C3: f32 = 2392.0 / 4096.0 * 32.0;
    let y = (nits / 10000.0).clamp(0.0, 1.0);
    let p = y.powf(M1);
    ((C1 + C2 * p) / (1.0 + C3 * p)).powf(M2)
}

   pub(crate) fn set_swap_chain(
    swap_chain: &IDXGISwapChain3,
    hdr10: bool,
    format: DXGI_FORMAT,
    display: Option<Display>,
) -> bool {
    let want_hdr = hdr10 && format == DXGI_FORMAT_R10G10B10A2_UNORM;
    let cs = if want_hdr {
        DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020
    } else {
        DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709
    };
    let ok = unsafe { swap_chain.SetColorSpace1(cs) }.is_ok();
    HDR_ACTIVE.store(want_hdr && ok, Ordering::Relaxed);
    if want_hdr && ok {
        if let Some(display) = display {
            set_metadata(swap_chain, display);
        }
        tracing::info!("swap chain: HDR10 (DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020) active");
    } else {
        if want_hdr {
            tracing::warn!("swap chain: SetColorSpace1(HDR10) failed; presenting SDR");
        } else {
            tracing::info!("swap chain: SDR (DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709) active");
        }
    }
    want_hdr && ok
}

  fn set_metadata(swap_chain: &IDXGISwapChain3, display: Display) {
    let metadata = DXGI_HDR_METADATA_HDR10 {
        RedPrimary: [35400, 14600],
        GreenPrimary: [8500, 39850],
        BluePrimary: [6550, 2300],
        WhitePoint: [15635, 16450],
        MaxMasteringLuminance: display.max_nits.round().clamp(0.0, u32::MAX as f32) as u32,
        MinMasteringLuminance: display.min_nits.round().clamp(0.0, u32::MAX as f32) as u32,
        MaxContentLightLevel: display.max_nits.round().clamp(0.0, u16::MAX as f32) as u16,
        MaxFrameAverageLightLevel: display
            .max_full_frame_nits
            .round()
            .clamp(0.0, u16::MAX as f32) as u16,
    };
    let Ok(chain) = swap_chain.cast::<IDXGISwapChain4>() else {
        tracing::warn!("HDR: this swap chain cannot carry HDR10 metadata");
        return;
    };
    let bytes = unsafe {
        std::slice::from_raw_parts(
            std::ptr::from_ref(&metadata).cast::<u8>(),
            std::mem::size_of::<DXGI_HDR_METADATA_HDR10>(),
        )
    };
    if let Err(e) = unsafe { chain.SetHDRMetaData(DXGI_HDR_METADATA_TYPE_HDR10, Some(bytes)) } {
        tracing::warn!(error = %e, "swap chain: HDR10 metadata refused");
    }
}

 pub(crate) fn apply_swap_chain(swap_chain: &IDXGISwapChain3, format: DXGI_FORMAT) {
    let display = start_display();
    set_swap_chain(swap_chain, display.is_some(), format, display);
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Graphics::Dxgi::Common::{
        DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_FORMAT_R16G16B16A16_FLOAT,
    };

    const R10: DXGI_FORMAT = DXGI_FORMAT_R10G10B10A2_UNORM;
    const R8: DXGI_FORMAT = DXGI_FORMAT_R8G8B8A8_UNORM;
    const R16F: DXGI_FORMAT = DXGI_FORMAT_R16G16B16A16_FLOAT;

    #[test]
    fn hdr_is_asked_for_by_1_with_spaces_around_it() {
        for value in ["1", "1 ", " 1", "\t1\r\n"] {
            assert!(asked_on(value), "{value:?} asks for HDR");
        }
        for value in ["", "0", " 0 ", "10", "on"] {
            assert!(!asked_on(value), "{value:?} does not");
        }
    }

    #[test]
    fn a_stated_colour_space_decides_over_the_format() {
        assert_eq!(plane_space(12, R10, true), Space::Pq2020);
        assert_eq!(plane_space(14, R10, true), Space::Pq2020);
        assert_eq!(plane_space(1, R16F, true), Space::Linear709);
        assert_eq!(plane_space(0, R10, true), Space::Gamma22);
        assert_eq!(plane_space(2, R8, false), Space::Gamma22);
    }

    #[test]
    fn an_unknown_word_falls_back_to_the_format() {
        assert_eq!(plane_space(UNKNOWN_SPACE, R16F, true), Space::Linear709);
        assert_eq!(plane_space(UNKNOWN_SPACE, R10, true), Space::Pq2020);
        assert_eq!(plane_space(UNKNOWN_SPACE, R10, false), Space::Gamma22);
        assert_eq!(plane_space(UNKNOWN_SPACE, R8, true), Space::Gamma22);
    }

    #[test]
    fn only_a_pq_10_bit_plane_is_copied_untouched() {
        assert!(passthrough(Space::Pq2020, R10));
        assert!(!passthrough(Space::Pq2020, R8));
        assert!(!passthrough(Space::Linear709, R10));
        assert!(!passthrough(Space::Gamma22, R10));
    }

    #[test]
    fn pq_encoding_ends_and_paper_white_land_where_the_standard_says() {
        assert!(pq_encode_nits(0.0) < 1e-6);
        assert!((pq_encode_nits(10_000.0) - 1.0).abs() < 1e-6);
        let code = pq_encode_nits(203.0) * 1023.0;
        assert!((592.0..=595.0).contains(&code), "203 nits is code {code}");
    }

    #[test]
    fn the_hdr_scene_second_is_what_gets_swapped() {
        assert!(scene_second(Space::Gamma22, Space::Pq2020));
        assert!(scene_second(Space::LinearPaper, Space::Linear709));
        assert!(!scene_second(Space::Pq2020, Space::Gamma22));
        assert!(!scene_second(Space::Gamma22, Space::Gamma22));
        assert!(!scene_second(Space::Pq2020, Space::Linear709));
    }
}
