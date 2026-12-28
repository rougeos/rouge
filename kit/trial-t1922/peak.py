"""A trial, never lands (T1922). The most address space that fcitx5 has with each method, after much typing: the bound in engine_limits.rs is to be twice the highest."""
import os, sys
here = os.path.dirname(os.path.abspath(__file__)); src = open(os.path.join(here, "line.py")).read()
argv0 = sys.argv[0]; sys.argv[0] = os.path.join(here, "line.py")
exec(compile(src[:src.index("\nROUNDS = {")].replace("os.path.realpath(__file__)", repr(os.path.join(here, "line.py"))), "line.py", "exec"))
TEXT = {"hangul": "gksrmfdmf Qkffl cuqhsek rmflrh " * 40, "chewing": "su3cl3" * 60,
        "pinyin": "".join(w + " " for w in "nihao woxiangqubeijing jintiantianqihenhao zhonghuarenmingongheguo womenyiqiquchifanba xianzaijidianle qingwenxishoujianzainali".split()) * 30}
worst = 0
for arenas in ("1", None):
    for method in TEXT:
        l = Line(f"peak-{method}-{arenas}", ["keyboard-us", method], SILENT, before=lambda d: ["env"] + ([f"MALLOC_ARENA_MAX={arenas}"] if arenas else []))
        try:
            took = l.keys(TEXT[method]); l.control("Save"); l.pump(1.0)
            its = {r.split(":")[0]: int(r.split()[1]) for r in open(f"/proc/{l.engine.pid}/status") if r.startswith(("VmPeak", "VmHWM", "Threads"))}
            if arenas: worst = max(worst, its["VmPeak"])
            print(f"PEAK {method}, heaps {arenas or 'as ever'}: address space {its['VmPeak'] / 1024:.1f} MiB, memory {its['VmHWM'] / 1024:.1f} MiB, {its['Threads']} threads, {len(took)} keys, slowest {max(took):.1f} ms", flush=True)
        finally: l.close()
print(f"PEAK highest {worst / 1024:.1f} MiB, twice that {worst / 512:.0f} MiB")
