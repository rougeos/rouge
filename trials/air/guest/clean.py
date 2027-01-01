"""Takes away what the parts made, and lists what is left: nothing but the account. No input, so it
runs after a stop too."""
import environments as envs
from report import check, fact
from session import App, until

APPS = ["com.rougeos.Files", "com.rougeos.Terminal", "com.rougeos.Notes", "com.rougeos.Store", "com.rougeos.Settings",
        "com.rougeos.TaskManager", "com.rougeos.Cosmos", "com.rougeos.Preview"]


class NoDesk:
    def __init__(self, person):
        self.person = person

    def windows(self, app=None):
        return []


def made(person):
    """Everything of ours in the account, by its name: `air-` files, in Files and in the Trash."""
    rc, out = person.run("sh", "-c", 'find "$HOME/files" -name "air-*" -prune -print 2>/dev/null')
    return out.split("\n") if out else []


def run(box):
    person = box.person
    for ident in APPS:
        App(NoDesk(person), ident, "").quit_hard()
    # With Developer Mode off nothing removes an environment: on for that, and off after it.
    if envs.records(person):
        envs.developer_mode(person, True)
    said = envs.remove_all(person)
    check("clean: the environments are removed", not said and not envs.records(person), said)
    if envs.developer_mode(person, False) not in ("done", "already"):
        fact("clean: Developer Mode", "could not be turned off")
    person.run("sh", "-c", 'find "$HOME/files" -name "air-*" -prune -exec rm -rf {} + ; '
                           'rmdir "$HOME/files/Projects" 2>/dev/null; rm -f "$HOME/config/environments/first-made"; true')
    # Part h's page server and its way to read Preview's window.
    person.systemctl("stop", "air-h-web.service")
    person.in_manager("flatpak", "override", "--user", "--reset", "com.rougeos.Preview")
    trash = person.trash
    person.run("sh", "-c", f'rm -rf {trash}/files/air-* {trash}/info/air-*.trashinfo 2>/dev/null; true')
    left = made(person) + [f"environment {i}" for i in envs.records(person)]
    rc, out = person.run("sh", "-c", f'ls -1 {trash}/files 2>/dev/null')
    left += [f"in the Trash: {n}" for n in out.split("\n") if n]
    rc, out = person.in_manager("flatpak", "list", "--user", "--app", "--columns=application")
    left += [f"installed by the person: {n}" for n in out.split("\n") if n and "." in n] if rc == 0 else []
    until(lambda: not person.run("flatpak", "ps", "--columns=application")[1].strip(), 10)
    left += [f"running: {n}" for n in person.run("flatpak", "ps", "--columns=application")[1].split()]
    check("clean: nothing is left but the account", not left, left)
