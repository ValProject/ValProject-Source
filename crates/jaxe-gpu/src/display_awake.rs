      use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Foundation::HWND;
use windows::Win32::System::Power::{
    ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED, SetThreadExecutionState,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, IsIconic, IsWindowVisible, SIZE_MINIMIZED, WA_INACTIVE, WM_ACTIVATE,
    WM_DESTROY, WM_NCDESTROY, WM_SHOWWINDOW, WM_SIZE,
};

  pub(crate) const WM_APP_DISPLAY_AWAKE: u32 = 0x8000 + 0x4E;

 static DISPLAY_REQUIRED: AtomicBool = AtomicBool::new(false);

  pub(crate) fn want_display_required(shown: bool, foreground: bool, minimized: bool, visible: bool) -> bool {
    shown && foreground && !minimized && visible
}

fn display_state(
    message: u32,
    wparam: usize,
    shown: bool,
    foreground: bool,
    minimized: bool,
    visible: bool,
) -> Option<bool> {
    if !shown {
        return None;
    }
    match message {
        WM_APP_DISPLAY_AWAKE => Some(want_display_required(true, foreground, minimized, visible)),
        WM_ACTIVATE => {
            let active = (wparam & 0xFFFF) != WA_INACTIVE as usize;
            Some(want_display_required(true, active, minimized, visible))
        }
        WM_SIZE => {
            if wparam as u32 == SIZE_MINIMIZED {
                Some(false)
            } else {
                Some(want_display_required(true, foreground, false, visible))
            }
        }
        WM_SHOWWINDOW => {
            let becoming_visible = wparam != 0;
            Some(want_display_required(true, foreground, minimized, becoming_visible))
        }
        WM_DESTROY | WM_NCDESTROY => Some(false),
        _ => None,
    }
}

fn apply(want: bool) {
    if DISPLAY_REQUIRED.load(Ordering::Relaxed) == want {
        return;
    }
    let flags = if want {
        ES_CONTINUOUS | ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED
    } else {
        ES_CONTINUOUS
    };
    let previous = unsafe { SetThreadExecutionState(flags) };
    if previous.0 == 0 {
        tracing::warn!("display power request could not be updated");
        return;
    }
    DISPLAY_REQUIRED.store(want, Ordering::Relaxed);
}

fn window_facts(hwnd: HWND) -> (bool, bool, bool) {
    unsafe {
        (
            GetForegroundWindow() == hwnd,
            IsIconic(hwnd).as_bool(),
            IsWindowVisible(hwnd).as_bool(),
        )
    }
}

  pub(crate) fn clear_for_thread() {
    apply(false);
}

  pub(crate) fn on_window_message(
    hwnd: *mut std::ffi::c_void,
    message: u32,
    wparam: usize,
    shown_in: usize,
) -> bool {
    if shown_in == 0 || hwnd as usize != shown_in {
        return false;
    }
    if !matches!(
        message,
        WM_APP_DISPLAY_AWAKE | WM_ACTIVATE | WM_SIZE | WM_SHOWWINDOW | WM_DESTROY | WM_NCDESTROY
    ) {
        return false;
    }
    let hwnd = HWND(hwnd);
    let (foreground, minimized, visible) = window_facts(hwnd);
    if let Some(want) = display_state(message, wparam, true, foreground, minimized, visible) {
        apply(want);
    }
    message == WM_APP_DISPLAY_AWAKE
}

#[cfg(test)]
mod tests {
    use super::{WM_APP_DISPLAY_AWAKE, display_state, want_display_required};
    use windows::Win32::UI::WindowsAndMessaging::{
        SIZE_MINIMIZED, WA_ACTIVE, WA_CLICKACTIVE, WA_INACTIVE, WM_ACTIVATE, WM_DESTROY,
        WM_NCDESTROY, WM_SHOWWINDOW, WM_SIZE,
    };

    #[test]
    fn display_request_needs_shown_foreground_visible_and_not_minimized() {
        assert!(want_display_required(true, true, false, true));
        assert!(!want_display_required(true, true, true, true));
        assert!(!want_display_required(true, false, false, true));
        assert!(!want_display_required(false, true, false, true));
        assert!(!want_display_required(true, true, false, false));
    }

    #[test]
    fn message_transitions_drive_display_request() {
        let cases: &[(u32, usize, bool, bool, bool, bool, Option<bool>)] = &[
            (WM_ACTIVATE, WA_ACTIVE as usize, true, false, false, true, Some(true)),
            (WM_ACTIVATE, WA_CLICKACTIVE as usize, true, false, false, true, Some(true)),
            (WM_ACTIVATE, WA_INACTIVE as usize, true, true, false, true, Some(false)),
            (WM_ACTIVATE, WA_ACTIVE as usize, true, false, true, true, Some(false)),
            (WM_ACTIVATE, WA_ACTIVE as usize, false, true, false, true, None),
            (WM_SIZE, SIZE_MINIMIZED as usize, true, true, false, true, Some(false)),
            (WM_SIZE, 0, true, true, false, true, Some(true)),
            (WM_SIZE, 0, true, false, false, true, Some(false)),
            (WM_SHOWWINDOW, 0, true, true, false, true, Some(false)),
            (WM_SHOWWINDOW, 1, true, true, false, false, Some(true)),
            (WM_SHOWWINDOW, 1, true, false, false, false, Some(false)),
            (WM_APP_DISPLAY_AWAKE, 0, true, true, false, true, Some(true)),
            (WM_APP_DISPLAY_AWAKE, 0, true, true, false, false, Some(false)),
            (WM_DESTROY, 0, true, true, false, true, Some(false)),
            (WM_NCDESTROY, 0, true, true, false, true, Some(false)),
            (0x000F, 0, true, true, false, true, None),
        ];
        for (i, &(message, wparam, shown, foreground, minimized, visible, expected)) in
            cases.iter().enumerate()
        {
            assert_eq!(
                display_state(message, wparam, shown, foreground, minimized, visible),
                expected,
                "case {i}: message={message:#x} wparam={wparam}"
            );
        }
    }
}
