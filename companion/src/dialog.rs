// Error dialog
pub fn show_error(headline: &str, detail: &str, is_right_to_left: bool) {
    platform::show_error(headline, detail, is_right_to_left);
}

// Windows
#[cfg(windows)]
mod platform {
    use std::ptr;

    use windows_sys::Win32::UI::WindowsAndMessaging::{
        MB_ICONERROR, MB_OK, MB_RIGHT, MB_RTLREADING, MB_SETFOREGROUND, MessageBoxW,
    };

    const TITLE: &str = "StreamXtras";

    pub fn show_error(headline: &str, detail: &str, is_right_to_left: bool) {
        let title = wide(TITLE);
        let text = wide(&format!("{headline}\n\n{detail}"));
        let mut style = MB_OK | MB_ICONERROR | MB_SETFOREGROUND;
        if is_right_to_left {
            style |= MB_RTLREADING | MB_RIGHT;
        }
        unsafe {
            MessageBoxW(ptr::null_mut(), text.as_ptr(), title.as_ptr(), style);
        }
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16()
            .map(|unit| if unit == 0 { u16::from(b' ') } else { unit })
            .chain([0])
            .collect()
    }
}

// macOS
#[cfg(target_os = "macos")]
mod platform {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSAlert, NSAlertStyle};
    use objc2_foundation::NSString;

    // AppKit windows can only be shown from the main thread, which is where start errors are
    // reported.
    pub fn show_error(headline: &str, detail: &str, _is_right_to_left: bool) {
        let Some(main_thread) = MainThreadMarker::new() else {
            return;
        };
        let alert = NSAlert::new(main_thread);
        alert.setAlertStyle(NSAlertStyle::Critical);
        alert.setMessageText(&NSString::from_str(headline));
        alert.setInformativeText(&NSString::from_str(detail));
        alert.runModal();
    }
}

// Linux and other Unix systems
#[cfg(all(unix, not(target_os = "macos")))]
mod platform {
    use std::env;
    use std::process::Command;

    const TITLE: &str = "StreamXtras";

    // There is no dialog API every desktop offers, so the common dialog tools are tried in turn,
    // ending with a notification.
    pub fn show_error(headline: &str, detail: &str, _is_right_to_left: bool) {
        if env::var_os("DISPLAY").is_none() && env::var_os("WAYLAND_DISPLAY").is_none() {
            return;
        }
        let text = format!("{headline}\n\n{detail}");
        let attempts: [(&str, Vec<&str>); 3] = [
            (
                "zenity",
                vec!["--error", "--no-markup", "--title", TITLE, "--text", &text],
            ),
            ("kdialog", vec!["--title", TITLE, "--error", &text]),
            (
                "notify-send",
                vec![
                    "--urgency=critical",
                    "--app-name",
                    TITLE,
                    "--",
                    headline,
                    detail,
                ],
            ),
        ];
        for (program, arguments) in attempts {
            if Command::new(program).args(arguments).status().is_ok() {
                return;
            }
        }
    }
}
