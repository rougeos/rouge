#!/usr/bin/env python3
"""What starts the workflow `kit` is what its `plan` job counts as its own. `on.push.paths` names the files, and
the step's `kit()` repeats them: one that is there alone starts a run that builds and checks nothing, and is green.
And what the build job puts beside the native module is what the test jobs are handed (T555).

    python3 kit/tests/ci/unittest-lines.py ci.plan kit/tests/ci/plan_test.py
"""
import os, re, subprocess, tempfile, textwrap, unittest

HERE = os.path.dirname(os.path.abspath(__file__))


def text_of(path):
    with open(os.path.join(HERE, path), encoding="utf-8") as f:
        return f.read()


WORKFLOW = text_of("../../../.github/workflows/kit.yml")


def filter_of(workflow):
    """`on.push.paths`, in order: (whether it takes a file, or with `!` leaves it out; the pattern)."""
    block = re.search(r"^    paths:\n((?:      .*\n)+)", workflow, re.M).group(1)
    entries = [row.strip()[2:].strip("'\"") for row in block.splitlines() if not row.strip().startswith("#")]
    return [(not e.startswith("!"), e.lstrip("!")) for e in entries]


def step_of(workflow):
    """The step's `kit()`, as bash."""
    return re.search(r"^        kit\(\) \{.*?^        \}\n", workflow, re.M | re.S).group(0)


def entries_of(step):
    """What `kit()` lists: {(whether it says yes, the pattern)}."""
    rows = re.findall(r"^ +([^\s()]+)\) return ([01]) ;;", re.sub(r"\\\n +", "", step), re.M)
    return {(code == "0", pattern) for patterns, code in rows for pattern in patterns.split("|")}


def in_bash(pattern):
    """A pattern of the filter as `case` has it, where `*` takes a `/` too."""
    return pattern.replace("/**/*", "/*").replace("/**", "/*")


def differences(workflow):
    asked = {(takes, in_bash(pattern)) for takes, pattern in filter_of(workflow)}
    return sorted(pattern for _, pattern in asked ^ entries_of(step_of(workflow)))


def starts(path, entries):
    """Whether the filter takes the file: the last pattern that is its own says."""
    said = False
    for takes, pattern in entries:
        parts = re.split(r"(\*\*/|\*\*|\*)", pattern)
        if re.fullmatch("".join({"**/": "(.*/)?", "**": ".*", "*": "[^/]*"}.get(p, re.escape(p)) for p in parts), path):
            said = takes
    return said


def braces(words):
    """What bash makes of `a{b,c}`, for each of the words."""
    out = set()
    for word in words:
        head, _, rest = word.partition("{")
        inner, _, tail = rest.partition("}")
        out |= {head + part + tail for part in inner.split(",")} if rest else {word}
    return out


def programs(text, folder):
    """The system helper's programs that a text names in a folder."""
    return {os.path.basename(p) for p in braces(re.findall(rf"{folder}/((?:kit-system|rouge-menus)[\w{{}},-]*)", text))}


def without_player(text):
    return re.sub(r"^ +\S+-fake-player\n", "", text, flags=re.M).replace("power,player}", "power}")


class Programs(unittest.TestCase):
    def handed(self, workflow, job):
        """The programs that the hand-over names, that the test jobs may run, and that a hosted job may."""
        upload = re.search(r"name: kit-bin-.*?retention-days", workflow, re.S).group(0)
        return [programs(upload, "addon"), programs(re.search(r"chmod \+x kit/target/release/vinput.*", workflow).group(0), "addon"),
                programs(re.search(r"for f in release/vinput.*", job).group(0), "addon")]

    def test_what_the_build_makes_is_handed_on(self):
        built = programs(re.search(r"install -m 755 (target/release/kit-system.*) \.\./target/addon/", text_of("suite.sh")).group(1), "release")
        self.assertGreater(len(built), 4)
        job = text_of("../../../.github/workflows/kit-job.yml")
        self.assertEqual(self.handed(WORKFLOW, job), [built] * 3)
        self.assertIn("--bin kit-web-stand-in", text_of("suite.sh"))
        self.assertEqual([WORKFLOW.count("release/kit-web-stand-in"), job.count("release/kit-web-stand-in")], [2, 1])
        missing = built - {"kit-system-fake-player"}
        self.assertEqual(self.handed(without_player(WORKFLOW), without_player(job)), [missing] * 3)


class Plan(unittest.TestCase):
    def test_the_two_lists_are_the_same(self):
        self.assertGreater(len(filter_of(WORKFLOW)), 20)
        self.assertEqual(differences(WORKFLOW), [])

    def test_an_entry_that_one_of_them_lacks_is_named(self):
        for takes, pattern in filter_of(WORKFLOW):
            row = f"      - {pattern}\n" if takes else f"      - '!{pattern}'\n"
            self.assertEqual(WORKFLOW.count(row), 1, pattern)
            self.assertEqual(differences(WORKFLOW.replace(row, "")), [in_bash(pattern)])
            step = step_of(WORKFLOW)
            without = re.sub(rf"(?<=[\s|]){re.escape(in_bash(pattern))}(?=[|)])", "no/such/file", step, count=1)
            self.assertEqual(differences(WORKFLOW.replace(step, without)), sorted([in_bash(pattern), "no/such/file"]))

    def test_the_step_answers_as_the_filter_does(self):
        entries = filter_of(WORKFLOW)
        files = ["README.md", "os/README.md", "desktop/compositor/src/main.rs", "kit/README.md", "tools/other"]
        for _, pattern in entries:
            one = pattern.replace("**/*", "**").replace("**", "a/b.c").replace("*", "a")
            files += [one, one + ".md", one.replace("a/b.c", "b.md")]
        script = step_of(WORKFLOW) + 'while read -r f; do if kit "$f"; then echo "True $f"; else echo "False $f"; fi; done'
        said = subprocess.run(["bash", "-c", script], input="\n".join(files) + "\n", capture_output=True, text=True, check=True)
        self.assertEqual(said.stdout.splitlines(), [f"{starts(f, entries)} {f}" for f in files])


def plan_of(files, event="push", message="a change", full="false"):
    """What the plan job's first step writes for a branch that changes these files, `gh` faked."""
    script = re.search(r"^    - id: plan\n(?:      .*\n)*?      run: \|\n((?:        .*\n|\n)+)", WORKFLOW, re.M).group(1)
    with tempfile.TemporaryDirectory() as folder:
        with open(os.path.join(folder, "gh"), "w") as f:
            f.write("#!/bin/sh\nprintf '%s\\n' " + " ".join([str(len(files)), *files]) + "\n")
        os.chmod(os.path.join(folder, "gh"), 0o755)
        env = {"PATH": folder + os.pathsep + os.environ["PATH"], "GITHUB_OUTPUT": os.path.join(folder, "out"),
               "GITHUB_STEP_SUMMARY": os.path.join(folder, "summary"), "GITHUB_REPOSITORY": "o/r", "GITHUB_SHA": "s",
               "BASE": "main", "EVENT": event, "MESSAGE": message}
        env.update({k: "false" for k in ("ASK_X86_64", "ASK_MACOS", "ASK_AUTOCORRECT")}, ASK_FULL=full)
        subprocess.run(["bash", "-eo", "pipefail", "-c", textwrap.dedent(script)], env=env, check=True, capture_output=True)
        with open(env["GITHUB_OUTPUT"]) as f:
            return dict(row.strip().split("=", 1) for row in f)


class ShortPath(unittest.TestCase):
    def test_only_apps_and_prose_may_go_the_short_way(self):
        for files in (["apps/files/src/a.ts"], ["apps/files/src/a.ts", "apps/README.md", "kit/docs/ci.md", "tasks/T1-x.md"]):
            said = plan_of(files)
            self.assertEqual((said.get("apps"), said["kit"], said["x86_64"], said["macos"]), ("true", "true", "false", "false"), files)
        for files in (["apps/files/src/a.ts", "kit/crates/core/src/lib.rs"], ["apps/files/src/a.ts", "package-lock.json"],
                      ["kit/apps/tasks/src/a.ts"], ["os/elements/a.bst", "apps/files/src/a.ts"], ["tasks/T1-x.md"],
                      # Markdown that is code to kit(): the Tasks app's fixture, which its parts draw.
                      ["kit/apps/tasks/fixture/tasks/T1-a.md"], ["apps/files/src/a.ts", "kit/apps/tasks/fixture/tasks/T1-a.md"]):
            self.assertNotIn("apps", plan_of(files), files)
        self.assertNotIn("apps", plan_of(["apps/files/src/a.ts"], event="workflow_dispatch"))
        self.assertNotIn("apps", plan_of(["apps/files/src/a.ts"], message="all of it [x86_64]"))


class Rounds(unittest.TestCase):
    """Who runs every round of the checks that repeat themselves (kit/tests/lib/rounds.py)."""

    def test_a_branch_that_changes_nothing_they_judge_runs_fewer(self):
        for files in (["kit/packages/icons/src/a.ts"], ["kit/packages/components/src/button.tsx", "desktop/compositor/README.md"]):
            self.assertEqual(plan_of(files)["full"], "false", files)

    def test_every_other_run_has_them_all(self):
        folder = os.path.join(HERE, "../../packages/components/test")
        checks = [f for f in sorted(os.listdir(folder)) if f.endswith(".py") and "from rounds import" in text_of(f"../../packages/components/test/{f}")]
        self.assertGreater(len(checks), 2)
        for f in [f"kit/packages/components/test/{c}" for c in checks] + ["kit/crates/core/src/lib.rs", "kit/packages/components/src/menuRow.tsx"]:
            self.assertEqual(plan_of([f, "kit/packages/icons/src/a.ts"])["full"], "true", f)
        other = ["kit/packages/icons/src/a.ts"]
        self.assertEqual(plan_of(other, message="a change [full]")["full"], "true")
        self.assertEqual(plan_of(other, full="true")["full"], "true")
        # No plan on main: nothing says fewer.
        self.assertEqual(re.findall(r"KIT_FEWER_ROUNDS: (.*)", WORKFLOW), ["${{ needs.plan.outputs.full == 'false' && '1' || '' }}"])


APPS = os.path.join(HERE, "../../../apps")


def reads_apps(text, names):
    """Whether a text reads a file of the repository's apps/ (not kit/apps): by an app's own folder, or
    by a path that says apps/ from outside kit/. A comment is not reading."""
    code = "\n".join(row for row in text.splitlines() if not row.lstrip().startswith(("#", "//", "*", "/*")))
    one = "|".join(map(re.escape, names))
    patterns = (
        rf"(?<!kit/)(?<!rouge/)(?<!share/)\bapps/(?:{one})(?![\w.-])",  # apps/files, $kit/../apps/files
        r"\.\./apps/\*",  # a list's `../apps/*/src`
        r"""["']\.\./apps(?:["'/]|/create-)""",  # join(kit, "../apps")
        r"""[(\[]["']kit["'], ["']apps["'][)\]]""",  # for d in ("kit", "apps")
        r"""KIT, ["']\.\.["'], ["']apps["']""",
        r"""dirname\(\w+\), ["']apps["']""",  # join(dirname(KIT), "apps")
    )
    return any(re.search(p, code) for p in patterns)


class BuiltKey(unittest.TestCase):
    def test_what_a_crate_reads_outside_its_folder_is_in_the_key(self):
        """built.sh takes an earlier run's files when the key is the same: a file compiled in and not
        in the key would be taken stale."""
        root = os.path.realpath(os.path.join(HERE, "../../.."))
        keyed = re.search(r"^sources=\((.*?)\)$", text_of("built.sh"), re.M | re.S).group(1).split()
        tracked = subprocess.run(["git", "ls-files", "-z", "--", "kit/crates", "kit/system", "kit/tests/tools"], cwd=root, capture_output=True, text=True)
        read = set()
        for f in tracked.stdout.split("\0"):
            if f.endswith(".rs"):
                with open(os.path.join(root, f), encoding="utf-8") as text:
                    for path in re.findall(r'(?:include_(?:str|bytes)!\(|#\[path = )"(\.\./[^"]+)"', text.read()):
                        read.add(os.path.relpath(os.path.normpath(os.path.join(root, os.path.dirname(f), path)), root))
        self.assertIn("kit/design/theme.css", read)
        self.assertEqual(sorted(r for r in read if not any(r == k or r.startswith(k + "/") for k in keyed)), [])


class AppsReaders(unittest.TestCase):
    def listed(self):
        rows = [row.split() for row in text_of("apps-readers").splitlines() if row and not row.startswith("#")]
        return {path: job for path, job in rows}

    def test_every_reader_of_apps_is_listed(self):
        root = os.path.join(HERE, "../../..")
        names = sorted(n for n in os.listdir(APPS) if os.path.isdir(os.path.join(APPS, n)))
        self.assertIn("files", names)
        listed = self.listed()
        tracked = subprocess.run(["git", "ls-files", "-z", "--", "kit", "tools"], cwd=root, capture_output=True, text=True)
        files = [f for f in tracked.stdout.split("\0") if f.endswith((".py", ".sh", ".mjs", ".js", ".ts", ".tsx", ".json"))
                 and not f.startswith("kit/docs/") and f != "kit/tests/ci/plan_test.py"]
        self.assertGreater(len(files), 500)
        found = set()
        for f in files:
            with open(os.path.join(root, f), encoding="utf-8", errors="replace") as text:
                if reads_apps(text.read(), names):
                    found.add(f)
        self.assertEqual(sorted(found - set(listed)), [], "reads apps/ and is not in kit/tests/ci/apps-readers")
        self.assertEqual(sorted(set(listed) - found), [], "in kit/tests/ci/apps-readers and reads apps/ no more")

    def test_a_new_reader_is_seen(self):
        names = ["files", "settings"]
        for line in ('cd "$kit/../apps/files"', 'open(f"{REPO}/apps/settings/src/x")', 'for d in ("kit", "apps"):',
                     'join(kit, "../apps")', '"include": ["../apps/*/src"]', 'os.path.join(KIT, "..", "apps", "files")'):
            self.assertTrue(reads_apps(line, names), line)
        for line in ('os.path.join(KIT, "apps", "tasks")', "kit/apps/files", "/usr/lib/rouge/apps/files", "# apps/files",
                     "// As apps/files does"):
            self.assertFalse(reads_apps(line, names), line)

    def test_the_short_path_runs_the_listed_jobs(self):
        suites = re.findall(r"^  apps-(?:arm64|x86_64):\n(?:    .*\n|\n)*?        suite: \[(.*)\]$", WORKFLOW, re.M)
        self.assertEqual(len(suites), 2)
        named = {job for job in self.listed().values() if job != "none"}
        for row in suites:
            self.assertEqual(set(row.split(", ")), named)
        screens = re.search(r"^apps-screens\)\n.*?;;", text_of("suite.sh"), re.M | re.S).group(0)
        self.assertIn("--only files-home,settings", screens)
        self.assertIn("--only clean-install", screens)


if __name__ == "__main__":
    unittest.main()
