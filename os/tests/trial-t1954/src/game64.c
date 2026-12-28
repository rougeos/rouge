/* A 64-bit "game": game64 exit N | term | leave FILE */
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
static void bye(int s) { (void)s; _exit(7); }
int main(int c, char **v) {
  (void)c; printf("  game: %zu-bit, pid is not 1: %d, argument \"%s\"\n", sizeof(long) * 8, getpid() != 1, v[1]); fflush(stdout);
  if (!strcmp(v[1], "exit")) return atoi(v[2]);
  if (!strcmp(v[1], "term")) { signal(SIGTERM, bye); for (;;) pause(); }
  if (!strcmp(v[1], "leave")) { if (!fork()) { if (!fork()) { usleep(400000); FILE *f = fopen(v[2], "w"); fputs("late", f); fclose(f); _exit(3); } _exit(0); } return 42; }
  return 1;
}
