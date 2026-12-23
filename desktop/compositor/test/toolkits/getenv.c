/* Which environment variables a program asks for (T479): preloaded, it writes each
 * name given to getenv or secure_getenv to the file GETENV_LOG names, a line each.
 *   cc -shared -fPIC -o getenv.so getenv.c */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <fcntl.h>
#include <string.h>
#include <unistd.h>

static char *(*next)(const char *);
static int out = -2;

static char *ask(const char *name)
{
    if (!next)
        next = dlsym(RTLD_NEXT, "getenv");
    if (out == -2) {
        char *path = next("GETENV_LOG");
        out = path ? open(path, O_WRONLY | O_CREAT | O_APPEND | O_CLOEXEC, 0600) : -1;
    }
    size_t n = strlen(name);
    if (out >= 0 && n < 200) {
        char line[201];
        memcpy(line, name, n);
        line[n] = '\n';
        if (write(out, line, n + 1) < 0)
            out = -1;
    }
    return next(name);
}

char *getenv(const char *name) { return ask(name); }
char *secure_getenv(const char *name) { return ask(name); }
