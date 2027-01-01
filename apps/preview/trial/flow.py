"""Preview's installed check on image 37 (T103): the steps, the same on both machines."""
import json
import os
import re
import time

import drive

FOLDER = "/run/t103"
USER = "p103"
PREVIEW = "/app/lib/app"
APP = "org.example.PreviewTrial"
FOLDER_HERE = os.path.dirname(os.path.abspath(__file__))
FILES = "/usr/lib/rouge/apps/files/"


class Check:
    def __init__(self, box, out):
        self.box, self.out = box, out
        os.makedirs(out, exist_ok=True)
        self.log = open(os.path.join(out, "steps.log"), "a")

    def note(self, words):
        print(words, flush=True)
        self.log.write(words + "\n")
        self.log.flush()

    def guest(self, *words, timeout=900):
        quoted = " ".join("'" + w.replace("'", "'\\''") + "'" for w in words)
        rc, out = self.box.sh(f"python3 -I {FOLDER}/guest.py {quoted} 2>&1", timeout=timeout)
        return out.replace("\r", "").strip()

    def person(self, command):
        return self.guest("run", USER, command)

    def root(self, command, timeout=300):
        return self.box.sh(command, timeout=timeout)[1].replace("\r", "").strip()

    def tree(self, part, label):
        said = self.guest("tree", USER, part)
        self.note(f"--- tree {label}\n{said}")
        return said

    def shot(self, name):
        drive.shot(self.box.qmp, os.path.join(self.out, f"{name}.png"))
        self.note(f"--- shot {name}")

    def key(self, *codes):
        drive.key(self.box.qmp, *codes)
        time.sleep(0.4)

    def click(self, x, y, times=1):
        drive.click(self.box.qmp, x, y, times)
        time.sleep(0.5)

    def open(self, *names):
        """Open files as the framework's opener does, which is what an app calls to open one (G12).
        Files itself opens folders only on this image."""
        paths = json.dumps([f"/home/{USER}/user/t103/{n}" for n in names])
        script = ("const host=require('/usr/lib/rouge/kit/kit_node_host.node');"
                  "host.openFiles(" + paths + ".map(p=>Buffer.from(p)),undefined,new host.OpenRequest(1))"
                  ".then(a=>{console.log(JSON.stringify(a));process.exit(0)})")
        said = self.guest("bus", USER, "systemd-run", "--user", "--wait", "--pipe", "--quiet", "--collect", "--slice=app.slice",
                          f"--unit=app-org.example.opener@{time.monotonic_ns()}.service", "node", "-e", script)
        self.note(f"--- open {names}: {said}")
        time.sleep(7)
        return said

    def windows(self):
        """Each Preview window by its frame's name and size, from what a screen reader is told."""
        said = self.guest("tree", USER, PREVIEW)
        found = re.findall(r"^ \? '(.*?)' \w* (\[[\d, -]+\])$", said, re.M)
        self.note(f"--- preview windows: {found}; processes: {len(re.findall('^== pid', said, re.M))}")
        return said

    def processes(self):
        said = self.root(f"pgrep -u {USER} -af '{PREVIEW}' | grep -v 'sh -c' | cut -c1-200")
        self.note(f"--- preview processes:\n{said}")
        return said

    def probe(self):
        """What Preview's own sandbox can do with each file it was given."""
        listed = self.person("flatpak documents --columns=id,origin,application,permissions")
        self.note(f"--- documents:\n{listed}")
        pid = self.root(f"pgrep -u {USER} -f '^/app/lib/kit/bin/node' | head -1")
        uid = self.root(f"id -u {USER}")
        for line in listed.splitlines():
            part = line.split("\t")
            if len(part) >= 4 and part[2] == "org.example.PreviewTrial":
                given = f"/run/user/{uid}/doc/{part[0]}/{os.path.basename(part[1])}"
                said = self.root(f"flatpak enter {pid} bash -s -- '{given}' /home/{USER}/user/t103 < {FOLDER}/probe.sh 2>&1")
                self.note(f"--- probe in the sandbox, {os.path.basename(part[1])}:\n{said}")
        self.note("--- files now:\n" + self.root(f"cd /home/{USER}/user/t103 && sha256sum * && ls -A"))

    def setup(self, pushed):
        self.box.push(pushed, FOLDER)
        self.note("--- setup\n" + self.guest("setup", USER, FOLDER, timeout=1500))
        time.sleep(3)
        self.root(f"pkill -u {USER} -f '/usr/lib/rouge/apps/(demo|tasks)( |$)'")


def first(check):
    """A first look: Files on the documents' folder, and what is on the screen."""
    check.shot("01-desktop")
    check.root(f"grep -E 'image/(jpeg|png)|application/pdf' /usr/share/applications/mimeinfo.cache "
               f"/usr/share/rouge/flatpak/core/exports/share/applications/mimeinfo.cache")
    check.note(check.person("gio open \"$HOME/user/t103\""))
    time.sleep(12)
    check.shot("02-files")
    check.tree(FILES, "Files")


def close_front(check):
    # The test image has Control as the person's key for shortcuts.
    check.click(640, 400)
    check.key("ctrl", "w")
    time.sleep(3)


def journal(check, what):
    said = check.root(f"journalctl -b _UID=$(id -u {USER}) --since '40 sec ago' --no-pager -o cat | grep -E '{what}' | tail -12")
    check.note(f"--- journal:\n{said}")


def essentials(check):
    check.open("photo.jpg")
    check.shot("03-consent")
    check.click(784, 486)
    time.sleep(10)
    check.shot("04-jpeg")
    check.windows()
    check.processes()
    check.probe()
    check.open("tall.png")
    check.shot("05-second-while-running")
    check.windows()
    check.processes()
    close_front(check)
    check.shot("06-second-closed")
    check.processes()
    close_front(check)
    check.shot("07-all-closed")
    check.processes()
    check.open("photo.jpg", "tall.png")
    check.shot("08-two-in-one-call")
    # The other order: bring the window behind to the front by its left edge, and close it first.
    check.click(360, 400)
    check.key("ctrl", "w")
    time.sleep(3)
    check.shot("09-behind-closed-first")
    check.processes()
    close_front(check)
    check.processes()
    for name in ("photo.png", "pages.pdf", "wide.pdf"):
        check.open(name)
        check.shot(f"10-{name.replace('.', '-')}")
        close_front(check)
    check.guest("bus", USER, "systemd-run", "--user", "--quiet", "--collect", "--slice=app.slice",
                f"--unit=app-{APP}@empty.service", "--setenv=WAYLAND_DISPLAY=wayland-1", "flatpak", "run", APP)
    time.sleep(12)
    check.shot("11-no-document")
    close_front(check)
    check.processes()


def diagnose(check):
    """Why a read fails: the installed bundle with three lines of logging added, in this machine only."""
    where = check.person(f"flatpak info --user --show-location {APP}").split("\n")[-1]
    bundle = f"{where}/files/lib/app/dist/app.mjs"
    patch = (
        "import re,sys\n"
        "p=sys.argv[1]; s=open(p).read(); n=[]\n"
        "def sub(a,b):\n global s; n.append(len(re.findall(a,s))); s=re.sub(a,b,s,count=1)\n"
        "sub(r'\\.catch\\(\\(\\)=>\\(\\{kind:\"failed\"\\}\\)\\)', '.catch(e=>(console.error(\"T103 threw\",e),{kind:\"failed\"}))')\n"
        "sub(r'catch\\((\\w+)\\)\\{return (\\1 instanceof)', r'catch(\\1){console.error(\"T103 open\",\\1);return \\2')\n"
        "sub(r'return (\\w+)\\((\\w+),(\\w+)\\)\\?\\((\\w+)=\\2,(\\w+)\\):\\{kind:\"failed\"\\}', "
        "r'return console.error(\"T103 read\",\\5.kind,\\1(\\2,\\3),\\2.ino===\\3.ino,\\2.ctimeNs===\\3.ctimeNs),\\1(\\2,\\3)?(\\4=\\2,\\5):{kind:\"failed\"}')\n"
        "print('replaced',n); open(p+'.new','w').write(s)\n")
    with open(os.path.join(check.out, "patch.py"), "w") as f:
        f.write(patch)
    check.box.push(check.out, f"{FOLDER}/patch")
    check.note(check.root(f"python3 {FOLDER}/patch/patch.py {bundle} && cat {bundle}.new > {bundle} && rm {bundle}.new"))
    for name in ("photo.jpg", "photo.png", "pages.pdf"):
        check.open(name)
        check.shot(f"12-{name.replace('.', '-')}")
        journal(check, "T103|\\[pictures\\]|Error|error:")
        if name.endswith("pdf"):
            check.click(640, 450)
            check.key("pgdn")
            time.sleep(3)
            check.shot("13-pdf-page-down")
            check.key("ctrl", "equal")
            time.sleep(4)
            check.shot("14-pdf-zoom")
        close_front(check)


def dialog(check):
    """The Open dialog, asked from inside Preview's sandbox: Preview has no Open command."""
    with open(f"{FOLDER_HERE}/../../../os/tests/dialogs-guest.py") as f:
        client = f.read().split("APP = r'''", 1)[1].split("\n'''", 1)[0]
    with open(os.path.join(check.out, "client.py"), "w") as f:
        f.write(client)
    check.box.push(check.out, f"{FOLDER}/patch")
    check.root(f"chmod 755 {FOLDER}/patch; chmod 644 {FOLDER}/patch/client.py")
    job = json.dumps({"token": "t103", "method": "OpenFile",
                      "options": {"current_folder": f"/home/{USER}/user/t103"},
                      "elsewhere": [f"/home/{USER}/user/t103/neighbor.txt"]})
    check.guest("bus", USER, "systemd-run", "--user", "--quiet", "--collect", "--unit=t103-ask", "--", "sh", "-c",
                f"flatpak run --command=python3 {APP} -c \"$(cat {FOLDER}/patch/client.py)\" '{job}' >/tmp/t103-ask.log 2>&1")
    time.sleep(10)
    check.shot("15-open-dialog")
    for code in "photo.png":
        check.key("dot" if code == "." else code)
    time.sleep(1)
    check.shot("16-open-dialog-typed")
    check.key("ret")
    time.sleep(6)
    check.shot("17-open-dialog-done")
    check.note("--- the app was told:\n" + check.root("cat /tmp/t103-ask.log"))


def run(check, steps):
    for step in steps.split(","):
        check.note(f"=== {step}")
        globals()[step](check)
