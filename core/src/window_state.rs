//! Size and position of the main window across starts (Inventar 11.4, D32). Kept in the
//! settings; restored only when it still fits a screen, e.g. not after a monitor was removed.

use serde::{Deserialize, Serialize};

/// How much of the window's top edge (where the title bar is) must lie on one screen, so the user
/// can still grab and move it.
const MIN_VISIBLE_WIDTH: i64 = 100;
const MIN_VISIBLE_HEIGHT: i64 = 30;
/// Larger values are no real window (e.g. a broken saved value).
const MAX_SIDE: u32 = 30_000;

/// The window in physical pixels: position of its outer top left corner, size of its content.
/// When it was maximized, size and position are those it had before, to return to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowState {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub maximized: bool,
    /// Kept above all other windows (D135); missing in places saved before.
    #[serde(default)]
    pub on_top: bool,
}

/// A screen in physical pixels, in the same coordinates as the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Screen {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl WindowState {
    /// True when the size is plausible and a strip of the top edge lies on one of the screens.
    pub fn fits(&self, screens: &[Screen]) -> bool {
        if self.width == 0 || self.height == 0 || self.width > MAX_SIDE || self.height > MAX_SIDE {
            return false;
        }
        let top = (
            i64::from(self.x),
            i64::from(self.y),
            i64::from(self.x) + i64::from(self.width),
            i64::from(self.y) + MIN_VISIBLE_HEIGHT,
        );
        screens.iter().any(|screen| {
            let left = top.0.max(i64::from(screen.x));
            let upper = top.1.max(i64::from(screen.y));
            let right = top.2.min(i64::from(screen.x) + i64::from(screen.width));
            let lower = top.3.min(i64::from(screen.y) + i64::from(screen.height));
            right - left >= MIN_VISIBLE_WIDTH && lower - upper >= MIN_VISIBLE_HEIGHT
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL_HD: Screen = Screen {
        x: 0,
        y: 0,
        width: 1920,
        height: 1080,
    };
    /// A second screen to the left of the first.
    const LEFT: Screen = Screen {
        x: -1920,
        y: 0,
        width: 1920,
        height: 1080,
    };

    fn window(x: i32, y: i32) -> WindowState {
        WindowState {
            x,
            y,
            width: 1400,
            height: 800,
            maximized: false,
            on_top: false,
        }
    }

    #[test]
    fn a_place_saved_before_the_pin_reads_as_not_on_top() {
        let state: WindowState =
            serde_json::from_str(r#"{"x":10,"y":20,"width":1400,"height":800,"maximized":true}"#)
                .unwrap();
        assert!(!state.on_top);
        assert!(state.maximized);
    }

    #[test]
    fn a_window_fits_while_its_top_edge_is_on_a_screen() {
        assert!(window(100, 100).fits(&[FULL_HD]));
        // Mostly off to the right, but 120 px of the title bar are still on the screen.
        assert!(window(1800, 100).fits(&[FULL_HD]));
        assert!(window(-1500, 50).fits(&[FULL_HD, LEFT]));
    }

    #[test]
    fn a_window_on_a_screen_that_is_gone_does_not_fit() {
        assert!(!window(-1500, 50).fits(&[FULL_HD]));
        assert!(
            !window(1850, 100).fits(&[FULL_HD]),
            "only 70 px left on the screen"
        );
        assert!(
            !window(100, 1070).fits(&[FULL_HD]),
            "the title bar below the screen"
        );
        assert!(
            !window(100, -40).fits(&[FULL_HD]),
            "the title bar above the screen"
        );
        assert!(!window(100, 100).fits(&[]));
    }

    #[test]
    fn a_size_that_is_no_window_does_not_fit() {
        for (width, height) in [(0, 800), (1400, 0), (MAX_SIDE + 1, 800)] {
            let state = WindowState {
                width,
                height,
                ..window(100, 100)
            };
            assert!(!state.fits(&[FULL_HD]), "{width}x{height}");
        }
    }
}
