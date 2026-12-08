//! Muxo's windows: mpv in a child window (D109) and keeping the window on top (D135).

use super::*;

/// Whether this system can show mpv in a child window of Muxo's (D109): Windows. Under Linux mpv
/// stays a window of its own (Wayland has no such windows; X11 could, not done).
pub const CHILD_WINDOWS: bool = cfg!(windows);

/// Where a child window sits inside its parent, in physical pixels from the top left of the
/// parent's inside; `None` hides it.
pub type ChildPlace = Option<(i32, i32, i32, i32)>;

/// mpv in the editor (D109), Windows: a native child window inside the window
/// `parent` (its HWND as a number), for mpv to draw into (`--wid`). It moves, hides and stays
/// behind other apps with its parent, as Windows does for child windows. Black and hidden until
/// placed; Windows destroys it with its parent. Call it on the thread of the parent's window
/// (Tauri's main thread): a window belongs to the thread that made it.
#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "Win32 has no safe way to make a child window; the call gets only constants, a \
              static string and the parent's handle (D109)"
)]
pub fn child_window(parent: isize) -> Result<isize, AppError> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{CreateWindowExW, WS_CHILD, WS_CLIPSIBLINGS};
    // The system's "STATIC" class: no window procedure of Muxo's own. SS_BLACKRECT (0x4, in the
    // Controls part of the API) paints it black until mpv draws.
    const SS_BLACKRECT: u32 = 0x4;
    let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
    // SAFETY: `class` is a NUL-terminated UTF-16 string that lives through the call; the title is
    // null (none); `parent` is a window handle from Tauri, and an invalid one makes the call fail
    // (null), it reads no memory through it; menu, instance and extra data are null, allowed for
    // a system class.
    let child = unsafe {
        CreateWindowExW(
            0,
            class.as_ptr(),
            std::ptr::null(),
            WS_CHILD | WS_CLIPSIBLINGS | SS_BLACKRECT,
            0,
            0,
            1,
            1,
            parent as _,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null(),
        )
    };
    if child.is_null() {
        return Err(AppError::Internal(format!(
            "The window for mpv could not be made: {}.",
            std::io::Error::last_os_error()
        )));
    }
    Ok(child as isize)
}

/// Not under Linux (D109): mpv stays a window of its own there.
#[cfg(not(windows))]
pub fn child_window(_parent: isize) -> Result<isize, AppError> {
    Err(AppError::InvalidState(
        "mpv in the editor works under Windows only.".to_owned(),
    ))
}

/// Puts the child window `child` (from [`child_window`]) at `place` above its siblings (the page's
/// WebView2), or hides it. Call it on the thread of the window, as [`child_window`].
#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "Win32 has no safe way to move a window; the call gets only numbers and handles \
              (D109)"
)]
pub fn place_child_window(child: isize, place: ChildPlace) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        HWND_TOP, SWP_HIDEWINDOW, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
        SWP_SHOWWINDOW, SetWindowPos,
    };
    let (x, y, width, height, flags) = match place {
        Some((x, y, width, height)) => (
            x,
            y,
            width.max(1),
            height.max(1),
            SWP_SHOWWINDOW | SWP_NOACTIVATE,
        ),
        None => (
            0,
            0,
            0,
            0,
            SWP_HIDEWINDOW | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        ),
    };
    // SAFETY: only numbers and window handles; a handle that is no window (any more) makes the
    // call fail, it reads no memory through it.
    let done = unsafe { SetWindowPos(child as _, HWND_TOP, x, y, width, height, flags) };
    if done == 0 {
        log::warn!(
            "The window for mpv could not be placed: {}.",
            std::io::Error::last_os_error()
        );
    }
}

#[cfg(not(windows))]
pub fn place_child_window(_child: isize, _place: ChildPlace) {}

/// Lets mpv in the child window `child` (from [`child_window`]) take the mouse (D109 addendum).
/// mpv makes the window it draws into a disabled one (`--wid`), so Windows hands the mouse past it
/// to the window behind, and mpv's own controls (OSC) never show. Enables those windows inside
/// `child` that are disabled; returns whether there was one. Any thread: mpv's windows belong to
/// mpv, the call only tells them.
#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "Win32 has no safe way to walk or enable windows; the calls get only window handles \
              (D109 addendum)"
)]
pub fn enable_child_input(child: isize) -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, IsWindowEnabled};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GW_CHILD, GW_HWNDNEXT, GetWindow};
    // mpv makes one window; the bound only keeps a list that changes meanwhile from going on.
    const AT_MOST: usize = 16;
    let mut enabled = false;
    // SAFETY: only window handles; a handle that is no window (any more) makes a call fail or
    // give null, none of them reads memory through it.
    let mut window = unsafe { GetWindow(child as _, GW_CHILD) };
    for _ in 0..AT_MOST {
        if window.is_null() {
            break;
        }
        // SAFETY: as above.
        unsafe {
            if IsWindowEnabled(window) == 0 {
                EnableWindow(window, 1);
                enabled = true;
            }
            window = GetWindow(window, GW_HWNDNEXT);
        }
    }
    enabled
}

#[cfg(not(windows))]
pub fn enable_child_input(_child: isize) -> bool {
    false
}

/// Why Muxo cannot keep its window above all others here (D135), or `None` when it can. Windows
/// and X11 let a program do that; Wayland does not (GTK ignores "keep above" there).
pub fn on_top_blocked() -> Option<String> {
    if cfg!(windows) {
        return None;
    }
    wayland_blocks_on_top(
        std::env::var_os("WAYLAND_DISPLAY").as_deref(),
        std::env::var_os("GDK_BACKEND").as_deref(),
    )
}

/// [`on_top_blocked`] for this environment: GTK draws on Wayland when `WAYLAND_DISPLAY` is set,
/// unless the first entry of `GDK_BACKEND` names another backend (e.g. `x11`, then XWayland).
fn wayland_blocks_on_top(
    wayland_display: Option<&OsStr>,
    gdk_backend: Option<&OsStr>,
) -> Option<String> {
    let on_wayland = wayland_display.is_some_and(|d| !d.is_empty());
    let first_backend = gdk_backend
        .and_then(OsStr::to_str)
        .and_then(|list| list.split(',').next())
        .map(str::trim)
        .unwrap_or_default();
    let gtk_takes_wayland = matches!(first_backend, "" | "*" | "wayland");
    (on_wayland && gtk_takes_wayland).then(|| {
        "Wayland does not let Muxo keep its window on top; the desktop may offer it in the \
         window menu."
            .to_owned()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_wayland_blocks_keeping_the_window_on_top() {
        let os = |s: &'static str| Some(OsStr::new(s));
        assert!(wayland_blocks_on_top(os("wayland-0"), None).is_some());
        assert!(wayland_blocks_on_top(os("wayland-0"), os("wayland,x11")).is_some());
        assert!(wayland_blocks_on_top(os("wayland-0"), os("*")).is_some());
        // XWayland, or an X11 session without Wayland.
        assert!(wayland_blocks_on_top(os("wayland-0"), os("x11")).is_none());
        assert!(wayland_blocks_on_top(os("wayland-0"), os(" x11 ,wayland")).is_none());
        assert!(wayland_blocks_on_top(None, None).is_none());
        assert!(wayland_blocks_on_top(os(""), None).is_none());
    }
}
