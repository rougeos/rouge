#!/usr/bin/env python3
"""What the `judged` job names (judged.py, T2600).

    python3 kit/tests/ci/unittest-lines.py ci.judged kit/tests/ci/judged_test.py
"""
import contextlib, io, json, os, tempfile, unittest
import unittest.mock

import judged


class Judged(unittest.TestCase):
    def logs(self, folder, **jobs):
        for job, text in jobs.items():
            os.makedirs(os.path.join(folder, f"kit-logs-{job}"), exist_ok=True)
            with open(os.path.join(folder, f"kit-logs-{job}", "stage.log"), "w") as f:
                f.write(text)

    def test_unjudged_is_by_architecture_and_any_judgement_counts(self):
        with tempfile.TemporaryDirectory() as d:
            self.logs(d, **{"a-ARM64": "UNJUDGED x.y: not judged\nUNJUDGED z: slow\n", "b-ARM64": "FAIL z: 7\n", "a-X64": "PASS x.y: {}\nUNJUDGED gles: frame: z\n"})
            self.assertEqual(judged.unjudged_of(d), ["gles (x86_64)", "x.y (arm64)"])

    def test_named_only_after_five_runs_in_a_row(self):
        with tempfile.TemporaryDirectory() as d:
            history = os.path.join(d, "history", "h.json")
            said = []
            for run, text in enumerate(["UNJUDGED a: n\nUNJUDGED b: n\n"] * 4 + ["UNJUDGED a: n\nPASS b: 1\n"]):
                self.logs(d, **{"job-ARM64": text})
                out = io.StringIO()
                with contextlib.redirect_stdout(out), unittest.mock.patch.dict(os.environ, {"GITHUB_STEP_SUMMARY": ""}):
                    judged.main([d, history, "--record", str(run)])
                said.append(out.getvalue())
            self.assertIn("4 of 5 runs are kept", said[3])
            self.assertIn("(1): a (arm64)\n", said[4])
            with open(history) as f:
                self.assertEqual(len(json.load(f)), 5)


if __name__ == "__main__":
    unittest.main()
