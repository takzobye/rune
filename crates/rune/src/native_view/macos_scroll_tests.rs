//! Live macOS AppKit (`NSView`) tests for [`NativeView::set_passes_scroll`]: the slot's clip view
//! steps out of `hitTest:` for scrolls only, so they reach Rune's view beneath while clicks still
//! reach the hosted view.
//!
//! Runs on the process's real main thread via [`crate::testing::on_main`] against offscreen
//! `NSView` parents without opening any visible GUI window.

#![allow(unsafe_code)]

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use rune_objc::app_kit::{NSEventType, NSView};
use rune_objc::{AnyObject, CGPoint, CGRect, CGSize, Retained, Weak as ObjcWeak, msg_send};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};

use crate::system_material::PresentFlag;
use crate::{Env, NativeView, Runtime, el};

use super::cutout::ClipMask;
use super::macos::NativeViews;
use super::macos::views::{ClipIvars, clip_hit_test};

fn rect(x: f64, y: f64, w: f64, h: f64) -> CGRect {
    CGRect { origin: CGPoint { x, y }, size: CGSize { width: w, height: h } }
}

fn offscreen_view(frame: CGRect) -> Retained<NSView> {
    // SAFETY: invoked on AppKit's real main thread via `crate::testing::on_main`.
    let view = unsafe { NSView::with_frame(frame) };
    view.set_wants_layer(true);
    view
}

fn hit_test(view: &NSView, point: CGPoint) -> *mut AnyObject {
    // SAFETY: main-thread `-[NSView hitTest:]` on a live `NSView`; no event is being routed.
    unsafe { msg_send![view, hitTest: point] }
}

fn container(slot: &NativeView) -> Retained<NSView> {
    let ptr = match slot.window_handle().map(|h| h.as_raw()) {
        Ok(RawWindowHandle::AppKit(ak)) => ak.ns_view.as_ptr().cast::<NSView>(),
        other => panic!("expected a live AppKit window handle, got {other:?}"),
    };
    // SAFETY: `slot` owns a live `ContainerView` (`NSView`) on the main thread while borrowed.
    unsafe { Retained::retain_raw(ptr) }.unwrap_or_else(|| panic!("null AppKit NSView pointer"))
}

#[test]
fn passing_scroll_yields_scrolls_and_keeps_clicks() {
    crate::testing::on_main();
}

fn passing_scroll_yields_scrolls_and_keeps_clicks_on_main(_mtm: crate::testing::MainThreadMarker) {
    let clip = offscreen_view(rect(20.0, 30.0, 120.0, 80.0));
    let child = offscreen_view(rect(0.0, 0.0, 120.0, 80.0));
    clip.add_subview(&child);
    let passes_scroll = Rc::new(Cell::new(false));
    let ivars = ClipIvars {
        hit_enabled: Rc::new(Cell::new(true)),
        container: ObjcWeak::from_retained(&child),
        mask: Rc::new(RefCell::new(ClipMask::default())),
        passes_scroll: Rc::clone(&passes_scroll),
    };
    let centre = CGPoint { x: 80.0, y: 70.0 };
    let child_ptr = child.as_objc_ptr();
    let reads = Cell::new(0);
    let hit = |routing: Option<NSEventType>| {
        clip_hit_test(&clip, &ivars, centre, || {
            reads.set(reads.get() + 1);
            routing
        })
    };

    // By default the hosted view takes everything that lands on it, without asking AppKit
    // which event is being routed.
    assert_eq!(hit(Some(NSEventType::ScrollWheel)), child_ptr);
    assert_eq!(hit(Some(NSEventType::LeftMouseDown)), child_ptr);
    assert_eq!(reads.get(), 0, "a slot that keeps its scrolls never reads the current event");

    // Passing scrolls: a scroll falls through to whatever lies beneath the slot.
    passes_scroll.set(true);
    assert!(hit(Some(NSEventType::ScrollWheel)).is_null());

    // Clicks, hovers and gestures, and hit tests outside any event, still reach the hosted view.
    for routing in [
        Some(NSEventType::LeftMouseDown),
        Some(NSEventType::RightMouseDown),
        Some(NSEventType::MouseMoved),
        Some(NSEventType::Magnify),
        None,
    ] {
        assert_eq!(hit(routing), child_ptr, "{routing:?}");
    }

    // Handing scrolls back restores the hosted view's own scrolling.
    passes_scroll.set(false);
    assert_eq!(hit(Some(NSEventType::ScrollWheel)), child_ptr);
}

#[test]
fn a_slot_passing_scroll_still_takes_clicks() {
    crate::testing::on_main();
}

fn a_slot_passing_scroll_still_takes_clicks_on_main(_mtm: crate::testing::MainThreadMarker) {
    let slot = NativeView::new();
    assert!(!slot.passes_scroll());
    slot.set_passes_scroll(true);
    assert!(slot.passes_scroll());
    assert!(slot.clone().passes_scroll(), "clones share the setting");

    let child = offscreen_view(rect(0.0, 0.0, 120.0, 80.0));
    container(&slot).add_subview(&child);
    let mut rt = Runtime::new(
        slot.clone(),
        |s, _| el().size(300.0, 200.0).child(el().absolute(20.0, 30.0).size(120.0, 80.0).native_view(s)),
        (300.0, 200.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    let root = offscreen_view(rect(0.0, 0.0, 300.0, 200.0));
    let mut host = NativeViews::new(Rc::new(Cell::new(PresentFlag::default())));
    host.sync_into_view(&root, rt.native_views(), 1.0);

    // Outside any scroll, AppKit's own `hitTest:` still finds the hosted view.
    let clip = slot.inner.backend.clip_view().unwrap_or_else(|| panic!("missing clip view"));
    let frame = clip.frame();
    let centre =
        CGPoint { x: frame.origin.x + frame.size.width / 2.0, y: frame.origin.y + frame.size.height / 2.0 };
    assert_eq!(hit_test(&clip, centre), child.as_objc_ptr());

    host.detach_all();
}

crate::testing::register_main_thread_tests! {
    passing_scroll_yields_scrolls_and_keeps_clicks => passing_scroll_yields_scrolls_and_keeps_clicks_on_main,
    a_slot_passing_scroll_still_takes_clicks => a_slot_passing_scroll_still_takes_clicks_on_main,
}
