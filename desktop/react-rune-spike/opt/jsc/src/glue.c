// JavaScriptCore (Fedora's javascriptcoregtk-6.0, GObject API) for the jsc-rune host: one
// context on the JavaScript thread, three native functions, script evaluation and the tick.
// JavaScriptCore runs pending promise jobs when the outermost call into it returns.
#include <jsc/jsc.h>
#include <stdio.h>

// Implemented in Rust (opt/jsc/src/main.rs).
extern char *rr_jsc_call(const char *name, const char *args_json);
extern void rr_jsc_free(char *s);
extern double rr_jsc_apply(const char *batch);
extern double rr_jsc_now(void);

static JSCContext *ctx;

static char *host_call(const char *name, const char *args, gpointer ud) {
  (void)ud;
  char *r = rr_jsc_call(name, args);
  char *out = g_strdup(r ? r : "null");
  rr_jsc_free(r);
  return out;  // adopted by JavaScriptCore
}
static double host_apply(const char *batch, gpointer ud) { (void)ud; return rr_jsc_apply(batch); }
static double host_now(gpointer ud) { (void)ud; return rr_jsc_now(); }

static int report(const char *where) {
  JSCException *e = jsc_context_get_exception(ctx);
  if (!e) return 0;
  char *s = jsc_exception_report(e);
  fprintf(stderr, "%s: %s\n", where, s);
  g_free(s);
  jsc_context_clear_exception(ctx);
  return 1;
}

int rr_jsc_init(void) {
  ctx = jsc_context_new();
  JSCValue *g = jsc_context_get_global_object(ctx);
  JSCValue *f;
  f = jsc_value_new_function(ctx, "__hostCall", G_CALLBACK(host_call), NULL, NULL, G_TYPE_STRING, 2, G_TYPE_STRING, G_TYPE_STRING);
  jsc_value_object_set_property(g, "__hostCall", f);
  g_object_unref(f);
  f = jsc_value_new_function(ctx, "__hostApply", G_CALLBACK(host_apply), NULL, NULL, G_TYPE_DOUBLE, 1, G_TYPE_STRING);
  jsc_value_object_set_property(g, "__hostApply", f);
  g_object_unref(f);
  f = jsc_value_new_function(ctx, "__hostNow", G_CALLBACK(host_now), NULL, NULL, G_TYPE_DOUBLE, 0);
  jsc_value_object_set_property(g, "__hostNow", f);
  g_object_unref(f);
  g_object_unref(g);
  return 0;
}

int rr_jsc_eval(const char *code, long len, const char *uri) {
  JSCValue *v = jsc_context_evaluate_with_source_uri(ctx, code, len, uri, 1);
  if (v) g_object_unref(v);
  return report(uri);
}

// Delivers what arrived (a JSON array [events, lines, watches]) and returns the delay to the next
// timer in ms, or -1.
double rr_jsc_tick(const char *msgs_json) {
  JSCValue *g = jsc_context_get_global_object(ctx);
  JSCValue *r = jsc_value_object_invoke_method(g, "__hostTickJson", G_TYPE_STRING, msgs_json, G_TYPE_NONE);
  double next = -1;
  if (r) { next = jsc_value_to_double(r); g_object_unref(r); }
  report("tick");
  g_object_unref(g);
  return next;
}

// The GObject API has no call to force a collection.
void rr_jsc_gc(void) {}
