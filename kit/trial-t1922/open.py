#!/usr/bin/python3 -I
"""A trial, never lands (T1922). The real fcitx5 in bubblewrap's place, with the arguments that bubblewrap gets but no walls:
this container lets nobody make them. Its folders are beside this file, its own log too, with every key that it hears."""
import ctypes, json, os, signal, sys
here, args, root = os.path.dirname(os.path.abspath(sys.argv[0])), sys.argv[1:], open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "root")).read().strip()
at = lambda name, n=1: [args[i + n] for i, a in enumerate(args) if a == name]
line, words = at("--ro-bind")[-1], at("--bind")[0]
place = os.path.join(here, "place"); os.makedirs(place + "/words", exist_ok=True); os.makedirs(place + "/room", 0o700, exist_ok=True)
if not os.path.islink(place + "/words/fcitx5"): os.symlink(words, place + "/words/fcitx5")
for fd, file in zip(at("--ro-bind-data"), at("--ro-bind-data", 2)):
    os.makedirs(os.path.dirname(place + file), exist_ok=True)
    with os.fdopen(int(fd)) as f, open(place + file, "w") as to: to.write(f.read())
env = dict(zip(at("--setenv"), at("--setenv", 2)))
for name, value in env.items():
    if name.startswith("XDG") or name == "HOME": env[name] = root + "/usr/share" if value == "/usr/share" else place + value
env.update(DBUS_SESSION_BUS_ADDRESS="unix:path=" + line, LD_LIBRARY_PATH=root + "/usr/lib64", FCITX_ADDON_DIRS=root + "/usr/lib64/fcitx5", FCITX_DATA_DIRS=root + "/usr/share/fcitx5",
           XKB_CONFIG_ROOT="/usr/share/X11/xkb", LIBHANGUL_KEYBOARD_PATH=root + "/usr/share/libhangul/keyboards")
its = args[args.index("--") + 1:]
pid = os.fork()
if pid: os.waitpid(pid, 0); sys.exit()
ctypes.CDLL(None).prctl(1, signal.SIGKILL)
log = os.open(here + "/fcitx5.log", os.O_WRONLY | os.O_CREAT | os.O_APPEND); os.dup2(log, 1); os.dup2(log, 2)
with open(here + "/pids", "a") as f: f.write(f"{os.getpid()}\n")
os.execve(root + its[0], [*its, "--verbose", "default=4,key_trace=5"], env)
