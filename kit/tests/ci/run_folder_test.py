#!/usr/bin/env python3
"""Importing the checks' library makes nothing; its folders are made when they are used
(tests/lib/kitapp.py, T1171). No folder is made here either: what the library asks for is listed.

    python3 kit/tests/ci/unittest-lines.py ci.run-folder kit/tests/ci/run_folder_test.py
"""
import contextlib, glob, importlib.util, io, os, re, subprocess, sys, unittest
from unittest import mock

LIB = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "lib")
# Python tells this hook before it makes a folder, opens a file or starts a program; the hook refuses.
REFUSES = """
import os, sys
def refuse(event, args):
    if event in ("os.mkdir", "subprocess.Popen") or event == "open" and args[2] & (os.O_WRONLY | os.O_RDWR | os.O_CREAT):
        raise RuntimeError(f"importing it makes something: {event} {args[0]}")
sys.addaudithook(refuse)
sys.path.insert(0, sys.argv[1])
__import__(sys.argv[2])
"""


@contextlib.contextmanager
def library(root):
    """The library as a workspace at `root` has it, and the list of the folders it asked for."""
    made = []
    with mock.patch("os.makedirs", lambda path, **_: made.append(path)), mock.patch.dict(os.environ), \
            contextlib.redirect_stderr(io.StringIO()):
        spec = importlib.util.spec_from_file_location("kitapp_of_a_test", os.path.join(LIB, "kitapp.py"))
        kitapp = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(kitapp)
        kitapp.ROOT = root
        kitapp.check_seat = lambda: None
        yield kitapp, made


class RunFolder(unittest.TestCase):
    def test_importing_makes_nothing(self):
        # The library's files that lead to kitapp.py, and itself.
        names = [os.path.basename(p)[:-3] for p in sorted(glob.glob(os.path.join(LIB, "*.py")))
                 if p.endswith("/kitapp.py") or re.search(r"^(from|import) kitapp\b", open(p).read(), re.M)]
        self.assertGreater(len(names), 3)
        for name in names:
            r = subprocess.run([sys.executable, "-B", "-c", REFUSES, LIB, name], capture_output=True, text=True)
            self.assertEqual(r.returncode, 0, f"{name}: {(r.stderr.strip().splitlines() or [''])[-1]}")

    def test_asking_for_a_folder_makes_it(self):
        with library("/work/kit") as (kitapp, made):
            self.assertEqual(made, [])
            self.assertEqual([kitapp.RUN, kitapp.RUN, kitapp.RESULTS], ["/work/kit/tests/run"] * 2 + ["/work/kit/tests/results"])
            self.assertEqual(made, ["/work/kit/tests/run", "/work/kit/tests/results"])

    def test_a_long_workspace_has_a_short_folder(self):
        with library("/work/" + "a-long-name/" * 9 + "kit") as (kitapp, made):
            self.assertRegex(kitapp.RUN, r"^/tmp/kit-run-[0-9a-f]{8}$")
            self.assertEqual(made, [kitapp.RUN])
            kitapp.inspect_path(os.path.join(kitapp.RUN, "inspect-10.sock"))  # ends the test if it is too long

    def test_starting_an_app_makes_them(self):
        with library("/work/kit") as (kitapp, made), mock.patch("subprocess.Popen") as started:
            # The folder is only listed, so the app's log cannot be opened: the start ends there.
            self.assertRaises(FileNotFoundError, kitapp.App)
            self.assertEqual(made, ["/work/kit/tests/run", "/work/kit/tests/results"])
            started.assert_not_called()


if __name__ == "__main__":
    unittest.main()
