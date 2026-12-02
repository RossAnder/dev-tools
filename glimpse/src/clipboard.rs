//! Clipboard access: the system clipboard directly where glimpse can reach it (Windows),
//! else the terminal's OSC 52 escape sequence, which a multiplexer may not pass on.

/// Puts `text` on the system clipboard without the terminal; `false` where that is
/// unsupported or failed, so the caller falls back to [`osc52`]. Waits at most
/// `OPEN_TRIES` times `OPEN_WAIT` for another program to let go of the clipboard.
pub(crate) fn set_system(text: &str) -> bool {
    imp::set(text)
}

#[cfg(windows)]
mod imp {
    use std::ptr;
    use std::time::Duration;

    use windows_sys::Win32::Foundation::{GlobalFree, HWND};
    use windows_sys::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
    };
    use windows_sys::Win32::System::Memory::{
        GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock,
    };
    use windows_sys::Win32::System::Ole::CF_UNICODETEXT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, HWND_MESSAGE,
    };

    const OPEN_TRIES: u32 = 5;
    const OPEN_WAIT: Duration = Duration::from_millis(10);

    pub(super) fn set(text: &str) -> bool {
        let wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
        // OpenClipboard with no window leaves the clipboard ownerless after
        // EmptyClipboard, and SetClipboardData is documented to fail then; a
        // message-only window owns it for the length of the write.
        let class: Vec<u16> = "STATIC".encode_utf16().chain(Some(0)).collect();
        // SAFETY: `class` is NUL-terminated UTF-16 naming a system class; every other
        // argument is a plain value or null, which CreateWindowExW accepts.
        let owner: HWND = unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                ptr::null(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null(),
            )
        };
        let written = open(owner) && {
            let filled = fill(&wide);
            // SAFETY: the clipboard was opened by `open` on this thread and is closed once.
            unsafe { CloseClipboard() };
            filled
        };
        if !owner.is_null() {
            // SAFETY: `owner` was created above on this thread and is destroyed once.
            unsafe { DestroyWindow(owner) };
        }
        written
    }

    fn open(owner: HWND) -> bool {
        for attempt in 0..OPEN_TRIES {
            if attempt > 0 {
                std::thread::sleep(OPEN_WAIT);
            }
            // SAFETY: `owner` is a window this thread created, or null, which the call accepts.
            if unsafe { OpenClipboard(owner) } != 0 {
                return true;
            }
        }
        false
    }

    /// Replaces the open clipboard's contents with `wide`, NUL-terminated UTF-16.
    fn fill(wide: &[u16]) -> bool {
        // SAFETY: the clipboard is open on this thread. The block is allocated movable, as
        // SetClipboardData requires, with room for all of `wide`, written only while
        // locked, and freed here unless SetClipboardData took ownership of it.
        unsafe {
            if EmptyClipboard() == 0 {
                return false;
            }
            let mem = GlobalAlloc(GMEM_MOVEABLE, std::mem::size_of_val(wide));
            if mem.is_null() {
                return false;
            }
            let dst = GlobalLock(mem).cast::<u16>();
            if dst.is_null() {
                GlobalFree(mem);
                return false;
            }
            ptr::copy_nonoverlapping(wide.as_ptr(), dst, wide.len());
            GlobalUnlock(mem);
            if SetClipboardData(u32::from(CF_UNICODETEXT), mem).is_null() {
                GlobalFree(mem);
                return false;
            }
            true
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub(super) fn set(_text: &str) -> bool {
        false
    }
}

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// The sequence that asks the terminal to place `text` on the system clipboard.
pub(crate) fn osc52(text: &str) -> String {
    format!("\u{1b}]52;c;{}\u{1b}\\", base64(text.as_bytes()))
}

/// RFC 4648 standard-alphabet base64 with `=` padding.
fn base64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |acc, (i, b)| acc | (u32::from(*b) << (16 - 8 * i)));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(char::from(ALPHABET[((n >> (18 - 6 * i)) & 0x3f) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_the_rfc_4648_vectors() {
        for (input, want) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64(input.as_bytes()), want, "input {input:?}");
        }
    }

    #[test]
    fn osc52_wraps_the_payload_in_the_clipboard_sequence() {
        assert_eq!(osc52("foo"), "\u{1b}]52;c;Zm9v\u{1b}\\");
        assert_eq!(osc52(""), "\u{1b}]52;c;\u{1b}\\");
    }
}
