"""Which links the portal's front end lets through to the desktop (T2597, D473): the judging code that our patch
adds to it, compiled by itself and asked, and its list of the system's own kinds held against the apps service's."""
import os
import re
import shutil
import subprocess
import tempfile
import unittest

OS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PATCH = os.path.join(OS, "patches/xdg-desktop-portal/0001-open-uri-web-links-only.patch")
LINKS = os.path.join(OS, "services/apps/src/links.rs")

# What the added code takes from GLib, and a program that says of each argument whether it is let through.
HEAD = """#include <stdio.h>
#include <string.h>
typedef int gboolean;
#define TRUE 1
#define FALSE 0
static gboolean g_str_has_prefix (const char *s, const char *p) { return strncmp (s, p, strlen (p)) == 0; }
"""
MAIN = """int main (int argc, char **argv)
{
  for (int i = 1; i < argc; i++)
    putchar (is_allowed_uri (argv[i]) ? 'y' : 'n');
  return 0;
}
"""

THROUGH = ["http://example.invalid/", "https://example.invalid/a?b=1#c", "example://done?code=1", "example:done",
           "org.example.chat:/back", "com.googleusercontent.apps.123-abc:/oauth2redirect", "web+tea://x", "x2:",
           "rougeline://x", "filex://x"]
CLOSED = ["file:///etc/passwd", "file:/", "FILE:///x", "HTTPS://example.invalid/", "Example://x", "http:example.invalid",
          "https:/x", "mailto:a@example.invalid", "tel:1", "javascript:alert(1)", "data:text/html,x",
          "blob:https://x/1", "about:blank", "smb://host/share", "sftp://host/x", "trash:///", "resource:///x",
          "admin:///etc", "rouge:", "rouge-settings://defaults", "rouge.x:1", "rouge+x:x", "com.rougeos.Files:x",
          "com.rougeos.files:x", "com.rougeos.:x", "c:\\x", "1abc://x",
          "-x://y", "a_b://x", "a b://x", "example", "://x", ":", "", "/home/x", "a" * 256 + "://x", "é://x"]


def added(path):
    """What the patch adds, as it stands in the patched file."""
    with open(path, encoding="utf-8") as f:
        diff = f.read().split("\ndiff --git ", 1)[1]
    return "".join(line[1:] + "\n" for line in diff.splitlines() if line.startswith("+") and not line.startswith("+++"))


def judging_code():
    """From the first line of the judging code to the end of is_allowed_uri()."""
    text = added(PATCH)
    end = text.index("\nstatic gboolean\nrefuse (")
    return text[:end]


def c_kinds():
    table = judging_code().split("system_kinds[] = {", 1)
    return re.findall(r'"([^"]+)"', table[1].split("};", 1)[0]) if len(table) == 2 else []


def service_kinds():
    with open(LINKS, encoding="utf-8") as f:
        return re.findall(r'"([^"]+)"', f.read().split("pub const SYSTEM: &[&str] = &[", 1)[1].split("];", 1)[0])


class FrontEnd(unittest.TestCase):
    def answers(self, links):
        compiler = os.environ.get("CC") or shutil.which("cc")
        self.assertTrue(compiler, "no C compiler")
        with tempfile.TemporaryDirectory() as folder:
            source, program = os.path.join(folder, "judge.c"), os.path.join(folder, "judge")
            with open(source, "w", encoding="utf-8") as f:
                f.write(HEAD + judging_code() + MAIN)
            subprocess.run([compiler, "-Wall", "-Werror", "-o", program, source], check=True)
            return subprocess.run([program, *links], check=True, capture_output=True, text=True).stdout

    def test_web_links_and_an_apps_own_kind_go_to_the_desktop_and_nothing_else(self):
        said = self.answers(THROUGH + CLOSED)
        wrong = [link for link, answer, due in zip(THROUGH + CLOSED, said, "y" * len(THROUGH) + "n" * len(CLOSED))
                 if answer != due]
        self.assertEqual((wrong, len(said)), ([], len(THROUGH + CLOSED)))

    def test_the_systems_own_kinds_are_the_apps_services(self):
        self.assertEqual(c_kinds(), service_kinds())
        self.assertEqual(len(set(c_kinds())), len(c_kinds()))

    def test_every_kind_of_the_list_is_closed(self):
        kinds = service_kinds()
        self.assertEqual(self.answers([f"{kind}:x" for kind in kinds if kind not in ("http", "https")]),
                         "n" * (len(kinds) - 2))


if __name__ == "__main__":
    unittest.main()
