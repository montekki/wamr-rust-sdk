/*
 * Copyright (C) 2025 The WAMR Project Developers. All rights reserved.
 * SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
 *
 * Minimal stdio.h for bare-metal esp-hal builds (no sysroot).
 * Provides vsnprintf/snprintf implemented in vsnprintf.c.
 */

#ifndef _STDIO_H
#define _STDIO_H

#include <stddef.h>
#include <stdarg.h>

int vsnprintf(char *buf, size_t size, const char *fmt, va_list args);
int snprintf(char *buf, size_t size, const char *fmt, ...);

#endif /* _STDIO_H */
