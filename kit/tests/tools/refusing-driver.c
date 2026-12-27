/* A Vulkan driver for one check (packages/components/test/graphics_drivers.py, T1887), shaped as
 * a card's driver on a computer without the card: it refuses the loader, which then closes it.
 * While loaded it has a fork handler that reads a page of its own, and as it is closed it gives the
 * page back and only later is gone, so that a program started meanwhile crashes. It says on standard
 * error each time it is asked and closed, and whether the loader's switch is in the environment. */
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/mman.h>
#include <time.h>
#include <unistd.h>

static volatile char *page;

static void before_fork(void) { (void)*page; }

__attribute__((constructor)) static void opened(void) {
  page = mmap(0, 4096, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
  pthread_atfork(before_fork, 0, 0);
}

__attribute__((destructor)) static void closed(void) {
  fprintf(stderr, "refusing-driver: closed\n");
  munmap((void *)page, 4096);
  struct timespec wait = {0, 200 * 1000 * 1000};
  nanosleep(&wait, 0);
}

__attribute__((visibility("default"))) int vk_icdNegotiateLoaderICDInterfaceVersion(unsigned *version) {
  (void)version;
  const char *s = getenv("VK_LOADER_DISABLE_DYNAMIC_LIBRARY_UNLOADING");
  fprintf(stderr, "refusing-driver: asked, switch %s\n", s ? s : "unset");
  return -9; /* VK_ERROR_INCOMPATIBLE_DRIVER */
}
