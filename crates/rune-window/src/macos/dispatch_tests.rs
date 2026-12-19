use rune_objc::app_kit::NSEventType;

use super::dispatch::{Scope, dispatching};

#[test]
fn between_events_nothing_is_dispatching() {
    assert_eq!(dispatching(), None);
    {
        let _scope = Scope::enter(Some(NSEventType::ScrollWheel));
        assert_eq!(dispatching(), Some(NSEventType::ScrollWheel));
    }
    assert_eq!(dispatching(), None, "a scroll's dispatch ends with it, unlike NSApp.currentEvent");
}

#[test]
fn nested_dispatch_reads_its_own_kind_and_restores_the_outer() {
    let _outer = Scope::enter(Some(NSEventType::LeftMouseDown));
    {
        let _inner = Scope::enter(Some(NSEventType::ScrollWheel));
        assert_eq!(dispatching(), Some(NSEventType::ScrollWheel));
    }
    assert_eq!(dispatching(), Some(NSEventType::LeftMouseDown));
}

#[test]
fn a_dispatch_that_unwinds_still_ends() {
    let unwound = std::panic::catch_unwind(|| {
        let _scope = Scope::enter(Some(NSEventType::ScrollWheel));
        panic!("a handler panics mid-dispatch");
    });
    assert!(unwound.is_err());
    assert_eq!(dispatching(), None);
}
