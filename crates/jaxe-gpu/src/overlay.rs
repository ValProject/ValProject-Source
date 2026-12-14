              mod font;
pub mod perf;
pub(crate) mod threads;

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

 #[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Heading,
    Text,
    Dim,
         Value,
         Fixed,
         Now,
         Later,
         Rgb([u8; 3]),
}

 #[derive(Debug, Clone, PartialEq, Eq)]
pub enum Band {
    Plain,
         Title,
         Selected,
         Rule,
                   Bars(Vec<(u8, Tone)>),
                   Head,
                                  Meter { parts: Vec<(u16, [u8; 3])>, mark: Option<u16>, thick: u8 },
}

 #[derive(Debug, Clone, PartialEq)]
pub struct Span {
    pub column: u16,
    pub text: String,
    pub tone: Tone,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub band: Band,
    pub spans: Vec<Span>,
}

  #[derive(Debug, Clone, PartialEq)]
pub struct Panel {
    pub columns: u16,
    pub rows: Vec<Row>,
}

   #[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    Middle = 0,
    Corner = 1,
    Top = 2,
    PauseAccess = 3,
}

const PLACES: [Place; 4] = [Place::Middle, Place::Corner, Place::Top, Place::PauseAccess];

  struct Slot {
    shown: AtomicBool,
    panel: Mutex<Option<(u64, Panel)>>,
}

static SLOTS: [Slot; 4] = [const { Slot { shown: AtomicBool::new(false), panel: Mutex::new(None) } }; 4];
 static SHOWN: AtomicBool = AtomicBool::new(false);
  static CHANGING: Mutex<()> = Mutex::new(());
static NUMBER: AtomicU64 = AtomicU64::new(0);

fn put(place: Place, panel: Panel) -> u64 {
    let slot = &SLOTS[place as usize];
    let number = NUMBER.fetch_add(1, Ordering::Relaxed) + 1;
    *slot.panel.lock().unwrap_or_else(|e| e.into_inner()) = Some((number, panel));
    let _changing = CHANGING.lock().unwrap_or_else(|e| e.into_inner());
    slot.shown.store(true, Ordering::Release);
    SHOWN.store(true, Ordering::Release);
    number
}

fn take_away(place: Place) {
    let _changing = CHANGING.lock().unwrap_or_else(|e| e.into_inner());
    SLOTS[place as usize].shown.store(false, Ordering::Release);
    SHOWN.store(SLOTS.iter().any(|s| s.shown.load(Ordering::Acquire)), Ordering::Release);
}

  pub fn show(panel: Panel) {
    put(Place::Middle, panel);
}

 pub fn hide() {
    take_away(Place::Middle);
}

  pub(crate) fn show_in_corner(panel: Panel) {
    put(Place::Corner, panel);
}

 pub(crate) fn hide_corner() {
    take_away(Place::Corner);
}

  pub(crate) fn show_at_top(panel: Panel) {
    put(Place::Top, panel);
}

   pub(crate) fn show_at_top_numbered(panel: Panel) -> u64 {
    put(Place::Top, panel)
}

 pub(crate) fn hide_top() {
    take_away(Place::Top);
}

  pub(crate) fn hide_top_if(number: u64) {
    let slot = &SLOTS[Place::Top as usize];
    let panel = slot.panel.lock().unwrap_or_else(|e| e.into_inner());
    if panel.as_ref().is_some_and(|(n, _)| *n == number) {
        take_away(Place::Top);
    }
}

 pub(crate) fn shown() -> bool {
    SHOWN.load(Ordering::Acquire)
}

  const CELL_W: u32 = 12;
const GLYPH_H: u32 = 18;
 const ROW_H: u32 = 26;
const TITLE_H: u32 = 34;
const RULE_H: u32 = 12;
const MARGIN: u32 = 20;

  #[derive(Debug, Clone, Copy, PartialEq)]
struct Look {
         scale: f32,
         margin: u32,
         row: u32,
         border: bool,
         bare: bool,
}

impl Look {
         fn menu(scale: u32) -> Look {
        Look { scale: scale as f32, margin: MARGIN, row: ROW_H, border: true, bare: false }
    }

         fn corner(scale: f32) -> Look {
        Look { scale, margin: 12, row: 22, border: false, bare: false }
    }

         fn px(&self, v: u32) -> u32 {
        (v as f32 * self.scale).round() as u32
    }
}

#[derive(Clone, Copy)]
struct Palette {
    background: [u8; 3],
    border: [u8; 3],
    title_band: [u8; 3],
    selected_band: [u8; 3],
    rule: [u8; 3],
    heading: [u8; 3],
    text: [u8; 3],
    dim: [u8; 3],
}

const PURPLE: Palette = Palette {
    background: [38, 16, 64],
    border: [214, 51, 160],
    title_band: [70, 32, 110],
    selected_band: [150, 40, 125],
    rule: [104, 56, 150],
    heading: [255, 176, 84],
    text: [246, 238, 250],
    dim: [196, 172, 214],
};

const RED: Palette = Palette {
    background: [14, 14, 16],
    border: [237, 28, 36],
    title_band: [31, 31, 35],
    selected_band: [92, 22, 28],
    rule: [50, 50, 55],
    heading: [237, 28, 36],
    text: [232, 232, 234],
    dim: [140, 140, 148],
};

 fn hex(text: &str) -> Option<[u8; 3]> {
    let t = text.trim().trim_start_matches('#');
    if t.len() != 6 || !t.is_ascii() {
        return None;
    }
    let byte = |at: usize| u8::from_str_radix(&t[at..at + 2], 16).ok();
    Some([byte(0)?, byte(2)?, byte(4)?])
}

 fn mix(a: [u8; 3], b: [u8; 3], part: f32) -> [u8; 3] {
    let m = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * part).round().clamp(0.0, 255.0) as u8;
    [m(a[0], b[0]), m(a[1], b[1]), m(a[2], b[2])]
}

  fn derived(accent: [u8; 3], background: [u8; 3]) -> Palette {
    let text = [236, 236, 240];
    Palette {
        background,
        border: accent,
        title_band: mix(background, accent, 0.16),
        selected_band: mix(background, accent, 0.32),
        rule: mix(background, accent, 0.26),
        heading: accent,
        text,
        dim: mix(text, background, 0.40),
    }
}

   fn palette() -> &'static Palette {
    static PICK: std::sync::OnceLock<Palette> = std::sync::OnceLock::new();
    PICK.get_or_init(|| {
        let skin = std::env::var("JAXE_THEME_ACCENT").ok().and_then(|a| hex(&a));
        let ground = std::env::var("JAXE_THEME_BG").ok().and_then(|b| hex(&b));
        let red = || {
            std::env::var("JAXE_THEME").ok().is_some_and(|t| t.trim().eq_ignore_ascii_case("red"))
        };
        match (skin, ground) {
            (Some([0xFF, 0xA8, 0x46]), Some([0x3A, 0x1A, 0x5C])) => PURPLE,
            (Some([0xED, 0x1C, 0x24]), Some([0x16, 0x16, 0x19])) => RED,
            (Some(accent), Some(background)) => derived(accent, background),
            _ if red() => RED,
            _ => PURPLE,
        }
    })
}

 pub(crate) fn accent() -> [u8; 3] {
    palette().heading
}

const MARK: [u8; 3] = [236, 236, 238];

fn tone(tone: Tone) -> [u8; 3] {
    match tone {
        Tone::Heading => palette().heading,
        Tone::Text => palette().text,
        Tone::Dim => palette().dim,
        Tone::Value => [120, 220, 230],
        Tone::Fixed => [245, 140, 50],
        Tone::Now => [88, 200, 124],
        Tone::Later => [242, 184, 64],
        Tone::Rgb(colour) => colour,
    }
}

fn row_height(band: &Band, look: &Look) -> u32 {
    match band {
        Band::Title => TITLE_H,
        Band::Rule => RULE_H,
        Band::Bars(_) | Band::Head => 2 * look.row,
        Band::Meter { thick, .. } => u32::from(*thick) + 3,
        Band::Plain | Band::Selected => look.row,
    }
}

  fn top(panel: &Panel, look: &Look) -> u32 {
    if panel.rows.first().is_some_and(|r| r.band == Band::Title) { 1 } else { look.margin }
}

 fn size(panel: &Panel, look: &Look) -> (u32, u32) {
    let width = 2 * look.margin + u32::from(panel.columns) * CELL_W;
    let height = top(panel, look) + look.margin + panel.rows.iter().map(|r| row_height(&r.band, look)).sum::<u32>();
    (width, height)
}

  fn scale(panel: &Panel, width: u32, height: u32) -> u32 {
    let (w, h) = size(panel, &Look::menu(1));
    let mut s = (height / 1080).max(1);
    while s > 0 && (w * s > width || h * s > height) {
        s -= 1;
    }
    s
}

 pub(crate) struct Picture {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) pixels: Vec<[u8; 3]>,
}

     fn raster(panel: &Panel, look: Look) -> Picture {
    let (w, h) = size(panel, &look);
    let px = |v: u32| look.px(v);
    let (width, height) = (px(w).max(1), px(h).max(1));
    let one = px(1).max(1);
    let mut pixels = vec![if look.bare { [0; 3] } else { palette().background }; (width * height) as usize];
    let mut fill = |x0: u32, y0: u32, x1: u32, y1: u32, colour: [u8; 3]| {
        let (x0, x1) = (x0.min(width), x1.min(width));
        for y in y0..y1.min(height) {
            let row = (y * width) as usize;
            if x0 < x1 {
                pixels[row + x0 as usize..row + x1 as usize].fill(colour);
            }
        }
    };
    if look.border {
        fill(0, 0, width, one, palette().border);
        fill(0, height - one, width, height, palette().border);
        fill(0, 0, one, height, palette().border);
        fill(width - one, 0, width, height, palette().border);
    }
    let mut y = top(panel, &look);
    let mut texts: Vec<(u32, u32, u32, &str, [u8; 3])> = Vec::new();
    for row in &panel.rows {
        let rh = row_height(&row.band, &look);
        let (y0, y1) = (px(y), px(y + rh));
        match &row.band {
            Band::Title => fill(one, y0, width - one, y1, palette().title_band),
            Band::Selected => fill(px(look.margin / 2), y0, width - px(look.margin / 2), y1, palette().selected_band),
            Band::Rule => {
                let line = px(y + rh / 2);
                fill(px(look.margin), line, width - px(look.margin), line + one, palette().rule);
            }
            Band::Bars(bars) => {
                let (left, right) = (look.margin, w - look.margin);
                let base = y + rh - 1;
                fill(px(left), px(base), px(right), y1, palette().rule);
                let shown = bars.len().min(((right - left) / 3) as usize);
                let mut x = right - shown as u32 * 3;
                for &(tall, tone_of) in &bars[bars.len() - shown..] {
                    let bar = (u32::from(tall) * (rh - 2) / 255).max(u32::from(tall > 0));
                    fill(px(x), px(base - bar), px(x + 2), px(base), tone(tone_of));
                    x += 3;
                }
                y += rh;
                continue;
            }
            Band::Meter { parts, mark, thick } => {
                let (left, right) = (px(look.margin), px(w - look.margin));
                let (top, bottom) = (px(y + 1), px(y + 1 + u32::from(*thick)));
                let bottom = bottom.max(top + 1);
                fill(left, top, right, bottom, palette().rule);
                let along = |at: u64| left + (at * u64::from(right - left) / u64::from(u16::MAX)) as u32;
                let mut at = 0u64;
                for &(len, colour) in parts {
                    let next = (at + u64::from(len)).min(u64::from(u16::MAX));
                    fill(along(at), top, along(next), bottom, colour);
                    at = next;
                }
                if let Some(mark) = mark {
                    let x = along(u64::from(*mark)).min(right - one);
                    fill(x, y0, x + one, y1, MARK);
                }
                y += rh;
                continue;
            }
            Band::Plain | Band::Head => {}
        }
        let head = row.band == Band::Head;
        let first = y + rh.saturating_sub(GLYPH_H * if head { 2 } else { 1 }) / 2;
        for (n, span) in row.spans.iter().enumerate() {
            let (big, at) = match (head, n) {
                (true, 0) => (2, first),
                (true, _) => (1, first + 14),
                (false, _) => (1, first),
            };
            texts.push((u32::from(span.column), at, big, span.text.as_str(), tone(span.tone)));
        }
        y += rh;
    }
    let is_zh_tw = jaxe_core::i18n::language() == "zh-TW";
    for (column, top, big, text, colour) in texts {
        let mut col = column;
        for c in text.chars() {
            let cw = jaxe_core::i18n::char_width(c) as u32 * big;
            if col + cw > u32::from(panel.columns) {
                break;
            }
            if c == ' ' {
                col += cw;
                continue;
            }
            if c.is_ascii() {
                let left = look.margin + col * CELL_W + big;
                let k = look.scale * big as f32;
                let (x0, y0) = (px(left), px(top));
                let x1 = px(left + 2 * font::WIDTH as u32 * big).min(width);
                let y1 = px(top + GLYPH_H * big).min(height);
                let shape = glyph_cover(c, k);
                for y in y0..y1 {
                    for x in x0..x1 {
                        let cover = shape.at((x - x0) as usize, (y - y0) as usize);
                        if cover > 0.0 {
                            let at = (y * width + x) as usize;
                            let under = pixels[at];
                            pixels[at] = std::array::from_fn(|n| {
                                (f32::from(under[n]) + (f32::from(colour[n]) - f32::from(under[n])) * cover).round() as u8
                            });
                        }
                    }
                }
            } else {
                let left = look.margin + col * CELL_W;
                let (x0, y0) = (px(left), px(top));
                let cell_w_px = px(cw * CELL_W).max(1);
                let cell_h_px = px(GLYPH_H * big).max(1);
                if let Some(mask) = font::rasterize_unicode(c, cell_w_px, cell_h_px, is_zh_tw) {
                    let x1 = (x0 + cell_w_px).min(width);
                    let y1 = (y0 + cell_h_px).min(height);
                    for y in y0..y1 {
                        let my = (y - y0) as usize;
                        for x in x0..x1 {
                            let mx = (x - x0) as usize;
                            let alpha = mask[my * cell_w_px as usize + mx];
                            if alpha > 0 {
                                let cover = f32::from(alpha) / 255.0;
                                let at = (y * width + x) as usize;
                                let under = pixels[at];
                                pixels[at] = std::array::from_fn(|n| {
                                    (f32::from(under[n]) + (f32::from(colour[n]) - f32::from(under[n])) * cover).round()
                                        as u8
                                });
                            }
                        }
                    }
                }
            }
            col += cw;
        }
    }
    Picture {
        width,
        height,
        pixels,
    }
}

 struct Cover {
    width: usize,
    cells: Vec<f32>,
}

impl Cover {
    fn at(&self, x: usize, y: usize) -> f32 {
        if x >= self.width { 0.0 } else { self.cells.get(y * self.width + x).copied().unwrap_or(0.0) }
    }
}

  fn glyph_cover(c: char, k: f32) -> std::sync::Arc<Cover> {
    use std::collections::HashMap;
    use std::sync::{Arc, OnceLock};
    static SHAPES: OnceLock<Mutex<HashMap<(char, u32), Arc<Cover>>>> = OnceLock::new();
    let shapes = SHAPES.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(hit) = shapes.lock().unwrap_or_else(|e| e.into_inner()).get(&(c, k.to_bits())) {
        return hit.clone();
    }
    let glyph = font::glyph(c);
    let width = (glyph[0].len() as f32 * k).ceil() as usize + 1;
    let height = (glyph.len() as f32 * k).ceil() as usize + 1;
    let mut cells = vec![0.0f32; width * height];
    for y in 0..height {
        let (v0, v1) = (y as f32 / k, (y + 1) as f32 / k);
        for x in 0..width {
            let (u0, u1) = (x as f32 / k, (x + 1) as f32 / k);
            let mut cover = 0.0f32;
            for gy in (v0 as usize)..glyph.len().min(v1.ceil() as usize) {
                let tall = v1.min(gy as f32 + 1.0) - v0.max(gy as f32);
                for gx in (u0 as usize)..glyph[gy].len().min(u1.ceil() as usize) {
                    if glyph[gy][gx] {
                        cover += tall * (u1.min(gx as f32 + 1.0) - u0.max(gx as f32));
                    }
                }
            }
            cells[y * width + x] = (cover / ((u1 - u0) * (v1 - v0))).clamp(0.0, 1.0);
        }
    }
    let shape = Arc::new(Cover { width, cells });
    shapes.lock().unwrap_or_else(|e| e.into_inner()).insert((c, k.to_bits()), shape.clone());
    shape
}

 #[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Texel {
    Rgba8,
    Bgra8,
    Rgb10a2,
              Rgb10a2Pq,
         Rgba16f,
}

impl Texel {
    pub(crate) fn bytes(self) -> usize {
        if self == Texel::Rgba16f { 8 } else { 4 }
    }
}

 fn half(v: f32) -> u16 {
    if v <= 0.0 {
        return 0;
    }
    let bits = v.to_bits();
    let exp = ((bits >> 23) & 0xFF) as i32 - 127 + 15;
    if exp <= 0 {
        return 0;
    }
    ((exp as u16) << 10) | ((bits >> 13) & 0x3FF) as u16
}

        pub(crate) unsafe fn encode(picture: &Picture, texel: Texel, to: *mut u8, pitch: usize) {
    let linear = |v: u8| {
        let c = f32::from(v) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let linear: [f32; 256] = std::array::from_fn(|v| linear(v as u8));
    let linear = |v: u8| linear[v as usize];
    let white = crate::hdr::paper_white();
    let mut pq_codes: std::collections::HashMap<[u8; 3], u32> = std::collections::HashMap::new();
    for y in 0..picture.height as usize {
        let row = &picture.pixels[y * picture.width as usize..(y + 1) * picture.width as usize];
        let out = unsafe { to.add(y * pitch) };
        for (x, &[r, g, b]) in row.iter().enumerate() {
            unsafe {
                match texel {
                    Texel::Rgba8 => out
                        .add(4 * x)
                        .cast::<[u8; 4]>()
                        .write_unaligned([r, g, b, 255]),
                    Texel::Bgra8 => out
                        .add(4 * x)
                        .cast::<[u8; 4]>()
                        .write_unaligned([b, g, r, 255]),
                    Texel::Rgb10a2 => {
                        let ten = |v: u8| u32::from(v) * 1023 / 255;
                        let v = ten(r) | ten(g) << 10 | ten(b) << 20 | 3 << 30;
                        out.add(4 * x).cast::<u32>().write_unaligned(v);
                    }
                    Texel::Rgb10a2Pq => {
                        let v = *pq_codes.entry([r, g, b]).or_insert_with(|| {
                            let (lr, lg, lb) = (linear(r), linear(g), linear(b));
                            let code = |nits: f32| {
                                (crate::hdr::pq_encode_nits(nits) * 1023.0).round().clamp(0.0, 1023.0) as u32
                            };
                            let r = (0.6274039 * lr + 0.3292830 * lg + 0.0433131 * lb) * white;
                            let g = (0.0690973 * lr + 0.9195404 * lg + 0.0113623 * lb) * white;
                            let b = (0.0163914 * lr + 0.0880133 * lg + 0.8955953 * lb) * white;
                            code(r) | code(g) << 10 | code(b) << 20 | 3 << 30
                        });
                        out.add(4 * x).cast::<u32>().write_unaligned(v);
                    }
                    Texel::Rgba16f => {
                        let v = [half(linear(r)), half(linear(g)), half(linear(b)), half(1.0)];
                        out.add(8 * x).cast::<[u16; 4]>().write_unaligned(v);
                    }
                }
            }
        }
    }
}

    fn picture(place: Place, drawn: u64, look_of: impl FnOnce(&Panel) -> Option<Look>) -> Option<(u64, Picture, Look)> {
    let (number, panel) = {
        let panel = SLOTS[place as usize].panel.lock().unwrap_or_else(|e| e.into_inner());
        let (number, panel) = panel.as_ref()?;
        if *number == drawn {
            return None;
        }
        (*number, panel.clone())
    };
    let look = look_of(&panel)?;
    Some((number, raster(&panel, look), look))
}

pub(crate) use copy::record;

 mod copy {
    use std::sync::Mutex;

    use windows::Win32::Graphics::Direct3D12::*;
    use windows::Win32::Graphics::Dxgi::Common::*;

    use super::{Look, PLACES, Panel, Place, SLOTS, Texel, encode, picture, scale, size};

                        struct Drawn {
        output: (u32, u32, i32),
        buffer: Option<(ID3D12Resource, D3D12_PLACED_SUBRESOURCE_FOOTPRINT)>,
        number: u64,
                          inset: u32,
                          runs: Vec<(u32, u32, u32)>,
        look: Option<Look>,
    }

         const CORNER_INSET: u32 = 16;

                                  fn corner_scale(back_height: u32) -> f32 {
        const AT_96_DPI: f32 = 0.75;
        let (dpi, client_height) = crate::host::shown_dpi().unwrap_or((96, back_height));
        let stretch = if client_height > 0 { back_height as f32 / client_height as f32 } else { 1.0 };
        ((dpi as f32 / 96.0 * AT_96_DPI * stretch * 8.0).round() / 8.0).clamp(0.5, 4.0)
    }

    static DRAWN: [Mutex<Option<Drawn>>; 4] = [const { Mutex::new(None) }; 4];

    fn texel(format: DXGI_FORMAT) -> Option<Texel> {
        Some(match format {
            DXGI_FORMAT_R8G8B8A8_UNORM => Texel::Rgba8,
            DXGI_FORMAT_B8G8R8A8_UNORM => Texel::Bgra8,
            DXGI_FORMAT_R10G10B10A2_UNORM => Texel::Rgb10a2,
            DXGI_FORMAT_R16G16B16A16_FLOAT => Texel::Rgba16f,
            _ => return None,
        })
    }

                             pub(crate) fn record(
        host: &crate::host::Host,
        list: &ID3D12GraphicsCommandList,
        back: &ID3D12Resource,
        format: DXGI_FORMAT,
        width: u32,
        height: u32,
    ) -> Option<Vec<ID3D12Resource>> {
        let texel = texel(format)?;
        let texel = if crate::hdr::hdr_active() && texel == Texel::Rgb10a2 { Texel::Rgb10a2Pq } else { texel };
        let buffers: Vec<ID3D12Resource> = PLACES
            .iter()
            .filter(|&&place| SLOTS[place as usize].shown.load(std::sync::atomic::Ordering::Acquire))
            .filter_map(|&place| record_one(host, list, back, format, texel, width, height, place))
            .collect();
        (!buffers.is_empty()).then_some(buffers)
    }

         #[allow(clippy::too_many_arguments)]
    fn record_one(
        host: &crate::host::Host,
        list: &ID3D12GraphicsCommandList,
        back: &ID3D12Resource,
        format: DXGI_FORMAT,
        texel: Texel,
        width: u32,
        height: u32,
        place: Place,
    ) -> Option<ID3D12Resource> {
        let mut drawn = DRAWN[place as usize].lock().unwrap_or_else(|e| e.into_inner());
        let output = (width, height, format.0);
        if drawn.as_ref().is_some_and(|d| d.output != output) {
            *drawn = None;
        }
        let d = drawn.get_or_insert_with(|| Drawn { output, buffer: None, number: 0, inset: 0, runs: Vec::new(), look: None });
        let look_of = |panel: &Panel| match place {
            Place::Middle => {
                let s = scale(panel, width, height);
                (s > 0).then(|| Look::menu(s))
            }
            Place::Corner | Place::Top | Place::PauseAccess => {
                let look = Look { bare: place == Place::Corner && super::perf::fps_only(), ..Look::corner(corner_scale(height)) };
                let (w, h) = size(panel, &look);
                (look.px(w + 2 * CORNER_INSET) <= width && look.px(h + 2 * CORNER_INSET) <= height).then_some(look)
            }
        };
        if let Some((number, picture, look)) = picture(place, d.number, look_of) {
            let pitch = (picture.width as u64 * texel.bytes() as u64)
                .next_multiple_of(u64::from(D3D12_TEXTURE_DATA_PITCH_ALIGNMENT));
            let (resource, data) = host.upload_buffer(crate::hostmem::Pool::Upload, pitch * u64::from(picture.height))?;
            let footprint = D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                Offset: 0,
                Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
                    Format: format,
                    Width: picture.width,
                    Height: picture.height,
                    Depth: 1,
                    RowPitch: pitch as u32,
                },
            };
            unsafe { encode(&picture, texel, data, pitch as usize) };
            d.buffer = Some((resource, footprint));
            d.number = number;
            d.look = Some(look);
            d.inset = if place == Place::Middle { 0 } else { look.px(CORNER_INSET) };
            d.runs.clear();
            if look.bare {
                for y in 0..picture.height {
                    let row = &picture.pixels[(y * picture.width) as usize..((y + 1) * picture.width) as usize];
                    let mut x = 0;
                    while x < picture.width {
                        if row[x as usize] == [0; 3] {
                            x += 1;
                            continue;
                        }
                        let start = x;
                        while x < picture.width && row[x as usize] != [0; 3] {
                            x += 1;
                        }
                        d.runs.push((y, start, x));
                    }
                }
            }
        }
        let (buffer, footprint) = d.buffer.as_ref()?;
        let f = footprint.Footprint;
        let inset = d.inset;
        if f.Width + inset > width || f.Height + inset > height {
            return None;
        }
        let (x, y) = match place {
            Place::Middle => ((width - f.Width) / 2, (height - f.Height) / 2),
            Place::Corner => (inset, inset),
            Place::Top => ((width - f.Width) / 2, inset),
            Place::PauseAccess => (width - f.Width - inset, height - f.Height - inset),
        };
        if let Some(look) = d.look { super::publish_pointer_layout(place, d.number, [width, height], [x, y, f.Width, f.Height], look); }
        let from = D3D12_TEXTURE_COPY_LOCATION {
            pResource: unsafe { std::mem::transmute_copy(buffer) },
            Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: *footprint },
        };
        let to = D3D12_TEXTURE_COPY_LOCATION {
            pResource: unsafe { std::mem::transmute_copy(back) },
            Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
        };
        if d.runs.is_empty() {
            unsafe { list.CopyTextureRegion(&to, x, y, 0, &from, None) };
        }
        for &(row, x0, x1) in &d.runs {
            let src = D3D12_BOX { left: x0, top: row, front: 0, right: x1, bottom: row + 1, back: 1 };
            unsafe { list.CopyTextureRegion(&to, x + x0, y + row, 0, &from, Some(&src)) };
        }
        Some(buffer.clone())
    }
}


  #[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointerHit { pub row: usize, pub column: f32 }
#[derive(Clone)]
struct PointerLayout {
    number: u64, output: [u32; 2], rect: [u32; 4],
    rows: Vec<(u32, u32)>, margin: u32, cell: f32,
}
static POINTER_LAYOUTS: [Mutex<Option<PointerLayout>>; 4] = [const { Mutex::new(None) }; 4];

pub fn show_pause_access(panel: Panel) { put(Place::PauseAccess, panel); }
pub fn hide_pause_access() { take_away(Place::PauseAccess); }

fn publish_pointer_layout(place: Place, number: u64, output: [u32; 2], rect: [u32; 4], look: Look) {
    let mut layout = POINTER_LAYOUTS[place as usize].lock().unwrap_or_else(|e| e.into_inner());
    if layout.as_ref().is_some_and(|p| p.number == number && p.output == output && p.rect == rect) { return; }
    let panel = SLOTS[place as usize].panel.lock().unwrap_or_else(|e| e.into_inner());
    let Some((current, panel)) = panel.as_ref().filter(|(current, _)| *current == number) else { *layout = None; return; };
    let mut y = top(panel, &look);
    let rows = panel.rows.iter().map(|row| {
        let next = y + row_height(&row.band, &look);
        let result = (look.px(y), look.px(next)); y = next; result
    }).collect();
    *layout = Some(PointerLayout { number: *current, output, rect, rows, margin: look.px(look.margin), cell: look.scale * CELL_W as f32 });
    if matches!(place,Place::Middle|Place::PauseAccess){tracing::debug!(?place,?output,?rect,"pc_controls: rendered pointer layout");}
}

fn hit_at(layout: &PointerLayout, nx: f32, ny: f32) -> Option<PointerHit> {
    if !nx.is_finite() || !ny.is_finite() || !(0.0..=1.0).contains(&nx) || !(0.0..=1.0).contains(&ny) { return None; }
    let [x, y, width, height] = layout.rect;
    let px = nx * layout.output[0] as f32; let py = ny * layout.output[1] as f32;
    if px < x as f32 || px >= (x + width) as f32 || py < y as f32 || py >= (y + height) as f32 { return None; }
    let local_y = py - y as f32;
    let row = layout.rows.iter().position(|&(top, bottom)| local_y >= top as f32 && local_y < bottom as f32)?;
    Some(PointerHit { row, column: ((px - x as f32 - layout.margin as f32) / layout.cell).max(0.0) })
}

 pub fn pointer_hit(pause_access: bool, nx: f32, ny: f32) -> Option<PointerHit> {
    let place = if pause_access { Place::PauseAccess } else { Place::Middle };
    if !SLOTS[place as usize].shown.load(Ordering::Acquire) { return None; }
    let layout = POINTER_LAYOUTS[place as usize].lock().unwrap_or_else(|e| e.into_inner());
    let layout = layout.as_ref()?;
    let panel = SLOTS[place as usize].panel.lock().unwrap_or_else(|e| e.into_inner());
    if panel.as_ref()?.0 != layout.number { return None; }
    hit_at(layout, nx, ny)
}

#[cfg(test)]
mod pointer_tests {
    use super::*;
    #[test]
    fn pointer_grid_uses_rendered_offset_scale_rows_and_exclusive_edges() {
        let layout = PointerLayout { number: 1, output: [1920,1080], rect: [480,240,960,600], rows: vec![(1,35),(35,61)], margin:20, cell:12.0 };
        let hit = hit_at(&layout, 560.0/1920.0, 280.0/1080.0).unwrap();
        assert_eq!(hit.row,1); assert!((hit.column-5.0).abs()<0.001);
        assert!(hit_at(&layout,1440.0/1920.0,280.0/1080.0).is_none());
        assert!(hit_at(&layout,0.1,0.1).is_none());
        assert!(hit_at(&layout,f32::NAN,0.1).is_none());
    }
}
