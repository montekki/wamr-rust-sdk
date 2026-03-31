/*
 * Copyright (C) 2025 The WAMR Project Developers. All rights reserved.
 * SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
 *
 * stdlib.h for bare-metal esp-hal builds.
 * Extends c-compat's stdlib with malloc/free/calloc/realloc/abort,
 * which are provided by wamr-sys/src/esp_hal_alloc.rs via the Rust
 * global allocator (esp-alloc).
 */

#ifndef _STDLIB_H
#define _STDLIB_H

#include <stddef.h>

/* Implemented in Rust (c-compat) */
int abs(int i);
void *bsearch(const void *key, const void *base, size_t nmemb, size_t size,
              int (*compar)(const void *, const void *));

/* Provided by tinyrlibc (via c-compat) */
int atoi(const char *str);
void qsort(void *base, size_t nmemb, size_t size,
           int (*compar)(const void *, const void *));

/* Memory allocation — provided by wamr-sys esp_hal_alloc.rs via esp-alloc */
void *malloc(size_t size);
void *calloc(size_t nmemb, size_t size);
void *realloc(void *ptr, size_t size);
void free(void *ptr);

/* Process control */
void abort(void);

#endif /* _STDLIB_H */
