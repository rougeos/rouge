#!/usr/bin/env python3
"""G37's guest side (task T2308): what the image holds of fcitx5, and Korean and Chinese (pinyin)
typed with it in the limits that the desktop will start it in.

    typing-guest.py                 as root in the TEST image: prints one line of JSON, the checks and
                                    what was seen
    typing-guest.py person FOLDER   the typing alone, as the person whose FOLDER it is, printed the
                                    same way; it needs no image

The list of files is rouge/typing.bst's: change both together. The limits are a copy of the compositor's
(desktop/compositor/src/engine_limits.rs, piece 2 of the input methods): bubblewrap's arguments, the
settings, the resource limits and the list of refused calls. The compositor itself is the bus that fcitx5
talks to; here a dbus-daemon stands in for it, and this script asks what the compositor asks
(engine_line.rs). So not shown here: that the compositor of the image starts it, which needs that piece."""
import glob
import json
import os
import platform
import pwd
import re
import resource
import socket
import struct
import subprocess
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import guest_lib  # noqa: E402

USER, PASSWORD = "noa", "Type-korean-37"

# The files of rouge/typing.bst. {lib} is the folder of the architecture's libraries.
FILES = [
    "/usr/bin/fcitx5",
    *(f"{{lib}}/{name}" for name in (
        "libFcitx5Config.so.6", "libFcitx5Config.so.5.1.25", "libFcitx5Core.so.7", "libFcitx5Core.so.5.1.25",
        "libFcitx5Utils.so.2", "libFcitx5Utils.so.5.1.25", "libhangul.so.1", "libhangul.so.1.1.0",
        "fcitx5/libdbus.so", "fcitx5/libdbusfrontend.so", "fcitx5/libhangul.so",
        "libIMECore.so.0", "libIMECore.so.1.1.18", "libIMEPinyin.so.0", "libIMEPinyin.so.1.1.18",
        "libboost_iostreams.so.1.90.0", "libime/zh_CN.lm",
        "fcitx5/libpinyin.so", "fcitx5/libpunctuation.so")),
    *(f"/usr/share/fcitx5/{name}" for name in (
        "addon/dbus.conf", "addon/dbusfrontend.conf", "addon/hangul.conf", "addon/keyboard.conf",
        "inputmethod/hangul.conf", "hangul/symbol.txt",
        "addon/pinyin.conf", "addon/punctuation.conf", "inputmethod/pinyin.conf",
        "punctuation/punc.mb.zh_CN", "punctuation/punc.mb.zh_HK", "punctuation/punc.mb.zh_TW",
        "pinyin/symbols", "pinyin/chaizi.dict")),
    "/usr/share/libime/sc.dict",
    "/usr/share/libime/extb.dict",
    "/usr/share/libhangul/hanja/hanja.txt",
    "/usr/share/libhangul/hanja/mssymbol.txt",
]
# Files with the same names in their paths that freedesktop-sdk's own elements put into every image,
# by their whole paths, so that any other new one is still seen. They are not this test's to judge: one
# that goes away fails nothing.
OTHERS = {
    # components/fcitx5-gtk.bst, in freedesktop-sdk's platform.bst: GTK 3's input module for fcitx5.
    "/usr/bin/fcitx5-gtk3-immodule-probing": "fcitx5-gtk",
    "{lib}/libFcitx5GClient.so.2": "fcitx5-gtk",
    "{lib}/libFcitx5GClient.so.5.1.7": "fcitx5-gtk",
    "{lib}/gtk-3.0/3.0.0/immodules/im-fcitx5.so": "fcitx5-gtk",
    "/usr/share/licenses/freedesktop-sdk/fcitx5-gtk/LICENSES/LGPL-2.1-or-later.txt": "fcitx5-gtk",
    # components/apparmor-profiles.bst: what a profile may include for a program that types through fcitx.
    "/etc/apparmor.d/abstractions/fcitx": "apparmor-profiles",
    "/etc/apparmor.d/abstractions/fcitx-strict": "apparmor-profiles",
}
# The image's own apps (T515) run on a Platform, which has fcitx5-gtk too: in their sandboxes
# and nowhere else.
RUNTIMES = "/usr/share/rouge/flatpak/core/runtime/"
LICENSES = "/usr/share/licenses/rouge-typing"
TEXTS = ["fcitx5/LGPL-2.1-or-later.txt", "fcitx5-hangul/LGPL-2.1-or-later.txt",
         "fcitx5-hangul/symbol-BSD-3-Clause.txt", "libhangul/COPYING", "libhangul/hanja-BSD-3-Clause.txt",
         "libhangul/mssymbol-BSD-3-Clause.txt", "nlohmann-json/LICENSE.MIT", "boost/LICENSE_1_0.txt",
         "libime/LGPL-2.1-or-later.txt", "libime/KenLM-LICENSE",
         "fcitx5-chinese-addons/LGPL-2.1-or-later.txt", "pinyin-words/LGPL-2.1-or-later.txt",
         "pinyin-words/NOTICE.txt"]

# engine_limits.rs, as at 4a0704f66 (kit/t1922-words).
PROGRAM = ["/usr/bin/fcitx5", "--disable", "all", "--enable",
           "dbus,dbusfrontend,keyboard,hangul,pinyin,punctuation"]
ENVIRONMENT = {"LANG": "C.UTF-8", "PATH": "/usr/bin", "HOME": "/room", "XDG_RUNTIME_DIR": "/room",
               "XDG_CACHE_HOME": "/room", "XDG_CONFIG_HOME": "/settings", "XDG_DATA_HOME": "/words",
               "XDG_DATA_DIRS": "/usr/share", "DBUS_SESSION_BUS_ADDRESS": "unix:path=/line",
               "MALLOC_ARENA_MAX": "1"}
SETTINGS = {
    "/settings/fcitx5/profile":
        "[Groups/0]\nName=Default\nDefault Layout=us\nDefaultIM=keyboard-us\n"
        "[Groups/0/Items/0]\nName=keyboard-us\nLayout=\n[Groups/0/Items/1]\nName=hangul\nLayout=\n"
        "[Groups/0/Items/2]\nName=pinyin\nLayout=\n"
        "[GroupOrder]\n0=Default\n",
    "/settings/fcitx5/config":
        "[Hotkey]\nTriggerKeys=\nAltTriggerKeys=\nActivateKeys=\nDeactivateKeys=\n"
        "EnumerateForwardKeys=\nEnumerateBackwardKeys=\nEnumerateGroupForwardKeys=\n"
        "EnumerateGroupBackwardKeys=\nPrevPage=\nNextPage=\nPrevCandidate=\nNextCandidate=\n"
        "TogglePreedit=\nEnumerateWithTriggerKeys=False\n[Behavior]\nShowInputMethodInformation=False\n",
    "/settings/fcitx5/conf/hangul.conf": "HanjaModeToggleKey=\n",
    "/settings/fcitx5/conf/pinyin.conf":
        "PageSize=9\nEmojiEnabled=False\nSymbolsEnabled=False\nExtBEnabled=False\nFirstRun=False\n"
        "ForgetWord=\nFilterByStroke=\nQuickPhraseKey=\nVAsQuickphrase=False\n"
        "ChooseCharFromPhrase=\nChooseLastCharFromPhrase=\n"
        "[PrevPage]\n0=minus\n1=Page_Up\n[NextPage]\n0=equal\n1=Page_Down\n"
        "[PrevCandidate]\n0=Up\n[NextCandidate]\n0=Down\n",
    "/settings/fcitx5/conf/punctuation.conf": "Hotkey=\n",
}
LIMITS = {resource.RLIMIT_AS: 256 << 20, resource.RLIMIT_FSIZE: 64 << 20, resource.RLIMIT_CORE: 1,
          resource.RLIMIT_NOFILE: 256}
CAPABLE = 1 << 1 | 1 << 4 | 1 << 39
# (key symbol, key code of XKB): g, k, s and the space bar. In the Korean layout of two sets they spell
# 한; the space finishes it and is not taken, so that the app gets the space itself.
KEYS = [(0x67, 42), (0x6b, 45), (0x73, 39), (0x20, 65)]
TYPED = "\ud55c"
# Key codes of XKB for what pinyin is typed with, on the US layout.
CODES = {c: first + i for row, first in (("qwertyuiop", 24), ("asdfghjkl", 38), ("zxcvbnm", 52))
         for i, c in enumerate(row)} | {" ": 65, "1": 10, "2": 11}
LEARNED = ["words/pinyin/user.dict", "words/pinyin/user.history"]

# The calls that it does not get, by architecture: ptrace, process_vm_readv and writev, add_key,
# request_key, keyctl, memfd_create, shmget, msgget, semget, io_uring_setup, bpf, perf_event_open,
# userfaultfd, fanotify_init, clone3 (and on x86_64 fork and vfork); then clone and socket.
CALLS = {
    "aarch64": (0xc00000b7, [117, 270, 271, 217, 218, 219, 279, 194, 186, 190, 425, 280, 241, 282, 262, 435], 220, 198),
    "x86_64": (0xc000003e, [101, 310, 311, 248, 249, 250, 319, 29, 68, 64, 425, 321, 298, 323, 300, 435, 57, 58], 56, 41),
}


def calls_filter():
    """The filter as bubblewrap reads it."""
    arch, refused, clone, sock = CALLS[platform.machine()]
    load, equal, at_least, any_bit, ret = 0x20, 0x15, 0x35, 0x45, 0x06
    allow, errno = 0x7fff0000, 0x00050000
    step = lambda code, k, jt=0, jf=0: struct.pack("HBBI", code, jt, jf, k)
    no = step(ret, errno | 38)  # ENOSYS
    out = [step(load, 4), step(equal, arch, 1, 0), step(ret, 0x80000000), step(load, 0),
           step(at_least, 0x40000000, 0, 1), no]
    for call in refused:
        out += [step(equal, call, 0, 1), no]
    # A thread of this process, never a new process.
    out += [step(equal, clone, 0, 4), step(load, 16), step(any_bit, 0x10000, 1, 0), step(ret, errno | 1),
            step(ret, allow)]
    # No socket but to a program on this computer.
    out += [step(equal, sock, 0, 4), step(load, 16), step(equal, 1, 1, 0), step(ret, errno | 97), step(ret, allow)]
    return b"".join(out + [step(ret, allow)])


# As much of D-Bus as is needed to ask what the compositor asks, so that the test needs nothing that the
# image does not have. busctl can't: fcitx5 forgets a field when the connection that made it closes.
ALIGN = {"y": 1, "g": 1, "v": 1, "n": 2, "q": 2, "b": 4, "i": 4, "u": 4, "s": 4, "o": 4, "a": 4, "h": 4,
         "x": 8, "t": 8, "d": 8, "(": 8, "{": 8}
NUMBERS = {"y": "B", "b": "I", "n": "h", "q": "H", "i": "i", "u": "I", "x": "q", "t": "Q", "d": "d", "h": "I"}


def one_type(signature):
    """The first whole type of the signature, and the rest."""
    end = 1
    if signature[0] == "a":
        first, rest = one_type(signature[1:])
        return "a" + first, rest
    if signature[0] in "({":
        depth = 1
        while depth:
            depth += {"(": 1, "{": 1, ")": -1, "}": -1}.get(signature[end], 0)
            end += 1
    return signature[:end], signature[end:]


def types(signature):
    while signature:
        first, signature = one_type(signature)
        yield first


def pad(out, to):
    out += bytes(-len(out) % to)


def write(out, kind, value):
    pad(out, ALIGN[kind[0]])
    if kind in NUMBERS:
        out += struct.pack("<" + NUMBERS[kind], value)
    elif kind in ("s", "o"):
        data = value.encode()
        out += struct.pack("<I", len(data)) + data + b"\0"
    elif kind == "g":
        out += bytes([len(value)]) + value.encode() + b"\0"
    elif kind == "v":
        write(out, "g", value[0])
        write(out, value[0], value[1])
    elif kind[0] == "a":
        at = len(out)
        out += bytes(4)
        pad(out, ALIGN[kind[1]])
        start = len(out)
        for item in value:
            write(out, kind[1:], item)
        out[at:at + 4] = struct.pack("<I", len(out) - start)
    else:
        for each, item in zip(types(kind[1:-1]), value):
            write(out, each, item)


def read(data, at, kind):
    at += -at % ALIGN[kind[0]]
    if kind in NUMBERS:
        code = "<" + NUMBERS[kind]
        return struct.unpack_from(code, data, at)[0], at + struct.calcsize(code)
    if kind in ("s", "o", "g"):
        width = 1 if kind == "g" else 4
        length = int.from_bytes(data[at:at + width], "little")
        start = at + width
        return data[start:start + length].decode(), start + length + 1
    if kind == "v":
        inner, at = read(data, at, "g")
        return read(data, at, inner)
    if kind[0] == "a":
        length, at = read(data, at, "u")
        at += -at % ALIGN[kind[1]]
        end, items = at + length, []
        while at < end:
            item, at = read(data, at, kind[1:])
            items.append(item)
        return items, at
    items = []
    for each in types(kind[1:-1]):
        item, at = read(data, at, each)
        items.append(item)
    return tuple(items), at


class Bus:
    def __init__(self, path):
        self.s = socket.socket(socket.AF_UNIX)
        self.s.settimeout(10)
        self.s.connect(path)
        self.serial, self.heard = 0, b""
        self.s.sendall(b"\0AUTH EXTERNAL " + str(os.getuid()).encode().hex().encode() + b"\r\n")
        while b"\r\n" not in self.heard:
            self.more()
        if not self.heard.startswith(b"OK "):
            raise RuntimeError(f"the bus refused: {self.heard!r}")
        self.heard = b""
        self.s.sendall(b"BEGIN\r\n")
        self.bus("Hello")

    def more(self):
        got = self.s.recv(65536)
        if not got:
            raise RuntimeError("the bus closed")
        self.heard += got

    def bus(self, member, signature="", *args):
        return self.call("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", member, signature, *args)

    def call(self, to, path, interface, member, signature="", *args):
        body = bytearray()
        for kind, value in zip(types(signature), args):
            write(body, kind, value)
        self.serial += 1
        fields = [(1, ("o", path)), (2, ("s", interface)), (3, ("s", member)), (6, ("s", to))]
        if signature:
            fields.append((8, ("g", signature)))
        message = bytearray(struct.pack("<cBBBII", b"l", 1, 0, 1, len(body), self.serial))
        write(message, "a(yv)", fields)
        pad(message, 8)
        self.s.sendall(bytes(message + body))
        while True:
            while len(self.heard) < 16:
                self.more()
            if self.heard[0] != ord("l"):
                raise RuntimeError("an answer of the other byte order")
            length, fields_length = struct.unpack_from("<I4xI", self.heard, 4)
            header = 16 + fields_length + (-fields_length % 8)
            while len(self.heard) < header + length:
                self.more()
            message, self.heard = self.heard[:header + length], self.heard[header + length:]
            got = dict(read(message, 12, "a(yv)")[0])
            if got.get(5) != self.serial:
                continue  # a signal
            values, at = [], header
            for kind in types(got.get(8, "")):
                value, at = read(message, at, kind)
                values.append(value)
            if message[1] != 2:
                raise RuntimeError(f"{member}: {got.get(4)}: {values}")
            return values


def fcitx5_pids():
    found = []
    for comm in glob.glob("/proc/[0-9]*/comm"):
        try:
            with open(comm) as f:
                if f.read() == "fcitx5\n" and os.stat(os.path.dirname(comm)).st_uid == os.getuid():
                    found.append(int(comm.split("/")[2]))
        except OSError:
            pass
    return found


def wait(what, seconds):
    end = time.monotonic() + seconds
    while not (got := what()) and time.monotonic() < end:
        time.sleep(0.01)
    return got


def arguments(line, words, settings, filter_fd):
    """engine_limits.rs's arguments."""
    out = ["--unshare-all", "--unshare-user", "--disable-userns", "--die-with-parent", "--new-session",
           "--as-pid-1", "--clearenv", "--chdir", "/"]
    for name, value in ENVIRONMENT.items():
        out += ["--setenv", name, value]
    out += ["--ro-bind", "/usr", "/usr", "--ro-bind-try", "/etc/ld.so.cache", "/etc/ld.so.cache"]
    for link in ("/bin", "/sbin", "/lib", "/lib64"):
        if os.path.islink(link):
            out += ["--symlink", os.readlink(link), link]
    out += ["--size", "4194304", "--perms", "0700", "--tmpfs", "/room"]
    for name, fd in settings:
        out += ["--ro-bind-data", str(fd), name]
    out += ["--bind", words, "/words/fcitx5", "--ro-bind", line, "/line"]
    return out + ["--remount-ro", "/", "--seccomp", str(filter_fd), "--", *PROGRAM]


def memory(data):
    """A descriptor that reads these bytes, for bubblewrap."""
    fd = os.memfd_create("typing")
    os.write(fd, data)
    os.lseek(fd, 0, 0)
    return fd


def limited():
    for what, most in LIMITS.items():
        resource.setrlimit(what, (most, most))


class Engine:
    """fcitx5 in the limits, asked over the stand-in bus as the compositor asks."""
    TO, CONTEXT = "org.fcitx.Fcitx5", "org.fcitx.Fcitx.InputContext1"

    def __init__(self, bus, line, words, settings, log):
        self.bus, self.serial = bus, 0
        files = [(name, memory(text.encode())) for name, text in settings.items()]
        filter_fd = memory(calls_filter())
        began = time.monotonic()
        self.process = subprocess.Popen(["/usr/bin/bwrap", *arguments(line, words, files, filter_fd)], env={},
                                        stdin=subprocess.DEVNULL, stdout=log, stderr=log, preexec_fn=limited,
                                        pass_fds=[fd for _, fd in files] + [filter_fd])
        for fd in [fd for _, fd in files] + [filter_fd]:
            os.close(fd)
        has = lambda: self.process.poll() is None and bus.bus("NameHasOwner", "s", self.TO)[0]
        self.started = bool(wait(has, 10))
        if not self.started:
            return
        self.field, _ = bus.call(self.TO, "/org/freedesktop/portal/inputmethod", "org.fcitx.Fcitx.InputMethod1",
                                 "CreateInputContext", "a(ss)", [("program", "rouge-compositor")])
        self.ask("SetCapability", "t", CAPABLE)
        self.ask("FocusIn")
        self.ready = round((time.monotonic() - began) * 1000)

    def ask(self, member, signature="", *args):
        return self.bus.call(self.TO, self.field, self.CONTEXT, member, signature, *args)

    def method(self, name):
        self.ask("Reset")
        self.bus.call(self.TO, "/controller", "org.fcitx.Fcitx.Controller1", "SetCurrentIM", "s", name)

    def type(self, keys):
        """The text the keys gave, and whether each was taken."""
        typed, taken = "", []
        for sym, code in keys:
            self.serial += 1
            events, is_taken = self.ask("ProcessKeyEventBatch", "uuubu", sym, code, 0, 0, self.serial)
            typed += "".join(value for kind, value in events if kind == 0)
            taken.append(bool(is_taken))
        return typed, taken

    def pinyin(self, text):
        typed = self.type([(ord(c), CODES[c]) for c in text])[0]
        self.ask("Reset")
        return typed

    def status(self):
        pids = fcitx5_pids()
        status = {}
        if len(pids) == 1:
            with open(f"/proc/{pids[0]}/status") as f:
                status = dict(row.split(":", 1) for row in f.read().splitlines() if ":" in row)
        return {what: status.get(what, "none").split()[0] for what in ("Seccomp", "NoNewPrivs", "CapEff", "VmRSS")}

    def end(self):
        if self.process.poll() is None:
            self.process.kill()
            self.process.wait(10)


def files_of(folder):
    return sorted(os.path.relpath(os.path.join(at, name), folder) for at, _, names in os.walk(folder) for name in names)


def person(folder):
    checks, seen = {}, {}
    walls = subprocess.run(["/usr/bin/bwrap", "--unshare-all", "--unshare-user", "--disable-userns", "--ro-bind", "/", "/",
                            "/usr/bin/true"], capture_output=True, text=True)
    checks["a person's program may make a user namespace"] = walls.returncode == 0
    seen["bwrap"] = walls.stderr.strip()
    line, words = f"{folder}/bus", f"{folder}/words"
    os.makedirs(words, 0o700, exist_ok=True)
    daemon = subprocess.Popen(["/usr/bin/dbus-daemon", "--session", "--nofork", f"--address=unix:path={line}"],
                              stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL)
    engine = None
    log = open(f"{folder}/fcitx5.log", "w+b")
    try:
        if not wait(lambda: os.path.exists(line), 10):
            raise RuntimeError("the stand-in bus did not start")
        bus = Bus(line)
        engine = Engine(bus, line, words, SETTINGS, log)
        checks["fcitx5 starts in the limits"] = engine.started
        if not engine.started:
            raise RuntimeError(f"it did not come, its end: {engine.process.poll()}")
        engine.method("hangul")
        seen["ready after, ms"] = engine.ready
        typed, taken = engine.type(KEYS)
        seen["typed"], seen["taken"] = typed, taken
        checks["one Korean syllable is typed"] = typed == TYPED and taken == [True, True, True, False]
        it = engine.status()
        seen["its status"] = it
        checks["it is in the limits itself"] = (it["Seccomp"], it["NoNewPrivs"], it["CapEff"].strip("0")) == ("2", "1", "")

        engine.method("pinyin")
        first, second, country = engine.pinyin("nihao "), engine.pinyin("nihao2"), engine.pinyin("zhongguo ")
        seen["pinyin: nihao, its second choice, zhongguo"] = [first, second, country]
        checks["pinyin's first choice for nihao is ni hao in Chinese"] = first == "\u4f60\u597d"
        checks["a number takes the second choice, which is words"] = (
            second not in ("", first) and all("\u4e00" <= c <= "\u9fff" for c in second))
        checks["zhongguo is typed in Chinese"] = country == "\u4e2d\u56fd"
        bus.call(Engine.TO, "/controller", "org.fcitx.Fcitx.Controller1", "Save")
        wait(lambda: os.path.getsize(f"{words}/pinyin/user.history") if os.path.exists(f"{words}/pinyin/user.history") else 0, 10)
        seen["memory with pinyin, VmRSS kB"] = engine.status()["VmRSS"]
        written = [name for name in files_of(folder) if name not in ("bus", "fcitx5.log")]
        seen["written"] = written
        checks["what is learned is written in the person's folder for it, and nothing else"] = written == LEARNED
        engine.end()
        checks["it ends with the program that started it"] = bool(wait(lambda: not fcitx5_pids(), 5))
    except (OSError, RuntimeError, subprocess.SubprocessError, KeyError, ValueError, struct.error) as e:
        checks["the typing was tried to its end"] = False
        seen["error"] = f"{type(e).__name__}: {e}"
    finally:
        if engine is not None:
            engine.end()
        if daemon.poll() is None:
            daemon.kill()
            daemon.wait(10)
        log.seek(0)
        seen["its log"] = log.read().decode(errors="replace")[-2000:]
        log.close()
    return {"checks": checks, "seen": seen}


def held(lib):
    """What the image holds."""
    want = sorted(f.format(lib=lib) for f in FILES)
    others = {f.format(lib=lib) for f in OTHERS}
    named = re.compile(r"fcitx|libhangul|libime|libboost", re.IGNORECASE)
    found, texts = [], []
    for top in ("/usr", "/etc", "/var"):
        for folder, folders, files in os.walk(top):
            # A link to a folder is listed with the folders.
            for name in files + [d for d in folders if os.path.islink(os.path.join(folder, d))]:
                path = os.path.join(folder, name)
                if path.startswith(LICENSES + "/"):
                    texts.append(path[len(LICENSES) + 1:])
                elif named.search(path) and path not in others and not path.startswith(RUNTIMES):
                    found.append(path)
    checks = {
        "the files are the list's and no other": sorted(found) == want,
        "the license texts are there": sorted(texts) == sorted(TEXTS) and all(os.path.getsize(f"{LICENSES}/{t}") > 200 for t in texts),
        "none of them is setuid or setgid": not any(os.lstat(f).st_mode & 0o6000 for f in want if os.path.lexists(f)),
    }
    size = sum(os.lstat(f).st_size for f in want if os.path.lexists(f))
    seen = {"missing": [f for f in want if f not in found], "more": [f for f in found if f not in want],
            "texts": sorted(texts), "bytes": size,
            "bytes of the texts": sum(os.path.getsize(f"{LICENSES}/{t}") for t in texts),
            "usr, MB": subprocess.run(["du", "-xsm", "/usr"], capture_output=True, text=True).stdout.split()[:1]}
    return checks, seen


def image():
    guest_lib.test_machine_only()
    [lib] = glob.glob("/usr/lib/*-linux-gnu")
    checks, seen = held(lib)
    version = subprocess.run(["/usr/bin/bwrap", "--version"], capture_output=True, text=True).stdout.strip()
    seen["bwrap's version"] = version
    env = dict(os.environ, NEWPASSWORD=PASSWORD, PASSWORD=PASSWORD)
    for step in (["create", USER, "--size", "1G"], ["signin", USER]):
        subprocess.run(["rouge-accounts", *step], env=env, check=True, capture_output=True, timeout=120)
    folder = "/run/typing-test"
    own = f"{folder}/own"
    os.makedirs(own, exist_ok=True)
    # Root's mask here lets nobody else in: the person goes through the first and owns the second.
    os.chmod(folder, 0o755)
    os.chmod(own, 0o700)
    them = pwd.getpwnam(USER)
    os.chown(own, them.pw_uid, them.pw_gid)
    said = subprocess.run(["setpriv", f"--reuid={them.pw_uid}", f"--regid={them.pw_gid}", "--init-groups", "--", "env", "-i",
                           "PATH=/usr/bin", "python3", "-I", os.path.abspath(__file__), "person", own],
                          capture_output=True, text=True, timeout=120)
    try:
        got = json.loads(said.stdout.strip().splitlines()[-1])
    except (ValueError, IndexError):
        got = {"checks": {"the person's part ran": False}, "seen": {"said": (said.stdout + said.stderr)[-3000:]}}
    return {"checks": {**checks, **got["checks"]}, "seen": {**seen, **got["seen"]}}


if __name__ == "__main__":
    print(json.dumps(person(sys.argv[2]) if sys.argv[1:2] == ["person"] else image()))
