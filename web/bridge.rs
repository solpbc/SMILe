// SPDX-License-Identifier: MIT
// Copyright (c) 2026 sol pbc
// Link the existing C exports unchanged. Each single-threaded instance owns
// one transfer buffer. No call borrows it beyond its synchronous return.
extern crate smile;

static mut TRANSFER: [u32; 1 + 65536 / 4] = [0; 16385];

#[unsafe(no_mangle)]
pub extern "C" fn smile_transfer() -> *mut u32 {
    (&raw mut TRANSFER).cast()
}

use smile::compact::{self, Motion, Scene};

// A private WebAssembly instance for the compact player. The transfer area
// carries input or output, never a pointer supplied by the document.
fn exchange(n: usize, f: impl FnOnce(&[u8]) -> Result<Vec<u8>, String>) -> i32 {
    if n > 65536 {
        return 0;
    }
    let ptr = smile_transfer().cast::<u8>();
    // No reentrant imports or shared memory. End the borrow before writing.
    let result = f(unsafe { std::slice::from_raw_parts(ptr, n) });
    let (data, sign) = match result {
        Ok(bytes) => (bytes, 1),
        Err(e) => (e.into_bytes(), -1),
    };
    if data.len() > 65536 {
        return 0;
    }
    unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), ptr, data.len()) }
    sign * data.len() as i32
}

#[unsafe(no_mangle)]
pub extern "C" fn scene_pack(n: usize, seq: u16) -> i32 {
    exchange(n, |xml| {
        compact::compile(std::str::from_utf8(xml).map_err(|_| "expected UTF-8")?, seq)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn scene_unpack(n: usize) -> i32 {
    exchange(n, |file| Ok(Scene::read(file)?.svg().into_bytes()))
}

// Keep the file in the first 2304 bytes, followed by up to 64 triggers
// (u64 time, u32 key, u32 packed position). Poses start at byte 4096.
#[unsafe(no_mangle)]
pub extern "C" fn scene_sample(n: usize, ms: u64, count: usize) -> i32 {
    if n > compact::LIMIT || count > 64 {
        return -1;
    }
    let ptr = smile_transfer().cast::<u8>();
    let Ok(scene) = Scene::read(unsafe { std::slice::from_raw_parts(ptr, n) }) else {
        return -1;
    };
    let mut events = [(0, 0, None); 64];
    for (i, event) in events[..count].iter_mut().enumerate() {
        let p = unsafe { smile_transfer().add(compact::LIMIT / 4 + 4 * i) };
        let [lo, hi, k, xy] = unsafe { p.cast::<[u32; 4]>().read() };
        *event = (
            u64::from(lo) | (u64::from(hi) << 32),
            k as u8,
            Some([(xy / 3201) as f32 / 16., (xy % 3201) as f32 / 16.]),
        );
    }
    // A validated file contains at most 150 shapes. The buffer is u32 aligned.
    let pose = unsafe {
        std::slice::from_raw_parts_mut(ptr.add(4096).cast::<[f32; 4]>(), *ptr.add(3) as usize)
    };
    match scene.sample(ms, &events[..count], pose) {
        Ok(Motion::Idle) => 0,
        Ok(Motion::Ambient) => 1000,
        Ok(Motion::Burst) => 1,
        Err(_) => -1,
    }
}
