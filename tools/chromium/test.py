#!/usr/bin/env python3
"""Self-tests of keep.py, guard.py, compare.py, table.py, change.py, package.py and
sample.py on
made-up input. No Chromium, no network.

    python3 -I -B tools/chromium/test.py
"""
import datetime
import json
import os
import shutil
import struct
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.realpath(__file__))
sys.path.insert(0, HERE)

import change  # noqa: E402
import compare  # noqa: E402
import guard  # noqa: E402
import keep  # noqa: E402
import libs  # noqa: E402
import package  # noqa: E402
import sample  # noqa: E402
import table  # noqa: E402

GOOD = {"GITHUB_REPOSITORY": "rougeos/rouge", "GITHUB_EVENT_NAME": "workflow_dispatch",
        "GITHUB_REF_TYPE": "branch", "GITHUB_REF": "refs/heads/kit/x", "STAGE": "build",
        "LABEL": "big", "MINUTES": "240"}
RUNNERS = {"max_dollars_per_job": 30.0, "runners": {"big": {"dollars_per_minute": 0.082}}}
TODAY = datetime.date(2027, 1, 5)


def ledger(*dollars, day="2027-01-02"):
    total, rows = 0.0, []
    for d in dollars:
        total += d
        rows.append(f"| {day} | 1 | job | 1 | {d:.2f} | {total:.2f} |")
    return "| Date | Run | Job | Minutes | Dollars | Sum |\n| --- | --- | --- | --- | --- | --- |\n" + "\n".join(rows)


def elf(path, sections):
    """A small ELF file with these (name, bytes) sections."""
    names, offsets, body = b"\0", [], b""
    for name, data in sections + [(".shstrtab", None)]:
        offsets.append(len(names))
        names += name.encode() + b"\0"
    entries = [struct.pack("<IIQQQQ", 0, 0, 0, 0, 0, 0)]
    for i, (name, data) in enumerate(sections + [(".shstrtab", names)]):
        entries.append(struct.pack("<IIQQQQ", offsets[i], 1, 0, 0, 64 + len(body), len(data)))
        body += data
    head = bytearray(64)
    head[:6] = b"\x7fELF\x02\x01"
    struct.pack_into("<Q", head, 0x28, 64 + len(body))
    struct.pack_into("<HHH", head, 0x3a, 64, len(entries), len(entries) - 1)
    with open(path, "wb") as f:
        f.write(bytes(head) + body + b"".join(e + bytes(24) for e in entries))


class Guard(unittest.TestCase):
    def why(self, **changes):
        return guard.judge({**GOOD, **changes}, RUNNERS, ledger(1), TODAY)[0]

    def test_a_good_paid_run_and_the_free_stages(self):
        self.assertEqual(guard.judge(GOOD, RUNNERS, ledger(1), TODAY), (None, 0.082))
        for changes in ({"STAGE": "check"}, {"STAGE": "compare"}, {"STAGE": "keep", "WHAT": "d8"},
                        {"STAGE": "go-on", "WHAT": "d8"}):
            self.assertEqual(guard.judge({**GOOD, "LABEL": "", **changes}, RUNNERS, "", TODAY), (None, None))
        self.assertIn("no runner label", self.why(STAGE="go-on", WHAT="browser", LABEL=""))

    def test_the_month_s_allowance(self):
        # The job at its limit: 240 minutes, $19.68.
        def why(rows, today=TODAY):
            return guard.judge(GOOD, RUNNERS, rows, today)[0]
        self.assertIsNone(why(ledger(43.41, 36.90)))
        self.assertIn("over the $100", why(ledger(43.41, 36.92)))
        self.assertIsNone(why(ledger(99, day="2026-12-31")))
        self.assertIsNone(why(ledger(99), datetime.date(2027, 2, 1)))
        self.assertIn("cannot be read", why(""))
        self.assertIn("cannot be read", why(ledger(2, 3).replace("5.00", "4.00")))
        with open(os.path.join(HERE, "spent.md")) as f:
            self.assertGreaterEqual(guard.spent(f.read()), 43.41)

    def test_only_this_branch_s_own_kept_build_is_taken_up(self):
        run = {"path": guard.WORKFLOW, "head_branch": guard.BRANCH, "event": "workflow_dispatch",
               "repository": {"full_name": guard.REPOSITORY}, "head_repository": {"full_name": guard.REPOSITORY}}
        entries = {"d8-x64": {"run": 12, "sha256": "a" * 64}}
        self.assertIsNone(guard.kept(entries, "d8-x64", lambda _: run)[0])
        self.assertIn("no whole entry", guard.kept(entries, "browser-x64", lambda _: run)[0])
        self.assertIn("no whole entry", guard.kept({"d8-x64": {"run": 12}}, "d8-x64", lambda _: run)[0])
        for change_ in ({"path": ".github/workflows/other.yml"}, {"head_branch": "main"}, {"event": "pull_request"},
                        {"head_repository": {"full_name": "someone/rouge"}}):
            self.assertIn("not", guard.kept(entries, "d8-x64", lambda _: {**run, **change_})[0])

    def test_each_refusal(self):
        for changes, word in (({"LABEL": ""}, "no runner label"), ({"LABEL": "other"}, "not in"),
                              ({"GITHUB_REPOSITORY": "someone/rouge"}, "fork"),
                              ({"GITHUB_EVENT_NAME": "pull_request"}, "by hand"),
                              ({"GITHUB_REF": "refs/heads/main"}, "never from main"),
                              ({"GITHUB_REF_TYPE": "tag", "GITHUB_REF": "refs/tags/v1"}, "not a branch"),
                              ({"MINUTES": "400"}, "over $30.00"), ({"STAGE": "all"}, "no stage")):
            self.assertIn(word, self.why(**changes), changes)

    def test_the_repository_s_list_is_whole(self):
        import tomllib
        with open(os.path.join(HERE, "runners.toml"), "rb") as f:
            runners = tomllib.load(f)
        for label, runner in runners.get("runners", {}).items():
            self.assertFalse(label.startswith(("ubuntu-", "macos-", "windows-")), label)
            self.assertGreater(runner["dollars_per_minute"], 0)

    def test_the_job_s_limit_is_the_one_the_guard_reads(self):
        import re
        with open(os.path.join(HERE, "../../.github/workflows/chromium.yml")) as f:
            text = f.read()
        minutes, = re.findall(r"^        MINUTES: (.+)$", text, re.M)
        self.assertEqual(minutes, "${{ inputs.stage == 'go-on' && 60 || 180 }}")
        for job, limit in (("build", "180"), ("tries", "${{ (inputs.what == 'd8' || inputs.stage == 'plan') && 150 || inputs.stage == 'go-on' && 60 || 180 }}")):
            body = re.split(r"^  [\w-]+:$", text[text.index(f"\n  {job}:\n") + len(job) + 5:], flags=re.M)[0]
            self.assertEqual(re.findall(r"^    timeout-minutes: (.+)$", body, re.M), [limit])


class Folders(unittest.TestCase):
    def setUp(self):
        self.root = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, self.root)

    def write(self, name, data):
        path = os.path.join(self.root, name)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "wb") as f:
            f.write(data)
        return path

    def two(self):
        a, b = os.path.join(self.root, "a"), os.path.join(self.root, "b")
        for d in (a, b):
            os.makedirs(d)
            elf(os.path.join(d, "chrome"), [(".text", b"code" * 100), (".rodata", b"text")])
            self.write(f"{os.path.basename(d)}/locales/en.pak", b"same")
        return a, b

    def test_the_same(self):
        self.assertEqual(compare.compare(*self.two()), ([], 2))

    def test_what_differs(self):
        a, b = self.two()
        elf(os.path.join(b, "chrome"), [(".text", b"code" * 100), (".rodata", b"teXt")])
        self.write("b/locales/en.pak", b"sane")
        self.write("b/extra", b"")
        lines, count = compare.compare(a, b)
        self.assertEqual(count, 3)
        self.assertIn("only in the second: extra", lines)
        self.assertTrue(any("chrome" in x and "section .rodata, 0x2 bytes in" in x for x in lines), lines)
        self.assertTrue(any("en.pak" in x and "first byte 0x2" in x for x in lines), lines)

    def test_an_empty_folder_is_not_a_pass(self):
        a, _ = self.two()
        os.makedirs(os.path.join(self.root, "c"))
        with self.assertRaises(SystemExit):
            compare.compare(a, os.path.join(self.root, "c"))

    def test_package_takes_what_the_list_names(self):
        self.write("out/chrome", b"x" * 10)
        self.write("out/locales/en.pak", b"y")
        self.write("out/libx.so.TOC", b"z")
        out = os.path.join(self.root, "out")
        names = list(package.files_of(out, ["./chrome", "locales/", "libx.so.TOC", "../../base/test/data", ""]))
        package.copy(out, names, os.path.join(self.root, "result", "x64"))
        self.assertEqual(table.result_size(self.root, "x64"), (2, 11))

    def test_each_change_once(self):
        for name, _ in change.CHANGES.values():
            self.write("src/" + name, b"#ifndef A\n#define A\n#endif\n")
        self.assertEqual({k.rpartition("-")[2] for k in change.CHANGES}, {"source", "header"})
        for kind in change.CHANGES:
            change.main(self.root, kind)
            with self.assertRaises(SystemExit):
                change.main(self.root, kind)
        with open(os.path.join(self.root, "src", change.CHANGES["header"][0])) as f:
            self.assertTrue(f.read().endswith("Probe = 1;\n#endif\n"))

    def test_the_times_a_kept_build_is_judged_by(self):
        for name in ("same.cc", "other.cc", "gone.cc", "new.cc"):
            self.write("src/" + name, name.encode())
        src = os.path.join(self.root, "src")
        for name in os.listdir(src):
            os.utime(os.path.join(src, name), ns=(5, 5))
        old = {"same.cc": [keep.now_of(os.path.join(src, "same.cc")), 7_000_000_001],
               "other.cc": ["0" * 64, 7], "gone.cc": ["0" * 64, 7]}
        # gone.cc was changed in the kept build and is not changed now.
        again = keep.settle(src, old, ["same.cc", "other.cc", "new.cc"])
        self.assertEqual(again, ["gone.cc", "new.cc", "other.cc"])
        self.assertEqual(os.stat(os.path.join(src, "same.cc")).st_mtime_ns, 7_000_000_001)
        for name in again:
            self.assertGreater(os.stat(os.path.join(src, name)).st_mtime_ns, 10**18)

    def test_gn_s_own_files_keep_their_time_when_their_bytes_are_the_same(self):
        for name in ("build.ninja", "toolchain.ninja"):
            path = self.write("src/out/x64/" + name, b"rules\npool p\n  depth = 64\n")
            os.utime(path, ns=(7, 7))
        folder = os.path.join(self.root, "src", "out", "x64")
        with open(os.path.join(self.root, keep.GN), "w") as f:
            json.dump(keep.gn_times(folder), f)
        # Written again on a smaller machine.
        self.write("src/out/x64/build.ninja", b"rules\npool p\n  depth = 4\n")
        for name in ("build.ninja", "toolchain.ninja"):
            shutil.copyfile(os.path.join(folder, name), os.path.join(self.root, "kept-" + name))
        self.write("src/out/x64/toolchain.ninja", b"others")
        keep.configured(self.root, "x64")
        self.assertEqual(os.stat(os.path.join(folder, "build.ninja")).st_mtime_ns, 7)
        self.assertGreater(os.stat(os.path.join(folder, "toolchain.ninja")).st_mtime_ns, 10**18)

    def test_the_files_a_patch_names(self):
        path = self.write("a.patch", b"--- a/x/y.cc\n+++ b/x/y.cc\n@@ -1 +1 @@\n-a\n+b\n--- /dev/null\n+++ b/n.h\n")
        self.assertEqual(keep.named(path), {"x/y.cc", "n.h"})

    def test_sample_counts_a_step_once_and_follows_includes(self):
        self.write("log", b"# ninja log v5\n0\t2000\t0\ta.o\th1\n0\t2000\t0\ta.d\th1\n0\t500\t0\tx\th2\n")
        self.assertEqual(sample.durations(os.path.join(self.root, "log")), {"a.o": 2.0, "x": 0.5})
        self.write(sample.HEADERS[0], b"")
        self.write("between.h", f'#include "{sample.HEADERS[0]}"\n'.encode())
        self.write("a.cc", b' # include "between.h"\n')
        self.write("b.cc", b"int x;\n")
        before = os.getcwd()
        os.chdir(self.root)
        try:
            sources = [os.path.abspath(n) for n in ("a.cc", "b.cc")]
            self.assertEqual(sample.readers(sources, [os.getcwd()])[sample.HEADERS[0]], 1)
        finally:
            os.chdir(before)

    def test_a_library_the_machine_lacks_is_named_and_the_target_s_are_left(self):
        ninja = ("build ./made: link a.o\n  ldflags = --sysroot=../sys-amd64-sysroot\n  libs = -lgone -lhere\n"
                 "build ./unused: link a.o\n  ldflags = --sysroot=../sys-amd64-sysroot\n  libs = -lnone\n"
                 "build ./for_arm: link a.o\n  ldflags = --sysroot=../sys-arm64-sysroot\n  libs = -lnone\n"
                 # An action that only waits for the program, through a phony.
                 "build phony/waits: phony ./made\nbuild gen/x: run x.py || phony/waits\n"
                 "build goal: phony gen/x ./for_arm\n")
        self.write("out/obj/a.ninja", ninja.encode())
        for name in ("gone", "here"):
            self.write(f"sys-amd64-sysroot/usr/lib/lib{name}.so", f"GROUP ( lib{name}.so.1 )".encode())
        looked, missing = libs.judge(os.path.join(self.root, "out"), ["goal"],
                                     load=lambda n: "no libgone" if "gone" in n else None)
        self.assertEqual(looked, ["made"])
        self.assertEqual(missing, {"no libgone": ["made"]})

    def test_a_source_and_a_tool_that_are_not_there(self):
        self.write("out/obj/a.ninja", b"build x.o: cxx ../here.cc | ../gone.h || phony/p\n"
                                      b"build phony/p: phony ../gone.py\nbuild other: cxx ../unused.cc\n")
        self.write("here.cc", b"")
        out = os.path.join(self.root, "out")
        self.assertEqual(libs.absent(out, libs.graph(out)[0], ["x.o"])[1], ["../gone.h", "../gone.py"])
        called = libs.tools(['cd x && A=1 perl ./a.pl --bison=bison ../b/flex --name file\n', "../c/clang++ -o d\n"])
        self.assertEqual(sorted(called), ["bison", "perl"])

    def test_a_listed_file_that_no_step_writes(self):
        out = os.path.join(self.root, "out")
        deps = ["./chrome", "./locales/", "./lost.pak", "../../src.txt", "./x.TOC"]
        self.assertEqual(list(package.unwritten(out, deps, {"chrome", "locales/en.pak"})), ["lost.pak"])


class Table(unittest.TestCase):
    def test_made_up_numbers(self):
        rows = [{"stage": "fetch", "seconds": 90, "peak_memory": 2e9, "peak_disk": 20e9, "exit": 0},
                {"stage": "build x64", "seconds": 6000, "peak_memory": 71e9, "peak_disk": 140e9, "exit": 0}]
        text = table.table(rows, 0.082, (80, 4.1e8))
        print("\n" + text)
        self.assertIn("| build x64 | 100.0 | 8.20 | 71.0 | 140 | 0 |", text)
        self.assertIn("at least 102 minutes, $8.36", text)


if __name__ == "__main__":
    unittest.main()
