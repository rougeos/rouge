/* The 32-bit test program. t32 hello | starter PROG ARGS | threads | signals | storm | raw | gs | bench | spawn N PROG ARGS | drm DEV */
#define _GNU_SOURCE
#define _FILE_OFFSET_BITS 64
#include <errno.h>
#include <fcntl.h>
#include <math.h>
#include <pthread.h>
#include <setjmp.h>
#include <signal.h>
#include <spawn.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ioctl.h>
#include <sys/mman.h>
#include <sys/prctl.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include <sys/time.h>
#include <sys/utsname.h>
#include <sys/wait.h>
#include <time.h>
#include <ucontext.h>
#include <unistd.h>
#ifndef __i386__
#define REG_EIP REG_RIP
#define REG_EAX REG_RAX
#endif
extern char **environ;
static __thread int tls_a = 11; static __thread char tls_b[4000];
static int bad; static const char *what;
#define CHECK(x, ...) do { if (!(x)) { bad++; printf("  FAILED %s: %s (line %d, errno %d)\n", what, #x, __LINE__, errno); } } while (0)
static double now(void) { struct timespec t; clock_gettime(CLOCK_MONOTONIC, &t); return t.tv_sec + t.tv_nsec / 1e9; }

static int hello(void) {
  struct utsname u; uname(&u); struct stat st; stat("/etc/passwd", &st); char *p = malloc(50 << 20); memset(p, 1, 50 << 20);
  FILE *f = fopen("/proc/self/exe", "r"); char l[256] = {0}; ssize_t n = readlink("/proc/self/exe", l, 255); if (f) fclose(f);
  printf("hello from a %zu-bit program (%s), /etc/passwd %lld bytes, exe %s\n", sizeof(void *) * 8, u.machine, (long long)st.st_size, n > 0 ? strrchr(l, '/') + 1 : "?");
  what = "hello"; CHECK(tls_a == 11); CHECK(sizeof(void *) == 4); CHECK(st.st_size > 10); free(p);
  time_t t = time(0); struct timespec q = {0, 1000000}; CHECK(nanosleep(&q, 0) == 0); CHECK(t > 1700000000);
  return bad;
}
/* ---- a starter: the program it starts, that program's children, the signals ---- */
static volatile pid_t kid; static void forward(int s) { if (kid > 0) kill(kid, s); }
static int starter(char **v) {
  prctl(PR_SET_CHILD_SUBREAPER, 1, 0, 0, 0); struct sigaction a = {.sa_handler = forward}; sigaction(SIGTERM, &a, 0); sigaction(SIGINT, &a, 0);
  if (!(kid = fork())) { execvp(v[0], v); perror("exec"); _exit(127); }
  int st, res = 0, others = 0; pid_t p; while ((p = wait(&st)) > 0 || errno == EINTR) { if (p <= 0) continue; if (p == kid) res = WIFSIGNALED(st) ? 128 + WTERMSIG(st) : WEXITSTATUS(st); else others++; }
  printf("  starter: the game ended with %d, %d more of its processes ended here\n", res, others); return res;
}
/* ---- threads ---- */
static pthread_mutex_t mu = PTHREAD_MUTEX_INITIALIZER; static pthread_cond_t cv = PTHREAD_COND_INITIALIZER; static int shared, turn;
static void *worker(void *arg) {
  int id = (intptr_t)arg; what = "threads"; CHECK(tls_a == 11); CHECK(tls_b[3999] == 0); tls_a = id; tls_b[3999] = id; double x = id;
  for (int i = 0; i < 2000; i++) { pthread_mutex_lock(&mu); shared++; pthread_mutex_unlock(&mu); x = sqrt(x * x + 1); free(malloc(1000 + i)); }
  CHECK(tls_a == id && tls_b[3999] == (char)id); return (void *)(intptr_t)(id * 2);
}
static void *ping(void *arg) { int me = (intptr_t)arg; for (int i = 0; i < 5000; i++) { pthread_mutex_lock(&mu); while (turn != me) pthread_cond_wait(&cv, &mu); turn = !me; pthread_cond_broadcast(&cv); pthread_mutex_unlock(&mu); } return 0; }
static void *sleeper(void *arg) { (void)arg; for (;;) sleep(100); return 0; }
static int threads(void) {
  pthread_t t[16]; what = "threads"; double t0 = now();
  for (int r = 0; r < 20; r++) { for (int i = 0; i < 16; i++) CHECK(pthread_create(t + i, 0, worker, (void *)(intptr_t)(i + 1)) == 0); for (int i = 0; i < 16; i++) { void *x; pthread_join(t[i], &x); CHECK(x == (void *)(intptr_t)(2 * (i + 1))); } }
  CHECK(shared == 20 * 16 * 2000); double t1 = now();
  pthread_create(t, 0, ping, (void *)0); pthread_create(t + 1, 0, ping, (void *)1); pthread_join(t[0], 0); pthread_join(t[1], 0); double t2 = now();
  pthread_create(t, 0, sleeper, 0); usleep(20000); CHECK(pthread_cancel(t[0]) == 0); void *x; pthread_join(t[0], &x); CHECK(x == PTHREAD_CANCELED);
  struct timespec to; clock_gettime(CLOCK_REALTIME, &to); to.tv_nsec += 20000000; if (to.tv_nsec > 999999999) to.tv_nsec -= 1000000000, to.tv_sec++; pthread_mutex_lock(&mu); CHECK(pthread_cond_timedwait(&cv, &mu, &to) == ETIMEDOUT); pthread_mutex_unlock(&mu);
  printf("threads: %d faults; 320 threads %.0f ms, 10000 hand-overs %.0f ms\n", bad, (t1 - t0) * 1e3, (t2 - t1) * 1e3); return bad;
}
/* ---- signals ---- */
static volatile int hits, got_value; static sigjmp_buf jb; static volatile uintptr_t fault_at, on_stack; static char altst[65536];
static void h_count(int s) { (void)s; hits++; }
static void h_info(int s, siginfo_t *i, void *u) { (void)s; (void)u; hits++; got_value = i->si_value.sival_int; CHECK(i->si_pid == getpid()); }
static void h_segv(int s, siginfo_t *i, void *u) { (void)s; (void)u; int here; fault_at = (uintptr_t)i->si_addr; on_stack = (uintptr_t)&here; siglongjmp(jb, 1); }
static void h_skip(int s, siginfo_t *i, void *u) { (void)s; (void)i; ucontext_t *c = u; c->uc_mcontext.gregs[REG_EIP] += 2; c->uc_mcontext.gregs[REG_EAX] = 77; }
static void h_kid(int s, siginfo_t *i, void *u) { (void)s; (void)u; if (i->si_code == CLD_EXITED) got_value = i->si_status; hits++; }
static void act(int s, void (*h)(int), void (*i)(int, siginfo_t *, void *), int fl) { struct sigaction a = {0}; if (i) a.sa_sigaction = i, fl |= SA_SIGINFO; else a.sa_handler = h; a.sa_flags = fl; sigaction(s, &a, 0); }
static pthread_t main_t; static int pfd[2];
static void *poke(void *a) { (void)a; usleep(50000); pthread_kill(main_t, SIGUSR1); usleep(50000); if (write(pfd[1], "x", 1) != 1) abort(); return 0; }
static __attribute__((noinline, optimize("O0"))) int deep(int n) { volatile char b[4096]; b[17] = n; b[5] = n; return b[17] + deep(n + 1) + b[5]; }
static int signals(void) {
  what = "signals"; act(SIGUSR1, h_count, 0, 0); raise(SIGUSR1); CHECK(hits == 1);
  act(SIGUSR2, 0, h_info, 0); hits = 0; sigqueue(getpid(), SIGUSR2, (union sigval){.sival_int = 4242}); CHECK(hits == 1 && got_value == 4242);
  sigset_t m, o, p; sigemptyset(&m); sigaddset(&m, SIGUSR1); sigprocmask(SIG_BLOCK, &m, &o); hits = 0; raise(SIGUSR1); CHECK(hits == 0); sigpending(&p); CHECK(sigismember(&p, SIGUSR1)); errno = 0; CHECK(sigsuspend(&o) == -1 && errno == EINTR); CHECK(hits == 1); sigprocmask(SIG_SETMASK, &o, 0);
  main_t = pthread_self(); pthread_t t; char c; if (pipe(pfd)) return 1;
  hits = 0; pthread_create(&t, 0, poke, 0); errno = 0; CHECK(read(pfd[0], &c, 1) == -1 && errno == EINTR); CHECK(hits == 1); pthread_join(t, 0); CHECK(read(pfd[0], &c, 1) == 1);
  act(SIGUSR1, h_count, 0, SA_RESTART); hits = 0; pthread_create(&t, 0, poke, 0); CHECK(read(pfd[0], &c, 1) == 1); CHECK(hits == 1); pthread_join(t, 0);
  stack_t ss = {.ss_sp = altst, .ss_size = sizeof altst}; sigaltstack(&ss, 0); act(SIGSEGV, 0, h_segv, SA_ONSTACK);
  if (!sigsetjmp(jb, 1)) { *(volatile int *)0x1234 = 1; CHECK(0); } CHECK(fault_at == 0x1234); CHECK(on_stack >= (uintptr_t)altst && on_stack < (uintptr_t)altst + sizeof altst);
  fault_at = 0; if (!sigsetjmp(jb, 1)) deep(1); CHECK(fault_at != 0);                       /* the stack runs out */
  act(SIGILL, 0, h_skip, 0); int v = 0; __asm__ volatile("ud2" : "=a"(v)::"memory"); CHECK(v == 77);
  act(SIGCHLD, 0, h_kid, 0); hits = 0; pid_t k = fork(); if (!k) _exit(9); while (!hits) usleep(1000); int st; CHECK(waitpid(k, &st, 0) == k && WEXITSTATUS(st) == 9); CHECK(got_value == 9);
  errno = 0; CHECK(read(-1, &c, 1) == -1 && errno == EBADF); errno = 0; CHECK(stat((char *)0x10, &(struct stat){0}) == -1 && errno == EFAULT); errno = 0; CHECK(syscall(SYS_clock_gettime, 1, 0x10) == -1 && errno == EFAULT);
  if (!(k = fork())) { signal(SIGSEGV, SIG_DFL); *(volatile int *)8 = 1; _exit(0); } waitpid(k, &st, 0); CHECK(WIFSIGNALED(st) && WTERMSIG(st) == SIGSEGV);
  printf("signals: %d faults\n", bad); return bad;
}
/* many signals into arithmetic, requests, and pipes: no result may change */
static int storm(void) {
  what = "storm"; act(SIGALRM, h_count, 0, SA_RESTART); struct itimerval it = {{0, 50}, {0, 50}}; hits = 0; if (pipe(pfd)) return 1; double t0 = now(), ref = 0; long n = 0, calls = 0; pid_t me = getppid(), k;
  if (!(k = fork())) { char b[512]; long s = 0, r; close(pfd[1]); while ((r = read(pfd[0], b, sizeof b)) > 0) for (long i = 0; i < r; i++) s += b[i]; _exit(s & 127); }
  close(pfd[0]); long sum = 0; setitimer(ITIMER_REAL, &it, 0);
  while (now() - t0 < 3) {
    double x = 0; float y = 1; unsigned h = 1; for (int i = 1; i < 3000; i++) { x += 1.0 / i; y = y * 1.0001f + 0.5f; h = h * 31 + i; } volatile double z = x + y + h; if (!n++) ref = z; CHECK(z == ref);
    for (int i = 0; i < 50; i++, calls++) CHECK(getppid() == me); char b[512]; memset(b, n, 512); CHECK(write(pfd[1], b, 512) == 512); sum += 512 * (char)n;
    struct stat st; CHECK(fstat(pfd[1], &st) == 0 && S_ISFIFO(st.st_mode));
    if (n % 100 == 0) { void *p = mmap(0, 65536, 3, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0); CHECK(p != MAP_FAILED); munmap(p, 65536); }
    if (bad > 5) break; }
  it = (struct itimerval){0}; setitimer(ITIMER_REAL, &it, 0); close(pfd[1]); int s; while (waitpid(k, &s, 0) < 0) ; CHECK(WEXITSTATUS(s) == (sum & 127));
  printf("storm: %d faults; %d signals, %ld rounds of arithmetic, %ld requests in 3 s\n", bad, hits, n, calls); return bad;
}
static int raw80(int nr) { int r; __asm__ volatile("int $0x80" : "=a"(r) : "a"(nr), "b"(0) : "memory", "cc"); return r; }
static int fast(int nr) { int r; __asm__ volatile("call *%%gs:0x10" : "=a"(r) : "a"(nr) : "memory", "cc"); return r; }
#define TIME(name, N, x) do { double b_ = 1e9; for (int k_ = 0; k_ < 5; k_++) { double t_ = now(); for (int i = 0; i < N; i++) { x; } t_ = (now() - t_) / N * 1e9; if (t_ < b_) b_ = t_; } printf("  %-34s %8.0f ns\n", name, b_); } while (0)
static int bench(void) {
  int z = open("/dev/null", O_WRONLY); struct stat st; char c = 0; struct timespec q;
#ifdef __i386__
  TIME("getppid, vDSO address", 200000, fast(64)); TIME("getppid, int 0x80", 100000, raw80(64));
#else
  TIME("getppid", 200000, syscall(SYS_getppid));
#endif
  TIME("write 1 byte to /dev/null", 200000, if (write(z, &c, 1)) {}); TIME("stat /etc/passwd", 100000, stat("/etc/passwd", &st)); TIME("clock_gettime (libc)", 200000, clock_gettime(CLOCK_MONOTONIC, &q));
  TIME("mmap+munmap 64 KB", 50000, munmap(mmap(0, 65536, 3, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0), 65536)); return 0;
}
static int spawn(int n, char **v) { double best = 1e9, sum = 0; for (int i = 0; i < n; i++) { double t = now(); pid_t p; int s; if (posix_spawnp(&p, v[0], 0, 0, v, environ)) { perror(v[0]); return 1; } waitpid(p, &s, 0); if (s) { printf("  status %x\n", s); return 1; } t = now() - t; sum += t; if (t < best) best = t; } printf("%.3f ms at best, %.3f ms on average of %d\n", best * 1e3, sum / n * 1e3, n); return 0; }
static int drm(const char *dev) {
  struct { int major, minor, patch; size_t nl; char *name; size_t dl; char *date; size_t el; char *desc; } v = {0}; char a[32] = {0}, b[32] = {0}, c[64] = {0}; v.nl = 31; v.name = a; v.dl = 31; v.date = b; v.el = 63; v.desc = c;
  int f = open(dev, O_RDWR); if (f < 0) { perror(dev); return 1; } int r = ioctl(f, _IOC(3, 'd', 0, sizeof v), &v); struct { uint32_t h, w, bpp, fl, handle, pitch; uint64_t size; } d = {600, 800, 32, 0, 0, 0, 0}; int r2 = ioctl(f, _IOC(3, 'd', 0xb2, 32), &d);
  struct { uint32_t handle, pad; uint64_t off; } m = {d.handle, 0, 0}; int r3 = ioctl(f, _IOC(3, 'd', 0xb3, 16), &m); int *p = mmap64(0, d.size, 3, MAP_SHARED, f, m.off); if (p != MAP_FAILED) { p[0] = 5; p[d.size / 4 - 1] = 6; }
  printf("drm: version answer %d, driver \"%s\" %d.%d \"%s\"; buffer %d of %llu bytes, map %d, written %s (offset %llx)\n", r, a, v.major, v.minor, c, r2, (unsigned long long)d.size, r3, p != MAP_FAILED && p[0] == 5 ? "yes" : "no", (unsigned long long)m.off); return r;
}
int main(int c, char **v) {
  setvbuf(stdout, 0, _IOLBF, 0);
  if (c < 2 || !strcmp(v[1], "hello")) return hello();
  if (!strcmp(v[1], "null")) return 0;
  if (!strcmp(v[1], "starter")) return starter(v + 2);
  if (!strcmp(v[1], "threads")) return threads();
  if (!strcmp(v[1], "signals")) return signals();
  if (!strcmp(v[1], "storm")) return storm();
  if (!strcmp(v[1], "raw")) { printf("int 0x80 getpid says %s\n", raw80(20) == getpid() ? "the right number" : "a wrong number"); return 0; }
  if (!strcmp(v[1], "bench")) return bench();
  if (!strcmp(v[1], "spawn")) return spawn(atoi(v[2]), v + 3);
  if (!strcmp(v[1], "drm")) return drm(v[2]);
  return 2;
}
