//! The kind of event `-[NSApplication sendEvent:]` is dispatching right now.
//!
//! Code AppKit calls back while it routes an event (such as a hosted view's `hitTest:`) can ask
//! which event it routes. `NSApp.currentEvent` cannot answer that: it keeps the last event until
//! the next one arrives, so the hit tests AppKit runs between events (cursor and tracking-area
//! updates after a scroll, say) would still see the scroll.

#![allow(unsafe_code)]

use std::cell::Cell;

use rune_objc::Sel;
use rune_objc::app_kit::{NSApplication, NSEvent, NSEventType};

thread_local! {
    static DISPATCHING: Cell<Option<NSEventType>> = const { Cell::new(None) };
}

/// `-[NSApplication sendEvent:]` as Rune installs it: the app's own dispatch
/// ([`super::app::send_event`]) inside the event's dispatch scope.
pub(super) unsafe extern "C-unwind" fn send_event(
    app_ptr: *mut NSApplication,
    sel: Sel,
    ev_ptr: *mut NSEvent,
) {
    // SAFETY: a non-null `ev_ptr` is the live `NSEvent` AppKit passes to `sendEvent:`.
    let kind = unsafe { ev_ptr.as_ref() }.map(NSEvent::event_type);
    let _scope = Scope::enter(kind);
    // SAFETY: forwards AppKit's own arguments to the `sendEvent:` body sharing its ABI.
    unsafe { super::app::send_event(app_ptr, sel, ev_ptr) }
}

/// The kind of event being dispatched on this thread, or `None` between events.
#[inline]
pub(crate) fn dispatching() -> Option<NSEventType> {
    DISPATCHING.get()
}

/// One event's dispatch. Restores the enclosing dispatch's kind when it ends, also by unwinding,
/// so nested dispatch (an event sent from inside another's handling) reads its own kind.
pub(super) struct Scope(Option<NSEventType>);

impl Scope {
    pub(super) fn enter(kind: Option<NSEventType>) -> Self {
        Self(DISPATCHING.replace(kind))
    }
}

impl Drop for Scope {
    fn drop(&mut self) {
        DISPATCHING.set(self.0);
    }
}
