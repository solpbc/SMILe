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
