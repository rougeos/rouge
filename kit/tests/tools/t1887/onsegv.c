/* T1887, a trial's tool: LD_PRELOADed into node. On a fatal signal it starts gdb on its own
 * process (no core is needed, which the job's container cannot have) and then dies by the same
 * signal. Later handlers for these signals are refused, or Node would reset ours at its start. */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/prctl.h>
#include <sys/syscall.h>
#include <sys/wait.h>
#include <ucontext.h>
#include <unistd.h>

static int (*real_sigaction)(int, const struct sigaction *, struct sigaction *);
static const char *dumper;
static char **saved_env;
extern char **environ;

static int ours(int sig) { return sig == SIGSEGV || sig == SIGBUS || sig == SIGABRT || sig == SIGILL || sig == SIGFPE; }

static void on_fatal(int sig, siginfo_t *si, void *uc) {
  static volatile int once;
  if (__sync_lock_test_and_set(&once, 1)) for (;;) pause();
  char pid[16], tid[16], line[200];
  snprintf(pid, sizeof pid, "%d", getpid());
  snprintf(tid, sizeof tid, "%ld", syscall(SYS_gettid));
  void *pc = 0;
#ifdef __x86_64__
  pc = (void *)((ucontext_t *)uc)->uc_mcontext.gregs[REG_RIP];
#endif
  int n = snprintf(line, sizeof line, "t1887: signal %d code %d address %p pc %p pid %s tid %s\n", sig, si->si_code, si->si_addr, pc, pid, tid);
  if (write(2, line, n) < 0) {}
  prctl(PR_SET_PTRACER, PR_SET_PTRACER_ANY, 0, 0, 0);
  long child = syscall(SYS_clone, SIGCHLD, 0, 0, 0, 0);
  if (child == 0) {
    char *argv[] = {(char *)dumper, pid, tid, line, 0};
    execve(dumper, argv, saved_env);
    _exit(127);
  }
  if (child > 0) waitpid(child, 0, 0);
  struct sigaction dfl;
  memset(&dfl, 0, sizeof dfl);
  dfl.sa_handler = SIG_DFL;
  real_sigaction(sig, &dfl, 0);
  syscall(SYS_tgkill, getpid(), syscall(SYS_gettid), sig);
}

int sigaction(int sig, const struct sigaction *act, struct sigaction *old) {
  if (!real_sigaction) real_sigaction = dlsym(RTLD_NEXT, "sigaction");
  if (dumper && act && ours(sig)) {
    if (old) real_sigaction(sig, 0, old);
    return 0;
  }
  return real_sigaction(sig, act, old);
}

__attribute__((constructor)) static void start(void) {
  real_sigaction = dlsym(RTLD_NEXT, "sigaction");
  const char *d = getenv("T1887_DUMPER");
  if (!d) return;
  int n = 0, k = 0;
  while (environ[n]) n++;
  saved_env = calloc(n + 1, sizeof *saved_env);
  for (int i = 0; i < n; i++)
    if (strncmp(environ[i], "LD_PRELOAD=", 11)) saved_env[k++] = strdup(environ[i]);
  struct sigaction sa;
  memset(&sa, 0, sizeof sa);
  sa.sa_sigaction = on_fatal;
  sa.sa_flags = SA_SIGINFO | SA_ONSTACK;
  int sigs[] = {SIGSEGV, SIGBUS, SIGABRT, SIGILL, SIGFPE};
  for (int i = 0; i < 5; i++) real_sigaction(sigs[i], &sa, 0);
  dumper = strdup(d);
}
