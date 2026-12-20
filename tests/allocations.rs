// SPDX-License-Identifier: MIT
// Copyright (c) 2026 sol pbc
use smile::*;
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
struct Meter;
static COUNT: AtomicUsize = AtomicUsize::new(0);
#[global_allocator]
static METER: Meter = Meter;
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        COUNT.fetch_add(1, Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        unsafe { System.dealloc(p, layout) }
    }
}
#[test]
fn no_allocations_after_load() {
    let start = COUNT.load(Relaxed);
    let mut p = Scene::parse(include_str!("../art/harbour.svg"))
        .unwrap()
        .player();
    let before = COUNT.load(Relaxed);
    assert!(before > start);
    for at in 0..10000 {
        let e = [
            Input {
                at,
                id: "hand",
                change: Change::Rotate((at % 120) as f32),
            },
            Input {
                at,
                id: "ping",
                change: Change::Begin,
            },
        ];
        p.advance(at, 400., 400., &e).unwrap();
        std::hint::black_box(p.rows());
    }
    assert_eq!(COUNT.load(Relaxed) - before, 0);
    for entry in std::fs::read_dir("art").unwrap() {
        let path = entry.unwrap().path();
        if path.extension().unwrap() != "svg" {
            continue;
        }
        let mut player = Scene::parse(&std::fs::read_to_string(&path).unwrap())
            .unwrap()
            .player();
        let start = COUNT.load(Relaxed);
        for t in (0..3600).step_by(16) {
            player.advance(t, 360., 360., &[]).unwrap();
            std::hint::black_box(player.rows());
        }
        assert_eq!(COUNT.load(Relaxed), start, "{path:?}");
    }
}
