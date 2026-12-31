#!/usr/bin/env python3
"""The remote tool's machine makes room when its disk is too full for a run (tests/tools/remote, T2498):
the tool's own script starts a run on a copy of the machine's folders, with stand-ins for docker, for
the free disk and for sizes (the files here are empty but for their length). Reads no network and no machine."""
import contextlib, importlib.machinery, importlib.util, io, json, os, re, subprocess, sys, tempfile, time, unittest

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
loader = importlib.machinery.SourceFileLoader("remote", os.path.join(HERE, "../tools/remote"))
remote = importlib.util.module_from_spec(importlib.util.spec_from_loader("remote", loader))
loader.exec_module(remote)

GB = 1024 ** 3
MB = 1024 ** 2
DAY = 86400

# The script puts $HOME/.orbstack/bin first on its path: what is here stands in for the machine's.
STAND_INS = {
    # The runs that are up are the lines of ~/up, from the call on that ~/up-from names.
    "docker": '''#!/bin/bash
case "$1" in
ps) [ ! -f ~/docker-down ] || exit 1
    echo >>~/asked; [ "$(wc -l <~/asked)" -lt "$(cat ~/up-from 2>/dev/null || echo 0)" ] || cat ~/up 2>/dev/null; exit 0 ;;
run) echo "$*" >>~/ran ;;
esac
''',
    "du": f'''#!{sys.executable}
import os, sys
p = sys.argv[-1]
if not os.path.lexists(p): sys.exit(1)
size = 0 if os.path.isdir(p) and not os.path.islink(p) else os.lstat(p).st_size
for d, _, names in os.walk(p) if not os.path.islink(p) else ():
    size += sum(os.lstat(os.path.join(d, n)).st_size for n in names)
print(size // 1024, p, sep="\\t")
''',
    # ~/disk holds the disk's size in KB; what the folders hold is taken from it.
    "df": '''#!/bin/bash
[ ! -f ~/df-down ] || exit 1
echo header; echo "disk 0 0 $(( $(cat ~/disk) - $(du -sk "$2" | cut -f1) ))"
''',
    "sleep": "#!/bin/sh\n",
}
if sys.platform != "darwin":
    STAND_INS |= {
        "lockf": '#!/bin/sh\n# lockf -k -t SECONDS FILE COMMAND…\nshift; shift; t=$1; shift; exec flock -o -w "$t" -E 75 "$@"\n',
        "stat": '#!/bin/sh\nshift; shift; exec /usr/bin/stat -c %Y "$@"\n',
        # (Not in the checks' image, which has no Perl.)
        "shasum": '#!/bin/sh\nexec sha1sum "$@"\n',
    }


class FullDisk(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        self.home = os.path.join(os.path.realpath(self.dir.name), "home")
        self.root = os.path.join(self.home, "checkout")
        for name, text in STAND_INS.items():
            self.write(os.path.join(self.home, ".orbstack/bin", name), text)
            os.chmod(os.path.join(self.home, ".orbstack/bin", name), 0o755)
        self.env = {"HOME": self.home, "PATH": os.environ["PATH"], "GIT_CONFIG_NOSYSTEM": "1"}
        origin = os.path.join(self.home, "origin")
        self.write(os.path.join(origin, "kit/tests/ci/setup-fedora.sh"), "")
        self.write(os.path.join(origin, "kit/rust-toolchain.toml"), "")
        self.write(os.path.join(origin, ".gitignore"), "build/\ntarget/\nresults/\n")
        self.git(origin, "init", "-q", "-b", "kit/x")
        self.git(origin, "add", ".")
        self.git(origin, "-c", "user.name=x", "-c", "user.email=x@example.invalid", "commit", "-q", "-m", "x")
        self.git(self.home, "clone", "-q", origin, self.root)
        for s in 1, 2:
            self.git(self.root, "worktree", "add", "-q", "--detach", self.slot(s))
            self.hold(self.slot(s, "kit/target/release/kit"), 3 * GB)
        self.free(13)

    def git(self, d, *args):
        subprocess.run(["git", "-C", d, *args], check=True, env=self.env)

    def write(self, path, text):
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w") as f:
            f.write(text)

    def slot(self, n, path=""):
        return os.path.join(self.root, f"build/worktrees/kit-remote-{n}", path)

    def hold(self, path, size, age=3600):
        """A file of SIZE, it and the folder it is in last written AGE seconds ago."""
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w") as f:
            f.truncate(size)
        for p in path, os.path.dirname(path):
            os.utime(p, (time.time() - age,) * 2)

    def free(self, gb):
        """The disk has GB free with what the folders hold now, and 100 MB for the little the tool writes."""
        env = self.env | {"PATH": os.path.join(self.home, ".orbstack/bin") + ":" + self.env["PATH"]}
        used = subprocess.run(["du", "-sk", self.root], env=env, capture_output=True, text=True, check=True).stdout
        self.write(os.path.join(self.home, "disk"), str(int(used.split()[0]) + gb * MB + 100 * 1024))

    def start(self):
        p = subprocess.run(["bash", "-c", remote.DRIVER, "kit-remote", self.root, "start", "20261229-000000-abcd", "kit/x", "true"],
                           env=self.env, capture_output=True, text=True, timeout=120)
        self.assertEqual(p.stderr, "")
        self.started = "KR-STARTED" in p.stdout
        self.assertEqual(self.started, os.path.exists(os.path.join(self.home, "ran")))
        self.assertEqual(p.returncode, 0 if self.started else 3)
        self.removed = re.findall(r"^kit-remote: removed (\S+) \((\d+) MB\): (.*)$", p.stdout, re.M)
        return p.stdout

    def names(self):
        return [name for name, _, _ in self.removed]

    def assertThere(self, *paths):
        self.assertEqual([p for p in paths if not os.path.exists(p)], [])

    def assertGone(self, *paths):
        self.assertEqual([p for p in paths if os.path.lexists(p)], [])

    def test_the_largest_leftovers_go_until_there_is_room_and_the_run_starts(self):
        # A disk short of room, with the leftovers of every slot within the bounds.
        self.hold(self.slot(1, "build/small/x"), 500 * MB)
        self.hold(self.slot(1, "build/larger/x"), 1200 * MB)
        self.hold(self.slot(1, "kit/build/x"), 1000 * MB)
        self.hold(self.slot(2, "build/largest one/x"), 1500 * MB)
        self.hold(self.slot(2, "desktop/compositor/target/x"), 900 * MB)
        self.free(13)
        out = self.start()
        self.assertTrue(self.started, out)
        self.assertIn("only 13 GB free", out)
        self.assertIn("kit-remote: removed kit-remote-2/build/largest one (1500 MB): the largest leftover", out)
        self.assertGone(self.slot(2, "build/largest one"), self.slot(1, "build/larger"))
        self.assertThere(*(self.slot(1, p) for p in ("build/small/x", "kit/build/x", "kit/target/release/kit")),
                         *(self.slot(2, p) for p in ("desktop/compositor/target/x", "kit/target/release/kit")))

    def test_what_a_run_may_remove_goes_first_and_in_every_slot(self):
        self.hold(self.slot(1, "kit/target/release/kit"), 9 * GB)
        self.hold(self.slot(2, "kit/target/debug/incremental/x"), 900 * MB)
        self.hold(self.slot(2, "build/old/x"), 10 * MB, 4 * DAY)
        self.hold(self.slot(2, "build/first/x"), 1 * GB, 3 * 3600)
        self.hold(self.slot(2, "build/second/x"), 2 * GB, 2 * 3600)
        self.hold(self.slot(2, "build/third/x"), 3 * GB)
        cargo = os.path.join(self.root, "build/kit-remote/cargo")
        self.hold(os.path.join(cargo, "git/checkouts/one/x"), 2 * GB)
        self.hold(os.path.join(cargo, "registry/src/one/x"), 1 * GB)
        self.hold(os.path.join(cargo, "git/db/one/x"), 500 * MB)
        self.free(2)
        out = self.start()
        self.assertTrue(self.started, out)
        self.assertEqual(self.names(), ["kit-remote-1/kit/target", "kit-remote-2/kit/target/debug/incremental", "kit-remote-2/build/old",
                                        "kit-remote-2/build/first", "cargo/git/checkouts/one", "cargo/registry/src/one"])
        self.assertThere(self.slot(2, "build/second/x"), self.slot(2, "build/third/x"), self.slot(2, "kit/target/release/kit"),
                         os.path.join(cargo, "git/db/one/x"))

    def test_with_nothing_left_to_remove_the_run_is_refused_and_told_what_holds_the_disk(self):
        self.hold(self.slot(1, "build/a/x"), 300 * MB)
        self.hold(self.slot(2, "kit/tests/results/x"), 200 * MB)
        self.free(13)
        out = self.start()
        self.assertFalse(self.started, out)
        self.assertEqual(self.names(), ["kit-remote-1/build/a", "kit-remote-2/kit/tests/results"])
        self.assertRegex(out, r"KR-ERROR only 13 GB free .*Still there: slot 1's target 3072 MB, slot 2's target 3072 MB, cargo's home 0 MB")
        self.assertThere(self.slot(1, "kit/target/release/kit"), self.slot(2, "kit/target/release/kit"))

    def test_nothing_goes_while_a_run_is_up(self):
        self.hold(self.slot(1, "build/a/x"), 4 * GB, 9 * DAY)
        self.free(13)
        for name in "kr-20261228-230000-0001", "kr-setup-77":
            self.write(os.path.join(self.home, "up"), name + "\n")
            out = self.start()
            self.assertFalse(self.started, out)
            self.assertIn(name, out)
            self.assertThere(self.slot(1, "build/a/x"))

    def test_nothing_goes_when_docker_does_not_answer(self):
        self.hold(self.slot(1, "build/a/x"), 4 * GB, 9 * DAY)
        self.free(13)
        self.write(os.path.join(self.home, "docker-down"), "")
        out = self.start()
        self.assertFalse(self.started, out)
        self.assertIn("docker does not answer", out)
        self.assertThere(self.slot(1, "build/a/x"))

    def test_a_run_that_comes_up_meanwhile_ends_the_cleaning(self):
        # Starts of this tool come one at a time; one of an older tool does not wait for them.
        for name in "a", "b", "c":
            self.hold(self.slot(1, f"build/{name}/x"), 1 * GB, 9 * DAY)
        self.free(10)
        self.write(os.path.join(self.home, "up"), "kr-20261228-230000-0001\n")
        self.write(os.path.join(self.home, "up-from"), "3")  # asked as it begins, then before each removal
        out = self.start()
        self.assertFalse(self.started, out)
        self.assertEqual(self.names(), ["kit-remote-1/build/a"])
        self.assertThere(self.slot(1, "build/b/x"), self.slot(1, "build/c/x"))

    def test_nothing_outside_the_slots_and_the_tool_s_folder_is_touched(self):
        others = [os.path.join(self.root, p) for p in ("build/big/x", "build/worktrees/other/build/x", "build/worktrees/kit-remote-1-old/build/x",
                                                       "build/kit-remote/yarn/x", "build/kit-remote/runs/20261228-000000-0001/log")]
        others += [self.slot(1, "node_modules/x"), os.path.join(self.home, "aside/debug/incremental/x"), os.path.join(self.home, "aside/x")]
        for p in others:
            self.hold(p, 2 * GB)
        # A run's command can leave any link in its slot: one is removed, what it leads to is not.
        aside = os.path.join(self.home, "aside")
        os.symlink(aside, self.slot(1, "build"))
        os.makedirs(self.slot(2, "build"))
        os.symlink(aside, self.slot(2, "build/link"))
        os.makedirs(self.slot(2, "desktop/compositor"))
        os.symlink(aside, self.slot(2, "desktop/compositor/target"))
        self.free(2)
        out = self.start()
        self.assertFalse(self.started, out)
        self.assertThere(*others, self.slot(1, "kit/rust-toolchain.toml"))
        self.assertIn("left kit-remote-1/build/x: a link on the way to it leads elsewhere", out)
        self.assertGone(self.slot(2, "build/link"), self.slot(2, "desktop/compositor/target"))

    def test_with_room_nothing_is_cleaned(self):
        self.hold(self.slot(1, "build/a/x"), 6 * GB, 9 * DAY)
        self.free(15)
        out = self.start()
        self.assertTrue(self.started, out)
        self.assertNotIn("removed", out)
        self.assertThere(self.slot(1, "build/a/x"))

    def test_a_free_disk_that_cannot_be_read_removes_nothing(self):
        self.hold(self.slot(1, "build/a/x"), 6 * GB, 9 * DAY)
        self.write(os.path.join(self.home, "df-down"), "")
        out = self.start()
        self.assertFalse(self.started, out)
        self.assertThere(self.slot(1, "build/a/x"))

    def test_a_start_waits_for_the_one_before_it(self):
        self.hold(self.slot(1, "build/a/x"), 1 * GB)
        self.hold(self.slot(1, "build/b/x"), 3 * GB)
        self.free(13)
        locks = os.path.join(self.root, "build/kit-remote/locks")
        os.makedirs(locks)
        env = self.env | {"PATH": self.env["PATH"] + ":" + os.path.join(self.home, ".orbstack/bin"), "B": self.slot(1, "build/b")}
        before = subprocess.Popen(["lockf", "-k", "-t", "9", os.path.join(locks, "start.lock"), "sh", "-c", 'echo held; sleep 1.5; rm -r "$B"'],
                                  env=env, stdout=subprocess.PIPE, text=True)
        self.assertEqual(before.stdout.readline(), "held\n")
        out = self.start()
        before.communicate()
        self.assertTrue(self.started, out)
        self.assertNotIn("only 13 GB free", out)  # it looked at the disk after the other had made room
        self.assertEqual(self.names(), [])

    def test_a_run_and_the_cleaning_know_the_same_leftovers(self):
        in_a_run = re.search(r"^for e in (/src/build/\* .*); do$", remote.DRIVER, re.M).group(1)
        cleaning = re.search(r'^ *for p in ("\$w"/build/\* .*); do$', remote.DRIVER, re.M).group(1)
        self.assertEqual(in_a_run.replace("/src/", ""), cleaning.replace('"$w"/', "").replace('"$w/', "").replace('"', ""))

    def test_the_answer_of_a_refused_start_names_what_went(self):
        said = 'kit-remote: removed kit-remote-1/build/a (300 MB): x\nKR-ERROR only 13 GB free\n'
        answers = iter([json.dumps({"block_ids": ["b"], "window_id": None}), said, '{"windows": []}'])
        self.addCleanup(setattr, remote.subprocess, "run", subprocess.run)
        remote.subprocess.run = lambda *a, **k: type("P", (), {"returncode": 0, "stdout": next(answers), "stderr": ""})()
        with contextlib.redirect_stderr(io.StringIO()) as err, self.assertRaises(SystemExit) as end:
            remote.call({"KIT_REMOTE_HOST": "h", "KIT_REMOTE_ROOT": "/r", "KIT_REMOTE_SESSION": "s"}, "start")
        self.assertIn("removed kit-remote-1/build/a", err.getvalue())
        self.assertIn("only 13 GB free", str(end.exception))


if __name__ == "__main__":
    unittest.main()
