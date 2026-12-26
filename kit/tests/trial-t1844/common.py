import importlib.util, os, re, subprocess, sys, time
from pathlib import Path
spec = importlib.util.spec_from_file_location("hc", "/src/desktop/compositor/test/headless-check.py")
hc = importlib.util.module_from_spec(spec); sys.modules["hc"] = hc; spec.loader.exec_module(hc)
O, rt, out, home = Path("/src/build/t1844"), os.environ["XDG_RUNTIME_DIR"], Path(os.environ["KIT_JOB_FILES"]), Path.home()
OLD, NEW = str(O / "before"), "/src/desktop/compositor/target/release"
lib = (O / "lib").read_text().strip()
config = home / "config/xdg/config"; config.mkdir(parents=True, exist_ok=True); os.environ["XDG_CONFIG_HOME"] = str(config)
CSS, SWITCH = config / "gtk-3.0/gtk.css", Path(rt) / "rouge-gtk-style"

def style(word, more=""):
    """on: as our session has it. gnome: no switch, and GNOME's own size of text."""
    CSS.unlink(missing_ok=True)
    done = subprocess.run(["/src/desktop/portal/target/checked/rouge-gtk-style", "off" if word == "gnome" else word], capture_output=True, text=True)
    CSS.parent.mkdir(parents=True, exist_ok=True)
    if word == "gnome": CSS.write_text("window, popover, tooltip { font-size: 11pt; }\n")
    if more: CSS.write_text(CSS.read_text() + more)
    print(f"style {word}: exit {done.returncode} {done.stderr.strip()}; the switch: {SWITCH.read_text().split() if SWITCH.exists() else None}", flush=True)

def start(target, name, scale, size):
    hc.SIZE = size
    return hc.start("pixman", target, rt, name, {"LD_LIBRARY_PATH": lib, "ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_LOG": "info,rouge_compositor::toolkit=debug"},
                    ("--no-shell-folders", "--scale", str(scale)))

def mapped(ctl): return [w for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["mapped"]]
def until(what, seconds):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        if got := what(): return got
        time.sleep(0.02)
def answers(name): return re.findall(r"toolkit: (\S+) for Some\((\d+)\), read in ([\d.]+) ms|toolkit: Some\((\d+)\) not read", Path(rt, name + ".log").read_text(errors="replace"))
