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


if __name__ == "__main__":
    unittest.main(verbosity=2)
