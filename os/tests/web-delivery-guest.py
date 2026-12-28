#!/usr/bin/env python3
"""DL6 (task T1662), the part that runs inside the machine, as root: the web
engine as an extension of its own, shared by the apps with a web view
(os/docs/web-engine-delivery.md). It stands on os/tests/app-delivery-guest.py,
which is on the same disk, with the source, the keys and the user that it
makes.

    web-delivery-guest.py setup REPO PUBLISH   before the user's sign-in
    web-delivery-guest.py install USER         DL6

/run/apprepo/web is the repository of os/elements/delivery/web-test-repo.bst:
the engine's extension, which holds a Chromium that is not our build (so the
publisher refuses it without its flag), and the TEST app with a web view. The
last line of each call is JSON, as the base script's.
"""
import importlib.util
import json
import re
import sys

spec = importlib.util.spec_from_file_location("app_delivery", "/run/apprepo/app-delivery-guest.py")
base = importlib.util.module_from_spec(spec)
spec.loader.exec_module(base)

WEB = "/run/apprepo/web"
APP = "com.rougeos.TestWeb"
ENGINE = "com.rougeos.Platform.Web"
checks, note, sh = base.checks, base.note, base.sh


def refs(repo):
    return sh(f"ostree --repo={repo} refs", check=True)[1].split()


def setup(repo, tool):
    base.setup(repo, tool)
    work = base.WORK
    sh(f"cp -a {WEB} {work}/web", check=True)
    web = f"{work}/web"
    engine = next(r for r in refs(web) if r.startswith(f"runtime/{ENGINE}/"))
    app = next(r for r in refs(web) if r.startswith(f"app/{APP}/"))
    keys = f"--key {base.key('a')} --one-key"

    def refused(built, words):
        """The publisher refuses BUILT with these words, and adds nothing."""
        before = sorted(refs(base.STATE))
        args = keys + "".join(f" --release {r.split('/')[1]}={base.RELEASE}" for r in refs(built) if r.startswith("app/"))
        rc, out = sh(f"{work}/app-publish sign {built} {base.STATE} {args}")
        note(f"publishing {built}: rc {rc}", out)
        return rc != 0 and words in out and sorted(refs(base.STATE)) == before

    checks["the engine as it is, a ready-made Chromium, is refused without the flag for tests"] = refused(web, "ready-made files")
    alone = f"{work}/web-app-alone"
    sh(f"ostree --repo={alone} init --mode=archive && ostree --repo={alone} pull-local {web} {app}", check=True)
    checks["an app with a web view is refused when no repository holds its engine"] = refused(alone, "names runtime/" + ENGINE)
    note("the web engine and its app, published for the test", base.publish(web, "a", extra="--allow-ready-made"))
    checks["and with the flag both are published"] = {engine, app} <= set(refs(base.STATE))


def install(user):
    u = base.User(user)
    note("the unit's result at sign-in", u.settle())

    def listed():
        return u("flatpak list --user --columns=ref,origin")[1]

    def got(cmd):
        rc, out = u(f"flatpak install --user -y --noninteractive {base.NAME} {cmd}", timeout=900)
        note(f"install {cmd} (rc {rc})", out)
        return rc == 0

    ok = got(base.APP)
    without = listed()
    note("installed, the app without a web view", without)
    checks["an app without a web view brings no web engine"] = ok and ENGINE not in without
    ok = got(APP)
    with_web = listed()
    note("installed, the app with one", with_web)
    branch = next(r.split("/")[3] for r in refs(base.STATE) if r.startswith(f"runtime/{ENGINE}/"))
    checks["the app with one brings the engine, in the branch of the interface's number"] = (
        ok and branch.startswith("1-") and bool(re.search(rf"^{re.escape(ENGINE)}/[^/]+/{re.escape(branch)}\s+{base.NAME}$", with_web, re.M)))
    seen = u(f"flatpak run --user --command=/app/lib/kit/bin/node {APP} -e "
             "'const fs=require(\"fs\");console.log(fs.existsSync(\"/app/lib/web-engine/kit-web-engine\"),"
             "fs.existsSync(\"/app/lib/web-engine/lib/web-engine/.ref\"))' 2>&1")[1]
    note("what the app sees where the engine is mounted", seen)
    checks["and it sees the engine's program where the framework looks, with the lock file"] = seen.split()[-2:] == ["true", "true"]


if __name__ == "__main__":
    {"setup": setup, "install": install}[sys.argv[1]](*sys.argv[2:])
    print(json.dumps({"checks": base.checks, "evidence": "\n".join(base.evidence)}))
