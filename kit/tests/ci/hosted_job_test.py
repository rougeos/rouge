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

RUN = {"id": 7, "status": "completed", "conclusion": "success", "head_branch": "kit/t1-x", "head_sha": "a" * 40,
       "created_at": "", "html_url": "https://example.invalid/7", "display_title": "kit-job someone T1 (arm64) x"}


class Hosted(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        self.calls = []
        self.answers = []  # what gh answers, in turn: (exit, output, error)
        for name, value in {"ROOT": self.dir.name, "gh": self.gh, "built_modules": lambda *a: "5",
                            "board_owner": lambda task: "someone"}.items():
            self.addCleanup(setattr, remote, name, getattr(remote, name))
            setattr(remote, name, value)
        for module, name, value in ((remote.time, "sleep", lambda s: self.calls.append(("sleep", s))),
                                    (remote.subprocess, "run", self.git)):
            self.addCleanup(setattr, module, name, getattr(module, name))
            setattr(module, name, value)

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

    def test_main_is_refused(self):
        self.assertIsNone(self.start("true", branch="main")[0])
        self.assertEqual(self.dispatches(), [])

    def test_a_start_says_it_is_public_and_which_modules_fit(self):
        self.answers = [(0, json.dumps({"workflow_run_id": 7}), "")]
        rid, said = self.start("true")
        self.assertEqual(rid, "gh-7")
        self.assertIn("PUBLIC", said)
        self.assertIn("of kit run 5", said)

    def test_a_start_whose_answer_was_lost_is_not_given_again(self):
        self.answers = [(1, "", "connection reset")] + [(1, "", "connection reset")] * 3
        with self.assertRaises(SystemExit) as e:
            self.start("true")
        self.assertEqual(e.exception.code, remote.UNREACHABLE)
        self.assertEqual(len(self.dispatches()), 1)

    def test_a_failed_call_is_not_an_end_and_the_exit_status_comes_through(self):
        going = dict(RUN, status="in_progress", conclusion=None)
        self.answers = [(1, "", "HTTP 403: rate limit"), (0, json.dumps(going), ""), (0, json.dumps(dict(RUN, conclusion="failure")), "")]
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            code = remote.hosted("wait", "gh-7")
        self.assertEqual((code, out.getvalue()), (3, "said\n"))
        self.assertEqual([c for c in self.calls if c[0] == "sleep"], [("sleep", 120)] * 2)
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
                              ("cd system && cargo build --release", False), ("npm test", False)):
            self.assertEqual(bool(remote.RUST.search(remote.words(command))), rust, command)


if __name__ == "__main__":
    unittest.main()
