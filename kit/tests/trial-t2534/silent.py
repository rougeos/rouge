"""T2534, a trial that never lands: the person's file missing and a portal that says nothing under KDE's names."""
import fb
from compat import PORTALS, UNITS, W

for name in ("portals/rouge.portal", "rouge-portals.conf"):
    (PORTALS / name).write_text((UNITS / name.split("/")[-1]).read_text())
(W / "backend").write_text(f"#!/bin/sh\nexec /src/desktop/portal/target/checked/rouge-portal 2>>{W}/backend.log\n")
(W / "backend").chmod(0o755)
# The writer is the same program as ever: only the portal was built without those answers.
fb.files.update(light=fb.writers("light"), dark=fb.writers("dark"))
fb.files["a"] = fb.files["light"]
for app in (W / "apps").read_text().split():
    cases = [("silent-none", fb.THREE, False, None), ("silent-a", fb.THREE, False, "a"), ("silent-a-person", fb.THREE, True, "a")]
    for tag, variables, person, system in cases:
        for scheme in ("light", "dark"):
            fb.one(app, tag, variables, person, system, scheme)
    fb.sheet(app, [c[0] for c in cases])
print(f"WHOLE silent: {fb.seen} starts", flush=True)
