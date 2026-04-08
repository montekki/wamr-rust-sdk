/*
 * Copyright (C) 2023 Liquid Reply GmbH. All rights reserved.
 * SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
 */

// Suppress the flurry of warnings caused by using "C" naming conventions
#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(feature = "esp-hal")]
mod esp_hal_alloc;

#[cfg(feature = "esp-hal")]
use c_compat as _;

// This matches bindgen::Builder output
include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

#[cfg(feature = "esp-hal")]
mod stack_management {
    use core::sync::atomic::{AtomicUsize, Ordering};

    static STACK_BOUNDARY: AtomicUsize = AtomicUsize::new(0);

    const STACK_SAFETY_MARGIN: usize = 8 * 1024;

    pub fn register_stack_boundary(stack_start: usize) {
        let boundary = stack_start.saturating_sub(STACK_SAFETY_MARGIN);
        STACK_BOUNDARY.store(boundary, Ordering::Relaxed);
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn os_thread_get_stack_boundary() -> *mut core::ffi::c_void {
        STACK_BOUNDARY.load(Ordering::Relaxed) as *mut core::ffi::c_void
    }
}

#[cfg(feature = "esp-hal")]
pub use stack_management::register_stack_boundary;
