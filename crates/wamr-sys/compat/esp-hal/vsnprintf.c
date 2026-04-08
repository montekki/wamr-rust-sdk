/*
 * Copyright (C) 2025 The WAMR Project Developers. All rights reserved.
 * SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
 *
 * Minimal vsnprintf / snprintf for bare-metal esp-hal builds.
 *
 * Supports: %s %d %i %u %x %X %p %c %% and length modifiers l ll z.
 * Width and zero-padding flags are supported. Precision is accepted but
 * ignored (sufficient for WAMR's internal logging needs).
 * No heap allocation — all formatting is done on the caller's stack.
 */

#include <stdio.h>
#include <stdarg.h>
#include <stddef.h>
#include <stdint.h>
#include <stdbool.h>

/* Write one character into buf[pos], respecting the size limit.
   pos is always advanced even when the buffer is full, so the return
   value of vsnprintf reflects the true output length. */
#define EMIT(c)                                    \
    do {                                           \
        if (pos + 1 < size) buf[pos] = (char)(c); \
        pos++;                                     \
    } while (0)

static size_t
emit_str(char *buf, size_t size, size_t pos, const char *s,
         int width, bool left_align)
{
    if (!s)
        s = "(null)";

    size_t slen = 0;
    while (s[slen])
        slen++;

    int pad = (width > 0 && (size_t)width > slen) ? width - (int)slen : 0;

    if (!left_align)
        for (int i = 0; i < pad; i++)
            EMIT(' ');
    for (size_t i = 0; i < slen; i++)
        EMIT(s[i]);
    if (left_align)
        for (int i = 0; i < pad; i++)
            EMIT(' ');

    return pos;
}

static size_t
emit_uint(char *buf, size_t size, size_t pos, unsigned long long val,
          int base, bool upper, int width, bool zero_pad)
{
    char tmp[24];
    int  len = 0;
    const char *digits = upper ? "0123456789ABCDEF" : "0123456789abcdef";

    if (val == 0) {
        tmp[len++] = '0';
    }
    else {
        while (val) {
            tmp[len++] = digits[val % (unsigned)base];
            val /= (unsigned)base;
        }
    }

    char pad_char = zero_pad ? '0' : ' ';
    for (int i = len; i < width; i++)
        EMIT(pad_char);
    for (int i = len - 1; i >= 0; i--)
        EMIT(tmp[i]);

    return pos;
}

int
vsnprintf(char *buf, size_t size, const char *fmt, va_list args)
{
    if (!buf || size == 0)
        return 0;

    size_t pos = 0;

    while (*fmt) {
        if (*fmt != '%') {
            EMIT(*fmt++);
            continue;
        }
        fmt++; /* skip '%' */

        /* Flags */
        bool left_align = false;
        bool zero_pad   = false;
        bool has_plus   = false;
        for (;;) {
            if (*fmt == '-')      { left_align = true; fmt++; }
            else if (*fmt == '0') { zero_pad   = true; fmt++; }
            else if (*fmt == '+') { has_plus   = true; fmt++; }
            else break;
        }

        /* Width */
        int width = 0;
        while (*fmt >= '0' && *fmt <= '9')
            width = width * 10 + (*fmt++ - '0');

        /* Precision (accept, ignore) */
        if (*fmt == '.') {
            fmt++;
            while (*fmt >= '0' && *fmt <= '9')
                fmt++;
        }

        /* Length modifier */
        enum { LEN_INT, LEN_LONG, LEN_LLONG, LEN_SIZE } length = LEN_INT;
        if (*fmt == 'l') {
            fmt++;
            if (*fmt == 'l') { fmt++; length = LEN_LLONG; }
            else              { length = LEN_LONG; }
        }
        else if (*fmt == 'z') {
            fmt++;
            length = LEN_SIZE;
        }

        char spec = *fmt++;

        switch (spec) {
        case 'd':
        case 'i': {
            long long val;
            if (length == LEN_LLONG)      val = va_arg(args, long long);
            else if (length == LEN_LONG)  val = va_arg(args, long);
            else if (length == LEN_SIZE)  val = (long long)va_arg(args, size_t);
            else                          val = va_arg(args, int);
            if (val < 0)      { EMIT('-'); val = -val; }
            else if (has_plus){ EMIT('+'); }
            pos = emit_uint(buf, size, pos, (unsigned long long)val,
                            10, false, width, zero_pad);
            break;
        }
        case 'u': {
            unsigned long long val;
            if (length == LEN_LLONG)     val = va_arg(args, unsigned long long);
            else if (length == LEN_LONG) val = va_arg(args, unsigned long);
            else if (length == LEN_SIZE) val = va_arg(args, size_t);
            else                         val = va_arg(args, unsigned int);
            pos = emit_uint(buf, size, pos, val, 10, false, width, zero_pad);
            break;
        }
        case 'x':
        case 'X': {
            unsigned long long val;
            if (length == LEN_LLONG)     val = va_arg(args, unsigned long long);
            else if (length == LEN_LONG) val = va_arg(args, unsigned long);
            else if (length == LEN_SIZE) val = va_arg(args, size_t);
            else                         val = va_arg(args, unsigned int);
            pos = emit_uint(buf, size, pos, val, 16, spec == 'X', width, zero_pad);
            break;
        }
        case 'p': {
            uintptr_t val = (uintptr_t)va_arg(args, void *);
            EMIT('0'); EMIT('x');
            pos = emit_uint(buf, size, pos, (unsigned long long)val,
                            16, false, sizeof(void *) * 2, true);
            break;
        }
        case 's': {
            const char *s = va_arg(args, const char *);
            pos = emit_str(buf, size, pos, s, width, left_align);
            break;
        }
        case 'c': {
            EMIT((char)va_arg(args, int));
            break;
        }
        case '%':
            EMIT('%');
            break;
        default:
            EMIT('%');
            EMIT(spec);
            break;
        }
    }

    buf[pos < size ? pos : size - 1] = '\0';
    return (int)pos;
}

int
snprintf(char *buf, size_t size, const char *fmt, ...)
{
    va_list args;
    va_start(args, fmt);
    int result = vsnprintf(buf, size, fmt, args);
    va_end(args);
    return result;
}
