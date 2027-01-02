"""F41: the kinds of file that the installed apps bring (T3140;
os/docs/apps-service.md, "Kinds of file that apps bring"): FileKinds(). Called
by apps-service-guest.py (as kinds.py), in the booted TEST image, as root.

An app of the test's is installed in the account from a source of its own. Its
MIME package brings one kind of its own beside what no app may bring: a kind
and an extension of the system's table, and a kind that its entry does not
name. An update of the app changes what it brings, and its removal takes it
away.
"""
import os

import fg
import pages

WORK = "/run/kd"
APP, RUNTIME, SOURCE = "org.rouge.Test.Kinds", "org.rouge.Test.Python", "rouge-test-kinds"
PREFIX = "F41: "
OWN, OTHER = "application/x-rouge-test-project", "application/x-rouge-test-unnamed"

PACKAGE = """<?xml version="1.0" encoding="UTF-8"?>
<mime-info xmlns="http://www.freedesktop.org/standards/shared-mime-info">
  <mime-type type="%s">
    <comment>%s</comment>
    <comment xml:lang="fr">Projet d'essai</comment>
    <sub-class-of type="application/json"/>
    %s
  </mime-type>
  <mime-type type="image/png"><glob pattern="*.rougepng"/></mime-type>
  <mime-type type="%s"><glob pattern="*.rougeother"/></mime-type>
</mime-info>
"""


def app(name, globs):
    at = f"{WORK}/build"
    for folder in ("files", "export/share/mime/packages", "export/share/applications"):
        os.makedirs(f"{at}/{folder}", exist_ok=True)
    arch = fg.sh("flatpak --default-arch")[1]
    with open(f"{at}/metadata", "w") as f:
        f.write(f"[Application]\nname={APP}\nruntime={RUNTIME}/{arch}/1\nsdk={RUNTIME}/{arch}/1\ncommand=true\n")
    # The system's own extension among the app's: refused by itself.
    patterns = "".join(f'<glob pattern="*.{g}"/>' for g in [*globs, "png"])
    with open(f"{at}/export/share/mime/packages/{APP}.xml", "w") as f:
        f.write(PACKAGE % (OWN, name, patterns, OTHER))
    with open(f"{at}/export/share/applications/{APP}.desktop", "w") as f:
        f.write(f"[Desktop Entry]\nType=Application\nName=Kinds\nExec=true %f\nMimeType={OWN};image/png;\n")
    return at


def run(user, note, call, restart):
    def check(name, ok, seen):
        note(PREFIX + name, bool(ok), seen)

    os.makedirs(WORK, exist_ok=True)
    os.chmod(WORK, 0o755)
    repo, runtime = f"{WORK}/repo", f"{WORK}/runtime"
    pages.runtime(runtime)
    arch = fg.sh("flatpak --default-arch")[1]
    with open(f"{runtime}/metadata", "w") as f:
        f.write(f"[Runtime]\nname={RUNTIME}\nruntime={RUNTIME}/{arch}/1\nsdk={RUNTIME}/{arch}/1\n")

    def export(what, kind="", branch="stable"):
        return fg.sh(f"flatpak build-export --disable-sandbox {kind} {repo} {what} {branch} && flatpak build-update-repo {repo} && chmod -R a+rX {repo}", timeout=600)

    def kinds():
        answer, error = call("FileKinds", {"languages": ["fr"]})
        return [k for k in answer.get("kinds", []) if k["app"] == APP], error

    built = [export(runtime, "--runtime --files=files", "1"), export(app("Test project", ["rougeone"]))]
    added = fg.as_user(user, f"flatpak remote-add --user --no-gpg-verify {SOURCE} file://{repo} && "
                             f"flatpak install --user -y --noninteractive {SOURCE} {APP}", timeout=600)

    def brought(name, extensions):
        return [{"app": APP, "kind": OWN, "extensions": extensions, "name": {"en": name, "fr": "Projet d'essai"}}]

    seen, error = kinds()
    check("an installed app's kind is given with its extensions and names, and nothing of the system's",
          error is None and seen == brought("Test project", ["rougeone"]), (built, added, seen, error))

    built = export(app("Newer project", ["rougetwo", "rougethree"]))
    updated = fg.as_user(user, f"flatpak update --user -y --noninteractive {APP}", timeout=600)
    seen, error = kinds()
    check("an update changes it", error is None and seen == brought("Newer project", ["rougetwo", "rougethree"]), (built, updated, seen, error))

    removed = fg.as_user(user, f"flatpak uninstall --user -y --noninteractive {APP}", timeout=600)
    seen, error = kinds()
    check("and its removal takes it away", removed[0] == 0 and error is None and seen == [], (removed, seen, error))

    left = fg.as_user(user, f"flatpak uninstall --user -y --noninteractive --unused; flatpak remote-delete --user --force {SOURCE}; "
                            f"rm -rf /home/{user}/apps/{APP}")
    undone = fg.sh(f"rm -rf {WORK}")
    note(PREFIX + "the test took away what it made", undone[0] == 0, (left, undone))
