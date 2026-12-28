#!/usr/bin/env python3
"""Unit tests of os/tools/kargs.py: each spelling of systemd.import_credentials=
read the way PID 1 of systemd 261.5 reads it (task T218).

    python3 -I os/tests/test_kargs.py
"""
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tools"))
import kargs  # noqa: E402


def v(line):
    return kargs.verdict(kargs.split(line))


class Verdict(unittest.TestCase):
    def test_missing_means_on(self):
        self.assertEqual(v("rw quiet"), "on")

    def test_no(self):
        self.assertEqual(v("rw systemd.import_credentials=no"), "off")

    def test_every_false_spelling(self):
        for s in ("0", "no", "n", "false", "f", "off", "NO", "Off"):
            self.assertEqual(v(f"systemd.import_credentials={s}"), "off", s)

    def test_last_value_wins(self):
        self.assertEqual(v("systemd.import_credentials=no systemd.import_credentials=yes"), "on")
        self.assertEqual(v("systemd.import_credentials=yes systemd.import_credentials=no"), "off")

    def test_hyphen_is_the_same_key(self):
        self.assertEqual(v("systemd.import-credentials=no"), "off")
        self.assertEqual(v("systemd.import_credentials=no systemd.import-credentials=yes"), "on")
        self.assertEqual(v("systemd-import_credentials=no"), "on")  # only - and _ are the same, not .

    def test_bare_key_alone_means_on(self):
        self.assertEqual(v("systemd.import_credentials"), "on")

    def test_bare_key_after_a_value_keeps_it(self):
        # cmdline_get_key: a bare key sets found but leaves the value seen before.
        self.assertEqual(v("systemd.import_credentials=no systemd.import_credentials"), "off")

    def test_unparseable_last_value_means_on(self):
        self.assertEqual(v("systemd.import_credentials=no systemd.import_credentials=nope"), "on")
        self.assertEqual(v("systemd.import_credentials="), "on")

    def test_double_dash_is_not_special_on_a_machine(self):
        self.assertEqual(v("systemd.import_credentials=no -- systemd.import_credentials=yes"), "on")
        self.assertEqual(v("rw -- systemd.import_credentials=no"), "off")

    def test_rd_prefix_counts_in_the_initrd_only(self):
        args = kargs.split("systemd.import_credentials=no rd.systemd.import_credentials=yes")
        self.assertTrue(kargs.import_on(args, initrd=True))
        self.assertFalse(kargs.import_on(args, initrd=False))
        self.assertEqual(kargs.verdict(args), "on")
        self.assertEqual(v("rd.systemd.import_credentials=no"), "on")  # the host still imports

    def test_quotes_removed(self):
        self.assertEqual(v('"systemd.import_credentials=no"'), "off")
        self.assertEqual(v('systemd.import_credentials=no "systemd.import_credentials=yes"'), "on")

    def test_longer_key_is_another_key(self):
        self.assertEqual(v("systemd.import_credentials_filter=no"), "on")

    def test_only_systemd_whitespace_separates(self):
        # A vertical tab or form feed is part of the word for systemd: the
        # switch is then another word and the import stays on.
        self.assertEqual(v("foo\x0bsystemd.import_credentials=no"), "on")
        self.assertEqual(v("systemd.import_credentials=no\x0cfoo"), "on")
        self.assertEqual(v("a\tsystemd.import_credentials=no\r\n"), "off")

    def test_open_quote_runs_to_the_end(self):
        self.assertEqual(v('foo="bar systemd.import_credentials=no'), "on")
        self.assertEqual(kargs.split('a="b c" d'), ["a=b c", "d"])

    def test_backslash_is_ordinary(self):
        # EXTRACT_RETAIN_ESCAPE: no escapes, so a backslash neither joins
        # words nor hides a quote.
        self.assertEqual(kargs.split('a\\ b'), ["a\\", "b"])
        self.assertEqual(v('foo="bar\\" systemd.import_credentials=no'), "off")
        self.assertEqual(v("systemd.import_credentials=no \\systemd.import_credentials=yes"), "off")
        self.assertEqual(v("systemd.import_credentials=\\no"), "on")

    def test_nul_ends_the_line(self):
        self.assertEqual(v("systemd.import_credentials=no\0systemd.import_credentials=yes"), "off")
        self.assertEqual(v("rw\0systemd.import_credentials=no"), "on")

    def test_switch_values_in_order(self):
        args = kargs.split("a systemd.import_credentials=no rd.systemd.import-credentials=yes b")
        self.assertEqual(kargs.switch_values(args), ["systemd.import_credentials=no", "rd.systemd.import-credentials=yes"])


class KargsD(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.d = os.path.join(self.tmp.name, "usr/lib/bootc/kargs.d")
        os.makedirs(self.d)

    def tearDown(self):
        self.tmp.cleanup()

    def put(self, name, text):
        with open(os.path.join(self.d, name), "w") as f:
            f.write(text)

    def test_byte_order_toml_and_arch(self):
        self.put("40-a.toml", '# systemd.import_credentials=yes in a comment\nkargs = ["systemd.import_credentials=no"]\n')
        self.put("90-b.toml", 'kargs = ["systemd.import_credentials=yes"]\nmatch-architectures = ["aarch64"]\n')
        self.put("Z-upper.toml", 'kargs = ["upper"]\n')  # "Z" sorts before "a" in byte order
        self.put("a-lower.toml", 'kargs = ["lower"]\n')
        self.put("not-toml.conf", 'kargs = ["ignored"]\n')
        x86 = kargs.kargs_d(self.tmp.name, "x86_64")
        self.assertEqual(x86, ["systemd.import_credentials=no", "upper", "lower"])
        self.assertEqual(kargs.verdict(x86), "off")
        arm = kargs.kargs_d(self.tmp.name, "aarch64")
        self.assertEqual(arm, ["systemd.import_credentials=no", "systemd.import_credentials=yes", "upper", "lower"])
        self.assertEqual(kargs.verdict(arm), "on")

    def test_empty_match_architectures_matches_nothing(self):
        self.put("40.toml", 'kargs = ["systemd.import_credentials=no"]\n')
        self.put("90.toml", 'kargs = ["systemd.import_credentials=yes"]\nmatch-architectures = []\n')
        self.assertEqual(kargs.kargs_d(self.tmp.name, "x86_64"), ["systemd.import_credentials=no"])

    def test_open_quote_in_one_file_swallows_the_next(self):
        self.put("20.toml", "kargs = ['foo=\"bar']\n")
        self.put("40.toml", 'kargs = ["systemd.import_credentials=no"]\n')
        args = kargs.kargs_d(self.tmp.name, "x86_64")
        self.assertEqual(args, ["foo=bar systemd.import_credentials=no"])
        self.assertEqual(kargs.verdict(args), "on")

    def test_several_in_one_entry(self):
        self.put("10.toml", 'kargs = ["a b", "systemd.import-credentials=no"]\n')
        self.assertEqual(kargs.kargs_d(self.tmp.name, "x86_64"), ["a", "b", "systemd.import-credentials=no"])

    def test_install_config(self):
        d = os.path.join(self.tmp.name, "usr/lib/bootc/install")
        os.makedirs(d)
        with open(os.path.join(d, "00.toml"), "w") as f:
            f.write('[install]\nkargs = ["systemd.import_credentials=yes"]\n')
        self.assertEqual(kargs.install_kargs(self.tmp.name),
                         {"/usr/lib/bootc/install/00.toml": ["systemd.import_credentials=yes"]})


class QuietStart(unittest.TestCase):
    def test_words_in_order_with_their_overrides(self):
        args = kargs.split("rw console=tty0 quiet loglevel=3 vt.global_cursor_default=0 debug loglevel=7")
        self.assertEqual(kargs.quiet_start(args),
                         ["quiet", "loglevel=3", "vt.global_cursor_default=0", "loglevel=7"])
        self.assertEqual(kargs.quiet_start(kargs.split("console=ttyS0 console=tty0")), [])


if __name__ == "__main__":
    unittest.main()
