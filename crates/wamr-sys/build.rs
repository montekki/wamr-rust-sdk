/*
 * Copyright (C) 2023 Liquid Reply GmbH. All rights reserved.
 * SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
 */

extern crate bindgen;
extern crate cmake;

use cmake::Config;
use std::{env, path::Path, path::PathBuf};

const LLVM_LIBRARIES: &[&str] = &[
    // keep alphabet order
    "LLVMOrcJIT",
    "LLVMOrcShared",
    "LLVMOrcTargetProcess",
    "LLVMPasses",
    "LLVMProfileData",
    "LLVMRuntimeDyld",
    "LLVMScalarOpts",
    "LLVMSelectionDAG",
    "LLVMSymbolize",
    "LLVMTarget",
    "LLVMTextAPI",
    "LLVMTransformUtils",
    "LLVMVectorize",
    "LLVMX86AsmParser",
    "LLVMX86CodeGen",
    "LLVMX86Desc",
    "LLVMX86Disassembler",
    "LLVMX86Info",
    "LLVMXRay",
    "LLVMipo",
];

fn check_is_espidf() -> bool {
    let is_espidf = env::var("CARGO_FEATURE_ESP_IDF").is_ok()
        && env::var("CARGO_CFG_TARGET_OS").expect("CARGO_CFG_TARGET_OS not set") == "espidf";

    if is_espidf
        && (env::var("WAMR_BUILD_PLATFORM").is_ok()
            || env::var("WAMR_SHARED_PLATFORM_CONFIG").is_ok())
    {
        panic!("ESP-IDF build cannot use custom platform build (WAMR_BUILD_PLATFORM) or shared platform config (WAMR_SHARED_PLATFORM_CONFIG)");
    }

    is_espidf
}

fn check_is_esp_hal() -> bool {
    env::var("CARGO_FEATURE_ESP_HAL").is_ok()
}

fn get_feature_flags() -> (String, String, String, String, String, String) {
    let enable_custom_section = if cfg!(feature = "custom-section") {
        "1"
    } else {
        "0"
    };
    let enable_dump_call_stack = if cfg!(feature = "dump-call-stack") {
        "1"
    } else {
        "0"
    };
    let enable_llvm_jit = if cfg!(feature = "llvmjit") { "1" } else { "0" };
    let enable_multi_module = if cfg!(feature = "multi-module") {
        "1"
    } else {
        "0"
    };
    let enable_name_section = if cfg!(feature = "name-section") {
        "1"
    } else {
        "0"
    };
    let disable_hw_bound_check = if cfg!(feature = "hw-bound-check") {
        "0"
    } else {
        "1"
    };

    (
        enable_custom_section.to_string(),
        enable_dump_call_stack.to_string(),
        enable_llvm_jit.to_string(),
        enable_multi_module.to_string(),
        enable_name_section.to_string(),
        disable_hw_bound_check.to_string(),
    )
}

fn link_llvm_libraries(llvm_cfg_path: &String, enable_llvm_jit: &String) {
    if enable_llvm_jit == "0" {
        return;
    }

    let llvm_cfg_path = PathBuf::from(llvm_cfg_path);
    assert!(llvm_cfg_path.exists());

    let llvm_lib_path = llvm_cfg_path
        .join("../../../lib")
        .canonicalize()
        .expect("failed to canonicalize LLVM lib path");
    assert!(llvm_lib_path.exists());

    println!("cargo:rustc-link-lib=dylib=dl");
    println!("cargo:rustc-link-lib=dylib=m");
    println!("cargo:rustc-link-lib=dylib=rt");
    println!("cargo:rustc-link-lib=dylib=stdc++");
    println!("cargo:rustc-link-lib=dylib=z");
    println!("cargo:libdir={}", llvm_lib_path.display());
    println!("cargo:rustc-link-search=native={}", llvm_lib_path.display());

    for &llvm_lib in LLVM_LIBRARIES {
        println!("cargo:rustc-link-lib=static={}", llvm_lib);
    }
}

fn setup_config(
    wamr_root: &Path,
    feature_flags: (String, String, String, String, String, String),
) -> Config {
    let (
        enable_custom_section,
        enable_dump_call_stack,
        enable_llvm_jit,
        enable_multi_module,
        enable_name_section,
        disable_hw_bound_check,
    ) = feature_flags;

    let mut cfg = Config::new(wamr_root);
    cfg.define("WAMR_BUILD_AOT", "1")
        .define("WAMR_BUILD_INTERP", "1")
        .define("WAMR_BUILD_FAST_INTERP", "1")
        .define("WAMR_BUILD_JIT", &enable_llvm_jit)
        .define("WAMR_BUILD_BULK_MEMORY", "1")
        .define("WAMR_BUILD_REF_TYPES", "1")
        .define("WAMR_BUILD_SIMD", "1")
        .define("WAMR_BUILD_LIBC_WASI", "1")
        .define("WAMR_BUILD_LIBC_BUILTIN", "0")
        .define("WAMR_DISABLE_HW_BOUND_CHECK", &disable_hw_bound_check)
        .define("WAMR_BUILD_MULTI_MODULE", &enable_multi_module)
        .define("WAMR_BUILD_DUMP_CALL_STACK", &enable_dump_call_stack)
        .define("WAMR_BUILD_CUSTOM_NAME_SECTION", &enable_name_section)
        .define("WAMR_BUILD_LOAD_CUSTOM_SECTION", &enable_custom_section);

    // always assume non-empty strings for these environment variables

    if let Ok(platform_name) = env::var("WAMR_BUILD_PLATFORM") {
        cfg.define("WAMR_BUILD_PLATFORM", &platform_name);
    }

    if let Ok(target_name) = env::var("WAMR_BUILD_TARGET") {
        cfg.define("WAMR_BUILD_TARGET", &target_name);
    }

    if let Ok(platform_config) = env::var("WAMR_SHARED_PLATFORM_CONFIG") {
        cfg.define("SHARED_PLATFORM_CONFIG", &platform_config);
    }

    if let Ok(llvm_cfg_path) = env::var("LLVM_LIB_CFG_PATH") {
        link_llvm_libraries(&llvm_cfg_path, &enable_llvm_jit);
        cfg.define("LLVM_DIR", &llvm_cfg_path);
    }

    // STDIN/STDOUT/STDERR redirect
    if let Ok(bh_vprintf) = env::var("WAMR_BH_VPRINTF") {
        cfg.define("WAMR_BH_VPRINTF", &bh_vprintf);
    }

    cfg
}

fn build_wamr_libraries(wamr_root: &Path) {
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let vmbuild_path = out_dir.join("vmbuild");

    let feature_flags = get_feature_flags();
    let mut cfg = setup_config(wamr_root, feature_flags);
    let dst = cfg.out_dir(vmbuild_path).build_target("vmlib").build();

    println!("cargo:rustc-link-search=native={}/build", dst.display());
    println!("cargo:rustc-link-lib=static=iwasm");
}

fn build_wamrc(wamr_root: &Path) {
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let wamrc_build_path = out_dir.join("wamrcbuild");

    let wamr_compiler_path = wamr_root.join("wamr-compiler");
    assert!(wamr_compiler_path.exists());

    Config::new(&wamr_compiler_path)
        .out_dir(wamrc_build_path)
        .define("WAMR_BUILD_WITH_CUSTOM_LLVM", "1")
        .define("LLVM_DIR", env::var("LLVM_LIB_CFG_PATH").expect("LLVM_LIB_CFG_PATH isn't specified in config.toml"))
        .build();
}

/// Build WAMR for bare-metal esp-hal targets using clang + c-compat headers.
///
/// This path avoids the ESP vendor toolchain entirely: all C stdlib symbols
/// (malloc/free, memcpy/memset, math) are provided by Rust via esp_hal_alloc.rs,
/// compiler-builtins, and the c-compat crate.  The WAMR C sources are compiled
/// with `clang --target=<WAMR_ESP_TARGET> -nostdinc`.
fn build_wamr_esp_hal(wamr_root: &Path, compat_dir: &Path) {
    let esp_target = env::var("WAMR_ESP_TARGET")
        .expect("WAMR_ESP_TARGET must be set in .cargo/config.toml when using the esp-hal feature");

    // Compiler: default clang; override via WAMR_C_TOOLCHAIN for targets that
    // need a custom LLVM fork (e.g. xtensa-esp-elf-clang for Xtensa).
    let compiler = env::var("WAMR_C_TOOLCHAIN").unwrap_or_else(|_| "clang".to_string());

    // c-compat exposes its header directory via the DEP_C_COMPAT_METADATA env var
    // (set by c-compat's build.rs as `cargo:metadata=include=<path>`).
    let c_compat_meta = env::var("DEP_C_COMPAT_METADATA")
        .expect("DEP_C_COMPAT_METADATA not set — ensure c-compat is in [dependencies]");
    let c_compat_includes = c_compat_meta
        .strip_prefix("include=")
        .expect("unexpected DEP_C_COMPAT_METADATA format (expected 'include=<path>')");

    // Architecture-specific build-target define and invokeNative assembly file.
    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap();
    let (build_target_define, invoke_native) = match target_arch.as_str() {
        "riscv32" => ("BUILD_TARGET_RISCV32_ILP32", "arch/invokeNative_riscv.S"),
        "xtensa" => ("BUILD_TARGET_XTENSA", "arch/invokeNative_xtensa.s"),
        arch => panic!("esp-hal: unsupported target architecture '{arch}'"),
    };
    let shared = wamr_root.join("core/shared");
    let iwasm = wamr_root.join("core/iwasm");

    let mut build = cc::Build::new();
    build
        .compiler(&compiler)
        // Cross-compile to the Rust target triple.
        .flag(format!("--target={esp_target}"))
        // Do not use the host's system headers; our include dirs supply everything.
        .flag("-nostdinc")
        .flag("-ffunction-sections")
        .flag("-fdata-sections")
        .flag("-Wno-unused-parameter")
        .flag("-Wno-pedantic")
        // Suppress warnings that are harmless for this build.
        .flag("-Wno-implicit-function-declaration")
        // ── Include search order ───────────────────────────────────────────
        // 1. Our supplementary headers (stdio.h w/ vsnprintf, stdlib.h w/ malloc,
        //    errno.h) — must come before c-compat to override its empty stdio.h.
        .include(compat_dir.join("include"))
        // 2. c-compat headers (string.h, math.h, stdint.h, stdarg.h, …).
        .include(c_compat_includes)
        // 3. Our platform_internal.h.
        .include(compat_dir)
        // 4. WAMR shared platform + internal headers.
        .include(shared.join("platform/include"))
        .include(shared.join("mem-alloc"))
        .include(shared.join("mem-alloc/ems"))
        .include(shared.join("utils"))
        // 5. WAMR iwasm headers.
        .include(iwasm.join("include"))
        .include(iwasm.join("common"))
        .include(iwasm.join("interpreter"))
        .include(iwasm.join("libraries/libc-builtin"))
        // ── Compile-time defines ───────────────────────────────────────────
        .define(build_target_define, None)
        .define("BH_PLATFORM_ESP_HAL", None)
        .define("BH_MALLOC", "wasm_runtime_malloc")
        .define("BH_FREE", "wasm_runtime_free")
        .define("BH_HAS_DLFCN", "0")
        // Interpreter only — no AOT, no JIT, no SIMD.
        .define("WASM_ENABLE_INTERP", "1")
        .define("WASM_ENABLE_FAST_INTERP", "1")
        .define("WASM_ENABLE_AOT", "0")
        .define("WASM_ENABLE_JIT", "0")
        .define("WASM_ENABLE_FAST_JIT", "0")
        .define("WASM_ENABLE_SIMD", "0")
        // libc-builtin only — no WASI (no file system / sockets).
        .define("WASM_ENABLE_LIBC_BUILTIN", "1")
        .define("WASM_ENABLE_LIBC_WASI", "0")
        // Disable unused subsystems.
        .define("WASM_ENABLE_MULTI_MODULE", "0")
        .define("WASM_ENABLE_DUMP_CALL_STACK", "0")
        .define("WASM_ENABLE_LOAD_CUSTOM_SECTION", "0")
        .define("WASM_ENABLE_CUSTOM_NAME_SECTION", "0")
        .define("WASM_ENABLE_THREAD_MGR", "0")
        .define("WASM_ENABLE_LIB_PTHREAD", "0")
        .define("WASM_ENABLE_BULK_MEMORY", "1")
        .define("WASM_ENABLE_REF_TYPES", "1")
        .define("WASM_ENABLE_MEMORY64", "0")
        .define("WASM_ENABLE_GC", "0")
        .define("WASM_ENABLE_SHARED_MEMORY", "0")
        // No hardware signal-based stack overflow detection on bare metal.
        .define("WASM_DISABLE_HW_BOUND_CHECK", "1")
        // ── Source files ───────────────────────────────────────────────────
        // Platform port.
        .file(compat_dir.join("esp_hal_platform.c"))
        .file(compat_dir.join("vsnprintf.c"))
        // Shared utilities.
        .file(shared.join("utils/bh_assert.c"))
        .file(shared.join("utils/bh_bitmap.c"))
        .file(shared.join("utils/bh_common.c"))
        .file(shared.join("utils/bh_hashmap.c"))
        .file(shared.join("utils/bh_leb128.c"))
        .file(shared.join("utils/bh_list.c"))
        .file(shared.join("utils/bh_log.c"))
        .file(shared.join("utils/bh_vector.c"))
        // Memory allocator.
        .file(shared.join("mem-alloc/mem_alloc.c"))
        .file(shared.join("mem-alloc/ems/ems_alloc.c"))
        .file(shared.join("mem-alloc/ems/ems_gc.c"))
        .file(shared.join("mem-alloc/ems/ems_hmu.c"))
        .file(shared.join("mem-alloc/ems/ems_kfc.c"))
        // iwasm common (wasm_c_api.c, wasm_shared_memory.c, wasm_blocking_op.c
        // are excluded: first has AOT/LLVM deps; latter two require threading).
        .file(iwasm.join("common/wasm_application.c"))
        .file(iwasm.join("common/wasm_exec_env.c"))
        .file(iwasm.join("common/wasm_loader_common.c"))
        .file(iwasm.join("common/wasm_memory.c"))
        .file(iwasm.join("common/wasm_native.c"))
        .file(iwasm.join("common/wasm_runtime_common.c"))
        // Architecture-specific native call trampoline.
        .file(iwasm.join("common").join(invoke_native))
        // Fast interpreter + loader.
        .file(iwasm.join("interpreter/wasm_interp_fast.c"))
        .file(iwasm.join("interpreter/wasm_loader.c"))
        .file(iwasm.join("interpreter/wasm_runtime.c"))
        // libc-builtin host functions exposed to Wasm.
        .file(iwasm.join("libraries/libc-builtin/libc_builtin_wrapper.c"));

    build.compile("iwasm");
}

fn generate_bindings(wamr_root: &Path, is_esp_hal: bool, compat_dir: &Path) {
    let wamr_header = wamr_root.join("core/iwasm/include/wasm_export.h");
    assert!(wamr_header.exists());

    let mut builder = bindgen::Builder::default()
        .ctypes_prefix("::core::ffi")
        .use_core()
        .header(wamr_header.into_os_string().into_string().unwrap())
        .derive_default(true);

    if is_esp_hal {
        // Point bindgen at our platform_internal.h so it resolves the korp_*
        // types and BH_PLATFORM_ESP_HAL guard correctly.
        builder = builder
            .clang_arg(format!("-I{}", compat_dir.display()))
            .clang_arg(format!(
                "-I{}",
                wamr_root
                    .join("core/shared/platform/include")
                    .display()
            ))
            .clang_arg("-DBH_PLATFORM_ESP_HAL");

        if let Ok(target) = env::var("WAMR_ESP_TARGET") {
            builder = builder.clang_arg(format!("--target={target}"));
        }
    }

    let bindings = builder.generate().expect("Unable to generate bindings");
    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write bindings");
}

fn main() {
    println!("cargo:rerun-if-env-changed=CARGO_FEATURE_ESP_IDF");
    println!("cargo:rerun-if-env-changed=CARGO_FEATURE_ESP_HAL");
    println!("cargo:rerun-if-env-changed=CARGO_CFG_TARGET_OS");
    println!("cargo:rerun-if-env-changed=CARGO_CFG_TARGET_ARCH");
    println!("cargo:rerun-if-env-changed=WAMR_BUILD_PLATFORM");
    println!("cargo:rerun-if-env-changed=WAMR_SHARED_PLATFORM_CONFIG");
    println!("cargo:rerun-if-env-changed=WAMR_ESP_TARGET");
    println!("cargo:rerun-if-env-changed=WAMR_C_TOOLCHAIN");
    println!("cargo:rerun-if-env-changed=LLVM_LIB_CFG_PATH");
    println!("cargo:rerun-if-env-changed=WAMR_BH_VPRINTF");

    let crate_dir = env::current_dir().unwrap();
    let wamr_root = crate_dir.join("wasm-micro-runtime");
    assert!(wamr_root.exists());
    let compat_dir = crate_dir.join("compat/esp-hal");

    let is_esp_hal = check_is_esp_hal();
    let is_espidf = check_is_espidf();

    if is_esp_hal {
        build_wamr_esp_hal(&wamr_root, &compat_dir);
    } else if !is_espidf {
        // because the ESP-IDF build procedure differs from the regular one
        // (built internally by esp-idf-sys),
        build_wamr_libraries(&wamr_root);
        build_wamrc(&wamr_root);
    }

    generate_bindings(&wamr_root, is_esp_hal, &compat_dir);
}
