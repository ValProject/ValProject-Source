  use std::sync::{OnceLock, atomic::{AtomicUsize, Ordering}};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::w;

const ICO: &[u8] = include_bytes!("../assets/gta-vi.ico");
pub(crate) const TITLE: windows::core::PCWSTR = w!("GtaVI | ValProject");

fn icon_image(size: i32) -> Option<&'static [u8]> {
    if ICO.get(..4)? != [0, 0, 1, 0] { return None; }
    let count = u16::from_le_bytes(ICO.get(4..6)?.try_into().ok()?) as usize;
    let entry = (0..count).filter_map(|index| ICO.get(6 + index * 16..22 + index * 16))
        .min_by_key(|entry| ((if entry[0] == 0 { 256 } else { i32::from(entry[0]) }) - size).abs())?;
    let length = u32::from_le_bytes(entry[8..12].try_into().ok()?) as usize;
    let offset = u32::from_le_bytes(entry[12..16].try_into().ok()?) as usize;
    ICO.get(offset..offset.checked_add(length)?)
}

 pub(crate) fn icons() -> (HICON, HICON) {
    static ICONS: OnceLock<(usize, usize)> = OnceLock::new();
    let &(large, small) = ICONS.get_or_init(|| {
        let load = |size| icon_image(size).and_then(|bytes| {
            unsafe { CreateIconFromResourceEx(bytes, true, 0x30000, size, size, LR_DEFAULTCOLOR).ok() }
        }).map_or(0, |icon| icon.0 as usize);
        (load(32), load(16))
    });
    (HICON(large as *mut _), HICON(small as *mut _))
}

fn apply(hwnd: HWND) {
    unsafe {
        if !IsWindow(Some(hwnd)).as_bool() { return; }
        let mut text = [0u16; 128];
        let length = InternalGetWindowText(hwnd, &mut text).max(0) as usize;
        if text[..length] != "GtaVI | ValProject".encode_utf16().collect::<Vec<_>>() {
            let _ = SetWindowTextW(hwnd, TITLE);
        }
        let (large, small) = icons();
        for (kind, icon) in [(ICON_BIG, large), (ICON_SMALL, small)] {
            if !icon.0.is_null() {
                SendMessageTimeoutW(hwnd, WM_SETICON, WPARAM(kind as usize), LPARAM(icon.0 as isize), SMTO_ABORTIFHUNG, 50, None);
            }
        }
    }
}

pub(crate) fn created(hwnd: HWND) { apply(hwnd); }

pub(crate) fn refresh(hwnd: HWND) {
    static PENDING: AtomicUsize = AtomicUsize::new(0);
    static WORKER: std::sync::Once = std::sync::Once::new();
    PENDING.store(hwnd.0 as usize, Ordering::Release);
    WORKER.call_once(|| {
        let _ = std::thread::Builder::new().name("ValProject-window".into()).spawn(|| loop {
            let hwnd = PENDING.swap(0, Ordering::AcqRel);
            if hwnd != 0 { apply(HWND(hwnd as *mut _)); }
            std::thread::sleep(std::time::Duration::from_millis(100));
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    unsafe extern "system" fn procedure(hwnd: HWND, message: u32, wp: WPARAM, lp: LPARAM) -> windows::Win32::Foundation::LRESULT {
        unsafe { DefWindowProcW(hwnd, message, wp, lp) }
    }
    #[test]
    fn game_window_has_exact_caption_and_both_embedded_icons() {
        unsafe {
            let instance = windows::Win32::System::LibraryLoader::GetModuleHandleW(None).unwrap();
            let class = WNDCLASSEXW { cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(procedure), hInstance: instance.into(),
                lpszClassName: w!("ValProjectIdentityTest"), ..Default::default() };
            RegisterClassExW(&class);
            let hwnd = CreateWindowExW(WINDOW_EX_STYLE(0), class.lpszClassName, w!("Original game caption"),
                WS_OVERLAPPEDWINDOW, 0, 0, 100, 100, None, None, Some(instance.into()), None).unwrap();
            created(hwnd);
            let mut title = [0u16; 128];
            let length = GetWindowTextW(hwnd, &mut title);
            assert_eq!(String::from_utf16_lossy(&title[..length as usize]), "GtaVI | ValProject");
            for kind in [ICON_BIG, ICON_SMALL] {
                assert_ne!(SendMessageW(hwnd, WM_GETICON, Some(WPARAM(kind as usize)), Some(LPARAM(0))).0, 0);
            }
            SetWindowTextW(hwnd, w!("Americas")).unwrap();
            created(hwnd);
            let length = GetWindowTextW(hwnd, &mut title);
            assert_eq!(String::from_utf16_lossy(&title[..length as usize]), "GtaVI | ValProject");
            DestroyWindow(hwnd).unwrap();
        }
    }
}
