// Who holds a process's heap (T421): loaded in front of the C library (LD_PRELOAD), it keeps the
// call stack of a sample of the allocations that are still held, and of each large mapping made by
// the program itself, and writes them when asked. memory.py builds it, loads it and reads it.
//
//   gcc -O2 -shared -fPIC -o heap.so heap.c -lm
//   KIT_HEAP=/path LD_PRELOAD=heap.so PROGRAM     then make /path.PID.ask; /path.PID appears
//
// One allocation is sampled for each 32 KB asked for, at random, so that every byte has the same
// chance: a sample of n bytes stands for n / (1 - e^(-n / 32768)). Its own memory is one mapping,
// named by its first line, and in none of the figures.
#define _GNU_SOURCE
#include <errno.h>
#include <execinfo.h>
#include <math.h>
#include <pthread.h>
#include <stdatomic.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/syscall.h>
#include <unistd.h>

extern void *__libc_malloc(size_t), *__libc_calloc(size_t, size_t), *__libc_realloc(void *, size_t), *__libc_memalign(size_t, size_t);
extern void __libc_free(void *);

enum { EVERY = 32768, DEPTH = 48, HELD = 1 << 17, BUCKETS = 1 << 16, MAPS = 1 << 14 };
typedef struct { void *at; double stands; size_t size; int next, tid, depth; void *stack[DEPTH]; } Held;
typedef struct { void *at; size_t size; int depth; void *stack[DEPTH]; } Map;
static struct Kept {
  Held held[HELD];
  int bucket[BUCKETS];
  _Atomic uint32_t in[BUCKETS]; // how many samples a bucket has: a free that finds 0 takes no lock
  Map map[MAPS];
} *kept;
static int spare, used = 1, maps, lost; // entry 0 is none
static pthread_mutex_t lock = PTHREAD_MUTEX_INITIALIZER;
static __thread int64_t left __attribute__((tls_model("initial-exec")));
static __thread uint64_t seed __attribute__((tls_model("initial-exec")));
static __thread int inside __attribute__((tls_model("initial-exec")));

static unsigned bucket_of(void *p) { return ((uintptr_t)p >> 4) * 0x9E3779B97F4A7C15ull >> 48; }

static void next_sample(void) {
  if (!seed) seed = (uintptr_t)&seed ^ (uint64_t)syscall(SYS_gettid) << 32 | 1;
  seed ^= seed << 13, seed ^= seed >> 7, seed ^= seed << 17;
  left = (int64_t)(-log(((seed >> 11) + 1) * 0x1p-53) * EVERY) + 1;
}

static void *took(void *p, size_t n) {
  if (!kept || !p || inside || (left -= (int64_t)n) > 0) return p;
  inside = 1;
  int first = !seed;
  next_sample();
  if (!first) { // a thread's first allocation only starts its count
    void *stack[DEPTH];
    int depth = backtrace(stack, DEPTH);
    unsigned b = bucket_of(p);
    pthread_mutex_lock(&lock);
    int i = spare;
    if (i) spare = kept->held[i].next;
    else if (used < HELD) i = used++;
    if (i) {
      Held *h = &kept->held[i];
      *h = (Held){.at = p, .size = n, .stands = n / -expm1(-(double)n / EVERY), .next = kept->bucket[b], .tid = (int)syscall(SYS_gettid), .depth = depth};
      memcpy(h->stack, stack, depth * sizeof *stack);
      kept->bucket[b] = i;
      atomic_fetch_add(&kept->in[b], 1);
    } else lost++;
    pthread_mutex_unlock(&lock);
  }
  inside = 0;
  return p;
}

static void gave(void *p) {
  unsigned b;
  if (!kept || !p || !atomic_load(&kept->in[b = bucket_of(p)])) return;
  pthread_mutex_lock(&lock);
  for (int *at = &kept->bucket[b]; *at; at = &kept->held[*at].next) {
    int i = *at;
    if (kept->held[i].at != p) continue;
    *at = kept->held[i].next;
    kept->held[i].next = spare;
    spare = i;
    atomic_fetch_sub(&kept->in[b], 1);
    break;
  }
  pthread_mutex_unlock(&lock);
}

void *malloc(size_t n) { return took(__libc_malloc(n), n); }
void *calloc(size_t a, size_t b) { return took(__libc_calloc(a, b), a * b); }
void *realloc(void *p, size_t n) { gave(p); return took(__libc_realloc(p, n), n); }
void *memalign(size_t a, size_t n) { return took(__libc_memalign(a, n), n); }
void *aligned_alloc(size_t a, size_t n) { return memalign(a, n); }
int posix_memalign(void **p, size_t a, size_t n) { return (*p = memalign(a, n)) ? 0 : ENOMEM; }
void free(void *p) { gave(p); __libc_free(p); }

void *mmap(void *want, size_t n, int prot, int flags, int fd, off_t off) {
  void *p = (void *)syscall(SYS_mmap, want, n, prot, flags, fd, off);
  if (!kept || p == MAP_FAILED || !(flags & MAP_ANONYMOUS) || inside) return p;
  inside = 1;
  void *stack[DEPTH];
  int depth = backtrace(stack, DEPTH);
  pthread_mutex_lock(&lock);
  if (maps < MAPS) {
    Map *m = &kept->map[maps++];
    *m = (Map){.at = p, .size = n, .depth = depth};
    memcpy(m->stack, stack, depth * sizeof *stack);
  } else lost++;
  pthread_mutex_unlock(&lock);
  inside = 0;
  return p;
}
void *mmap64(void *want, size_t n, int prot, int flags, int fd, off_t off) { return mmap(want, n, prot, flags, fd, off); }

static void line(FILE *f, char kind, void *at, double size, int tid, int depth, void **stack) {
  fprintf(f, "%c %lx %.0f %d", kind, (unsigned long)at, size, tid);
  for (int i = 0; i < depth; i++) fprintf(f, " %lx", (unsigned long)stack[i]);
  fputc('\n', f);
}

static void *writer(void *path) {
  char ask[4096], out[4096], part[4096];
  inside = 1; // nothing of this thread's is counted
  snprintf(out, sizeof out, "%s.%d", (char *)path, getpid());
  snprintf(ask, sizeof ask, "%s.ask", out);
  snprintf(part, sizeof part, "%s.part", out);
  for (;; usleep(100000)) {
    if (access(ask, F_OK)) continue;
    FILE *f = fopen(part, "w");
    if (!f) continue;
    pthread_mutex_lock(&lock);
    fprintf(f, "own %lx %zu lost %d\n", (unsigned long)kept, sizeof *kept, lost);
    for (int b = 0; b < BUCKETS; b++)
      for (int i = kept->bucket[b]; i; i = kept->held[i].next) line(f, 'h', kept->held[i].at, kept->held[i].stands, kept->held[i].tid, kept->held[i].depth, kept->held[i].stack);
    for (int i = 0; i < maps; i++) line(f, 'm', kept->map[i].at, kept->map[i].size, 0, kept->map[i].depth, kept->map[i].stack);
    pthread_mutex_unlock(&lock);
    fclose(f);
    unlink(ask);
    rename(part, out);
  }
  return NULL;
}

__attribute__((constructor)) static void start(void) {
  char *path = getenv("KIT_HEAP");
  if (!path) return;
  void *stack[2];
  inside = 1;
  backtrace(stack, 2); // loads the unwinder now, and not inside an allocation
  struct Kept *k = (void *)syscall(SYS_mmap, NULL, sizeof *k, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS | MAP_NORESERVE, -1, 0);
  if (k == MAP_FAILED) _exit(99);
  pthread_t t;
  kept = k;
  pthread_create(&t, NULL, writer, path);
  pthread_detach(t);
  inside = 0;
}
