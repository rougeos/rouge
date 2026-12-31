#!/usr/bin/env python3
"""Unit tests of os/tools/variant-check's rule 4 (task T260, stage 4): where
a hardware variant's keeper of the machine's secret may be, over made-up
owners maps.

    python3 -I os/tests/test_variant_check.py
"""
import hashlib
import importlib.machinery
import importlib.util
import os
import unittest

PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tools", "variant-check")
loader = importlib.machinery.SourceFileLoader("variant_check", PATH)
vc = importlib.util.module_from_spec(importlib.util.spec_from_loader("variant_check", loader))
loader.exec_module(vc)

NAME = "apple-m1"
EXE = f"usr/libexec/rouge/variants/{NAME}/machine-secret"
CONF = f"usr/lib/rouge/variants/{NAME}/machine-secret.conf"
MINE = f"rouge:variants/{NAME}/keeper.bst"
OWN = [f"usr/libexec/rouge/variants/{NAME}/**", f"usr/lib/rouge/variants/{NAME}/**"]


def f(text):
    return "f:" + hashlib.sha256(text.encode()).hexdigest()


GENERIC = {
    "usr/bin/bash": ("freedesktop-sdk:components/bash.bst", f("bash")),
    "usr/libexec/rouge/machine-secret": ("rouge:rouge/machine-area.bst", f("ms")),
    "usr/libexec/rouge/machine-secret.d/tpm2": ("rouge:rouge/machine-area.bst", f("tpm2")),
}


def variant(extra):
    v = dict(GENERIC)
    v.update({p: (MINE, sig) for p, sig in extra.items()})
    return v


class KeeperRule(unittest.TestCase):
    def bad(self, extra):
        return vc.check(NAME, GENERIC, variant(extra), OWN)[0]

    def test_a_keeper_where_it_belongs_passes(self):
        self.assertEqual(self.bad({EXE: f("#!/bin/sh"), CONF: f(f"/{EXE}\n")}), [])

    def test_no_keeper_passes(self):
        self.assertEqual(self.bad({f"usr/libexec/rouge/variants/{NAME}/tool": f("t")}), [])

    def test_a_second_keeper_refused(self):
        b = self.bad({EXE: f("#!/bin/sh"), CONF: f(f"/{EXE}\n"),
                      f"usr/libexec/rouge/variants/{NAME}/other/machine-secret": f("#!/bin/sh")})
        self.assertTrue(any("second" in x for x in b), b)

    def test_a_keeper_elsewhere_refused(self):
        b = self.bad({f"usr/libexec/rouge/variants/{NAME}/bin/machine-secret": f("#!/bin/sh"),
                      f"usr/lib/rouge/variants/{NAME}/bin/machine-secret.conf": f("x\n")})
        self.assertTrue(any("elsewhere" in x for x in b), b)

    def test_a_keeper_in_the_image_list_folder_refused(self):
        b = self.bad({"usr/libexec/rouge/machine-secret.d/apple-m1": f("#!/bin/sh")})
        self.assertTrue(b, b)

    def test_a_conf_naming_another_path_refused(self):
        b = self.bad({EXE: f("#!/bin/sh"), CONF: f("/usr/libexec/rouge/machine-secret.d/tpm2\n")})
        self.assertTrue(any("exactly one line" in x for x in b), b)

    def test_a_conf_without_the_executable_refused(self):
        b = self.bad({CONF: f(f"/{EXE}\n")})
        self.assertTrue(any("needs both" in x for x in b), b)

    def test_an_executable_without_a_conf_refused(self):
        b = self.bad({EXE: f("#!/bin/sh")})
        self.assertTrue(any("needs both" in x for x in b), b)

    def test_a_link_refused(self):
        b = self.bad({EXE: "l:/usr/bin/true", CONF: f(f"/{EXE}\n")})
        self.assertTrue(any("not l:" in x for x in b), b)

    def test_a_conf_for_another_name_refused(self):
        b = self.bad({EXE: f("#!/bin/sh"), CONF: f(f"/{EXE}\n"),
                      "usr/lib/rouge/variants/other/machine-secret.conf": f("x\n")})
        self.assertTrue(any("second" in x for x in b), b)


class KeeperName(unittest.TestCase):
    def bad(self, name, generic=GENERIC):
        exe = f"usr/libexec/rouge/variants/{name}/machine-secret"
        conf = f"usr/lib/rouge/variants/{name}/machine-secret.conf"
        v = dict(generic)
        v.update({exe: (f"rouge:variants/{name}/keeper.bst", f("#!/bin/sh")),
                  conf: (f"rouge:variants/{name}/keeper.bst", f(f"/{exe}\n"))})
        own = [f"usr/libexec/rouge/variants/{name}/**", f"usr/lib/rouge/variants/{name}/**"]
        return [x for x in vc.check(name, generic, v, own)[0] if x.startswith("keeper")]

    def test_a_good_name_passes(self):
        self.assertEqual(self.bad("apple-m1"), [])

    def test_a_name_longer_than_32_refused(self):
        self.assertTrue(any("at most 32" in x for x in self.bad("a" * 33)))

    def test_none_refused(self):
        self.assertTrue(any("image's own keepers" in x for x in self.bad("none")))

    def test_tpm2_refused(self):
        self.assertTrue(any("image's own keepers" in x for x in self.bad("tpm2")))

    def test_a_name_in_machine_secret_d_refused(self):
        g = dict(GENERIC)
        g["usr/libexec/rouge/machine-secret.d/apple-m1"] = ("rouge:rouge/machine-area.bst", f("x"))
        self.assertTrue(any("image's own keepers" in x for x in self.bad("apple-m1", g)))

    def test_a_conf_with_a_comment_refused(self):
        b = vc.check(NAME, GENERIC, variant({EXE: f("#!/bin/sh"), CONF: f(f"# keeper\n/{EXE}\n")}), OWN)[0]
        self.assertTrue(any("exactly one line" in x for x in b), b)


class ServiceUser(unittest.TestCase):
    """The user of a variant's own service (BOUND): a sysusers file named
    after the variant, and only when the variant's own list has it."""

    def bad(self, path, own):
        return vc.check(NAME, GENERIC, variant({path: f("u x 851 - / -\n")}), OWN + own)[0]

    def test_a_sysusers_file_named_after_the_variant_passes(self):
        p = f"usr/lib/sysusers.d/rouge-{NAME}-biometrics.conf"
        self.assertEqual(self.bad(p, [p]), [])

    def test_a_sysusers_file_not_in_the_variants_list_refused(self):
        b = self.bad(f"usr/lib/sysusers.d/rouge-{NAME}-biometrics.conf", [])
        self.assertTrue(b, b)

    def test_a_sysusers_file_under_another_name_refused(self):
        for p in ("usr/lib/sysusers.d/rouge-biometrics.conf", "usr/lib/sysusers.d/basic.conf",
                  f"usr/lib/sysusers.d/rouge-{NAME}.conf", "usr/lib/sysusers.d/rouge-other-x.conf"):
            b = self.bad(p, [p])
            self.assertTrue(any("outside the paths a variant may use" in x for x in b), (p, b))

    def test_the_limit_of_its_services_folder(self):
        p = f"usr/lib/rouge/area.d/rouge-{NAME}-fwextract.conf"
        self.assertEqual(self.bad(p, [p]), [])
        self.assertTrue(self.bad(p, []))
        for q in ("usr/lib/rouge/area.d/rouge-fwextract.conf", f"usr/lib/rouge/area.d/rouge-{NAME}.conf",
                  "usr/lib/rouge/area.d/accounts.conf", "usr/lib/rouge/area.d/rouge-other-x.conf"):
            self.assertTrue(self.bad(q, [q]), q)


class AppleAudioGating(unittest.TestCase):
    """T600: only AppleJ313 activates speaker protection at -30.00 dB; every
    other Apple Silicon model stays isolated and muted."""

    def test_only_j313_profile_shipped_at_minus_30_db_and_udev_gated(self):
        import json
        repo = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
        prof_dir = os.path.join(repo, "os", "files", "variants", "apple", "audio-dsp")
        entries = sorted(os.listdir(prof_dir))
        profiles = [e for e in entries if e.endswith(".json")]
        self.assertEqual(profiles, ["j313.json"], f"only tried model j313 may ship: {profiles}")
        self.assertEqual(entries, ["NOTICE", "j313.json"], f"unexpected audio-dsp files: {entries}")
        with open(os.path.join(prof_dir, "j313.json"), encoding="utf-8") as fh:
            data = json.load(fh)
        self.assertEqual(data["compatibles"], ["apple,j313"])
        self.assertEqual(data["limiter"]["ceiling_db"], "-30.00")

        rules_path = os.path.join(repo, "os", "files", "variants", "apple", "udev", "72-audio-rouge-apple.rules")
        with open(rules_path, encoding="utf-8") as fh:
            rules = [l.strip() for l in fh if l.strip() and not l.strip().startswith("#")]
        # All macaudio cards must strip uaccess on raw speaker D1p and sense D2c.
        self.assertTrue(any('DRIVERS=="snd-soc-macaudio"' in r and 'KERNEL=="pcmC*D1p"' in r and 'TAG-="uaccess"' in r for r in rules))
        self.assertTrue(any('DRIVERS=="snd-soc-macaudio"' in r and 'KERNEL=="pcmC*D2c"' in r and 'TAG-="uaccess"' in r for r in rules))
        # Loading snd-aloop must be strictly gated to ATTR{id}=="AppleJ313".
        kmod_lines = [r for r in rules if "kmod load snd-aloop" in r]
        self.assertEqual(len(kmod_lines), 1, kmod_lines)
        self.assertIn('ATTR{id}=="AppleJ313"', kmod_lines[0])
        self.assertIn('DRIVERS=="snd-soc-macaudio"', kmod_lines[0])
        # Starting rouge-audio-dsp.service must only trigger on RougeSpkLoop.
        wants_lines = [r for r in rules if "rouge-audio-dsp.service" in r]
        self.assertEqual(len(wants_lines), 1, wants_lines)
        self.assertIn('ATTRS{id}=="RougeSpkLoop"', wants_lines[0])


class VariantFirmware(unittest.TestCase):
    """From-source firmware built by a variant (EXACT): under
    usr/lib/firmware/<name>/*.bin, each file named literally in allowed-paths,
    never replacing a file the generic image already carries."""

    def test_exact_literal_firmware_in_variant_folder_passes(self):
        p = f"usr/lib/firmware/{NAME}/avd-fw-v2-t0.bin"
        b = vc.check(NAME, GENERIC, variant({p: f("fw")}), OWN + [p])[0]
        self.assertEqual(b, [])

    def test_wildcard_in_variants_list_refused(self):
        p = f"usr/lib/firmware/{NAME}/avd-fw-v2-t0.bin"
        b = vc.check(NAME, GENERIC, variant({p: f("fw")}), OWN + [f"usr/lib/firmware/{NAME}/*.bin"])[0]
        self.assertTrue(any("named literally" in x for x in b), b)

    def test_bin_outside_variants_own_folder_refused(self):
        for p in ("usr/lib/firmware/other/avd-fw-v2-t0.bin",
                  "usr/lib/firmware/avd-fw-v2-t0.bin",
                  f"usr/lib/firmware/{NAME}/sub/avd-fw-v2-t0.bin"):
            b = vc.check(NAME, GENERIC, variant({p: f("fw")}), OWN + [p])[0]
            self.assertTrue(any("outside the paths a variant may use" in x for x in b), (p, b))

    def test_firmware_that_generic_image_already_has_refused(self):
        p = f"usr/lib/firmware/{NAME}/shared.bin"
        g = dict(GENERIC)
        g[p] = ("rouge:rouge/firmware.bst", f("generic-fw"))
        v = dict(g)
        v[p] = (MINE, f("variant-fw"))
        b = vc.check(NAME, g, v, OWN + [p])[0]
        self.assertTrue(any(x.startswith("changed") and p in x for x in b), b)


if __name__ == "__main__":
    unittest.main(verbosity=2)
