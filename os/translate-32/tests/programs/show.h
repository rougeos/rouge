/* A test program shows what its requests answer, one line each. The same program runs twice: as the
   kernel runs 32-bit programs, and through the translator. Both must show the same. So nothing is shown
   that differs from run to run, such as a time or an address. */
#define _GNU_SOURCE
#include <errno.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/syscall.h>
#include <unistd.h>

/* The request's answer, or its error. */
#define SHOW(request) show(#request, (long)(request))
/* Any number. */
#define NUMBER(name, number) printf("%s: %lld\n", name, (long long)(number))
/* That something holds. */
#define HOLDS(what) printf("%s: %s\n", #what, (what) ? "yes" : "NO")

/* The C library would take room for what is shown from the heap, at a moment of its own. */
static __attribute__((constructor)) void begin(void)
{
    static char room[4096];
    setvbuf(stdout, room, _IOLBF, sizeof room);
}

static inline long show(const char *name, long answer)
{
    if (answer == -1)
        printf("%s: %s\n", name, strerrorname_np(errno));
    else
        printf("%s: %ld\n", name, answer);
    fflush(stdout);
    return answer;
}

/* Only whether it went well: the answer itself differs from run to run. */
#define WORKS(request) ({ \
    long answer_ = (long)(request); \
    printf("%s: %s\n", #request, answer_ == -1 ? strerrorname_np(errno) : "works"); \
    fflush(stdout); \
    answer_; })
