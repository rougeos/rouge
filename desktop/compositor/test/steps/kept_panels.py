"""What a program is told of the screen by a panel of its that is kept off it (T2524, launcher.rs `tell_drawn_for`):
the launcher's, the row of apps and the list of words, all of one test client. A screen reader goes by it."""
import os
import socket

SECONDS = (4, 4)  # pixman and gles on a hosted runner

PANEL, ROW, WORDS = (f"org.rouge.Shell.{name}" for name in ("launcher", "switcher", "words"))
LOGO, SPACE = 125, 57
NEXT, LAST = (900, 640), (700, 500)


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: kept panels: {what} (T2524)")
    rt = os.path.join(work, f"{renderer}-kept-panels")
    folder = os.path.join(rt, "shell.d")
    os.makedirs(folder, 0o700)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    path = os.path.join(rt, "desk.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(1)
    with open(os.path.join(folder, "desk.shell"), "w") as f:
        f.write(f"command = {probe} --connect {path}\nfeed = yes\nlauncher = {PANEL}\nswitcher = {ROW}\nwords = {WORDS}\n")
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-kept-panels", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}, ("--shell-folders", folder))
    desk = None
    done = lambda cmd, **q: hc.told_to(ctl, {"cmd": cmd, **q})
    is_open = lambda: hc.ask(ctl, {"cmd": "launcher"})["launcher"]["open"]
    # How often its surfaces were told that they came on a screen, and that they left one.
    told = lambda: tuple(int(n) for n in desk("output-told").split()[1::2])

    def key():
        """The launcher's key: whether its panel is open then, and what was told."""
        done("test_key", code=LOGO, state="press")
        done("test_key", code=SPACE)
        done("test_key", code=LOGO, state="release")
        return is_open(), told()

    def commits():
        for name in (PANEL, ROW, WORDS):
            desk(f"layer-commit {name} damage")
        return told()

    def comes(size):
        """Another screen, which the client binds."""
        name = done("test_screen_add", width=size[0], height=size[1])["output"]
        desk("output-told 1")
        return name

    try:
        desk = hc.ShellProbe(listener)
        main = hc.ask(ctl, {"cmd": "scale"})["outputs"][0]["name"]
        # (With no size of its own it has its screen's.)
        desk(f"layer {PANEL} overlay 0 0 cc2222 anchor=tblr keyboard=exclusive")
        desk(f"layer {ROW} overlay 300 100 22cc22")
        desk(f"layer {WORDS} overlay 100 80 2222cc")
        r = told()
        say(r == (3, 3), f"a client that asks for the screen after it made them is told that each came on it and left it: {r}")
        r = commits()
        say(r == (3, 3), f"and no more as they are drawn again: {r}")
        r = key(), key(), commits()
        say(r == ((True, (4, 3)), (False, (4, 4)), (4, 4)), f"the launcher's is on it as it opens, and on none from its closing on, drawn again too: {r}")
        desk(f"layer-destroy {ROW}")
        desk(f"layer {ROW} overlay 300 100 22cc22")
        r = told()
        say(r == (5, 5), f"one that is made anew is told so as the first ones: {r}")

        # The main screen goes, and with it the only one that they were told of.
        after = comes(NEXT)
        r = told()
        say(r == (5, 5), f"another screen is nothing to them: {r}")
        done("test_screen_remove", output=main)
        r, size = told(), desk("layer-size")
        say(r == (8, 8) and size == "size %d %d" % NEXT and desk("layers-closed") == "closed 0",
            f"as it takes the main one's place each is told of it, the launcher's with its size: {r}, {size}")
        r = key(), key(), commits()
        say(r == ((True, (9, 8)), (False, (9, 9)), (9, 9)), f"and there the launcher's opens and closes: {r}")

        # The same with the launcher open.
        comes(LAST)
        key()
        done("test_screen_remove", output=after)
        r = is_open(), told()
        say(r == (True, (13, 12)), f"open, it goes over to the next screen, and the other two are told of that one: {r}")
        r = key(), commits()
        say(r == ((False, (13, 13)), (13, 13)), f"and as it closes it is told of none any more: {r}")
    finally:
        if desk:
            desk.close()
        listener.close()
        hc.stop(comp, log)
