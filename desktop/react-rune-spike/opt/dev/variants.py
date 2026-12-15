"""Variants measured in the optimisation round. Each is a command head (the launcher; the driver
appends --bundle B --size WxH -- <rune args>), an environment, a default bundle and the files it
ships. {ROOT} is the spike folder; {NODE}, {BUN}, {DENO} are the runtimes in the machine."""
import os

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
PATHS = {
    "ROOT": ROOT,
    "NODE": "/opt/node-v26.15.0/bin/node",
    "BUN": "/opt/bun-v1.4.5/bun",
    "DENO": "/opt/deno-v2.9.9/deno",
}


def expand(x):
    if isinstance(x, str):
        for k, v in PATHS.items():
            x = x.replace("{" + k + "}", v)
        return x
    if isinstance(x, list):
        return [expand(i) for i in x]
    if isinstance(x, dict):
        return {k: expand(v) for k, v in x.items()}
    return x


CONFIGS = {
    "default": {},
    "single": {"prefix": ["taskset", "-c", "3"], "env": {"MALLOC_ARENA_MAX": "1", "LP_NUM_THREADS": "0"}},
}

NODE_SHIPS = {"runtime_bytes": "{NODE}", "addon_bytes": "{ROOT}/rune_react_host.node"}
BUN_SHIPS = {"runtime_bytes": "{BUN}", "addon_bytes": "{ROOT}/rune_react_host.node"}

# V8 options that trade peak speed for memory and start-up (step 1).
V8_LEAN = ["--max-lazy", "--single-threaded-gc", "--v8-pool-size=0", "--max-semi-space-size=1", "--no-concurrent-recompilation"]

VARIANTS = {
    # The proof, unchanged: launcher on the main thread, the app in a worker.
    "node": {"cmd": ["{NODE}", "{ROOT}/dev/launch.mjs"], "ships": NODE_SHIPS},
    "bun": {"cmd": ["{BUN}", "{ROOT}/dev/launch.mjs"], "ships": BUN_SHIPS},
    # Step 1: flags and environment, one at a time, then combined.
    "node-jitless": {"cmd": ["{NODE}", "--jitless", "{ROOT}/dev/launch.mjs"], "ships": NODE_SHIPS},
    "node-lite": {"cmd": ["{NODE}", "--lite-mode", "{ROOT}/dev/launch.mjs"], "ships": NODE_SHIPS},
    "node-maxlazy": {"cmd": ["{NODE}", "--max-lazy", "{ROOT}/dev/launch.mjs"], "ships": NODE_SHIPS},
    "node-stgc": {"cmd": ["{NODE}", "--single-threaded-gc", "{ROOT}/dev/launch.mjs"], "ships": NODE_SHIPS},
    "node-pool0": {"cmd": ["{NODE}", "--v8-pool-size=0", "{ROOT}/dev/launch.mjs"], "ships": NODE_SHIPS},
    "node-semi1": {"cmd": ["{NODE}", "--max-semi-space-size=1", "{ROOT}/dev/launch.mjs"], "ships": NODE_SHIPS},
    "node-uv1": {"cmd": ["{NODE}", "{ROOT}/dev/launch.mjs"], "env": {"UV_THREADPOOL_SIZE": "1"}, "ships": NODE_SHIPS},
    "node-lean": {"cmd": ["{NODE}"] + V8_LEAN + ["{ROOT}/dev/launch.mjs"], "env": {"UV_THREADPOOL_SIZE": "1"}, "ships": NODE_SHIPS},
    "node-lean-lite": {"cmd": ["{NODE}", "--lite-mode"] + V8_LEAN + ["{ROOT}/dev/launch.mjs"], "env": {"UV_THREADPOOL_SIZE": "1"}, "ships": NODE_SHIPS},
    "node-cc": {"cmd": ["{NODE}", "{ROOT}/dev/launch.mjs"], "env": {"NODE_COMPILE_CACHE": "{ROOT}/run/node-cc"}, "ships": NODE_SHIPS},
    "node-trim": {"cmd": ["{NODE}", "{ROOT}/dev/launch.mjs"], "env": {"MALLOC_TRIM_THRESHOLD_": "131072", "MALLOC_TOP_PAD_": "0", "MALLOC_MMAP_THRESHOLD_": "131072"}, "ships": NODE_SHIPS},
    "node-mimalloc": {"cmd": ["{NODE}", "{ROOT}/dev/launch.mjs"], "env": {"LD_PRELOAD": "/usr/lib64/libmimalloc.so.2"}, "ships": NODE_SHIPS},
    "node-jemalloc": {"cmd": ["{NODE}", "{ROOT}/dev/launch.mjs"], "env": {"LD_PRELOAD": "/usr/lib64/libjemalloc.so.2", "MALLOC_CONF": "narenas:1,background_thread:false,dirty_decay_ms:1000"}, "ships": NODE_SHIPS},
    "node-arena1": {"cmd": ["{NODE}", "{ROOT}/dev/launch.mjs"], "env": {"MALLOC_ARENA_MAX": "1"}, "ships": NODE_SHIPS},
    "bun-arena1": {"cmd": ["{BUN}", "{ROOT}/dev/launch.mjs"], "env": {"MALLOC_ARENA_MAX": "1"}, "ships": BUN_SHIPS},
    "bun-smol": {"cmd": ["{BUN}", "--smol", "{ROOT}/dev/launch.mjs"], "ships": BUN_SHIPS},
    # Bun's JavaScriptCore options (BUN_JSC_*): fewer GC and JIT helper threads.
    "bun-gc1": {"cmd": ["{BUN}", "{ROOT}/dev/launch.mjs"], "env": {"BUN_JSC_numberOfGCMarkers": "1", "BUN_JSC_useConcurrentGC": "0", "BUN_JSC_useConcurrentJIT": "0"}, "ships": BUN_SHIPS},
    # Step 2: Deno, the other V8 runtime, running the proof's launcher, addon and bundle unchanged.
    "deno": {"cmd": ["{DENO}", "run", "-A", "{ROOT}/dev/launch.mjs"], "env": {"DENO_NO_UPDATE_CHECK": "1", "DENO_NO_PROMPT": "1"},
             "ships": {"runtime_bytes": "{DENO}", "addon_bytes": "{ROOT}/rune_react_host.node"}},
    # Step 2: JavaScriptCore (Fedora's javascriptcoregtk-6.0, JIT) embedded in the Rust host (opt/jsc).
    "jsc": {"cmd": ["{ROOT}/bin/jsc-rune"], "bundle": "dist-opt/app-jsc.js",
            "ships": {"runtime_bytes": "{ROOT}/bin/jsc-rune", "libjsc_bytes": "/usr/lib64/libjavascriptcoregtk-6.0.so.1",
                      "icu_data_bytes": "/usr/lib64/libicudata.so.77"}},
    # Step 2: QuickJS-ng embedded in the Rust host (opt/qjs).
    "qjs": {"cmd": ["{ROOT}/bin/qjs-rune"], "bundle": "dist-opt/app-qjs.mjs",
            "ships": {"runtime_bytes": "{ROOT}/bin/qjs-rune"}},
    "bun-nojit": {"cmd": ["{BUN}", "{ROOT}/dev/launch.mjs"], "env": {"BUN_JSC_useJIT": "0"}, "ships": BUN_SHIPS},
    "bun-bytecode": {"cmd": ["{BUN}", "{ROOT}/dev/launch.mjs"], "bundle": "dist-opt/bun-bc/app.js", "ships": BUN_SHIPS},
    # Step 1, removing the second isolate. (ii) Linux only: Rune on a native thread (patched Rune),
    # the app on the main thread, plain `node`/`bun` with no worker.
    "node-anythread": {"cmd": ["{NODE}", "{ROOT}/opt/anythread/launch-main.mjs"], "env": {"RUNE_REACT_ADDON": "{ROOT}/addons/anythread.node"},
                       "ships": {"runtime_bytes": "{NODE}", "addon_bytes": "{ROOT}/addons/anythread.node"}},
    # (i) A native launcher: Rune on the main thread, Node (Fedora's libnode 24) embedded on a
    # second thread, one isolate. Compared with Fedora's own node 24 running the proof's launcher.
    "libnode": {"cmd": ["{ROOT}/bin/rr-node"], "env": {"RR_ROOT": "{ROOT}", "RUNE_REACT_ADDON": "{ROOT}/addons/main.node"},
                "ships": {"launcher_bytes": "{ROOT}/bin/rr-node", "runtime_bytes": "/usr/lib64/libnode.so.137", "addon_bytes": "{ROOT}/addons/main.node"}},
    "node24": {"cmd": ["/usr/bin/node-24", "{ROOT}/dev/launch.mjs"], "env": {"RUNE_REACT_ADDON": "{ROOT}/addons/main.node"},
               "ships": {"runtime_bytes": "/usr/bin/node-24", "libnode_bytes": "/usr/lib64/libnode.so.137", "addon_bytes": "{ROOT}/addons/main.node"}},
    # Node's user-land start-up snapshot (opt/snapshot), any-thread design; --bundle is ignored.
    "node-snapshot": {"cmd": ["{ROOT}/opt/snapshot/run.sh"], "env": {"RR_NODE": "{NODE}", "RUNE_REACT_ADDON": "{ROOT}/addons/anythread.node"},
                      "ships": {"runtime_bytes": "{NODE}", "snapshot_bytes": "{ROOT}/dist-opt/snap.blob", "addon_bytes": "{ROOT}/addons/anythread.node"}},
    # Bun single-file executable with bytecode, any-thread design (opt/anythread/bun-entry.mjs).
    "bun-exe": {"cmd": ["{ROOT}/bin/rr-bun-app"], "env": {"RUNE_REACT_ADDON": "{ROOT}/addons/anythread.node"},
                "ships": {"runtime_bytes": "{ROOT}/bin/rr-bun-app", "addon_bytes": "{ROOT}/addons/anythread.node"}},
    "bun-anythread": {"cmd": ["{BUN}", "{ROOT}/opt/anythread/launch-main.mjs"], "env": {"RUNE_REACT_ADDON": "{ROOT}/addons/anythread.node"},
                      "ships": {"runtime_bytes": "{BUN}", "addon_bytes": "{ROOT}/addons/anythread.node"}},
    # Step 4 combinations: no second isolate, one malloc arena, and the V8 flags of step 1.
    "node-at-arena1": {"cmd": ["{NODE}", "{ROOT}/opt/anythread/launch-main.mjs"],
                       "env": {"RUNE_REACT_ADDON": "{ROOT}/addons/anythread.node", "MALLOC_ARENA_MAX": "1"},
                       "ships": {"runtime_bytes": "{NODE}", "addon_bytes": "{ROOT}/addons/anythread.node"}},
    "node-at-lite": {"cmd": ["{NODE}", "--lite-mode", "{ROOT}/opt/anythread/launch-main.mjs"],
                     "env": {"RUNE_REACT_ADDON": "{ROOT}/addons/anythread.node", "MALLOC_ARENA_MAX": "1", "UV_THREADPOOL_SIZE": "1"},
                     "ships": {"runtime_bytes": "{NODE}", "addon_bytes": "{ROOT}/addons/anythread.node"}},
    "node-at-lean": {"cmd": ["{NODE}"] + V8_LEAN + ["{ROOT}/opt/anythread/launch-main.mjs"],
                     "env": {"RUNE_REACT_ADDON": "{ROOT}/addons/anythread.node", "MALLOC_ARENA_MAX": "1", "UV_THREADPOOL_SIZE": "1"},
                     "ships": {"runtime_bytes": "{NODE}", "addon_bytes": "{ROOT}/addons/anythread.node"}},
    "bun-at-arena1": {"cmd": ["{BUN}", "{ROOT}/opt/anythread/launch-main.mjs"],
                      "env": {"RUNE_REACT_ADDON": "{ROOT}/addons/anythread.node", "MALLOC_ARENA_MAX": "1"},
                      "ships": {"runtime_bytes": "{BUN}", "addon_bytes": "{ROOT}/addons/anythread.node"}},
    # Bun with JavaScriptCore's GC on one marker and not concurrent: its idle wake-ups are the
    # parallel GC helper threads (opt/results/wakeups.jsonl). The JIT stays on.
    "bun-at-quiet": {"cmd": ["{BUN}", "{ROOT}/opt/anythread/launch-main.mjs"],
                     "env": {"RUNE_REACT_ADDON": "{ROOT}/addons/anythread.node", "MALLOC_ARENA_MAX": "1",
                             "BUN_JSC_numberOfGCMarkers": "1", "BUN_JSC_useConcurrentGC": "0"},
                     "ships": {"runtime_bytes": "{BUN}", "addon_bytes": "{ROOT}/addons/anythread.node"}},
    "bun-at-smol": {"cmd": ["{BUN}", "--smol", "{ROOT}/opt/anythread/launch-main.mjs"],
                    "env": {"RUNE_REACT_ADDON": "{ROOT}/addons/anythread.node", "MALLOC_ARENA_MAX": "1"},
                    "ships": {"runtime_bytes": "{BUN}", "addon_bytes": "{ROOT}/addons/anythread.node"}},
    # Step 4: QuickJS-ng with one malloc arena (the light combination).
    "qjs-arena1": {"cmd": ["{ROOT}/bin/qjs-rune"], "bundle": "dist-opt/app-qjs.mjs", "env": {"MALLOC_ARENA_MAX": "1"},
                   "ships": {"runtime_bytes": "{ROOT}/bin/qjs-rune"}},
    # Step 4: Preact (opt/renderers) on the lightest engine and on Node without the second isolate.
    "qjs-preact": {"cmd": ["{ROOT}/bin/qjs-rune"], "bundle": "dist-opt/preact-qjs.mjs", "ships": {"runtime_bytes": "{ROOT}/bin/qjs-rune"}},
    "node-at-preact": {"cmd": ["{NODE}", "--lite-mode", "{ROOT}/opt/anythread/launch-main.mjs"], "bundle": "dist-opt/preact.mjs",
                       "env": {"RUNE_REACT_ADDON": "{ROOT}/addons/anythread.node", "MALLOC_ARENA_MAX": "1", "UV_THREADPOOL_SIZE": "1"},
                       "ships": {"runtime_bytes": "{NODE}", "addon_bytes": "{ROOT}/addons/anythread.node"}},
    # Step 3 (opt/renderers): other renderers on the same protocol, same launcher and runtime.
    "node-react-nomemo": {"cmd": ["{NODE}", "{ROOT}/dev/launch.mjs"], "bundle": "dist-opt/react-nomemo.mjs", "ships": NODE_SHIPS},
    "node-react-rc": {"cmd": ["{NODE}", "{ROOT}/dev/launch.mjs"], "bundle": "dist-opt/react-rc.mjs", "ships": NODE_SHIPS},
    "node-react-rc-nomemo": {"cmd": ["{NODE}", "{ROOT}/dev/launch.mjs"], "bundle": "dist-opt/react-rc-nomemo.mjs", "ships": NODE_SHIPS},
    "node-preact": {"cmd": ["{NODE}", "{ROOT}/dev/launch.mjs"], "bundle": "dist-opt/preact.mjs", "ships": NODE_SHIPS},
    "node-solid": {"cmd": ["{NODE}", "{ROOT}/dev/launch.mjs"], "bundle": "dist-opt/solid.mjs", "ships": NODE_SHIPS},
}
