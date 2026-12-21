// Throwaway spike (T135), second part: the same calls as addon.c, each under a budget kept by a
// watchdog thread that stops a call past its budget with V8's own Isolate::TerminateExecution
// (what Node's vm timeout does, without a thread per call). Node-API has no such call, so this
// uses V8's C++ interface from Node's headers. With `fn` undefined it calls nothing: the
// machine's own pauses, as a control.
//
// run(fn, seconds, hz, perFrame, budgetMs) -> durations in ns; terminations() -> count.

#include <node_api.h>
#include <v8.h>

#include <atomic>
#include <cstdlib>
#include <cstring>
#include <ctime>
#include <thread>

static double now_ns() {
  timespec t;
  clock_gettime(CLOCK_MONOTONIC, &t);
  return double(t.tv_sec) * 1e9 + double(t.tv_nsec);
}

static v8::Isolate *iso = nullptr;
static std::atomic<double> started{0};  // 0: no call; -1: claimed by the watchdog
static std::atomic<bool> issued{false};
static std::atomic<bool> stop{false};
static std::atomic<double> budget_ns{4e6};
static double terminations = 0;

static void watch() {
  while (!stop.load()) {
    double s = started.load(std::memory_order_acquire);
    if (s > 0 && now_ns() - s > budget_ns.load()) {
      if (started.compare_exchange_strong(s, -1.0)) {
        iso->TerminateExecution();
        issued.store(true, std::memory_order_release);
      }
    }
    timespec t{0, 250000};
    nanosleep(&t, nullptr);
  }
}

static napi_value Run(napi_env env, napi_callback_info info) {
  size_t argc = 5;
  napi_value argv[5];
  napi_get_cb_info(env, info, &argc, argv, nullptr, nullptr);
  napi_valuetype ft;
  napi_typeof(env, argv[0], &ft);
  bool call = ft == napi_function;
  double secs, hz, per, budget;
  napi_get_value_double(env, argv[1], &secs);
  napi_get_value_double(env, argv[2], &hz);
  napi_get_value_double(env, argv[3], &per);
  napi_get_value_double(env, argv[4], &budget);
  budget_ns.store(budget * 1e6);
  if (!iso) {
    iso = v8::Isolate::GetCurrent();
    std::thread(watch).detach();
  }
  size_t max = hz > 0 ? size_t(secs * hz * per) : size_t(secs * 1e5);
  double *d = static_cast<double *>(malloc(max * sizeof(double)));
  napi_value global;
  napi_get_global(env, &global);
  double x = 0, y = 0;
  timespec next;
  clock_gettime(CLOCK_MONOTONIC, &next);
  size_t n = 0;
  while (n < max) {
    if (hz > 0) {
      next.tv_nsec += long(1e9 / hz);
      while (next.tv_nsec >= 1000000000L) {
        next.tv_nsec -= 1000000000L;
        next.tv_sec += 1;
      }
      clock_nanosleep(CLOCK_MONOTONIC, TIMER_ABSTIME, &next, nullptr);
    }
    for (int k = 0; k < int(per) && n < max; k++) {
      x += 1.7;
      y += 0.9;
      if (x > 1000) x = -200;
      if (y > 1000) y = -200;
      double t0 = now_ns();
      napi_handle_scope scope;
      napi_open_handle_scope(env, &scope);
      if (call) {
        napi_value a[2], r;
        napi_create_double(env, x, &a[0]);
        napi_create_double(env, y, &a[1]);
        started.store(t0, std::memory_order_release);
        napi_status st = napi_call_function(env, global, argv[0], 2, a, &r);
        double s = started.exchange(0);
        if (s == -1.0) {
          while (!issued.load(std::memory_order_acquire)) {
          }
          issued.store(false);
          iso->CancelTerminateExecution();
          terminations += 1;
        }
        if (st != napi_ok) {
          napi_value e;
          napi_get_and_clear_last_exception(env, &e);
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

static napi_value Terminations(napi_env env, napi_callback_info) {
  napi_value v;
  napi_create_double(env, terminations, &v);
  return v;
}

NAPI_MODULE_INIT() {
  napi_value f;
  napi_create_function(env, "run", NAPI_AUTO_LENGTH, Run, nullptr, &f);
  napi_set_named_property(env, exports, "run", f);
  napi_create_function(env, "terminations", NAPI_AUTO_LENGTH, Terminations, nullptr, &f);
  napi_set_named_property(env, exports, "terminations", f);
  return exports;
}
