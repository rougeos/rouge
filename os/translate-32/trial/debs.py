# Not for main: fetches packages and what they need, checks them against the list, unpacks them.
"""debs.py ARCH ROOT NAME...: Debian packages and what they need. DEBS_FROM and DEBS_DIST name the source."""
import hashlib, lzma, os, re, subprocess, sys, urllib.request
arch, root, names = sys.argv[1], sys.argv[2], sys.argv[3:]
base = os.environ.get("DEBS_FROM", "https://deb.debian.org/debian/")
def fetch(p):
    for i in range(3):
        try: return urllib.request.urlopen(base + p, timeout=60).read()
        except Exception as e: err = e
    raise err
have, prov = {}, {}
for sec in lzma.decompress(fetch("dists/" + os.environ.get("DEBS_DIST", "trixie") + "/main/binary-" + arch + "/Packages.xz")).decode().split("\n\n"):
    d = dict(re.findall(r"^([\w-]+): (.*)$", sec, re.M))
    if "Package" in d:
        have[d["Package"]] = d
        for x in d.get("Provides", "").split(","): prov.setdefault(x.split("(")[0].strip(), d["Package"])
todo, done, size = list(names), set(), 0
skip = {"dpkg", "debconf", "perl-base", "init-system-helpers", "media-types", "tzdata"}
os.makedirs(root + "/.debs", exist_ok=True)
while todo:
    n = todo.pop().split(":")[0]; n = n if n in have else prov.get(n)
    if not n or n in done or n in skip: continue
    done.add(n); d = have[n]; b = fetch(d["Filename"]); assert hashlib.sha256(b).hexdigest() == d["SHA256"]
    f = f"{root}/.debs/{n}.deb"; open(f, "wb").write(b); size += len(b)
    m = [x for x in subprocess.run(["ar", "t", f], capture_output=True, text=True).stdout.split() if x.startswith("data.tar")][0]
    subprocess.run(f"ar p {f} {m} | tar x{'J' if m.endswith('xz') else '' if m.endswith('.tar') else 'z' if m.endswith('gz') else ' --zstd'}f - -C {root} --no-same-owner", shell=True, check=True)
    for k in ("Depends", "Pre-Depends"):
        todo += [x.split("|")[0].split("(")[0].strip() for x in d.get(k, "").split(",") if x.strip()]
print(len(done), "packages,", size >> 20, "MB:", " ".join(sorted(done)))
