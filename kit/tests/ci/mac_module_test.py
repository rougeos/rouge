#!/usr/bin/env python3
"""Which native module for macOS a worktree takes without compiling it (T673, T2087): the stamp and
the name of its inputs (apps/canvas/dev/addon-inputs), the modules our workflow keeps for main and
for a branch (dev/addon-prebuilt), the command that has a branch's made (tests/tools/ci), and the
workflow's own limits. A small git repository stands in for ours, and
`gh` for GitHub: it gives answers written in the form the API gave on 2026-12-23. Nothing is asked
of GitHub and nothing is compiled.

    python3 kit/tests/ci/unittest-lines.py ci.mac-module kit/tests/ci/mac_module_test.py
"""
import hashlib, json, os, platform, pwd, re, shutil, subprocess, tempfile, unittest, zipfile

KIT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DEV = os.path.join(KIT, "apps/canvas/dev")
WORKFLOW = os.path.join(KIT, "../.github/workflows/kit-mac-module.yml")
HERE, ELSEWHERE = 1491958792, 1500000001
NODE = "kit_node_host.node"
GH = """#!/usr/bin/env bash
# gh api repos/rougeos/rouge/PATH [...]: the file of that name in $ANSWERS, noted in $ANSWERS/asked
# gh workflow run ...: noted in $ANSWERS/started; prints a run's address, as gh does
if [ "$1" = workflow ]; then echo "$*" >> "$ANSWERS/started"; echo https://github.com/rougeos/rouge/actions/runs/9; exit; fi
p=${2#repos/rougeos/rouge/}; p=${p%%\\?*}; echo "$p" >> "$ANSWERS/asked"
echo "$HOME" >> "$ANSWERS/homes"
f=$ANSWERS/$(tr / _ <<<"$p"); [ -f "$f" ] || { echo "HTTP 404: $2" >&2; exit 1; }
# A list of artifacts by name holds those of that name alone, the query read as GitHub reads it: a form,
# in which "+" is a space.
[[ $p == actions/artifacts && $2 == *name=* ]] && exec python3 -c 'import json, sys, urllib.parse
want = urllib.parse.parse_qs(urllib.parse.urlsplit(sys.argv[2]).query)["name"][0]
listed = json.load(open(sys.argv[1]))
listed["artifacts"] = [a for a in listed["artifacts"] if a["name"] == want]
json.dump(listed, sys.stdout)' "$f" "$2"
exec cat "$f"
"""
FILES = {
    "kit/Cargo.toml": "[workspace]\n", "kit/Cargo.lock": "lock\n", "kit/rust-toolchain.toml": "1\n",
    "kit/design/theme.css": "a{}\n", "kit/crates/node-host/build-addon.sh": "cargo build\n",
    "kit/crates/node-host/Cargo.toml": 'default = ["hunspell"]\n', "kit/crates/node-host/src/lib.rs": "mod a;\n",
    "kit/crates/core/Cargo.toml": "[package]\n", "kit/crates/core/src/lib.rs": "fn a() {}\n",
    "kit/crates/core/src/linux.rs": "// Not in a Mac's build.\n",
    "kit/crates/core/tests/a.rs": "#[test]\n", "kit/crates/core/README.md": "words\n",
}
READ = ["kit/crates/node-host/src/lib.rs", "kit/crates/core/src/lib.rs", "kit/design/theme.css"]


def sha(data):
    return hashlib.sha256(data).hexdigest()


class Case(unittest.TestCase):
    def setUp(self):
        self.dir = os.path.realpath(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.dir)
        self.top, self.build, self.answers, bin_ = (os.path.join(self.dir, d) for d in ("repo", "build", "answers", "bin"))
        for d in (self.top, self.build, self.answers, bin_):
            os.mkdir(d)
        with open(os.path.join(bin_, "gh"), "w") as f:
            f.write(GH)
        os.chmod(os.path.join(bin_, "gh"), 0o755)
        drop = ("KIT_ADDON_FEATURES", "GITHUB_ACTIONS", "RUSTFLAGS")
        self.env = {k: v for k, v in os.environ.items() if k not in drop and not k.startswith(("GIT_", "CARGO_"))}
        self.env.update(PATH=bin_ + os.pathsep + self.env["PATH"], ANSWERS=self.answers, KIT_MAC_BUILD=self.build,
                        GIT_CONFIG_GLOBAL="/dev/null", GIT_CONFIG_SYSTEM="/dev/null")
        for rel, text in FILES.items():
            self.write(rel, text)
        self.git("init", "-q", "-b", "main")
        self.commit("first")
        self.git("clone", "-q", "--bare", self.top, os.path.join(self.dir, "origin.git"))
        self.git("remote", "add", "origin", os.path.join(self.dir, "origin.git"))
        self.git("fetch", "-q", "origin")

    # The stand-in repository.
    def write(self, rel, text):
        path = os.path.join(self.top, rel)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w") as f:
            f.write(text)

    def git(self, *args):
        p = subprocess.run(["git", "-C", self.top, "-c", "user.name=a", "-c", "user.email=a@b", "-c", "commit.gpgsign=false", *args],
                           capture_output=True, text=True, env=self.env)
        if p.returncode:
            raise AssertionError(p.stderr)
        return p.stdout.strip()

    def commit(self, message):
        self.git("add", "-A")
        self.git("commit", "-q", "-m", message)
        return self.git("rev-parse", "HEAD")

    def run_(self, tool, *args, **env):
        return subprocess.run([os.path.join(DEV, tool), *args], capture_output=True, text=True, env={**self.env, **env})

    def key(self, *args, **env):
        p = self.run_("addon-inputs", "key", self.top, *args, **env)
        self.assertEqual(p.returncode, 0, p.stderr)
        return p.stdout.strip()

    def module(self, folder, data=b"module", read=READ, **env):
        """A module built from the repository as it is, with its stamp."""
        os.makedirs(folder, exist_ok=True)
        module, dep = os.path.join(folder, NODE), os.path.join(self.dir, "lib.d")
        with open(module, "wb") as f:
            f.write(data)
        with open(dep, "w") as f:
            f.write(f"{module}: " + " ".join(os.path.join(self.top, r) for r in read) + " /registry/src/x.rs\n")
        p = self.run_("addon-inputs", "stamp", self.top, dep, module, **env)
        return module, p

    def matches(self, module, **env):
        return self.run_("addon-inputs", "match", self.top, module, **env).returncode == 0

    # What GitHub answers.
    def kept(self, commit=None, change=None, artifact=None, run=None, by=None, facts=None, members=None, digest=None):
        """main's workflow keeps the module of the repository as it is; each argument changes one thing."""
        commit = commit or self.git("rev-parse", "HEAD")
        folder = os.path.join(self.dir, "made")
        module, p = self.module(folder, GITHUB_ACTIONS="true", GITHUB_RUN_ID="5")
        self.assertEqual(p.returncode, 0, p.stderr)
        p = self.run_("addon-prebuilt", "pack", self.top, module, os.path.join(self.dir, "packed"))
        self.assertEqual(p.returncode, 0, p.stderr)
        packed = os.path.join(self.dir, "packed")
        said = json.load(open(os.path.join(packed, "facts.json")))
        said.update({"commit": commit, **(facts or {})})
        json.dump(said, open(os.path.join(packed, "facts.json"), "w"))
        if change:
            change(packed)
        data = os.path.join(self.answers, "actions_artifacts_7_zip")
        with zipfile.ZipFile(data, "w") as z:
            for name in members or sorted(os.listdir(packed)):
                z.write(os.path.join(packed, name), name) if os.path.exists(os.path.join(packed, name)) else z.writestr(name, "x")
        made = {"id": 5, "repository_id": HERE, "head_repository_id": HERE, "head_branch": "main", "head_sha": commit, **(by or {})}
        one = {"id": 7, "name": "kit-mac-module-" + self.key(), "size_in_bytes": os.path.getsize(data), "expired": False,
               "digest": digest or "sha256:" + sha(open(data, "rb").read()), "created_at": "2026-12-23T07:02:01Z",
               "expires_at": "2026-12-26T07:02:01Z", "workflow_run": made, **(artifact or {})}
        its = {"id": 5, "path": ".github/workflows/kit-mac-module.yml", "event": "push", "head_branch": "main", "head_sha": commit,
               "repository": {"id": HERE, "full_name": "rougeos/rouge"}, "head_repository": {"id": HERE}, **(run or {})}
        json.dump({"total_count": 1, "artifacts": [one]}, open(os.path.join(self.answers, "actions_artifacts"), "w"))
        json.dump(its, open(os.path.join(self.answers, "actions_runs_5"), "w"))

    def fetch(self):
        return self.run_("addon-prebuilt", "fetch", self.top)

    def asked(self):
        path = os.path.join(self.answers, "asked")
        return open(path).read().split() if os.path.exists(path) else []

    def refused(self, why):
        p = self.fetch()
        self.assertEqual((p.returncode, p.stdout), (1, ""), p.stderr)
        self.assertIn(why, p.stderr)
        root = os.path.join(self.build, "prebuilt")
        self.assertEqual([d for d in os.listdir(root) if not d.startswith((".lock-", ".none-"))], [], "something was kept")


class Stamp(Case):
    def differs(self, rel, text, **env):
        module, p = self.module(os.path.join(self.dir, "m"))
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertTrue(self.matches(module))
        self.write(rel, text)
        self.assertFalse(self.matches(module), rel)

    def test_stamp_source(self):
        self.differs("kit/crates/core/src/lib.rs", "fn b() {}\n")

    def test_stamp_crate_features(self):
        self.differs("kit/crates/node-host/Cargo.toml", 'default = ["hunspell", "overlay-surfaces"]\n')

    def test_stamp_build_script_appears(self):
        self.differs("kit/crates/core/build.rs", "fn main() {}\n")

    def test_stamp_cargo_settings_appear(self):
        self.differs("kit/.cargo/config.toml", "[build]\n")

    def test_stamp_build_command(self):
        self.differs("kit/crates/node-host/build-addon.sh", "cargo build --features x\n")

    def test_stamp_features_asked(self):
        module, _ = self.module(os.path.join(self.dir, "m"), KIT_ADDON_FEATURES="test-hooks b")
        self.assertFalse(self.matches(module))
        self.assertTrue(self.matches(module, KIT_ADDON_FEATURES="b,test-hooks"))
        # And the other way: a module built without them is not taken by who asks for some.
        plain, _ = self.module(os.path.join(self.dir, "plain"))
        self.assertTrue(self.matches(plain))
        self.assertFalse(self.matches(plain, KIT_ADDON_FEATURES="terminal-engine"))

    def test_stamp_module_replaced(self):
        module, _ = self.module(os.path.join(self.dir, "m"))
        with open(module, "wb") as f:
            f.write(b"another")
        self.assertFalse(self.matches(module))

    def test_stamp_older_form(self):
        module, _ = self.module(os.path.join(self.dir, "m"))
        lines = [l for l in open(module + ".inputs") if "  " in l and "absent" not in l and "node-host/Cargo.toml" not in l]
        open(module + ".inputs", "w").writelines(lines)
        self.assertFalse(self.matches(module))

    def test_stamp_other_platforms_file(self):
        module, _ = self.module(os.path.join(self.dir, "m"))
        self.write("kit/crates/core/src/linux.rs", "// Changed.\n")
        self.assertTrue(self.matches(module))

    def test_stamp_refuses_settings_it_cannot_see(self):
        module, p = self.module(os.path.join(self.dir, "m"), RUSTFLAGS="-C target-cpu=native")
        self.assertNotEqual(p.returncode, 0)
        self.assertFalse(os.path.exists(module + ".inputs"))

    def test_stamp_refuses_a_file_no_key_covers(self):
        self.write("kit/crates/new/src/lib.rs", "\n")
        module, p = self.module(os.path.join(self.dir, "m"), read=READ + ["kit/crates/new/src/lib.rs"])
        self.assertIn("kit/crates/new/src/lib.rs", p.stderr)
        self.assertFalse(os.path.exists(module + ".inputs"))

    def test_stamp_refuses_an_engine_linked_here(self):
        module, p = self.module(os.path.join(self.dir, "vt"), KIT_ADDON_FEATURES="terminal-engine")
        self.assertIn("another libghostty-vt", p.stderr)
        self.assertFalse(os.path.exists(module + ".inputs"))
        module, p = self.module(os.path.join(self.dir, "vt-run"), KIT_ADDON_FEATURES="terminal-engine", GITHUB_ACTIONS="true", GITHUB_RUN_ID="5")
        self.assertTrue(os.path.exists(module + ".inputs"), p.stderr)

    def test_first_built_here(self):
        a, _ = self.module(os.path.join(self.dir, "a"), GITHUB_ACTIONS="true", GITHUB_RUN_ID="5")
        b, _ = self.module(os.path.join(self.dir, "b"))
        first = lambda *x: self.run_("addon-inputs", "first", self.top, *x).stdout.strip()
        self.assertEqual(first("/none", a, b), a)
        self.assertEqual(first("--built-here", a, b), b)
        self.assertEqual(first("--built-here", a), "")


THEME = "kit/design/theme.css"
TOKENS = """@theme {
  --color-only-through-var: light-dark(#f0b100, #d08700);
  --color-never-read: #ffffff;
  --color-selection: #112233;
  --caret-width: 2px;
  --caret-ink: var(--color-only-through-var);
}
"""


class Theme(Case):
    """Of the theme a module holds only what the core reads (T2014)."""

    def built(self, css=TOKENS):
        self.write(THEME, css)
        module, p = self.module(os.path.join(self.dir, "m"))
        self.assertEqual(p.returncode, 0, p.stderr)
        return module, self.key()

    def stays(self, before, css):
        module, key = before
        self.write(THEME, css)
        self.assertTrue(self.matches(module), css)
        self.assertEqual(self.key(), key)

    def changes(self, before, css):
        module, key = before
        self.write(THEME, css)
        self.assertFalse(self.matches(module), css)
        self.assertNotEqual(self.key(), key)

    def test_theme_value_the_core_does_not_read(self):
        before = self.built()
        self.stays(before, TOKENS.replace("#ffffff", "#000000") + "/* words */ a{}\n")

    def test_theme_value_the_core_reads(self):
        before = self.built()
        self.changes(before, TOKENS.replace("#112233", "#445566"))
        self.changes(before, TOKENS.replace("--caret-width: 2px", "--caret-width: 3px"))
        self.changes(before, TOKENS + ".dark { --color-selection: #000000; }\n")

    def test_theme_value_read_through_var(self):
        before = self.built()
        self.changes(before, TOKENS.replace("#f0b100", "#00ff00"))

    def test_theme_value_begins_to_be_read_through_var(self):
        css = TOKENS.replace("--color-selection: #112233", "--color-selection: var(--color-never-read)")
        before = self.built(css)
        self.changes(before, css.replace("#ffffff", "#000000"))

    def test_theme_stamp_of_the_whole_file(self):
        module, _ = self.built()
        lines = [f"{sha(TOKENS.encode())}  {THEME}\n" if l.endswith(f"  {THEME}\n") else l for l in open(module + ".inputs")]
        open(module + ".inputs", "w").writelines(lines)
        self.assertTrue(self.matches(module))
        self.write(THEME, TOKENS + "a{}\n")
        self.assertFalse(self.matches(module))

    def test_theme_names_are_those_the_core_asks_for(self):
        with open(os.path.join(KIT, "crates/core/src/theme.rs")) as f:
            code = "".join(l for l in f if not l.lstrip().startswith("//"))
        asked = set(re.findall(r'"(?:--)?([a-z0-9]+(?:-[a-z0-9]+)+):?"', code))
        with open(os.path.join(DEV, "addon-inputs")) as f:
            listed = f.read().split('THEME_READS = """')[1].split('"""')[0].split()
        self.assertGreater(len(asked), 20)
        self.assertEqual(sorted(asked), sorted(listed))

    def test_why_names_what_differs(self):
        module, _ = self.built()
        self.write(THEME, TOKENS.replace("#112233", "#445566"))
        self.write("kit/crates/core/src/lib.rs", "fn b() {}\n")
        said = self.run_("addon-inputs", "why", self.top, "/none", module).stdout
        self.assertIn(f"{module}, differs in: kit/crates/core/src/lib.rs, {THEME} (a value the module holds)", said)
        self.assertIn("no kept module", self.run_("addon-inputs", "why", self.top, "/none").stdout)


class Key(Case):
    def test_key_of_files_and_of_commit(self):
        self.assertEqual(self.key(), self.key("--commit", "HEAD"))

    def test_key_changes_with_an_input(self):
        before = self.key()
        for rel in ("kit/crates/core/src/lib.rs", "kit/crates/node-host/Cargo.toml", "kit/Cargo.lock", "kit/.cargo/config.toml", "kit/crates/core/src/new.rs"):
            self.write(rel, "changed\n")
            self.assertNotEqual(self.key(), before, rel)
            self.assertEqual(self.key("--commit", "HEAD"), before)
            before = self.key()
            self.commit(rel)

    def test_key_stays_for_what_is_not_built(self):
        before = self.key()
        for rel in ("kit/crates/core/tests/a.rs", "kit/crates/core/README.md", "apps/a.ts", "kit/crates/web/src/lib.rs"):
            self.write(rel, "changed\n")
        self.assertEqual(self.key(), before)


class Fetch(Case):
    def test_fetch_takes_mains(self):
        self.kept()
        p = self.fetch()
        self.assertEqual(p.returncode, 0, p.stderr)
        module = p.stdout.strip()
        self.assertEqual(open(module, "rb").read(), b"module")
        self.assertTrue(self.matches(module) and os.access(module, os.X_OK))
        asked = len(self.asked())
        self.assertEqual(self.fetch().stdout.strip(), module)
        self.assertEqual(len(self.asked()), asked, "GitHub was asked again for a module kept here")

    def test_fetch_takes_a_module_with_a_feature(self):
        # Its name holds a "+".
        self.env.update(KIT_ADDON_FEATURES="terminal-engine")
        self.kept(artifact={"name": f"kit-mac-module-{self.key()}+terminal-engine"})
        p = self.fetch()
        self.assertEqual(p.returncode, 0, p.stderr)

    def test_fetch_takes_one_started_by_hand(self):
        self.kept(run={"event": "workflow_dispatch"})
        self.assertEqual(self.fetch().returncode, 0)

    def test_fetch_learns_of_a_new_main(self):
        self.write("kit/crates/core/src/lib.rs", "fn c() {}\n")
        self.commit("landed")
        self.git("push", "-q", os.path.join(self.dir, "origin.git"), "main")
        self.kept()
        self.assertEqual(self.fetch().returncode, 0)

    def test_fetch_asks_from_the_persons_home(self):
        # An app of ours gives what it starts another HOME, and `gh` has no sign-in there: a press on
        # Open Preview in the Tasks app compiled for four minutes instead of fetching.
        self.kept()
        self.env["HOME"] = self.build
        self.assertEqual(self.fetch().returncode, 0)
        with open(os.path.join(self.answers, "homes")) as f:
            self.assertEqual(set(f.read().split()), {pwd.getpwuid(os.getuid()).pw_dir})

    def test_fetch_none(self):
        json.dump({"total_count": 0, "artifacts": []}, open(os.path.join(self.answers, "actions_artifacts"), "w"))
        self.refused("kept none")
        self.refused("less than two minutes ago")
        self.assertEqual(self.asked(), ["actions/artifacts"], "asked more than once")

    def test_fetch_no_answer(self):
        self.refused("GitHub did not answer")

    def test_fetch_refuses_another_branch(self):
        self.kept(by={"head_branch": "kit/other"})
        self.refused("kept none")

    def test_fetch_refuses_another_repository(self):
        self.kept(by={"head_repository_id": ELSEWHERE})
        self.refused("kept none")

    def test_fetch_refuses_a_run_of_another_repository(self):
        self.kept(run={"head_repository": {"id": ELSEWHERE}})
        self.refused("kept none")

    def test_fetch_refuses_another_workflow(self):
        self.kept(run={"path": ".github/workflows/kit.yml"})
        self.refused("kept none")

    def test_fetch_refuses_a_pull_request(self):
        self.kept(run={"event": "pull_request"})
        self.refused("kept none")

    def test_fetch_refuses_expired_or_renamed(self):
        self.kept(artifact={"expired": True})
        self.refused("kept none")

    def test_fetch_refuses_another_name(self):
        self.kept(artifact={"name": "kit-mac-module-other"})
        self.refused("kept none")

    def test_fetch_refuses_a_commit_not_in_main(self):
        self.write("note", "not landed\n")
        self.kept(commit=self.commit("never landed"))
        self.refused("is not in origin/main")

    def test_fetch_refuses_a_commit_that_is_none(self):
        self.kept(commit="refs/heads/main")
        self.refused("is not in origin/main")

    def test_fetch_refuses_a_commit_of_other_inputs(self):
        first = self.git("rev-parse", "HEAD")
        self.write("kit/crates/core/src/lib.rs", "fn c() {}\n")
        self.commit("landed")
        self.git("push", "-q", "origin", "main")
        self.kept(commit=first)
        self.refused("has other inputs")

    def test_fetch_refuses_other_bytes(self):
        self.kept(digest="sha256:" + "0" * 64)
        self.refused("GitHub's digest")

    def test_fetch_refuses_no_digest(self):
        self.kept(artifact={"digest": None})
        self.refused("no digest")

    def test_fetch_refuses_a_module_its_facts_do_not_name(self):
        self.kept(change=lambda d: open(os.path.join(d, NODE), "wb").write(b"other"))
        self.refused("not the one its facts say")

    def test_fetch_refuses_a_stamp_of_other_inputs(self):
        def change(d):
            path = os.path.join(d, NODE + ".inputs")
            text = open(path).read()
            open(path, "w").write(text.replace(sha(FILES["kit/crates/core/src/lib.rs"].encode()), "0" * 64))
        self.kept(change=change)
        self.refused("not this checkout's")

    def test_fetch_refuses_facts_of_another_commit(self):
        self.kept(facts={"commit": "0" * 40})
        self.refused("another commit")

    def test_fetch_refuses_more_files(self):
        self.kept(members=[NODE, NODE + ".inputs", "facts.json", "../../escaped"])
        self.refused("does not hold what")

    def test_exists(self):
        ask = lambda: self.run_("addon-prebuilt", "exists", self.top, "--commit", "HEAD").returncode
        self.assertEqual(ask(), 3)
        self.kept()
        self.assertEqual(ask(), 0)
        self.kept(by={"head_repository_id": ELSEWHERE})
        self.assertEqual(ask(), 1)


class Branch(Case):
    """A branch's module, made by a run by hand (T2087). self.top is a worktree on kit/x, whose Rust
    is not main's; self.main is the main checkout."""
    def setUp(self):
        super().setUp()
        self.main, self.top = self.top, os.path.join(self.dir, "wt")
        subprocess.run(["git", "-C", self.main, "worktree", "add", "-q", "-b", "kit/x", self.top], check=True, env=self.env)
        self.write("kit/crates/core/src/lib.rs", "fn mine() {}\n")
        self.head = self.commit("its Rust")
        self.push()

    def push(self, branch="kit/x"):
        self.git("push", "-q", "origin", f"HEAD:refs/heads/{branch}")

    def documents(self, message="words"):
        """A commit that changes nothing the module is made of."""
        self.write("note.md", message + "\n")
        return self.commit(message)

    def made(self, commit=None, branch="kit/x", by=None, run=None):
        self.kept(commit=commit, by={"head_branch": branch, **(by or {})},
                  run={"head_branch": branch, "event": "workflow_dispatch", **(run or {})})

    def takes(self):
        p = self.fetch()
        self.assertEqual(p.returncode, 0, p.stderr)
        return p.stdout.strip(), p.stderr

    def test_branch_takes_its_own_and_says_so(self):
        self.made()
        module, said = self.takes()
        self.assertIn(f"the branch's, kit/x, commit {self.head[:9]}, run 5", said)
        self.assertTrue(self.matches(module))
        again, said = self.takes()
        self.assertEqual(again, module)
        self.assertIn("the branch's, kit/x, run 5, kept here", said)

    def test_branch_takes_mains_first(self):
        self.git("reset", "-q", "--hard", "origin/main")
        self.kept()
        self.assertIn("main's own", self.takes()[1])

    def test_branch_takes_its_older_commit_of_the_same_inputs(self):
        self.documents()
        self.push()
        self.documents("not pushed")
        self.made(commit=self.head)
        self.assertIn(self.head[:9], self.takes()[1])

    def test_branch_refuses_its_older_commit_of_other_inputs(self):
        self.write("kit/crates/core/src/lib.rs", "fn later() {}\n")
        self.commit("later Rust")
        self.push()
        self.made(commit=self.head)
        self.refused("has other inputs")

    def test_branch_refuses_a_commit_origin_has_not_on_it(self):
        self.made(commit=self.documents("not pushed"))
        self.refused("is not on the branch as origin has it")

    def test_branch_refuses_a_commit_the_checkout_has_not(self):
        newer = self.documents()
        self.push()
        self.git("reset", "-q", "--hard", self.head)
        self.made(commit=newer)
        self.refused("is not in this checkout's history")

    def test_branch_refuses_a_commit_of_another_branch_with_the_same_inputs(self):
        self.git("checkout", "-q", "-b", "kit/y")
        other = self.documents("another branch's")
        self.push("kit/y")
        self.git("checkout", "-q", "kit/x")
        self.made(commit=other)
        self.refused("is not on the branch as origin has it")

    def test_branch_refuses_another_branchs_artifact(self):
        self.made(by={"head_branch": "kit/y"})
        self.refused("none is kept of a run by hand")

    def test_branch_refuses_a_run_that_says_another_branch(self):
        self.made(run={"head_branch": "kit/y"})
        self.refused("none is kept of a run by hand")

    def test_branch_refuses_a_run_that_a_push_started(self):
        self.made(run={"event": "push"})
        self.refused("none is kept of a run by hand")

    def test_branch_refuses_another_repository(self):
        self.made(by={"head_repository_id": ELSEWHERE})
        self.refused("none is kept of a run by hand")

    def test_branch_refuses_what_origin_no_longer_has(self):
        self.made()
        # Gone there; this machine's view of it stays.
        self.git("--git-dir", os.path.join(self.dir, "origin.git"), "update-ref", "-d", "refs/heads/kit/x")
        self.refused("could not be fetched")

    def test_branch_module_is_for_that_branch_alone(self):
        self.made()
        module, _ = self.takes()
        self.git("checkout", "-q", "-b", "kit/y")
        self.push("kit/y")
        # The same inputs: nothing but the branch keeps it from being taken.
        self.assertFalse(self.matches(module))
        self.assertIn("the branch it is for (kit/x)", self.run_("addon-inputs", "why", self.top, module).stdout)
        self.assertEqual(self.run_("addon-inputs", "first", self.top, module).returncode, 1)
        self.refused_branch("none is kept of a run by hand")
        self.git("checkout", "-q", "--detach")
        self.assertFalse(self.matches(module))

    def refused_branch(self, why):
        p = self.fetch()
        self.assertEqual((p.returncode, p.stdout), (1, ""), p.stderr)
        self.assertIn(why, p.stderr)

    def test_branch_none_for_the_main_checkout(self):
        self.made()
        module, _ = self.takes()
        # The main checkout on the very branch: neither the one kept here nor one fetched.
        subprocess.run(["git", "-C", self.main, "worktree", "remove", "--force", self.top], check=True, env=self.env)
        self.top = self.main
        self.git("checkout", "-q", "kit/x")
        self.assertFalse(self.matches(module))
        self.refused_branch("kept none")
        shutil.rmtree(os.path.join(self.build, "prebuilt"))
        self.refused("kept none")

    def test_branch_none_is_its_own(self):
        self.made(branch="kit/y")
        self.refused("none is kept of a run by hand")
        asked = len(self.asked())
        self.refused("less than two minutes ago")
        self.assertEqual(len(self.asked()), asked)
        self.git("checkout", "-q", "-b", "kit/y")
        self.push("kit/y")
        self.takes()

    def test_branch_exists(self):
        ask = lambda *a: self.run_("addon-prebuilt", "exists", self.top, *a).returncode
        self.made()
        self.assertEqual(ask("--branch", "kit/x"), 0)
        self.assertEqual(ask("--commit", "HEAD", "--branch", "kit/x"), 0)
        self.assertEqual(ask(), 1)
        self.made(commit=self.documents("not pushed"))
        self.assertEqual(ask("--branch", "kit/x"), 1)

    def ci(self, *args):
        for rel in ("apps/canvas/dev/addon-inputs", "apps/canvas/dev/addon-prebuilt", "tests/tools/ci", "tests/tools/github_runs.py"):
            to = os.path.join(self.top, "kit", rel)
            os.makedirs(os.path.dirname(to), exist_ok=True)
            shutil.copy(os.path.join(KIT, rel), to)
        return subprocess.run([os.path.join(self.top, "kit/tests/tools/ci"), *args], capture_output=True, text=True, cwd=self.top, env=self.env)

    def workflow(self, text):
        self.write(".github/workflows/kit-mac-module.yml", text)
        self.git("add", ".github")
        self.git("commit", "-q", "-m", "the workflow")
        self.push()

    def started(self):
        path = os.path.join(self.answers, "started")
        return open(path).read().splitlines() if os.path.exists(path) else []

    def test_ci_has_a_branchs_module_made(self):
        self.workflow(open(WORKFLOW).read())
        self.write(".gitignore", "/build/\n")
        json.dump({"total_count": 0, "artifacts": []}, open(os.path.join(self.answers, "actions_artifacts"), "w"))
        p = self.ci("module", "--branch", "kit/x")
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertEqual(self.started(), ["workflow run kit-mac-module.yml --ref kit/x"])
        self.assertIn("actions/runs/9", p.stdout)

    def test_ci_starts_none_for_a_module_kept_already(self):
        self.workflow(open(WORKFLOW).read())
        self.made(commit=self.git("rev-parse", "HEAD"))
        p = self.ci("module", "--branch", "kit/x")
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertIn("kept already: run 5", p.stdout)
        self.assertEqual(self.started(), [])

    def test_ci_refuses_a_branch_whose_workflow_would_skip_it(self):
        self.workflow("if: github.ref == 'refs/heads/main'\n")
        p = self.ci("module", "--branch", "kit/x")
        self.assertEqual(p.returncode, 1)
        self.assertIn("merge main into it", p.stderr)
        self.assertEqual(self.started(), [])

    def test_name_says_the_features(self):
        plain = self.run_("addon-prebuilt", "name", self.top).stdout.strip()
        engine = self.run_("addon-prebuilt", "name", self.top, KIT_ADDON_FEATURES="terminal-engine").stdout.strip()
        self.assertRegex(plain, r"^kit-mac-module-[0-9a-f]+$")
        self.assertRegex(engine, r"^kit-mac-module-[0-9a-f]+\+terminal-engine$")
        self.assertNotEqual(engine.split("+")[0], plain)

    def test_ci_has_a_module_with_features_made(self):
        self.workflow(open(WORKFLOW).read())
        json.dump({"total_count": 0, "artifacts": []}, open(os.path.join(self.answers, "actions_artifacts"), "w"))
        p = self.ci("module", "--branch", "kit/x", "--features", "terminal-engine")
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertEqual(self.started(), ["workflow run kit-mac-module.yml --ref kit/x -f features=terminal-engine"])
        self.assertNotEqual(self.ci("module", "--branch", "kit/x", "--features", "test-hooks").returncode, 0)

    def test_an_entry_names_its_features(self):
        self.write("apps/t/term.canvas.tsx", '// addon-features: terminal-engine\nexport const A = entry("Terminal window", () => null, { group: "Apps/T" });\n')
        self.write("apps/t/other.canvas.tsx", 'export const B = entry("Plain", () => null);\n')
        asked = lambda *e: self.run_("addon-features", self.top, *e)
        self.assertEqual(asked("Terminal window").stdout, "terminal-engine\n")
        self.assertEqual(asked("Plain", "Terminal window").stdout, "terminal-engine\n")
        self.assertEqual(asked("Plain").stdout, "\n")
        self.assertEqual(asked("Apps/T/Terminal window").stdout, "terminal-engine\n")
        self.assertEqual(asked("src/term.canvas.tsx#A").stdout, "\n")
        self.assertEqual(asked("t/term.canvas.tsx#A").stdout, "terminal-engine\n")
        self.assertEqual(asked("Apps/Other/Terminal window").stdout, "\n")
        self.write("apps/t/bad.canvas.tsx", '// addon-features: test-hooks\nexport const C = entry("Bad", () => null);\n')
        self.assertNotEqual(asked("Bad").returncode, 0)
        with open(os.path.join(DEV, "focus-mac")) as f:
            self.assertIn('KIT_ADDON_FEATURES=$("$CANVAS_DEV/addon-features" "$top" "${entries[@]}")', f.read())

    def test_ci_takes_kit_branches_only(self):
        p = self.ci("module", "--branch", "main")
        self.assertEqual(p.returncode, 1)
        self.assertIn("for kit/ branches", p.stderr)
        self.assertEqual(self.started(), [])


STUBS = {
    "uname": "echo Darwin",
    # lockf -k FILE COMMAND...
    "lockf": 'shift; f=$1; shift; exec flock "$f" "$@"',
    "shasum": 'shift 2; exec sha256sum "$@"',
    "cargo": '''[ "$1" = build ] || exit 0
echo cargo >> "$ANSWERS/ran"; mkdir -p "$CARGO_TARGET_DIR/release"; top=$(git rev-parse --show-toplevel); c=$top/kit/crates
echo "built from $(cat "$c/core/src/lib.rs")" > "$CARGO_TARGET_DIR/release/libkit_node_host.dylib"
echo "x: $c/core/src/lib.rs $c/node-host/src/lib.rs $top/kit/design/theme.css" > "$CARGO_TARGET_DIR/release/libkit_node_host.d"''',
}


@unittest.skipIf(platform.system() == "Darwin", "on a Mac dev/mac-env.sh puts the installed rustup's folder before "
                 "the stand-ins, so the real cargo would run; it is judged on Linux")
class BuildMac(Case):
    """The whole of dev/build-mac, with stand-ins for macOS's own commands, Yarn and cargo."""
    def setUp(self):
        super().setUp()
        for name, body in STUBS.items():
            path = os.path.join(self.dir, "bin", name)
            with open(path, "w") as f:
                f.write("#!/usr/bin/env bash\n" + body + "\n")
            os.chmod(path, 0o755)
        dev = os.path.join(self.top, "kit/apps/canvas/dev")
        shutil.copytree(DEV, dev)
        shutil.copy(os.path.join(KIT, "crates/node-host/build-addon.sh"), os.path.join(self.top, "kit/crates/node-host"))
        self.write("yarn.lock", "\n")
        # The Yarn that build-mac runs, a stand-in for tools/yarn.
        self.write("tools/yarn", '#!/usr/bin/env bash\nmkdir -p node_modules; echo yarn >> "$ANSWERS/ran"\n')
        os.chmod(os.path.join(self.top, "tools/yarn"), 0o755)
        self.write(".gitignore", "/build/\nnode_modules/\n__pycache__/\n")
        self.commit("the scripts")
        self.git("push", "-q", "origin", "main")
        del self.env["KIT_MAC_BUILD"]
        self.build = os.path.join(self.top, "build/kit-mac")
        self.main, self.wt = self.top, os.path.join(self.dir, "wt")
        self.git("worktree", "add", "-q", "-b", "mine", self.wt)

    def build_mac(self, top=None, timeout=60, **env):
        top = top or self.wt
        p = subprocess.run([os.path.join(top, "kit/apps/canvas/dev/build-mac")], capture_output=True, text=True, timeout=timeout,
                           env={**self.env, "KIT_ADDON_REUSE": "1", **env})
        self.assertEqual(p.returncode, 0, p.stderr)
        return p.stderr

    def ran(self):
        path = os.path.join(self.answers, "ran")
        said = open(path).read().split() if os.path.exists(path) else []
        if said:
            os.unlink(path)
        return said

    def placed(self, name="wt"):
        folder = "target-main/addon-main" if name == "main" else f"target/addon-{name}"
        return os.path.join(self.build, folder, NODE)

    def test_build_takes_mains_without_a_compile(self):
        self.kept()
        # Another worktree compiles meanwhile: this one does not wait for it.
        os.makedirs(os.path.join(self.build, "target"))
        lock = os.path.join(self.build, "target/.addon.lock")
        held = subprocess.Popen(["flock", lock, "sleep", "60"])
        self.addCleanup(held.wait)
        self.addCleanup(held.kill)
        said = self.build_mac(timeout=30)
        self.assertIn("made by our workflow", said)
        self.assertEqual(self.ran(), ["yarn"])
        self.assertEqual(open(self.placed(), "rb").read(), b"module")
        self.assertIn("native module current", self.build_mac(timeout=30))
        self.assertEqual(self.ran(), [])

    def test_build_compiles_when_none_is_kept(self):
        said = self.build_mac()
        self.assertIn("no module to take", said)
        self.assertIn("no module is made of this checkout's Rust yet: a build of about", said)
        self.assertEqual(self.ran(), ["yarn", "cargo"])
        self.assertIn("native module current", self.build_mac())
        self.assertEqual(self.ran(), [])

    def test_build_compiles_its_own_rust(self):
        self.kept()
        with open(os.path.join(self.wt, "kit/crates/core/src/lib.rs"), "w") as f:
            f.write("fn mine() {}\n")
        self.build_mac()
        self.assertEqual(self.ran(), ["yarn", "cargo"])
        self.assertIn("fn mine", open(self.placed()).read())

    def test_build_compiles_its_own_features(self):
        self.kept()
        self.build_mac()
        self.ran()
        with open(os.path.join(self.wt, "kit/crates/node-host/Cargo.toml"), "a") as f:
            f.write("more = []\n")
        self.build_mac()
        self.assertEqual(self.ran(), ["cargo"])

    def test_build_takes_another_worktrees(self):
        self.git("worktree", "add", "-q", "-b", "other", os.path.join(self.dir, "other"))
        self.build_mac(os.path.join(self.dir, "other"))
        self.ran()
        self.assertIn("native module from addon-other", self.build_mac())
        self.assertEqual(self.ran(), ["yarn"])

    def test_build_takes_its_branchs_without_a_compile(self):
        with open(os.path.join(self.wt, "kit/crates/core/src/lib.rs"), "w") as f:
            f.write("fn mine() {}\n")
        self.top = self.wt
        head = self.commit("its Rust")
        self.git("push", "-q", "origin", "mine")
        self.kept(by={"head_branch": "mine"}, run={"head_branch": "mine", "event": "workflow_dispatch"})
        said = self.build_mac()
        self.assertIn(f"the branch's, mine, commit {head[:9]}", said)
        self.assertEqual(self.ran(), ["yarn"])
        self.assertIn("native module current", self.build_mac())
        # Another worktree with the same Rust does not take it from this one.
        other = os.path.join(self.dir, "other")
        self.git("worktree", "add", "-q", "-b", "other", other, "mine")
        self.build_mac(other)
        self.assertEqual(self.ran(), ["yarn", "cargo"])

    def test_build_main_checkout_takes_none_the_workflow_made(self):
        self.kept()
        self.build_mac()
        self.ran()
        # Neither from GitHub nor from the worktree that has it.
        asked = len(self.asked())
        self.build_mac(self.main)
        self.assertEqual(self.ran(), ["yarn", "cargo"])
        self.assertEqual(len(self.asked()), asked)
        self.assertIn("built from", open(self.placed("main")).read())

    def test_build_without_reuse_asks_cargo(self):
        self.kept()
        self.build_mac(KIT_ADDON_REUSE="")
        self.assertEqual((self.ran(), self.asked()), (["yarn", "cargo"], []))

    def test_build_says_what_it_waits_for(self):
        os.makedirs(os.path.join(self.build, "target"))
        lock = os.path.join(self.build, "target/.addon.lock")
        # As builds look in the Mac's process list, whatever the age of their scripts.
        ps = os.path.join(self.dir, "bin/ps")
        with open(ps, "w") as f:
            f.write(f"""#!/usr/bin/env bash
echo "  100     1       12:30 lockf -k {lock} /x/worktrees/t1/kit/apps/canvas/dev/build-mac"
echo "  101   100       02:10 bash /x/worktrees/t1/kit/apps/canvas/dev/build-mac"
echo "  102     1       01:00 lockf -k {lock} /x/worktrees/t2/kit/apps/canvas/dev/build-mac"
echo "  103     1    1-02:00:00 lockf -k /elsewhere/.addon.lock /x/worktrees/t3/kit/apps/canvas/dev/build-mac"
""")
        os.chmod(ps, 0o755)
        said = self.build_mac()
        self.assertIn("it waits for 2 builds", said)
        self.assertIn("t1 (compiling, asked 12 min ago), t2 (waiting, asked 1 min ago)", said)


class BothSystems(unittest.TestCase):
    """macOS 15 and macOS 27 run one list of checks, the action kit-mac-checks (T1034, T2365)."""

    github = os.path.join(KIT, "../.github")

    def read(self, name):
        return open(os.path.join(self.github, name), encoding="utf-8").read()

    def jobs(self):
        kit = self.read("workflows/kit.yml")
        first, second = kit[kit.index("\n  macos:\n"):].split("\n  macos-27:\n")
        after = self.read("workflows/kit-macos-27.yml")
        return (first, "15"), (second, "27"), (after[after.index("\n  macos-27:\n"):], "27")

    def test_checks_run_on_both_systems(self):
        for job, system in self.jobs():
            self.assertIn(f"      uses: ./.github/actions/kit-mac-checks\n      with:\n        system: '{system}'\n", job)
        self.assertNotRegex("".join(job for job, _ in self.jobs()), r"os\.mac\b.*\n      run:")

    def test_no_check_ends_the_ones_after_it(self):
        steps = re.split(r"(?m)^    - (?=name: )", self.read("actions/kit-mac-checks/action.yml"))[1:]
        self.assertGreater(len(steps), 20)
        for step in steps:
            self.assertIn("\n      if: ${{ !cancelled()", step, step.split("\n")[0])
        # The two that need what came before them: the flick, and the menus after the flick.
        self.assertEqual([s.split("\n")[0] for s in steps if "inputs.ready" in s], [s.split("\n")[0] for s in steps[3:5]])

    def test_both_run_the_node_we_ship(self):
        for (job, _), step in zip(self.jobs(), ("- &node", "- *node", "- name: Node, the version we ship")):
            self.assertEqual(re.findall(r"^    - (.*)$", job, re.M)[1], step[2:],
                             "Node comes right after the checkout, before a step that runs it")
        ci = os.path.join(KIT, "tests/ci")
        version = re.search(r"^node_version=(\S+)$", open(os.path.join(ci, "setup-fedora.sh")).read(), re.M).group(1)
        self.assertIn(f"node-v{version}-darwin-arm64.tar.xz", open(os.path.join(ci, "node-mac")).read(),
                      "node-mac's sha256 is another version's than the container's Node")


class After(unittest.TestCase):
    """kit-macos-27.yml runs in main's scope: what it takes and may do (T2365)."""
    text = open(os.path.join(KIT, "../.github/workflows/kit-macos-27.yml"), encoding="utf-8").read()

    def test_only_reads_and_uses_no_secret(self):
        rights = re.findall(r"^ +([\w-]+): (read|write|none)$", self.text, re.M)
        self.assertEqual(rights, [("contents", "read"), ("actions", "read")])
        self.assertEqual(self.text.count("permissions:"), 1)
        self.assertNotIn("secrets", self.text.replace("no secret is used", ""))

    def test_takes_a_run_of_main_of_this_repository_only(self):
        self.assertIn("    branches: [main]\n", self.text)
        for rule in ('.head_repository.full_name == .repository.full_name', '.head_branch == "main"',
                     '(.event == "push" or .event == "workflow_dispatch")', '.path == ".github/workflows/kit.yml"',
                     "ref: ${{ needs.look.outputs.sha }}"):
            self.assertIn(rule, self.text)


class Workflow(unittest.TestCase):
    text = open(WORKFLOW).read()

    def test_workflow_starts_on_a_branch_by_hand_only(self):
        on = self.text[self.text.index("\non:"):self.text.index("\npermissions:")]
        self.assertEqual(re.findall(r"^  (\w+):", on, re.M), ["push", "workflow_dispatch"])
        self.assertIn("branches: [main]", on)
        self.assertEqual(" ".join(re.search(r"^    if: >-\n((?:      .*\n)+)", self.text, re.M).group(1).split()),
                         "${{ github.repository == 'rougeos/rouge' && (github.ref == 'refs/heads/main' || "
                         "(github.event_name == 'workflow_dispatch' && startsWith(github.ref, 'refs/heads/kit/'))) }}")

    def test_workflow_branch_never_holds_up_main(self):
        self.assertIn("  group: kit-mac-module-${{ github.ref }}-${{ inputs.features }}\n  cancel-in-progress: ${{ github.ref != 'refs/heads/main' }}\n", self.text)

    def test_workflow_keeps_a_renderer_for_main_only(self):
        for step in ("Pack the renderer build for later runs", "Keep that too"):
            after = self.text[self.text.index(f"- name: {step}\n"):].split("\n")[1]
            self.assertIn("if: github.ref == 'refs/heads/main' && ", after)

    def test_workflow_asks_for_a_branchs_own_module(self):
        self.assertIn("BRANCH: ${{ github.ref != 'refs/heads/main' && github.ref_name || '' }}", self.text)
        self.assertIn('exists "$GITHUB_WORKSPACE" ${BRANCH:+--branch "$BRANCH"}', self.text)
        self.assertIn("fetch-depth: ${{ github.ref == 'refs/heads/main' && '1' || '0' }}", self.text)

    def test_workflow_takes_only_known_features(self):
        self.assertIn("options: [plain, terminal-engine]", self.text)
        self.assertIn("KIT_ADDON_FEATURES: ${{ inputs.features == 'terminal-engine' && 'terminal-engine' || '' }}", self.text)
        self.assertNotIn("env -u KIT_ADDON_FEATURES", self.text)

    def test_workflow_only_reads(self):
        rights = re.findall(r"^ +([\w-]+): (read|write|none)$", self.text, re.M)
        self.assertEqual(rights, [("contents", "read"), ("actions", "read")])
        self.assertEqual(self.text.count("permissions:"), 1)

    def test_workflow_pins_its_actions(self):
        used = re.findall(r"uses: (\S+)", self.text)
        self.assertTrue(used and all(re.fullmatch(r"actions/[\w-]+@[0-9a-f]{40}", u) for u in used), used)

    def test_workflow_watches_every_input(self):
        ns = {}
        source = open(os.path.join(DEV, "addon-inputs")).read()
        exec(source[source.index("FILES = ["):source.index("NOT_BUILT")], ns)
        paths = re.findall(r"^      - ([^'\n]\S*)$", self.text, re.M)
        covered = lambda f: any(f == p or (p.endswith("/**") and f.startswith(p[:-2])) for p in paths)
        self.assertEqual([f for f in ns["FILES"] + [f"kit/crates/{c}/src/lib.rs" for c in ns["CRATES"]] if not covered(f)], [])


if __name__ == "__main__":
    unittest.main()
