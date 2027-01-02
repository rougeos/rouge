#!/usr/bin/env python3
"""No test file imports another test file (T3132): what tests share is in kit/tests/lib, so that a
change to one check cannot break others. A test file is a .py under a `test` or `tests` folder of
kit/, desktop/, apps/ or tools/, outside kit/tests/lib. `STILL_IMPORTED` is what was imported from
such a file when this check came (T3120): it may lose names and gains none. Only `import` lines are
read, not a file loaded by its path.

    python3 kit/tests/ci/unittest-lines.py ci.test-imports kit/tests/ci/imports_test.py"""
import ast, os, subprocess, sys, unittest

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
STILL_IMPORTED = set("""
apart appIcons app_menus assistive awake back_forward behaviour bench border calls canvas_checks caret_height
check chevron client column command_key commands compositor_gone content_size curve demo_checks description
dialogs disk dock drag_out edit_menu first_frame flick focus_at_start focusring folders github_runs helpers
icon_grid images interrupted judged key_delay launchers launches lifetime link_question list_checks lists
login_stand_in long_menus lsp mac_input mac_list made_emoji_font may_confirm measure memory menubar mono_fonts
motion_checks notices nowPlaying overlay_surfaces pan password paused press_hold program queries questions
reopen restore rings row_menu run scroll_checks scroll_into_view scroll_points several_surfaces
several_windows shape shards show_in_files signIn spacepress spdx speed switch_checks table_edit toolbar_title
toolkits truncate_fade truncate_middle verdicts window_min_prop window_min_size window_parent
""".split())


def python_files():
    out = subprocess.run(["git", "-c", f"safe.directory={ROOT}", "-C", ROOT, "ls-files", "-z", "--", "kit/*.py", "desktop/*.py", "apps/*.py", "tools/*.py"],
                         capture_output=True, text=True, check=True).stdout
    return [f for f in out.split("\0") if f]


def is_test(path):
    return not path.startswith("kit/tests/lib/") and any(part in ("test", "tests") for part in path.split("/")[:-1])


def imported_tests():
    """(file, line, module) for every import, in a test file, of a module that is a test file's."""
    files = python_files()
    stem = lambda f: os.path.basename(f)[:-3]
    library = {stem(f) for f in files if f.startswith("kit/tests/lib/")}
    tests = {stem(f) for f in files if is_test(f)} - library - set(sys.stdlib_module_names)
    beside = {(os.path.dirname(f), stem(f)) for f in files if not is_test(f)}
    found = []
    for file in filter(is_test, files):
        with open(os.path.join(ROOT, file), encoding="utf-8") as f:
            tree = ast.parse(f.read(), file)
        for node in ast.walk(tree):
            names = [a.name for a in node.names] if isinstance(node, ast.Import) else [node.module] if isinstance(node, ast.ImportFrom) and node.module else []
            for name in names:
                module = name.split(".")[0]
                if module in tests and (os.path.dirname(file), module) not in beside:
                    found.append((file, node.lineno, module))
    return found


class Imports(unittest.TestCase):
    def test_no_test_file_imports_another(self):
        new = [f"{file}:{line} imports {module}" for file, line, module in imported_tests() if module not in STILL_IMPORTED]
        self.assertFalse(new, "put what is shared in kit/tests/lib: " + "; ".join(new))


if __name__ == "__main__":
    unittest.main()
