/* A program whose parts lie far apart, as Wine's loader is built: what is between them is free, as under
   the kernel. Linked with one place in memory and its part ".far" at 0x30000000 (build.sh). */
#include "programs/show.h"
#include <sys/mman.h>

__attribute__((section(".far"))) static volatile char far[16] = "far";

/* Whether nothing lies there. */
static int is_free(uintptr_t at, size_t length)
{
    int flags = MAP_PRIVATE | MAP_ANONYMOUS | MAP_NORESERVE | MAP_FIXED_NOREPLACE;
    void *mapped = mmap((void *)at, length, PROT_NONE, flags, -1, 0);
    if (mapped != (void *)at)
        return 0;
    munmap(mapped, length);
    return 1;
}

int main(void)
{
    HOLDS((uintptr_t)far == 0x30000000 && far[0] == 'f');
    HOLDS(is_free(0x10000000, 0x10000000));
    HOLDS(is_free(0x2ffff000, 0x1000));
    HOLDS(!is_free(0x30000000, 0x1000));
    /* A place that the program only wishes for is taken too. */
    void *mapped = mmap((void *)0x20000000, 4096, PROT_NONE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
    HOLDS(mapped == (void *)0x20000000);
    return 0;
}
