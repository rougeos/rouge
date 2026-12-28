#!/usr/bin/env python3
"""What a move of the list of words costs where the computer draws, with and without the blur behind it
(T2491). A trial, not for main. The list moves as it does for a person: its app says that the caret is on
another line. A window over the whole screen, all of it drawn anew with each change, as the worst.

    python3 -I test/words-cost.py [--renderer pixman]
"""
import argparse, importlib.util, json, os, shutil, socket, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
_spec = importlib.util.spec_from_file_location("frame_cost_tool", os.path.join(HERE, "frame-cost.py"))
fc = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(fc)
hc = fc.hc
NS = "org.rouge.Shell.words"
# The list with nine words, and the room around it for its shadow.
LIST, ROOM, TIMES = (200, 290), 20, 40


def one(target, work, renderer, size, scale, what, nth):
    rt = os.path.join(work, str(nth))
    os.mkdir(rt, 0o700)
    hc.SIZE = size
    beside, folder, path = os.path.join(rt, "stand-in"), os.path.join(rt, "shell.d"), os.path.join(rt, "words.sock")
    for d in (beside, folder):
        os.mkdir(d, 0o700)
    program = shutil.copy(os.path.join(HERE, "engine-stand-in.py"), os.path.join(beside, "bwrap"))
    os.chmod(program, 0o700)
    with open(os.path.join(beside, "how"), "w") as f:
        json.dump({"start": "at once", "keys": "answers"}, f)
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(4)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    with open(os.path.join(folder, "words.shell"), "w") as f:
        f.write(f"command = {probe} --connect {path}\nfeed = yes\nwords = {NS}\n")
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_ENGINE": program, "XDG_DATA_HOME": os.path.join(rt, "data")}
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-words", env, ("--scale", str(scale), "--shell-folders", folder), plain=False)
    try:
        piece = hc.ShellProbe(listener)
        ask = lambda cmd, **q: hc.ask(ctl, {"cmd": cmd, **q})
        library = os.path.join(rt, "libgdk-3.so.0")
        with open(library, "wb") as f:
            f.write(b"x" * 4096)
        ask("test_typing", list=["pinyin"])
        a = hc.Probe(target, dict(cenv, PROBE_MAPS=library))
        pw, ph = int(size[0] / scale), int(size[1] / scale)
        a(f"toplevel {pw} {ph - 60} 02000000")
        a("t new 1")
        ask("test_typing", on=True, method="pinyin")
        hc.wait_for(lambda: ask("test_typing")["is_ready"], 5, 0.005)
        a("t 0 enable caret=300,100,2,16 commit picture")
        w, h = LIST[0] + 2 * ROOM, LIST[1] + 2 * ROOM
        ask("test_key", code=49)
        piece(f"layer {NS} overlay {w} {h} d6ffffff keyboard=none")
        piece(f"layer-input {NS} {ROOM} {ROOM} {LIST[0]} {LIST[1]}")
        if what == "blur":
            piece("material version 2")
            piece(f"material layer:{NS} rects {ROOM} {ROOM} {LIST[0]} {LIST[1]} 12")
            piece(f"material layer:{NS} commit")
        told = [l["words"] for l in map(json.loads, json.loads(piece("feed"))["lines"]) if "words" in l][-1]
        piece("feed-write " + (json.dumps({"words": "drawn", "n": told["n"]}) + "\n").encode().hex())
        report = lambda: ask("word_list")["word_list"]
        if not hc.wait_for(lambda: report()["shown"], 3, 0.01):
            raise RuntimeError(f"the list is not seen: {report()}")
        time.sleep(1.0)
        for name, carets in (("a letter, the list stays", ((310, 100), (320, 100))), ("a new line, the list moves", ((300, 100), (300, 130)))):
            ask("frame_cost", mode="times", age=1)
            before, places = ask("material")["stats"], set()
            for n in range(TIMES):
                x, y = carets[n % 2]
                a(f"t 0 caret={x},{y},2,16 commit picture")
                time.sleep(0.06)
                places.add(tuple(report()["at"]))
            after = ask("material")
            steps = hc.ask(ctl, {"cmd": "frame_cost"}, timeout=30)["cost"]["steps"]
            ask("frame_cost", mode="off")
            say = lambda k: f"{steps[k]['p50_us'] / 1000:.1f} (most {steps[k]['max_us'] / 1000:.1f})" if k in steps else "-"
            print(f"ROW {renderer} {size[0]}x{size[1]} at {scale}, {name}, {what}: ms a frame: compose {say('compose')}, "
                  f"draw {say('render (damage and drawing)')}; {TIMES} changes, {len(places)} places, frames {steps.get('compose', {}).get('n')}, "
                  f"blurs {after['stats']['blurs'] - before['blurs']}, the last {after['stats']['last_blur_ms']:.1f} ms, drawn {after['drawn']}", flush=True)
        a.close()
    finally:
        hc.stop(comp, log)
        listener.close()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--renderer", default="pixman")
    ap.add_argument("--target", default=os.environ.get("CARGO_TARGET_DIR", "target") + "/checked")
    a, n = ap.parse_args(), 0
    with tempfile.TemporaryDirectory(prefix="rouge-words-cost-") as work:
        for size, scale in (((1920, 1080), 1), ((2560, 1600), 2), ((3840, 2160), 2)):
            for what in ("none", "blur", "none"):
                one(a.target, work, a.renderer, size, scale, what, n)
                n += 1
    print(f"DONE: {n} scenes read", flush=True)


if __name__ == "__main__":
    main()
