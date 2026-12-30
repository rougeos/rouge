#!/usr/bin/env python3
"""T2696/D567: package-lock.json -> yarn.lock with the same versions. Run from the repository's root.

  migrate.py          edits every package.json, writes a v1 yarn.lock that Yarn 4 imports
"""
import base64, binascii, json, os, re, sys, glob

os.chdir(sys.argv[1] if len(sys.argv) > 1 else ".")
lock = json.load(open("package-lock.json"))["packages"]
root = json.load(open("package.json"))
is_root = "workspaces" in root
folders = []
for w in root.get("workspaces", []):
    folders += sorted(p for p in glob.glob(w) if os.path.isdir(p))
own = {json.load(open(f"{f}/package.json"))["name"]: f for f in folders}

def resolve(from_key, name):
    at = from_key
    while True:
        k = (at + "/" if at else "") + "node_modules/" + name
        if k in lock: return k
        if not at: return None
        at = at.rsplit("/node_modules/", 1)[0] if "/node_modules/" in at else ""

def edit(folder, extra):
    path = os.path.join(folder, "package.json")
    text = open(path).read()
    for name in own:
        text = re.sub(rf'("{re.escape(name)}": )"\*"', r'\1"workspace:*"', text)
    for m in re.finditer(r'"([^"@][^"]*|@[^"]+)": "\*"', text):
        k = resolve(folder, m[1])
        if k: text = text.replace(m[0], f'"{m[1]}": "{lock[k]["version"]}"')
    for section, name, version in extra:
        d = json.loads(text)
        if name in d.get(section, {}): continue
        line = f'    "{name}": "{version}"'
        if section in d:
            entries = dict(d[section]); 
            text = re.sub(rf'("{section}": \{{\n)', lambda m: m[1] + line + ",\n", text, count=1)
        else:
            text = text.rstrip()[:-1].rstrip() + f',\n  "{section}": {{\n{line}\n  }}\n}}\n'
        d = json.loads(text)
    open(path, "w").write(text)

version = lambda n: lock["node_modules/" + n]["version"]
# What a workspace uses from a script or a peer and npm found at the root.
extra = {}
def add(folder, name, value=None, section="devDependencies"):
    extra.setdefault(folder, []).append((section, name, value or version(name)))
for f in folders:
    d = json.load(open(f"{f}/package.json"))
    deps = {**d.get("dependencies", {}), **d.get("devDependencies", {})}
    if "react-test-renderer" in deps and "react" not in deps: add(f, "react")
    if re.search(r"(^|&& )tsc ", " && ".join(d.get("scripts", {}).values())): add(f, "typescript")
if is_root:
    add(".", "@rouge-kit/canvas", "workspace:*")
    add(".", "@rouge-kit/cli", "workspace:*")
for f in [".", *folders]:
    edit(f, extra.get(f, []))

# The template `kit-react create` copies is no workspace itself; what it makes is one.
if is_root:
    edit("kit/apps/template", [])
# The v1 lock: each name@range that package-lock resolves, at the version it resolves it to.
wanted = {}
def want(from_key, deps):
    for name, rng in deps.items():
        if name in own or rng.startswith("workspace:"): continue
        k = resolve(from_key, name)
        if not k: continue
        old = wanted.setdefault((name, rng), k)
        if lock[old]["version"] != lock[k]["version"]:
            sys.exit(f"{name}@{rng}: two versions, {lock[old]['version']} and {lock[k]['version']}")
for f in [".", *folders]:
    d = json.load(open(os.path.join(f, "package.json")))
    want("" if f == "." else f, {**d.get("dependencies", {}), **d.get("devDependencies", {})})
for key, e in lock.items():
    if "node_modules/" in key and not e.get("link"):
        want(key, {**e.get("dependencies", {}), **e.get("optionalDependencies", {})})
entries = {}
for (name, rng), k in wanted.items():
    entries.setdefault((name, lock[k]["version"]), (k, set()))[1].add(f"{name}@{rng}")
out = ["# yarn lockfile v1", ""]
for (name, v), (k, keys) in sorted(entries.items()):
    e = lock[k]
    digest = binascii.hexlify(base64.b64decode(e["integrity"].split("-", 1)[1])).decode()
    url = f"https://registry.yarnpkg.com/{name}/-/{name.split('/')[-1]}-{v}.tgz"
    out += [", ".join(f'"{x}"' for x in sorted(keys)) + ":", f'  version "{v}"', f'  resolved "{url}"',
            f'  integrity {e["integrity"]}']
    for section in ("dependencies", "optionalDependencies"):
        if e.get(section):
            out.append(f"  {section}:")
            out += [f'    "{n}" "{r}"' for n, r in e[section].items()]
    out.append("")
if is_root:
    text = open("package.json").read().rstrip()[:-1].rstrip()
    more = {"dependenciesMeta": {"esbuild": {"built": False}},
            "resolutions": {"fsevents": "https://registry.npmjs.org/fsevents/-/fsevents-2.3.3.tgz"},
            "packageManager": "yarn@4.19.0"}
    body = ",\n".join(f'  "{k}": ' + json.dumps(v, indent=2).replace("\n", "\n  ") for k, v in more.items())
    open("package.json", "w").write(text + ",\n" + body + "\n}\n")
open("yarn.lock", "w").write("\n".join(out))
os.remove("package-lock.json")
missing = [f"{k}@{e['version']}" for k, e in lock.items()
           if "node_modules/" in k and not e.get("link") and (k.rsplit("node_modules/", 1)[1], e["version"]) not in entries]
print(len(entries), "entries; in package-lock and reached by no range:", missing)
