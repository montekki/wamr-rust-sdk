/*
 * Copyright (C) 2025 The WAMR Project Developers. All rights reserved.
 * SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
 *
 * C stdlib memory allocation symbols for bare-metal esp-hal builds.
 *
 * WAMR C code (and our platform port) calls malloc/free/calloc/realloc.
 * These are provided here as `#[no_mangle]` Rust functions that delegate
 * to the application's global allocator (typically esp-alloc).
 *
 * To recover the layout on `free`/`realloc`, each allocation is preceded
 * by a `usize`-sized header that records the total allocation length
 * (header + requested size).  The returned pointer is advanced past the
 * header so callers receive a normally-aligned data pointer.
 *
 * Header layout (HEADER bytes before the returned pointer):
 *   [ total_len: usize | <alignment padding> | user data … ]
 *   ^                                          ^
 *   raw ptr                                    returned ptr
 */

extern crate alloc;

use alloc::alloc::{alloc as rust_alloc, alloc_zeroed, dealloc, realloc as rust_realloc, Layout};
use core::ffi::c_void;

/// Alignment used for every allocation.  16 bytes satisfies WASM data
/// section alignment requirements and is the natural alignment of the
/// header field on 64-bit hosts.
const ALIGN: usize = 16;
/// Space reserved before each user pointer for the total-length header.
const HEADER: usize = ALIGN; // same as ALIGN so user data stays aligned

#[inline]
fn layout_for(user_size: usize) -> Option<Layout> {
    let total = user_size.checked_add(HEADER)?;
    Layout::from_size_align(total, ALIGN).ok()
}

#[no_mangle]
pub unsafe extern "C" fn malloc(size: usize) -> *mut c_void {
    if size == 0 {
        return core::ptr::null_mut();
    }
    let layout = match layout_for(size) {
        Some(l) => l,
        None => return core::ptr::null_mut(),
    };
    let raw = rust_alloc(layout);
    if raw.is_null() {
        return core::ptr::null_mut();
    }
    // Write total allocation length into the header slot.
    (raw as *mut usize).write(layout.size());
    raw.add(HEADER) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn calloc(nmemb: usize, size: usize) -> *mut c_void {
    let user_size = match nmemb.checked_mul(size) {
        Some(n) => n,
        None => return core::ptr::null_mut(),
    };
    if user_size == 0 {
        return core::ptr::null_mut();
    }
    let layout = match layout_for(user_size) {
        Some(l) => l,
        None => return core::ptr::null_mut(),
    };
    let raw = alloc_zeroed(layout);
    if raw.is_null() {
        return core::ptr::null_mut();
    }
    (raw as *mut usize).write(layout.size());
    raw.add(HEADER) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn free(ptr: *mut c_void) {
    if ptr.is_null() {
        return;
    }
    let raw = (ptr as *mut u8).sub(HEADER);
    let total = (raw as *const usize).read();
    let layout = Layout::from_size_align_unchecked(total, ALIGN);
    dealloc(raw, layout);
}

#[no_mangle]
pub unsafe extern "C" fn realloc(ptr: *mut c_void, new_size: usize) -> *mut c_void {
    if ptr.is_null() {
        return malloc(new_size);
    }
    if new_size == 0 {
        free(ptr);
        return core::ptr::null_mut();
    }
    let raw = (ptr as *mut u8).sub(HEADER);
    let old_total = (raw as *const usize).read();
    let old_layout = Layout::from_size_align_unchecked(old_total, ALIGN);

    let new_total = match new_size.checked_add(HEADER) {
        Some(n) => n,
        None => return core::ptr::null_mut(),
    };
    let new_raw = rust_realloc(raw, old_layout, new_total);
    if new_raw.is_null() {
        return core::ptr::null_mut();
    }
    (new_raw as *mut usize).write(new_total);
    new_raw.add(HEADER) as *mut c_void
}

#[no_mangle]
pub extern "C" fn abort() -> ! {
    panic!("abort() called from C code");
}
