#!/usr/bin/env python3
"""A trial, never lands (T1922, for step B). fcitx5 with no bus and no display at all: one socket, with
this script at its other end, answering the few questions the program asks of a bus and typing into it.
Rounds: line (typing, choosing), ends (it hangs, it is killed), learned (words kept, words cleared),
words (another word list and statistics of ours, built by its own tools)."""
import os, re, shutil, signal, stat, subprocess, sys, time, traceback

import gi
gi.require_version("Gio", "2.0")
from gi.repository import Gio, GLib

ROOT, WORK, HERE = os.environ["TRIAL_ROOT"], os.environ["TRIAL_WORK"], os.path.dirname(os.path.realpath(__file__))
OFF = ["classicui", "virtualkeyboard", "notificationitem", "notifications", "cloudpinyin", "clipboard", "quickphrase", "unicode", "imselector",
       "xcb", "xim", "ibusfrontend", "fcitx4frontend", "wayland", "waylandim", "spell", "luaaddonloader", "imeapi", "kimpanel"]
US = ":1.0"
SPECIAL = {" ": 0x20, "Return": 0xFF0D, "Down": 0xFF54, "Up": 0xFF52, "Tab": 0xFF09, "Escape": 0xFF1B, "BackSpace": 0xFF08, "F9": 0xFFC6}
CONTROL, CAPS = 1 << 2, 1 << 1
CAPABLE = 1 << 1 | 1 << 4 | 1 << 39  # unfinished text, with its looks, and the word list drawn by us
BUS = """<node><interface name="org.freedesktop.DBus">
<method name="Hello"><arg type="s" direction="out"/></method>
<method name="RequestName"><arg type="s" direction="in"/><arg type="u" direction="in"/><arg type="u" direction="out"/></method>
<method name="ReleaseName"><arg type="s" direction="in"/><arg type="u" direction="out"/></method>
<method name="AddMatch"><arg type="s" direction="in"/></method><method name="RemoveMatch"><arg type="s" direction="in"/></method>
<method name="GetNameOwner"><arg type="s" direction="in"/><arg type="s" direction="out"/></method>
<method name="NameHasOwner"><arg type="s" direction="in"/><arg type="b" direction="out"/></method></interface></node>"""
points = bad = 0


class Broken(Exception):
    pass


def point(ok, what, seen=""):
    global points, bad
    points, bad = points + 1, bad + (not ok)
    print(f"{'as expected' if ok else 'NOT AS EXPECTED'}: {what}" + (f"  [{seen}]" if seen != "" else ""), flush=True)


class Line:
    def __init__(self, name, methods, config=None, fresh=True, data=None, args=(), before=None):
        self.before = before or (lambda _: [])
        self.dir, self.asked, self.names, self.conns = f"{WORK}/{name}", {}, {}, []
        if fresh:
            shutil.rmtree(self.dir, ignore_errors=True)
        for d in ("home", "config/fcitx5/conf", "data", "cache", "run"):
            os.makedirs(f"{self.dir}/{d}", mode=0o700, exist_ok=True)
        rows = ["[Groups/0]", "Name=Default", "Default Layout=us", f"DefaultIM={methods[-1]}"]
        for i, m in enumerate(methods):
            rows += [f"[Groups/0/Items/{i}]", f"Name={m}", "Layout="]
        config = {"profile": "\n".join(rows + ["[GroupOrder]", "0=Default", ""]),
                  "config": "[Behavior]\nShowInputMethodInformation=False\n", **(config or {})}
        for file, text in config.items():
            open(f"{self.dir}/config/fcitx5/{file}", "w").write(text)
        self.data, self.args, self.methods = data, list(args), methods
        self.text, self.unfinished, self.list, self.lists, self.closed = "", "", None, 0, None
        path = f"{self.dir}/run/line"
        if os.path.exists(path):
            os.unlink(path)
        self.server = Gio.DBusServer.new_sync(f"unix:path={path}", Gio.DBusServerFlags.NONE, Gio.dbus_generate_guid(), None, None)
        self.server.connect("new-connection", self.on_new)
        self.server.start()
        self.begin()

    def on_new(self, _server, conn):
        self.conns.append(conn)
        who = f":1.{len(self.conns)}"
        info = Gio.DBusNodeInfo.new_for_xml(BUS).interfaces[0]

        def asked(_c, _s, _p, _i, member, args, call):
            self.asked[member] = self.asked.get(member, 0) + 1
            a = args.unpack()
            if member == "Hello":
                call.return_value(GLib.Variant("(s)", (who,)))
            elif member == "RequestName":
                self.names[a[0]] = (who, conn)
                call.return_value(GLib.Variant("(u)", (1,)))
            elif member == "ReleaseName":
                call.return_value(GLib.Variant("(u)", (1,)))
            elif member in ("GetNameOwner", "NameHasOwner"):
                owner = US if a[0] == US else self.names.get(a[0], (None,))[0]
                if member == "NameHasOwner":
                    call.return_value(GLib.Variant("(b)", (owner is not None,)))
                elif owner:
                    call.return_value(GLib.Variant("(s)", (owner,)))
                else:
                    call.return_dbus_error("org.freedesktop.DBus.Error.NameHasNoOwner", "nobody has it")
            else:
                call.return_value(None)
        conn.register_object("/org/freedesktop/DBus", info, asked, None, None)
        conn.signal_subscribe(None, "org.fcitx.Fcitx.InputContext1", None, None, None, Gio.DBusSignalFlags.NONE, self.on_told)
        conn.connect("closed", self.on_closed)
        return True

    def on_closed(self, *_):
        self.closed = self.closed or time.monotonic()

    def on_told(self, _c, _s, _p, _i, member, args):
        v = args.unpack()
        if member == "CommitString":
            self.text += v[0]
        elif member == "UpdateFormattedPreedit":
            self.unfinished = "".join(s for s, _ in v[0])
        elif member == "UpdateClientSideUI":
            self.list, self.lists, self.listed = v, self.lists + 1, time.monotonic()

    def begin(self):
        env = dict(PATH=os.environ["PATH"], LANG="C.UTF-8", HOME=f"{self.dir}/home", XDG_CONFIG_HOME=f"{self.dir}/config", XDG_DATA_HOME=f"{self.dir}/data",
                   XDG_CACHE_HOME=f"{self.dir}/cache", XDG_RUNTIME_DIR=f"{self.dir}/run", DBUS_SESSION_BUS_ADDRESS=f"unix:path={self.dir}/run/line",
                   LD_LIBRARY_PATH=f"{ROOT}/usr/lib64", FCITX_ADDON_DIRS=f"{ROOT}/usr/lib64/fcitx5", FCITX_DATA_DIRS=f"{ROOT}/usr/share/fcitx5",
                   XDG_DATA_DIRS=(f"{self.data}:" if self.data else "") + f"{ROOT}/usr/share:/usr/share", CHEWING_PATH=f"{ROOT}/usr/share/libchewing",
                   LIBIME_MODEL_DIRS=(f"{self.data}/libime:" if self.data else "") + f"{ROOT}/usr/lib64/libime")
        self.conns, self.names, self.closed = [], {}, None
        at = time.monotonic()
        self.engine = subprocess.Popen(self.before(self.dir) + [f"{ROOT}/usr/bin/fcitx5", "--disable", ",".join(OFF)] + self.args, env=env, stdin=subprocess.DEVNULL,
                                       stdout=open(f"{self.dir}/engine.log", "a"), stderr=subprocess.STDOUT)
        self.until(lambda: "org.fcitx.Fcitx5" in self.names, 20, "name taken")
        self.who, self.conn = self.names["org.fcitx.Fcitx5"]
        end = time.monotonic() + 10
        while True:  # Its object for typing comes a moment after its name.
            try:
                (self.field, _) = self.ask("/org/freedesktop/portal/inputmethod", "org.fcitx.Fcitx.InputMethod1", "CreateInputContext", GLib.Variant("(a(ss))", ([("program", "field")],)))
                break
            except GLib.Error:
                if time.monotonic() > end:
                    raise Broken("no place to type into: " + self.tail())
                self.pump(0.002)
        self.ic("SetCapability", GLib.Variant("(t)", (CAPABLE,)))
        self.ic("FocusIn")
        self.method(self.methods[-1])
        self.ready = (time.monotonic() - at) * 1000

    def send(self, path, interface, member, args, timeout, done):
        m = Gio.DBusMessage.new_method_call(None, path, interface, member)
        m.set_sender(US)
        m.set_destination(self.who)
        if args is not None:
            m.set_body(args)

        def answered(conn, result):
            try:
                r = conn.send_message_with_reply_finish(result)
                if r.get_message_type() == Gio.DBusMessageType.ERROR:
                    r.to_gerror()
                done(r.get_body().unpack() if r.get_body() else (), None)
            except GLib.Error as e:
                done(None, e)
        self.conn.send_message_with_reply(m, Gio.DBusSendMessageFlags.NONE, timeout, None, answered)

    def ask(self, path, interface, member, args=None, timeout=5000):
        got = []
        self.send(path, interface, member, args, timeout, lambda v, e: got.append((v, e)))
        self.until(lambda: got, 10, f"answer to {member}")
        if got[0][1]:
            raise got[0][1]
        return got[0][0]

    def ic(self, member, args=None):
        return self.ask(self.field, "org.fcitx.Fcitx.InputContext1", member, args)

    def control(self, member, args=None):
        return self.ask("/controller", "org.fcitx.Fcitx.Controller1", member, args)

    def method(self, name):
        self.control("SetCurrentIM", GLib.Variant("(s)", (name,)))

    def key(self, key, state=0, patience=5000):
        """One key, down: the one answer, with all it led to in order. None if there was none in time."""
        sym, at, got = SPECIAL.get(key) or ord(key), time.monotonic(), []
        self.send(self.field, "org.fcitx.Fcitx.InputContext1", "ProcessKeyEventBatch", GLib.Variant("(uuubu)", (sym, 38, state, False, int(at * 1000) & 0xFFFFFFFF)), patience, lambda v, e: got.append((v, e, time.monotonic())))
        self.until(lambda: got, 20, "answer or its absence")
        v, e, when = got[0]
        if e:
            return None
        events, taken = v
        for kind, value in events:
            if kind == 0:
                self.text += value
            elif kind == 1:
                self.unfinished = "".join(s for s, _ in value[0])
        self.took = taken
        self.events = [(("text", v) if k == 0 else ("unfinished", "".join(s for s, _ in v[0])) if k == 1 else ("other", v)) for k, v in events]
        if not taken and len(key) == 1 and not state & CONTROL:
            self.text += key
        return (when - at) * 1000

    def keys(self, keys):
        return [self.key(k) for k in keys]

    def rows(self):
        self.pump(0.02)
        return [r[1] for r in self.list[4]] if self.list else []

    def pump(self, seconds):
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            if not GLib.MainContext.default().iteration(False):
                time.sleep(0.0001)

    def until(self, true, seconds, what):
        end = time.monotonic() + seconds
        while not true():
            if time.monotonic() > end or (what == "name taken" and self.engine.poll() is not None):
                raise Broken(f"no {what}: {self.tail()}")
            if not GLib.MainContext.default().iteration(False):
                time.sleep(0.00005)

    def tail(self):
        return " / ".join(open(f"{self.dir}/engine.log", errors="replace").read().splitlines()[-6:])

    def log(self):
        return open(f"{self.dir}/engine.log", errors="replace").read()

    def stop(self, how=signal.SIGTERM):
        if self.engine.poll() is None:
            self.engine.send_signal(signal.SIGCONT)
            self.engine.send_signal(how)
            try:
                self.engine.wait(5)
            except subprocess.TimeoutExpired:
                self.engine.kill()
                self.engine.wait()

    def close(self):
        self.stop()
        self.server.stop()


def ms(v):
    v = sorted(v)
    return f"median {v[len(v) // 2]:.2f} ms, 95 of 100 under {v[int(len(v) * 0.95)]:.2f}, slowest {v[-1]:.2f}, of {len(v)}"


def line():
    print("\n######## A. One socket, no bus, no display: typing and choosing")
    w = Line("line", ["keyboard-us", "hangul"])
    try:
        print(f"   ready to type {w.ready:.0f} ms after its start; connections {len(w.conns)}; names asked for {sorted(w.names)}; asked of the bus {w.asked}")
        w.keys("gksrmf")
        point((w.text, w.unfinished) == ("한", "글"), "gksrmf: 한 finished, 글 unfinished", (w.text, w.unfinished))
        w.key(" ")
        point(w.text == "한글 " and w.events[0] == ("text", "글") and not w.took, "a space: in one answer, first the text, and that the space is not taken", (w.events, w.took))
        w.text = ""
        w.key("G", CAPS), w.key("K", CAPS), w.key("S", CAPS)
        print(f"   with Caps Lock on, gks gives: finished {w.text!r}, unfinished {w.unfinished!r}")
        w.key(" ")
        w.text = ""
        w.keys("gks")
        w.key("c", CONTROL)
        print(f"   Control-C in the middle of 한: finished {w.text!r}, unfinished {w.unfinished!r}, taken {w.took}, {w.events}")
        w.text = ""
        w.keys("gks")
        w.ic("FocusOut")
        w.pump(0.1)
        print(f"   the field goes in the middle of 한: finished {w.text!r}, unfinished {w.unfinished!r}")
        w.ic("FocusIn")
        w.text = ""
        w.keys("gks")
        w.method("keyboard-us")
        w.pump(0.1)
        point(w.text == "한", "a switch in the middle of 한 finishes it", (w.text, w.unfinished))
        w.method("hangul")
        w.text = ""
        w.keys("gks")
        w.ic("Reset")
        w.pump(0.1)
        print(f"   Reset in the middle of 한: finished {w.text!r}, unfinished {w.unfinished!r}")
        words = [w.key(k) for k in "dkssudgktpdy gksrmf rkatkgkqslek " * 5]
        print("   a key and its answer, Korean:", ms(words))
        inodes = {os.readlink(f"/proc/{w.engine.pid}/fd/{f}") for f in os.listdir(f"/proc/{w.engine.pid}/fd")}
        sockets = {i[8:-1] for i in inodes if i.startswith("socket:")}
        net = "".join(open(f"/proc/{w.engine.pid}/net/{f}").read() for f in ("tcp", "tcp6", "udp", "udp6"))
        point(len(sockets) == 2 and not any(re.search(rf"\b{s}\b", net) for s in sockets), "its only sockets are its two on our line, none of a network", len(sockets))
    finally:
        w.close()
    w = Line("line-zh", ["keyboard-us", "pinyin"], {"conf/pinyin.conf": "PageSize=9\n", "conf/chttrans.conf": "[EnabledIM]\n"})
    try:
        w.keys("nihao")
        point(w.rows()[:1] == ["你好"], "the word list comes on the same line", (w.list[4][:3], "marked", w.list[5], "pages", w.list[7:]))
        w.ic("NextPage")
        second = w.rows()
        w.ic("PrevPage")
        point(second != w.rows() and w.rows()[0] == "你好", "pages turn on it", second[:3])
        w.ic("SelectCandidate", GLib.Variant("(i)", (2,)))
        w.pump(0.05)
        point(w.text == "拟好", "a press on the third row", w.text)
        w.text = ""
        w.keys("nihao")
        w.ic("FocusOut")
        w.pump(0.1)
        print(f"   the field goes in the middle of nihao: finished {w.text!r}, unfinished {w.unfinished!r}")
        w.ic("FocusIn")
        w.text = ""
        w.keys("nihao")
        w.method("keyboard-us")
        w.pump(0.1)
        print(f"   a switch in the middle of nihao: finished {w.text!r}")
        w.method("pinyin")
        w.control("SetConfig", GLib.Variant("(sv)", ("fcitx://config/addon/chttrans", GLib.Variant("a{sv}", {"EnabledIM": GLib.Variant("a{sv}", {"0": GLib.Variant("s", "pinyin")})}))))
        w.text = ""
        w.keys("zhongguo")
        point(w.rows()[:1] == ["中國"], "Traditional from pinyin is set on it too", w.rows()[:2])
        w.key("Escape")
        words = [w.key(k) for k in "nihao zhongguo xiexie women jintian tianqi henhao gongzuo " * 3]
        print("   a key and its answer, pinyin:", ms(words))
        log = w.log()
        point(not re.search("[\u3130-\u9fff\uac00-\ud7a3]|nihao|zhongguo", log), "nothing typed is in its log", len(log.splitlines()))
    finally:
        w.close()
    w = Line("line-loud", ["keyboard-us", "pinyin"], args=["--verbose=default=5,key_trace=5"])
    try:
        w.keys("nihao ")
        point(bool(re.search(r"KeyEvent|Key\(", w.log())), "the same look at a log that was told to trace keys finds them", len(re.findall(r"KeyEvent|Key\(", w.log())))
    finally:
        w.close()


def ends():
    print("\n######## B. It hangs, and it is killed, in the middle of a word")
    w = Line("ends", ["keyboard-us", "hangul"])
    try:
        w.keys("gksr")
        shown = w.unfinished
        w.engine.send_signal(signal.SIGSTOP)
        at = time.monotonic()
        point(w.key("m", patience=200) is None, "stopped, it gives no answer, and that is known at the time set (200 ms)", f"{(time.monotonic() - at) * 1000:.0f} ms, shown until then {shown!r}")
        w.engine.send_signal(signal.SIGCONT)
        w.pump(0.3)
        point(w.key("m") is not None, "going again, it answers the next key", (w.text, w.unfinished))
        w.engine.kill()
        at = time.monotonic()
        w.until(lambda: w.closed, 5, "end of the line")
        gone = (w.closed - at) * 1000
        w.engine.wait()
        w.unfinished, w.text, w.list = "", "", None
        w.begin()
        w.key("g")
        point(w.unfinished == "ㅎ", "killed, the line ends; started again it types", f"known after {gone:.1f} ms, ready again {w.ready:.0f} ms after the start")
        again = []
        for _ in range(5):
            w.stop(signal.SIGKILL)
            w.begin()
            again.append(w.ready)
        print("   five starts more, ms:", [round(a) for a in again])
    finally:
        w.close()
    w = Line("ends-zh", ["keyboard-us", "pinyin"])
    try:
        first = w.key("n")
        print(f"   pinyin: ready {w.ready:.0f} ms after its start, first key {first:.0f} ms")
        again = []
        for _ in range(5):
            w.stop(signal.SIGKILL)
            w.begin()
            again.append((round(w.ready), round(w.key("n"))))
        print("   five starts more, ms to ready and of the first key:", again)
    finally:
        w.close()


def learned():
    print("\n######## C. Learned words: where, when, and cleared")
    w = Line("learned", ["keyboard-us", "pinyin"], {"conf/pinyin.conf": "PageSize=9\nEmojiEnabled=False\n"})

    def files():
        out = []
        for base in ("data", "config", "cache", "home", "run"):
            for at, _, names in os.walk(f"{w.dir}/{base}"):
                for n in names:
                    s = os.lstat(f"{at}/{n}")
                    out.append(f"{at[len(w.dir) + 1:]}/{n} {stat.S_IMODE(s.st_mode):o} {s.st_size}")
        return sorted(out)

    def teach():
        for _ in range(3):
            w.keys("nihao")
            w.ic("SelectCandidate", GLib.Variant("(i)", (w.rows().index("拟好"),)))
            w.pump(0.02)

    def first():
        w.keys("nihao")
        r = w.rows()
        w.key("Escape")
        return r[0]
    try:
        point(first() == "你好", "before", "你好")
        teach()
        point(first() == "拟好", "chosen three times, it comes first", "拟好")
        before = files()
        w.stop(signal.SIGKILL)
        w.begin()
        print("   killed before it saved, then first is:", first())
        teach()
        w.control("Save")
        w.stop(signal.SIGKILL)
        w.begin()
        point(first() == "拟好", "saved on the line's word, it is there after a kill", first())
        print("   files before the save:", before)
        print("   files after:", files())
        w.control("SetConfig", GLib.Variant("(sv)", ("fcitx://config/addon/pinyin/clearalldict", GLib.Variant("a{sv}", {}))))
        w.control("Save")
        point(first() == "你好", "cleared by one word on the line", first())
        w.stop(signal.SIGTERM)
        w.begin()
        point(first() == "你好", "and still cleared after a start", first())
        print("   files after the clearing:", files())
        w.key("n")
        w.ic("SetCapability", GLib.Variant("(t)", (CAPABLE | 1 << 36,)))
        w.key("Escape")
        teach()
        w.ic("SetCapability", GLib.Variant("(t)", (CAPABLE,)))
        point(first() == "你好", "in a field said to be private nothing is learned", first())
    finally:
        w.close()


SAID = """今天天气很好 我们一起去吃饭吧 你什么时候回来 我不知道他在哪里 这个问题很重要 明天早上九点开会 请把文件发给我 他昨天已经到北京了
我想买一张去上海的火车票 你的电话号码是多少 谢谢你的帮助 我觉得这本书很有意思 孩子们在公园里玩 医生说他需要休息 下个星期我要出差 这家餐厅的菜很好吃
我正在学习中文 他们公司最近很忙 外面下雨了记得带伞 我妈妈做的饭最好吃 手机没电了 你能帮我一个忙吗 周末我们去爬山吧 他的意见我完全同意
这件衣服太贵了 我每天坐地铁上班 图书馆晚上十点关门 她喜欢听音乐 我们需要更多的时间 新年快乐 祝你生日快乐 请等一下 没有关系 他是我的好朋友 你吃了吗 我先走了
价格比去年高了很多 房间里没有人 我忘了带钥匙 请问洗手间在哪里"""
SOUNDS = """jintiantianqihenhao womenyiqiquchifanba nishenmeshihouhuilai wobuzhidaotazainali zhegewentihenzhongyao mingtianzaoshangjiudiankaihui qingbawenjianfageiwo tazuotianyijingdaobeijingle
woxiangmaiyizhangqushanghaidehuochepiao nidedianhuahaomashiduoshao xiexienidebangzhu wojuedezhebenshuhenyouyisi haizimenzaigongyuanliwan yishengshuotaxuyaoxiuxi xiagexingqiwoyaochuchai zhejiacantingdecaihenhaochi
wozhengzaixuexizhongwen tamengongsizuijinhenmang waimianxiayulejidedaisan womamazuodefanzuihaochi shoujimeidianle ninengbangwoyigemangma zhoumowomenqupashanba tadeyijianwowanquantongyi
zhejianyifutaiguile womeitianzuoditieshangban tushuguanwanshangshidianguanmen taxihuantingyinyue womenxuyaogengduodeshijian xinniankuaile zhunishengrikuaile qingdengyixia meiyouguanxi tashiwodehaopengyou nichilema woxianzoule
jiagebiquniangaolehenduo fangjianlimeiyouren wowangledaiyaoshi qingwenxishoujianzainali"""


def words():
    print("\n######## D. The same program over another word list")
    said, sounds = SAID.split(), SOUNDS.split()
    if len(said) != len(sounds):
        raise Broken(f"{len(said)} sentences and {len(sounds)} readings")
    base = f"{WORK}/words"
    shutil.rmtree(base, ignore_errors=True)
    os.makedirs(f"{base}/data/libime")
    import base64, math, urllib.request
    url = "https://android.googlesource.com/platform/packages/inputmethods/PinyinIME/+/refs/heads/main/jni/data/rawdict_utf16_65105_freq.txt?format=TEXT"
    rows = [r.split() for r in base64.b64decode(urllib.request.urlopen(url, timeout=60).read()).decode("utf-16").splitlines() if r.strip()]
    env = {**os.environ, "LD_LIBRARY_PATH": f"{ROOT}/usr/lib64"}
    seen, total = {}, 0.0
    with open(f"{base}/dict.txt", "w") as f:
        for r in rows:
            f.write(f"{r[0]}\t{chr(39).join(r[3:])}\t0\n")
            seen[r[0]] = max(seen.get(r[0], 0), float(r[1]))
    total = sum(seen.values())
    with open(f"{base}/lm.arpa", "w") as f:
        f.write(f"\\data\\\nngram 1={len(seen) + 3}\nngram 2=1\n\n\\1-grams:\n-8\t<unk>\n-99\t<s>\t0\n-1\t</s>\n")
        for word, n in seen.items():
            f.write(f"{math.log10(n / total):.5f}\t{word}\t0\n")
        f.write("\n\\2-grams:\n-1\t<s> 我\n\n\\end\\\n")
    at = time.monotonic()
    for args in ([f"{ROOT}/usr/bin/libime_pinyindict", f"{base}/dict.txt", f"{base}/data/libime/sc.dict"],
                 [f"{ROOT}/usr/bin/libime_slm_build_binary", "-s", "-a", "22", "-q", "8", "trie", f"{base}/lm.arpa", f"{base}/data/libime/zh_CN.lm"]):
        r = subprocess.run(args, env=env, capture_output=True, text=True)
        if r.returncode:
            raise Broken(f"{args[0]} ended with {r.returncode}: {(r.stdout + r.stderr)[-500:]}")
    print(f"   built by its own tools in {time.monotonic() - at:.1f} s:", {n: os.path.getsize(f"{base}/data/libime/{n}") for n in os.listdir(f"{base}/data/libime")})
    result = {}
    for name, data in (("shipped", None), ("phone list", f"{base}/data")):
        w = Line("words-" + name.split()[0], ["keyboard-us", "pinyin"], {"conf/pinyin.conf": "PageSize=9\nEmojiEnabled=False\n"}, data=data)
        try:
            right, wrong = 0, []
            for want, keys in zip(said, sounds):
                w.keys(keys)
                got = w.rows()[0]
                w.key("Escape"), w.key("Escape")
                right += got == want
                if got != want:
                    wrong.append(f"{want} -> {got}")
            rss = next(int(r.split()[1]) / 1024 for r in open(f"/proc/{w.engine.pid}/smaps_rollup") if r.startswith("Rss"))
            result[name] = right
            print(f"   {name}: {right} of {len(said)} sentences right as first offer; resident {rss:.0f} MB; wrong: {wrong[:14]}")
        finally:
            w.close()
    point(result["shipped"] > 20, "the shipped list gets most of the sentences (else the trial's readings are at fault)", result)


SHIFT, ALT, LOGO = 1 << 0, 1 << 3, 1 << 6
SPECIAL.update(Shift=0xFFE1, Hangul=0xFF31, Hanja=0xFF34, Romaja=0xFF36, Zenkaku=0xFF2A, grave=0x60)
SILENT = {"config": "[Hotkey]\n" + "".join(f"{k}=\n" for k in ("TriggerKeys", "AltTriggerKeys", "ActivateKeys", "DeactivateKeys", "EnumerateForwardKeys", "EnumerateBackwardKeys",
          "EnumerateGroupForwardKeys", "EnumerateGroupBackwardKeys", "PrevPage", "NextPage", "PrevCandidate", "NextCandidate", "TogglePreedit")) + "EnumerateWithTriggerKeys=False\n[Behavior]\nShowInputMethodInformation=False\n",
          "conf/pinyin.conf": "PageSize=9\nEmojiEnabled=False\nSymbolsEnabled=False\nForgetWord=\nFilterByStroke=\nQuickPhraseKey=\nVAsQuickphrase=False\nFirstRun=False\n",
          "conf/chttrans.conf": "Hotkey=\n[EnabledIM]\n", "conf/punctuation.conf": "Hotkey=\n", "conf/fullwidth.conf": "Hotkey=\n"}
SHORTCUTS = [("Control-Space", " ", CONTROL), ("Command-Space", " ", LOGO), ("Shift alone", "Shift", 0), ("the Hangul key", "Hangul", 0), ("the Romaja key", "Romaja", 0),
             ("Zenkaku", "Zenkaku", 0), ("Control-Option-P", "P", CONTROL | ALT), ("Control-Shift-F", "F", CONTROL | SHIFT), ("Control-period", ".", CONTROL),
             ("the stroke filter", "grave", 0), ("forgetting a word", "7", CONTROL)]


def silent():
    print("\n######## F. Its own shortcuts and help lines, as it is shipped and with all of them taken off")
    for name, config in (("as shipped", {"config": ""}), ("taken off", SILENT)):
        w = Line("silent-" + name.split()[0], ["keyboard-us", "pinyin"], config)
        did = []
        try:
            for what, key, state in SHORTCUTS:
                w.method("pinyin")
                w.keys("ma")
                w.pump(0.02)
                before = [r[1] for r in w.list[4]]
                w.key(key, state)
                if key == "Shift":
                    w.ask(w.field, "org.fcitx.Fcitx.InputContext1", "ProcessKeyEvent", GLib.Variant("(uuubu)", (0xFFE1, 50, SHIFT, True, 0)))
                w.pump(0.05)
                help_lines = "".join(s for s, _ in w.list[2] + w.list[3])
                now = w.control("CurrentInputMethod")[0]
                if help_lines or now != "pinyin":
                    did.append(f"{what}: {help_lines or 'now ' + now}")
                w.method("keyboard-us")
                w.pump(0.02)
            print(f"   {name}: {len(did)} of {len(SHORTCUTS)} did something:", did)
            if config is SILENT:
                point(did == [], "with them taken off none switches and none shows a line of its own")
                point(not re.search("[\U0001F300-\U0001FAFF]", "".join(before)), "and no emoji is among the words", before)
            else:
                point(len(did) >= 3, "as shipped the same presses do something", len(did))
        finally:
            w.close()
    for method, keys, shown in (("hangul", "gks", "한"), ("pinyin", "nihao", "nihao"), ("chewing", "su3cl3", "你好")):
        w = Line("silent-end-" + method, ["keyboard-us", method], SILENT)
        try:
            w.keys(keys)
            w.method("keyboard-us")
            w.pump(0.1)
            point(w.text == shown, f"a switch in the middle of a word, {method}", w.text)
            w.method(method)
            w.pump(0.05)
            warm = w.key("a") if method == "pinyin" else 0
            w.key("Escape")
            print(f"      after a letter and Escape at the switch ({warm:.0f} ms), the next key takes {w.key(keys[0]):.1f} ms")
        finally:
            w.close()
    w = Line("silent-forget", ["keyboard-us", "pinyin"], SILENT)
    try:
        for _ in range(3):
            w.keys("nihao")
            w.ic("SelectCandidate", GLib.Variant("(i)", (w.rows().index("拟好"),)))
            w.pump(0.02)
        w.control("Save")
        w.stop(signal.SIGKILL)
        kept = sorted(os.listdir(f"{w.dir}/data/fcitx5/pinyin"))
        shutil.rmtree(f"{w.dir}/data/fcitx5")
        w.begin()
        w.keys("nihao")
        point(w.rows()[0] == "你好" and kept != [], "stopped, its folder of learned words removed, started: as new", (kept, w.rows()[:2]))
    finally:
        w.close()


def shut(d):
    """Its limits: nothing but the system's files to read, its own folder to write, the one socket, no network."""
    bwrap = shutil.which("bwrap") or f"{ROOT}/usr/bin/bwrap"
    links = [a for l in ("lib", "lib64", "bin", "sbin") if os.path.islink("/" + l) for a in ("--symlink", os.readlink("/" + l), "/" + l)]
    return [bwrap, "--unshare-all", "--die-with-parent", "--new-session", "--ro-bind", "/usr", "/usr", *links, "--ro-bind-try", "/etc/ld.so.cache", "/etc/ld.so.cache",
            "--proc", "/proc", "--dev", "/dev", "--ro-bind", ROOT, ROOT, "--ro-bind", d, d, "--bind", f"{d}/config", f"{d}/config", "--bind", f"{d}/data", f"{d}/data"]


def limits():
    print("\n######## G. In its limits: one folder to write, one socket, no network")
    probe = "import os,socket,sys\nd=sys.argv[1]\n" + """
def can(f):
    try: f(); return True
    except OSError as e: return e.strerror
print('home seen', os.path.exists(sys.argv[2]))
print('write beside', can(lambda: open(d + '/home/x', 'w')))
print('write its own', can(lambda: open(d + '/data/x', 'w')))
print('network', can(lambda: socket.create_connection(('1.1.1.1', 53), 2)))
print('links', sorted(os.listdir('/sys/class/net')) if os.path.isdir('/sys/class/net') else 'none seen')
print('processes', len([p for p in os.listdir('/proc') if p.isdigit()]))
"""
    d = f"{WORK}/limits-probe"
    for s in ("home", "config", "data"):
        os.makedirs(f"{d}/{s}", exist_ok=True)
    r = subprocess.run(shut(d) + [sys.executable, "-c", probe, d, HERE], capture_output=True, text=True, timeout=30)
    if r.returncode:
        raise Broken("this runner makes no such limits: " + r.stderr.strip()[-300:])
    said = dict(l.split(" ", 1) if l.startswith(("network", "links", "processes")) else l.rsplit(" ", 1) if l.startswith("home") else (" ".join(l.split()[:2]) if l.startswith("write beside") else "write its own", l.split(maxsplit=2 if l.startswith("write beside") else 3)[-1]) for l in r.stdout.splitlines())
    print("   a small program in the same limits:", said)
    point(said["home seen"] == "False" and said["write beside"] != "True" and said["write its own"] == "True" and said["network"] != "True", "the limits hold")
    for method, keys, shown in (("hangul", "gksrmf ", "한글"), ("pinyin", "nihao ", "你好"), ("chewing", "su3cl3", None)):
        free, w = Line("free-" + method, ["keyboard-us", method], SILENT), Line("shut-" + method, ["keyboard-us", method], SILENT, before=shut)
        try:
            for l in (free, w):
                l.keys(keys)
                l.pump(0.05)
            point((w.text, w.unfinished) == (free.text, free.unfinished) and (shown is None or shown in w.text), f"it types as without them, {method}", (w.text, w.unfinished, f"ready in {w.ready:.0f} ms, without {free.ready:.0f}"))
            if method == "pinyin":
                for _ in range(3):
                    w.keys("nihao")
                    w.ic("SelectCandidate", GLib.Variant("(i)", (w.rows().index("拟好"),)))
                    w.pump(0.02)
                w.control("Save")
                point(os.path.exists(f"{w.dir}/data/fcitx5/pinyin/user.history"), "and keeps what it learned in its folder")
            print("   its own words on standard error:", len(open(f"{w.dir}/engine.log").read().splitlines()), "lines;", [l[-110:] for l in open(f"{w.dir}/engine.log").read().splitlines() if re.search("rror|fail|denied|[Cc]annot", l)][:4])
        finally:
            free.close()
            w.close()


ROUNDS = {f.__name__: f for f in (line, ends, learned, words, silent, limits)}
broken = 0
for name in sys.argv[1:] or ROUNDS:
    try:
        ROUNDS[name]()
    except Exception as e:
        broken += 1
        print(f"BROKEN {name}: {e}")
        traceback.print_exc()
print(f"\nEND: {points} points, {bad} not as expected, {broken} rounds broken")
sys.exit(9 if broken else 1 if bad else 0)
