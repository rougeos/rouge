/* T1683, a trial: what Writer's GTK 3 is told and what Writer asks of the clipboard, in order, on standard error.
   No header of GTK is needed: only pointers and the first fields of its events are read. */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <execinfo.h>
#include <stdarg.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>

static int depth;
static void *lib(const char *name) { return dlopen(name, RTLD_LAZY | RTLD_NOLOAD) ?: dlopen(name, RTLD_LAZY); }
static void *gtk(const char *s) { static void *l; if (!l) l = lib("libgtk-3.so.0"); return dlsym(l, s); }
static void *gdk(const char *s) { static void *l; if (!l) l = lib("libgdk-3.so.0"); return dlsym(l, s); }
static void say(const char *f, ...) {
  char b[900]; struct timespec t; clock_gettime(CLOCK_MONOTONIC, &t);
  int n = snprintf(b, sizeof b, "[%7ld.%03ld] SHIM %*s", (long)(t.tv_sec * 1000 + t.tv_nsec / 1000000) % 10000000, t.tv_nsec / 1000 % 1000, depth * 2, "");
  va_list a; va_start(a, f); n += vsnprintf(b + n, sizeof b - n - 2, f, a); va_end(a);
  if (n > (int)sizeof b - 2) n = sizeof b - 2;
  b[n++] = '\n'; (void)!write(2, b, n);
}
static const char *atom(void *a) { static char *(*f)(void *); if (!f) f = gdk("gdk_atom_name"); return a ? f(a) : "none"; }
static void who(void) {
  void *p[40]; int n = backtrace(p, 40); char **s = backtrace_symbols(p, n); char line[800]; int k = 0;
  for (int i = 2; i < n && k < 560; i++) {
    char *o = strchr(s[i], '('), *e = o ? strpbrk(o, "+)") : 0, *b = strrchr(s[i], '/');
    if (!o || !e || e == o + 1) continue;
    if (b > o) b = 0;
    if (!strstr(s[i], "libsw") && !strstr(s[i], "libvcl") && !strstr(s[i], "libsfx") && !strstr(s[i], "libgtk") && !strstr(s[i], "libsvx")) continue;
    k += snprintf(line + k, sizeof line - k, " < %.*s", (int)(e - o - 1 > 70 ? 70 : e - o - 1), o + 1);
  }
  line[k] = 0; say("  by%s", line); free(s);
}

typedef void (*Handler)(void *, void *);
static Handler real_handler;
static void handler(void *e, void *data) {
  int type = *(int *)e; char *p = e; const char *name = 0; char more[200] = "";
  switch (type) {
    case 4: name = "BUTTON_PRESS"; break;
    case 7: name = "BUTTON_RELEASE"; break;
    case 8: name = "KEY_PRESS"; break;
    case 12: name = "FOCUS_CHANGE"; snprintf(more, sizeof more, *(int16_t *)(p + 18) ? "in" : "out"); break;
    case 17: name = "SELECTION_CLEAR"; break;
    case 18: name = "SELECTION_REQUEST"; break;
    case 19: name = "SELECTION_NOTIFY"; snprintf(more, sizeof more, "%s, %s", atom(*(void **)(p + 32)), *(void **)(p + 40) ? "with its data" : "EMPTY"); break;
    case 34: name = "OWNER_CHANGE"; snprintf(more, sizeof more, "%s", atom(*(void **)(p + 40))); break;
    case 35: name = "GRAB_BROKEN"; break;
  }
  if (name) say("event %s %s {", name, more);
  depth++; real_handler(e, data); depth--;
  if (name) say("} %s", name);
}
void gdk_event_handler_set(Handler f, void *data, void *notify) {
  void (*r)(Handler, void *, void *) = gdk("gdk_event_handler_set");
  if (f) { real_handler = f; r(handler, data, notify); } else r(f, data, notify);
}
void *gtk_clipboard_wait_for_contents(void *c, void *target) {
  void *(*r)(void *, void *) = gtk("gtk_clipboard_wait_for_contents"); int (*len)(void *) = gtk("gtk_selection_data_get_length");
  say("wait_for_contents %s {", atom(target)); who(); depth++; void *d = r(c, target); depth--;
  say("} wait_for_contents %s: %d bytes", atom(target), d ? len(d) : -1); return d;
}
char *gtk_clipboard_wait_for_text(void *c) {
  char *(*r)(void *) = gtk("gtk_clipboard_wait_for_text");
  say("wait_for_text {"); who(); depth++; char *t = r(c); depth--;
  say("} wait_for_text: %.60s", t ? t : "NOTHING"); return t;
}
int gtk_clipboard_wait_for_targets(void *c, void ***targets, int *n) {
  int (*r)(void *, void ***, int *) = gtk("gtk_clipboard_wait_for_targets");
  say("wait_for_targets {"); who(); depth++; int ok = r(c, targets, n); depth--;
  char b[400] = ""; int k = 0; for (int i = 0; ok && i < *n && k < 330; i++) k += snprintf(b + k, sizeof b - k, " %.60s", atom((*targets)[i]));
  say("} wait_for_targets: %s, %d:%s", ok ? "yes" : "NO", ok ? *n : 0, b); return ok;
}
void gtk_clipboard_clear(void *c) { void (*r)(void *) = gtk("gtk_clipboard_clear"); say("clipboard_clear"); r(c); }
int gtk_clipboard_set_with_data(void *c, void *t, unsigned n, void *g, void *l, void *d) {
  int (*r)(void *, void *, unsigned, void *, void *, void *) = gtk("gtk_clipboard_set_with_data"); say("set_with_data, %u types", n); return r(c, t, n, g, l, d);
}
