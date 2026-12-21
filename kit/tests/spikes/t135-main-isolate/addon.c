// Throwaway spike (T135): the cost of calling a small JavaScript function from native code on
// Node's main thread, while that thread is held inside a native call, as the framework's drawing
// loop holds it (`run` in crates/node-host). Not part of the framework; removed after measuring.
//
// run(fn, seconds, hz, perFrame, shared) calls fn(x, y) perFrame times every 1/hz s (hz 0: back
// to back) for `seconds` (or, with hz 0, seconds * 1e5 calls), each inside its own handle scope,
// and reads the two numbers it gives back: from the array it returns, or, when `shared` is a
// Float64Array, from that array's memory. Returns each call's duration in ns.

#include <node_api.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

static double now_ns(void) {
  struct timespec t;
  clock_gettime(CLOCK_MONOTONIC, &t);
  return (double)t.tv_sec * 1e9 + (double)t.tv_nsec;
}

static double errors = 0, sink = 0;

static napi_value Run(napi_env env, napi_callback_info info) {
  size_t argc = 5;
  napi_value argv[5];
  napi_get_cb_info(env, info, &argc, argv, NULL, NULL);
  double secs, hz, per;
  napi_get_value_double(env, argv[1], &secs);
  napi_get_value_double(env, argv[2], &hz);
  napi_get_value_double(env, argv[3], &per);
  double *shared = NULL;
  bool is_ta = false;
  if (argc > 4) napi_is_typedarray(env, argv[4], &is_ta);
  if (is_ta) {
    napi_typedarray_type tt;
    size_t len, off;
    void *data;
    napi_value ab;
    napi_get_typedarray_info(env, argv[4], &tt, &len, &data, &ab, &off);
    shared = (double *)data;
  }
  size_t max = hz > 0 ? (size_t)(secs * hz * per) : (size_t)(secs * 1e5);
  double *d = malloc(max * sizeof(double));
  napi_value global;
  napi_get_global(env, &global);
  errors = 0;
  double x = 0, y = 0;
  struct timespec next;
  clock_gettime(CLOCK_MONOTONIC, &next);
  size_t n = 0;
  while (n < max) {
    if (hz > 0) {
      long step = (long)(1e9 / hz);
      next.tv_nsec += step;
      while (next.tv_nsec >= 1000000000L) { next.tv_nsec -= 1000000000L; next.tv_sec += 1; }
      clock_nanosleep(CLOCK_MONOTONIC, TIMER_ABSTIME, &next, NULL);
    }
    for (int k = 0; k < (int)per && n < max; k++) {
      x += 1.7; y += 0.9;
      if (x > 1000) x = -200;
      if (y > 1000) y = -200;
      double t0 = now_ns();
      napi_handle_scope scope;
      napi_open_handle_scope(env, &scope);
      napi_value a[2], r;
      napi_create_double(env, x, &a[0]);
      napi_create_double(env, y, &a[1]);
      napi_status st = napi_call_function(env, global, argv[0], 2, a, &r);
      if (st != napi_ok) {
        napi_value e;
        napi_get_and_clear_last_exception(env, &e);
        errors += 1;
      } else if (shared) {
        sink += shared[0] + shared[1];
      } else {
        napi_valuetype t;
        napi_typeof(env, r, &t);
        if (t == napi_object) {
          napi_value e;
          double v;
          napi_get_element(env, r, 0, &e);
          napi_get_value_double(env, e, &v);
          sink += v;
          napi_get_element(env, r, 1, &e);
          napi_get_value_double(env, e, &v);
          sink += v;
        }
      }
      napi_close_handle_scope(env, scope);
      d[n++] = now_ns() - t0;
    }
  }
  void *buf;
  napi_value ab, out;
  napi_create_arraybuffer(env, n * sizeof(double), &buf, &ab);
  memcpy(buf, d, n * sizeof(double));
  free(d);
  napi_create_typedarray(env, napi_float64_array, n, ab, 0, &out);
  return out;
}

static napi_value Errors(napi_env env, napi_callback_info info) {
  napi_value v;
  napi_create_double(env, errors, &v);
  return v;
}

NAPI_MODULE_INIT() {
  napi_value f;
  napi_create_function(env, "run", NAPI_AUTO_LENGTH, Run, NULL, &f);
  napi_set_named_property(env, exports, "run", f);
  napi_create_function(env, "errors", NAPI_AUTO_LENGTH, Errors, NULL, &f);
  napi_set_named_property(env, exports, "errors", f);
  return exports;
}
