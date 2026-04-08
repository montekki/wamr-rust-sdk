#include "platform_api_extension.h"
#include "platform_api_vmcore.h"

extern int wamr_esp_hal_write(const uint8_t *buf, uint32_t len);

int
bh_platform_init(void)
{
    return 0;
}

void
bh_platform_destroy(void)
{}

void *
os_malloc(unsigned size)
{
    return malloc(size);
}

void *
os_realloc(void *ptr, unsigned size)
{
    return realloc(ptr, size);
}

void
os_free(void *ptr)
{
    free(ptr);
}

#define WAMR_PRINTF_BUF_SIZE 256

int
os_printf(const char *format, ...)
{
    va_list ap;
    va_start(ap, format);
    int len = os_vprintf(format, ap);
    va_end(ap);
    return len;
}

int
os_vprintf(const char *format, va_list ap)
{
    char buf[WAMR_PRINTF_BUF_SIZE];
    int len = vsnprintf(buf, sizeof(buf), format, ap);
    if (len > 0) {
        wamr_esp_hal_write((const uint8_t *)buf, (uint32_t)len);
    }
    return len;
}

uint64
os_time_get_boot_us(void)
{
    return 0;
}

uint64
os_time_thread_cputime_us(void)
{
    return 0;
}

int
os_usleep(uint32 usec)
{
    /* Busy-wait fallback; applications can override if a real timer is
     * available. The value 100 is a rough cycle-count guess. */
    volatile uint32 i;
    for (i = 0; i < usec * 100; i++) {
        (void)i;
    }
    return 0;
}

korp_tid
os_self_thread(void)
{
    return (korp_tid)0;
}

void
os_thread_jit_write_protect_np(bool enabled)
{
    (void)enabled;
}

int
os_mutex_init(korp_mutex *mutex)
{
    *mutex = 0;
    return 0;
}

int
os_mutex_destroy(korp_mutex *mutex)
{
    (void)mutex;
    return 0;
}

int
os_mutex_lock(korp_mutex *mutex)
{
    (void)mutex;
    return 0;
}

int
os_mutex_unlock(korp_mutex *mutex)
{
    (void)mutex;
    return 0;
}

int
os_recursive_mutex_init(korp_mutex *mutex)
{
    *mutex = 0;
    return 0;
}

int
os_cond_init(korp_cond *cond)
{
    *cond = 0;
    return 0;
}

int
os_cond_destroy(korp_cond *cond)
{
    (void)cond;
    return 0;
}

int
os_cond_wait(korp_cond *cond, korp_mutex *mutex)
{
    (void)cond;
    (void)mutex;
    return 0;
}

int
os_cond_reltimedwait(korp_cond *cond, korp_mutex *mutex, uint64 useconds)
{
    (void)cond;
    (void)mutex;
    (void)useconds;
    return 0;
}

int
os_cond_signal(korp_cond *cond)
{
    (void)cond;
    return 0;
}

int
os_cond_broadcast(korp_cond *cond)
{
    (void)cond;
    return 0;
}

int
os_rwlock_init(korp_rwlock *lock)
{
    *lock = 0;
    return 0;
}

int
os_rwlock_rdlock(korp_rwlock *lock)
{
    (void)lock;
    return 0;
}

int
os_rwlock_wrlock(korp_rwlock *lock)
{
    (void)lock;
    return 0;
}

int
os_rwlock_unlock(korp_rwlock *lock)
{
    (void)lock;
    return 0;
}

int
os_rwlock_destroy(korp_rwlock *lock)
{
    (void)lock;
    return 0;
}

static bool g_thread_env_inited = false;

int
os_thread_env_init(void)
{
    g_thread_env_inited = true;
    return 0;
}

void
os_thread_env_destroy(void)
{
    g_thread_env_inited = false;
}

bool
os_thread_env_inited(void)
{
    return g_thread_env_inited;
}

int
os_thread_create(korp_tid *p_tid, thread_start_routine_t start, void *arg,
                 unsigned int stack_size)
{
    (void)p_tid;
    (void)start;
    (void)arg;
    (void)stack_size;
    return -1;
}

int
os_thread_create_with_prio(korp_tid *p_tid, thread_start_routine_t start,
                           void *arg, unsigned int stack_size, int prio)
{
    (void)p_tid;
    (void)start;
    (void)arg;
    (void)stack_size;
    (void)prio;
    return -1;
}

int
os_thread_join(korp_tid thread, void **retval)
{
    (void)thread;
    (void)retval;
    return -1;
}

int
os_thread_detach(korp_tid thread)
{
    (void)thread;
    return 0;
}

void
os_thread_exit(void *retval)
{
    (void)retval;
}

int errno = 0;

void *
os_mmap(void *hint, size_t size, int prot, int flags, os_file_handle file)
{
    (void)hint;
    (void)prot;
    (void)flags;
    (void)file;

    if (size == 0 || size >= UINT32_MAX) {
        return NULL;
    }

    void *p = malloc(size);
    if (p) {
        memset(p, 0, size);
    }
    return p;
}

void
os_munmap(void *addr, size_t size)
{
    (void)size;
    free(addr);
}

int
os_mprotect(void *addr, size_t size, int prot)
{
    (void)addr;
    (void)size;
    (void)prot;
    return 0;
}

void *
os_mremap(void *old_addr, size_t old_size, size_t new_size)
{
    return os_mremap_slow(old_addr, old_size, new_size);
}

void
os_dcache_flush(void)
{}

void
os_icache_flush(void *start, size_t len)
{
    (void)start;
    (void)len;
}

void
wasm_trap_delete(void *trap)
{
    (void)trap;
}
