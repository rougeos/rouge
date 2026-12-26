#!/usr/bin/env python3
"""T1729: makes the counting build's sources, in a checkout that is thrown away after (it changes
tracked files: job.sh puts them back). Copies the Smithay sources cargo fetched to
build/smithay-probe, has the generated EGL and GLES functions that are counted tell probe.rs, has
the compositor mark each pass's end, and points the compositor's Cargo.toml at the copy.

    python3 -I patch.py SMITHAY_SOURCES REPOSITORY
"""
import os
import shutil
import sys

src, repo = sys.argv[1], sys.argv[2]
here = os.path.dirname(os.path.abspath(__file__))
copy = os.path.join(repo, "build", "smithay-probe")
compositor = os.path.join(repo, "desktop", "compositor")


def change(path, old, new, times=1):
    with open(path) as f:
        text = f.read()
    if text.count(old) != times:
        sys.exit(f"patch.py: {path}: {old!r} is there {text.count(old)} times, not {times}")
    with open(path, "w") as f:
        f.write(text.replace(old, new))


shutil.rmtree(copy, ignore_errors=True)
shutil.copytree(src, copy, ignore=shutil.ignore_patterns("target", ".git"))
shutil.copy(os.path.join(here, "probe.rs"), os.path.join(copy, "src", "probe.rs"))
change(os.path.join(copy, "src", "lib.rs"), "pub mod backend;\n", "pub mod backend;\npub mod probe;\n")

build = os.path.join(copy, "build.rs")
for name, api in (("egl", "egl"), ("gl", "gl")):
    change(build, f'let mut file = File::create(dest.join("{name}_bindings.rs")).unwrap();', "let mut file: Vec<u8> = Vec::new();")
    generator = "GlobalGenerator" if name == "egl" else "StructGenerator"
    change(build, f".write_bindings(gl_generator::{generator}, &mut file)\n        .unwrap();",
           f".write_bindings(gl_generator::{generator}, &mut file)\n        .unwrap();\n"
           f'        std::fs::write(dest.join("{name}_bindings.rs"), probe_wrap(&String::from_utf8(file).unwrap(), "{api}")).unwrap();')
with open(build, "a") as f, open(os.path.join(here, "wrap.rs")) as w:
    f.write(w.read())

backend = os.path.join(compositor, "src", "backend.rs")
change(backend, "card_times::frame_end(renderer, t, wrote.is_some());\n                }\n",
       "card_times::frame_end(renderer, t, wrote.is_some());\n                }\n"
       "                let _ = renderer.with_context(smithay::probe::boundary);\n")

with open(os.path.join(copy, "Cargo.toml")) as f:
    text = f.read()
with open(os.path.join(copy, "Cargo.toml"), "w") as f:
    f.write(text.replace("[dependencies]\n", '[dependencies]\nbacktrace = "0.3"\n', 1))

with open(os.path.join(compositor, "Cargo.toml"), "a") as f:
    f.write(f'\n[patch."https://github.com/Smithay/smithay.git"]\nsmithay = {{ path = "{copy}" }}\n')
print("patched")
