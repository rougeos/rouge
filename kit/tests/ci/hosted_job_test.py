#!/usr/bin/env python3
"""The hosted side of tests/tools/remote (kit/docs/remote.md, "On a hosted runner"), with a stand-in
for GitHub: a start is given once, a failed call is never an end, a command's exit status comes
through, and what may not be public is refused. Reads no network."""
import base64, contextlib, gzip, importlib.machinery, importlib.util, io, json, os, sys, tarfile, tempfile, unittest

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
loader = importlib.machinery.SourceFileLoader("remote", os.path.join(HERE, "../tools/remote"))
remote = importlib.util.module_from_spec(importlib.util.spec_from_loader("remote", loader))
loader.exec_module(remote)

RUN = {"id": 7, "status": "completed", "conclusion": "success", "head_branch": "kit/t1-x", "head_sha": "a" * 40, "run_attempt": 1,
       "created_at": "", "html_url": "https://example.invalid/7", "display_title": "kit-job someone T1 (arm64) x",
       "path": ".github/workflows/kit-job.yml"}


class Hosted(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        self.calls = []
        self.answers = []  # what gh answers, in turn: (exit, output, error)
        self.states = []   # what the shared answer's calls bring, in turn: runs, or why none
        self.now = 1_800_000_000
        shared = remote.github_runs.Runs(os.path.join(self.dir.name, "runs.json"), self)
        shared.call = self.recent
        for name, value in {"ROOT": self.dir.name, "gh": self.gh, "RUNS": shared, "built_modules": lambda *a: "5",
                            "board_owner": lambda task: "someone"}.items():
            self.addCleanup(setattr, remote, name, getattr(remote, name))
            setattr(remote, name, value)
        for module, name, value in ((remote.time, "sleep", self.sleep), (remote.time, "time", self.time),
                                    (remote.subprocess, "run", self.git)):
            self.addCleanup(setattr, module, name, getattr(module, name))
            setattr(module, name, value)

    def time(self):
        return self.now

    def sleep(self, seconds):
        self.now += seconds

    def recent(self, state, path):  # the last of STATES goes on being the answer
        got = self.states.pop(0) if len(self.states) > 1 else self.states[0]
        if isinstance(got, str):
            raise remote.github_runs.Failed(got)
        return {"workflow_runs": got}

    def git(self, *a, **k):  # every git command of a start succeeds
        return type("P", (), {"returncode": 0, "stdout": "a" * 40, "stderr": ""})()

    def gh(self, *args, data=None):
        self.calls.append(args)
        if args[:2] == ("run", "download"):
            return self.download(args[args.index("--dir") + 1])
        return self.answers.pop(0)

    def download(self, d, code=3):
        with open(os.path.join(d, "output.log"), "w") as f:
            f.write("said\n")
        with open(os.path.join(d, "about"), "w") as f:
            f.write(f"exit={code}\nprepared_s=30\ncommand_s=2\nmodules=none\n")
        with tarfile.open(os.path.join(d, "files.tar.gz"), "w:gz") as t:
            i = tarfile.TarInfo("job-files/a.txt"); i.size = 1
            t.addfile(i, io.BytesIO(b"x"))
            out = tarfile.TarInfo("job-files/out"); out.type = tarfile.SYMTYPE; out.linkname = "/etc"
            t.addfile(out)
        return 0, "", ""

    def start(self, command, branch="kit/t1-x", **o):
        err = io.StringIO()
        with contextlib.redirect_stderr(err):
            rid = remote.hosted_start(branch, command, dict({"hosted": True}, **o))
        return rid, err.getvalue()

    def dispatches(self):
        return [c for c in self.calls if any("dispatches" in str(x) for x in c)]

    def test_what_may_not_be_public_is_refused(self):
        packed = base64.b64encode(gzip.compress(b"cat /Users/someone/notes\n" + os.urandom(60))).decode()
        for command in ("ls /Users/someone", f"echo {packed} | base64 -d | gunzip | bash",
                        "echo -----BEGIN OPENSSH PRIVATE KEY-----", "x=ghp_" + "a1" * 12):
            rid, said = self.start(command)
            self.assertIsNone(rid)
            self.assertIn("public", said)
        self.assertEqual(self.dispatches(), [])

    def test_an_archive_with_its_makers_name_is_refused(self):
        def packed(name, form, breaks):
            made = io.BytesIO()
            with tarfile.open(fileobj=made, mode="w:gz", format=form) as t:
                i = tarfile.TarInfo("a.sh"); i.uname = i.gname = name; i.size = 900
                t.addfile(i, io.BytesIO(os.urandom(900)))
            b = base64.encodebytes(made.getvalue()) if breaks else base64.b64encode(made.getvalue())
            return f"base64 -d <<E | tar xz\n{b.decode()}\nE"
        for form in (tarfile.USTAR_FORMAT, tarfile.GNU_FORMAT):
            for breaks in (False, True):
                rid, said = self.start(packed("someone", form, breaks))
                self.assertIsNone(rid)
                self.assertIn("account name", said)
                self.assertEqual(remote.refused("kit/t1-x", packed("root", form, breaks), {"task": "T1", "as": "a"}), ("T1", "a"))
        self.assertEqual(self.dispatches(), [])

    def test_main_is_refused(self):
        self.assertIsNone(self.start("true", branch="main")[0])
        self.assertEqual(self.dispatches(), [])

    def test_a_start_says_it_is_public_and_which_modules_fit(self):
        self.answers = [(0, json.dumps({"workflow_run_id": 7}), "")]
        rid, said = self.start("true")
        self.assertEqual(rid, "gh-7")
        self.assertIn("PUBLIC", said)
        self.assertIn("of kit run 5", said)

    def test_a_mac_is_asked_for_by_name_and_offered_no_module(self):
        given, looked = [], []
        remote.gh = lambda *a, data=None: given.append(json.loads(data)["inputs"]["arch"]) or (0, json.dumps({"workflow_run_id": 7}), "")
        remote.built_modules = lambda *a: looked.append(a) or "5"
        self.addCleanup(setattr, sys, "argv", sys.argv)
        for options, code, wanted in ((["--macos"], 0, ["macos"]), ([], 0, ["arm64"]), (["--x86_64", "--macos"], 2, []), (["--macos", "--x86_64"], 2, [])):
            given.clear(); looked.clear()
            sys.argv = ["remote", "start", "--hosted", *options, "kit/t1-x", "--", "true"]
            with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
                self.assertEqual(remote.main(), code)
            self.assertEqual((given, len(looked)), (wanted, wanted.count("arm64")), options)

    def test_a_start_whose_answer_was_lost_is_not_given_again(self):
        self.answers, self.states = [(1, "", "connection reset")], ["HTTP 502"]
        with self.assertRaises(SystemExit) as e:
            self.start("true")
        self.assertEqual(e.exception.code, remote.UNREACHABLE)
        self.assertEqual(len(self.dispatches()), 1)

    def test_a_start_whose_answer_was_lost_is_found_by_its_mark(self):
        self.answers = [(1, "", "connection reset")]
        self.addCleanup(setattr, remote.secrets, "token_hex", remote.secrets.token_hex)
        remote.secrets.token_hex = lambda n: "f00dcafe"
        self.states = [[RUN], [dict(RUN, id=8, display_title="kit-job someone T1 (arm64) f00dcafe"), RUN]]
        self.assertEqual(self.start("true")[0], "gh-8")

    def test_a_failed_call_is_not_an_end_and_the_exit_status_comes_through(self):
        going = dict(RUN, status="in_progress", conclusion=None)
        self.states = ["HTTP 502", [going], "HTTP 502", [dict(RUN, conclusion="failure")]]
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            code = remote.hosted("wait", "gh-7")
        self.assertEqual((code, out.getvalue()), (3, "said\n"))
        self.assertEqual(self.states, [[dict(RUN, conclusion="failure")]])  # it went on through both
        with open(os.path.join(self.dir.name, "build/hosted-jobs/gh-7/files/a.txt")) as f:
            self.assertEqual(f.read(), "x")
        self.assertFalse(os.path.lexists(os.path.join(self.dir.name, "build/hosted-jobs/gh-7/files/out")))
        self.assertIn("job-files/out", err.getvalue())

    def test_a_command_of_several_words_is_refused_on_both_places(self):
        given = []
        for name, value in {"hosted_start": lambda branch, command, o: given.append(command) or "gh-7",
                            "start": lambda cfg, branch, command, proof=False: given.append(command) or "id",
                            "config": dict}.items():
            self.addCleanup(setattr, remote, name, getattr(remote, name))
            setattr(remote, name, value)
        self.addCleanup(setattr, sys, "argv", sys.argv)
        script = "set -uo pipefail\necho \"a  b\" 'c'"
        for place in (["--hosted"], []):
            for words, code, wanted in (([script], 0, [script]), (["bash", "-c", script], 2, []), (["npm", "test"], 2, [])):
                given.clear()
                sys.argv = ["remote", "start", *place, "kit/t1-x", "--", *words]
                err = io.StringIO()
                with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(err):
                    self.assertEqual(remote.main(), code)
                self.assertEqual(given, wanted)
                self.assertEqual("one quoted string" in err.getvalue(), code == 2)

    def test_a_command_that_compiles_the_framework_is_seen(self):
        for command, rust in (("crates/node-host/build-addon.sh", True), ("cargo test --locked -p kit-core", True),
                              ("cd ../desktop/system && cargo build --release", False), ("npm test", False)):
            self.assertEqual(bool(remote.RUST.search(remote.words(command))), rust, command)


if __name__ == "__main__":
    unittest.main()
