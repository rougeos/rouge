// Variant (i) of step 1: a native launcher that owns the process's main thread for Rune and
// embeds Node.js (libnode, Fedora's nodejs24-libs) on a second thread, so the app needs one
// JavaScript isolate instead of two (no launcher isolate, no worker).
//
//   rr-node --bundle dist-opt/app.mjs [--size 800x600] [-- rune flags...]
//
// The main thread opens the addon and calls its C entry point `rune_react_run_main` (Rune's
// loop, blocking). The Node thread runs opt/anythread/launch-main.mjs as Node's main module; that
// script loads the same addon through Node-API (the same library instance, so the same state)
// and imports the bundle. Environment: RUNE_REACT_ADDON (default addons/main.node),
// RR_LAUNCH_SCRIPT (default opt/anythread/launch-main.mjs). Built by opt/libnode/build.sh.
#include <node.h>
#include <uv.h>

#include <dlfcn.h>
#include <unistd.h>

#include <cstdio>
#include <cstdlib>
#include <memory>
#include <string>
#include <thread>
#include <vector>

using RunMain = void (*)(const char*, double, double, const char*);

static std::string Env(const char* k, const char* d) {
  const char* v = std::getenv(k);
  return v && *v ? v : d;
}

static int RunNodeInstance(node::MultiIsolatePlatform* platform, const std::vector<std::string>& args,
                           const std::vector<std::string>& exec_args) {
  std::vector<std::string> errors;
  std::unique_ptr<node::CommonEnvironmentSetup> setup =
      node::CommonEnvironmentSetup::Create(platform, &errors, args, exec_args);
  if (!setup) {
    for (const std::string& e : errors) fprintf(stderr, "rr-node: %s\n", e.c_str());
    return 1;
  }
  v8::Isolate* isolate = setup->isolate();
  node::Environment* env = setup->env();
  int exit_code = 0;
  {
    v8::Locker locker(isolate);
    v8::Isolate::Scope isolate_scope(isolate);
    v8::HandleScope handle_scope(isolate);
    v8::Context::Scope context_scope(setup->context());
    // No callback: Node runs process.argv[1] as its main module, as `node script.mjs` does.
    if (node::LoadEnvironment(env, node::StartExecutionCallback{}).IsEmpty()) return 1;
    exit_code = node::SpinEventLoop(env).FromMaybe(1);
    node::Stop(env);
  }
  return exit_code;
}

static int RunNode(std::vector<std::string> args) {
  std::shared_ptr<node::InitializationResult> result = node::InitializeOncePerProcess(
      args, {node::ProcessInitializationFlags::kNoInitializeV8, node::ProcessInitializationFlags::kNoInitializeNodeV8Platform});
  for (const std::string& e : result->errors()) fprintf(stderr, "rr-node: %s\n", e.c_str());
  if (result->early_return() != 0) return result->exit_code();
  int pool = std::atoi(Env("RR_V8_POOL", "4").c_str());
  std::unique_ptr<node::MultiIsolatePlatform> platform = node::MultiIsolatePlatform::Create(pool);
  v8::V8::InitializePlatform(platform.get());
  v8::V8::Initialize();
  int ret = RunNodeInstance(platform.get(), result->args(), result->exec_args());
  v8::V8::Dispose();
  v8::V8::DisposePlatform();
  node::TearDownOncePerProcess();
  return ret;
}

int main(int argc, char** argv) {
  argv = uv_setup_args(argc, argv);
  std::string root = Env("RR_ROOT", ".");
  std::string addon = Env("RUNE_REACT_ADDON", (root + "/addons/main.node").c_str());
  std::string script = Env("RR_LAUNCH_SCRIPT", (root + "/opt/anythread/launch-main.mjs").c_str());
  setenv("RUNE_REACT_ADDON", addon.c_str(), 1);
  setenv("RR_RUNE_ON_MAIN", "1", 1);  // the script must not start Rune itself

  // Our own arguments: --size WxH; everything after "--" is Rune's (passed as a JSON array).
  double w = 1000, h = 760;
  std::string rune_args = "[";
  std::vector<std::string> node_args = {argv[0]};
  // Node options for the embedded instance may come first, as for `node` (e.g. --max-lazy).
  std::string extra = Env("RR_NODE_OPTIONS", "");
  for (size_t i = 0, j; i < extra.size(); i = j + 1) {
    j = extra.find(' ', i);
    if (j == std::string::npos) j = extra.size();
    if (j > i) node_args.push_back(extra.substr(i, j - i));
  }
  node_args.push_back(script);
  bool rune = false;
  for (int i = 1; i < argc; i++) {
    std::string a = argv[i];
    if (rune) {
      std::string q;
      for (char c : a) { if (c == '"' || c == '\\') q += '\\'; q += c; }
      rune_args += (rune_args.size() > 1 ? ",\"" : "\"") + q + "\"";
      continue;
    }
    if (a == "--") { rune = true; continue; }
    if (a == "--size" && i + 1 < argc) sscanf(argv[i + 1], "%lfx%lf", &w, &h);
    node_args.push_back(a);
  }
  rune_args += "]";

  void* lib = dlopen(addon.c_str(), RTLD_NOW | RTLD_GLOBAL);
  if (!lib) { fprintf(stderr, "rr-node: %s\n", dlerror()); return 1; }
  auto run = reinterpret_cast<RunMain>(dlsym(lib, "rune_react_run_main"));
  if (!run) { fprintf(stderr, "rr-node: the addon has no rune_react_run_main\n"); return 1; }

  std::thread js([node_args]() { _exit(RunNode(node_args)); });
  js.detach();
  std::string title = Env("RR_TITLE", "React on Rune");
  run(title.c_str(), w, h, rune_args.c_str());  // blocks until the window closes
  _exit(0);
}
