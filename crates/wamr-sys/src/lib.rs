/*
 * Copyright (C) 2023 Liquid Reply GmbH. All rights reserved.
 * SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
 */

// Suppress the flurry of warnings caused by using "C" naming conventions
#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![cfg_attr(not(feature = "std"), no_std)]

// For the esp-hal feature, malloc/free/calloc/realloc/abort are provided
// as #[no_mangle] Rust symbols backed by the application's global allocator.
// Import the alloc crate so those implementations can use Rust's allocator API.
#[cfg(feature = "esp-hal")]
extern crate alloc;

#[cfg(feature = "esp-hal")]
mod esp_hal_alloc;

// Pull in c-compat's math and stdlib symbols (abs, qsort, libm functions …)
// so they are visible to the linker when wamr-sys is used with esp-hal.
#[cfg(feature = "esp-hal")]
use c_compat as _;

// This matches bindgen::Builder output
include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
