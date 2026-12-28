/* What a request costs: run it as the kernel runs it, and through the translator. */
#include <fcntl.h>
#include <pthread.h>
#include <stdio.h>
#include <sys/syscall.h>
#include <time.h>
#include <unistd.h>

enum { TIMES = 200000 };

static long long now(void)
{
    struct timespec time;
    clock_gettime(CLOCK_MONOTONIC, &time);
    return time.tv_sec * 1000000000LL + time.tv_nsec;
}

#define COST(what, code) do { \
    long long start = now(); \
    for (int i = 0; i < TIMES; i++) code; \
    printf("%-28s %6lld ns\n", what, (now() - start) / TIMES); \
} while (0)

int main(void)
{
    char byte[4096];
    struct timespec time;
    int file = open("/proc/self/exe", O_RDONLY);
    COST("the least request", syscall(SYS_getppid));
    COST("reading 4 KB of a file", pread(file, byte, sizeof byte, 0));
    COST("the clock", clock_gettime(CLOCK_MONOTONIC, &time));
    return 0;
}
