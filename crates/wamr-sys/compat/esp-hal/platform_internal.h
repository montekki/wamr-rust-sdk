/*
 * Copyright (C) 2025 The WAMR Project Developers. All rights reserved.
 * SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
 *
 * Bare-metal platform port for esp-hal (no OS, no POSIX, newlib only).
 */

#ifndef _PLATFORM_INTERNAL_H
#define _PLATFORM_INTERNAL_H

#include <stdint.h>
#include <stdarg.h>
#include <stdbool.h>
#include <string.h>
#include <stdlib.h>
#include <stdio.h>
#include <math.h>
#include <errno.h>

#ifdef __cplusplus
extern "C" {
#endif

#ifndef BH_PLATFORM_ESP_HAL
#define BH_PLATFORM_ESP_HAL
#endif

/* Stub synchronization primitive types for single-threaded bare-metal. */
typedef int korp_tid;
typedef int korp_mutex;
typedef int korp_cond;
typedef int korp_thread;
typedef int korp_rwlock;
typedef int korp_sem;

#define OS_THREAD_MUTEX_INITIALIZER 0

#define BH_APPLET_PRESERVED_STACK_SIZE (2 * BH_KB)
#define BH_THREAD_DEFAULT_PRIORITY 5

/* No dynamic linker on bare metal. */
#define BH_HAS_DLFCN 0

static inline int
os_getpagesize(void)
{
    return 4096;
}

/* File handle types — unused on bare metal, provided for compilation. */
typedef int os_file_handle;
typedef void *os_dir_stream;
typedef int os_raw_file_handle;

static inline os_file_handle
os_get_invalid_handle(void)
{
    return -1;
}

#ifdef __cplusplus
}
#endif

#endif /* _PLATFORM_INTERNAL_H */
