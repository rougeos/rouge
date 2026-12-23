#!/usr/bin/env python3
"""Which run `renderer.sh find` takes an artifact from: the newest of main or of the branch itself,
made by this repository's own runs. `gh` is a stand-in that gives a recorded answer of the
artifacts API to the script's own filter, through jq; nothing is asked of GitHub.

    python3 kit/tests/ci/unittest-lines.py ci.artifact kit/tests/ci/renderer_test.py
"""
import json, os, stat, subprocess, tempfile, unittest

SCRIPT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "renderer.sh")
HERE, ELSEWHERE = 1491958792, 1500000001
GH = """#!/usr/bin/env bash
# gh api PATH --jq FILTER
[ "$1" = api ] && [ "$3" = --jq ] || { echo "unexpected: gh $*" >&2; exit 2; }
exec jq -r "$4" "$ANSWER"
"""


def artifact(run, branch, at, *, source=HERE, expired=False, **over):
    """One entry as the API gives it (recorded 2026-12-23 from main's run 51269673389)."""
    made = {"id": run, "repository_id": HERE, "head_repository_id": source, "head_branch": branch,
            "head_sha": "e2b84dd2beada10c9acffc62da1d05299336c231"}
    made.update(over)
    return {"id": 17637425478, "name": "KEY", "size_in_bytes": 759046697, "expired": expired,
            "digest": "sha256:3d43499fc5e65198dce47db750d5c67b8a893b57354b47719736679b7cb3245d",
            "created_at": at, "expires_at": "2027-01-22T07:01:53Z", "workflow_run": made}


def find(*artifacts, branch="kit/mine"):
    with tempfile.TemporaryDirectory() as d:
        gh, answer = os.path.join(d, "gh"), os.path.join(d, "answer.json")
        with open(gh, "w") as f:
            f.write(GH)
        os.chmod(gh, os.stat(gh).st_mode | stat.S_IXUSR)
        with open(answer, "w") as f:
            json.dump({"total_count": len(artifacts), "artifacts": list(artifacts)}, f)
        env = {**os.environ, "PATH": d + os.pathsep + os.environ["PATH"], "ANSWER": answer,
               "GITHUB_REPOSITORY": "o/r", "GITHUB_REF_NAME": branch}
        p = subprocess.run(["bash", SCRIPT, "find", "KEY"], env=env, capture_output=True, text=True)
        if p.returncode:
            raise AssertionError(p.stderr)
        return p.stdout.strip()


class Find(unittest.TestCase):
    def test_main(self):
        self.assertEqual(find(artifact(1, "main", "2026-12-23T07:00:00Z")), "1")

    def test_own_branch(self):
        self.assertEqual(find(artifact(2, "kit/mine", "2026-12-23T07:00:00Z")), "2")

    def test_newest(self):
        self.assertEqual(find(artifact(1, "main", "2026-12-23T07:00:00Z"), artifact(2, "kit/mine", "2026-12-23T08:00:00Z"),
                              artifact(3, "main", "2026-12-23T06:00:00Z")), "2")

    def test_another_branch(self):
        self.assertEqual(find(artifact(3, "kit/other", "2026-12-23T07:00:00Z")), "")

    def test_on_main_only_mains(self):
        self.assertEqual(find(artifact(1, "main", "2026-12-23T07:00:00Z"), artifact(3, "kit/other", "2026-12-23T08:00:00Z"), branch="main"), "1")
        self.assertEqual(find(artifact(3, "kit/other", "2026-12-23T08:00:00Z"), branch="main"), "")

    def test_expired(self):
        self.assertEqual(find(artifact(1, "main", "2026-12-23T07:00:00Z", expired=True)), "")

    def test_another_repository(self):
        for branch in ("main", "kit/mine"):
            self.assertEqual(find(artifact(4, branch, "2026-12-23T09:00:00Z", source=ELSEWHERE)), "", branch)

    def test_another_repository_newer_than_ours(self):
        for branch in ("main", "kit/mine"):
            self.assertEqual(find(artifact(1, branch, "2026-12-23T07:00:00Z"),
                                  artifact(4, branch, "2026-12-23T09:00:00Z", source=ELSEWHERE)), "1", branch)

    def test_source_not_said(self):
        self.assertEqual(find(artifact(5, "main", "2026-12-23T07:00:00Z", source=None)), "")
        self.assertEqual(find(artifact(5, "main", "2026-12-23T07:00:00Z", source=None, repository_id=None)), "")

    def test_none(self):
        self.assertEqual(find(), "")


if __name__ == "__main__":
    unittest.main()
