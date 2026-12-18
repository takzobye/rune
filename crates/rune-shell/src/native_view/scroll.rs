//! Who takes scrolling over a hosted view: the view itself, or Rune ([`NativeView::set_passes_scroll`]).

use super::NativeView;

impl NativeView {
    /// Hands wheel and trackpad scrolls that land on this slot to Rune, so the Rune scroll around
    /// it moves, or (`false`, the default) leaves them to the hosted view.
    ///
    /// For a view that does not scroll on its own, such as a web view sized to its content inside
    /// a Rune scroll: without it, the view swallows every scroll over it and the column stops
    /// under the pointer. Clicks, hovers, gestures and keys still go to the hosted view. Shared
    /// by every clone of the slot.
    ///
    /// Supported on macOS; elsewhere the setting is recorded and the hosted view keeps its
    /// scrolls.
    pub fn set_passes_scroll(&self, passes: bool) {
        self.inner.passes_scroll.set(passes);
        #[cfg(all(feature = "desktop-shell", target_os = "macos"))]
        self.inner.backend.set_passes_scroll(passes);
    }

    /// Whether scrolls over this slot go to Rune ([`Self::set_passes_scroll`]).
    #[inline]
    pub fn passes_scroll(&self) -> bool {
        self.inner.passes_scroll.get()
    }
}
