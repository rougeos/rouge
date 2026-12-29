"""The list of what the compositor offers (os/tests/offered-globals): its form, and how what a
client finds is held against it. Read by os/tools/offered-globals-check and, in the test
machine, by offered-guest.py. Standard library only.
"""
HEADER = "rouge-offered-globals 1"
# "portal" and "task-manager": one named program of the desktop, known by its unit.
WHO = ("all", "programs", "shell", "portal", "task-manager")
# What each kind of client is to find.
FINDS = {"app": ("all",), "program": ("all", "programs")}


def parse(text):
    """{name: (who, ruled, is_optional, version or None)}; ValueError for a list that is none."""
    lines = text.split("\n")
    if lines[0] != HEADER:
        raise ValueError(f'line 1 is not "{HEADER}"')
    listed = {}
    for n, line in enumerate(lines[1:], start=2):
        if not line or line.startswith("#"):
            continue
        fields = [f.strip() for f in line.split("|")]
        if len(fields) != 5 or not all(fields):
            raise ValueError(f"line {n}: not the five fields")
        name, who, ruled, present, version = fields
        if name in listed:
            raise ValueError(f"line {n}: {name} is listed twice")
        if who not in WHO or present not in ("always", "optional"):
            raise ValueError(f"line {n}: {name}: who is one of {', '.join(WHO)}; present is always or optional")
        if version == "-" if who != "shell" else version != "-":
            raise ValueError(f'line {n}: {name}: the version is a number, and "-" for the shell\'s alone')
        if version != "-" and not (version.isdigit() and int(version) > 0):
            raise ValueError(f"line {n}: {name}: {version} is no version")
        listed[name] = (who, ruled, present == "optional", None if version == "-" else int(version))
    if not listed:
        raise ValueError("it lists nothing")
    return listed


def differences(listed, found, client):
    """What a client ("app" or "program") finds, {name: version}, against the list. One line a
    difference; none when they agree."""
    out = []
    for name, version in sorted(found.items()):
        if name not in listed:
            out.append(f"{name} (version {version}) is offered and is not in the list")
            continue
        who, _, _, looked_at = listed[name]
        if who not in FINDS[client]:
            out.append(f"{name} is offered to this {client}; the list says {who}")
        elif version > looked_at:
            out.append(f"{name} is offered at version {version}; the highest the list holds is {looked_at}")
    out += [f"{name} is not offered to this {client}; the list says {who}"
            for name, (who, _, is_optional, _) in sorted(listed.items())
            if who in FINDS[client] and not is_optional and name not in found]
    return out
