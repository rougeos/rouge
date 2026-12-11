#!/usr/bin/env python3
"""Spec 09 step 4: does `btrfs send --no-data -p A B | btrfs receive --dump` report
every change between two snapshots, deletions and renames included?

  sendcheck.py USERSV HISTDIR [TREE]   (TREE: directory inside USERSV to change; default USERSV/src)
Takes snapshot A, makes ~1,000 scripted changes in USERSV/src (modify, create,
delete, rename files, rename a folder, create-then-delete), takes snapshot B,
runs the dump, and compares it with the expected set. Run as root.
"""
import os, random, subprocess, sys, time

usersv, hist = sys.argv[1], sys.argv[2]
r = random.Random(7)
src = sys.argv[3] if len(sys.argv) > 3 else os.path.join(usersv, "src")
files = sorted(os.path.join(dp, n) for dp, _, ns in os.walk(src) for n in ns)
rel = lambda p: os.path.relpath(p, usersv)
tag = str(int(time.time()))
A, B = f"{hist}/send-A-{tag}", f"{hist}/send-B-{tag}"
subprocess.run(["btrfs", "subvolume", "snapshot", "-r", usersv, A], check=True, capture_output=True)

pool = r.sample(files, 900)
mod, dele, ren = pool[:400], pool[400:600], pool[600:800]
exp_mod, exp_del, exp_ren, exp_new = set(), set(), {}, set()
for p in mod:
    with open(p, "ab") as f: f.write(b"changed\n")
    exp_mod.add(rel(p))
for p in dele:
    os.unlink(p); exp_del.add(rel(p))
for p in ren:
    q = p + ".renamed"; os.rename(p, q); exp_ren[rel(p)] = rel(q)
newdir = os.path.join(src, f"new-{tag}"); os.makedirs(newdir)
for i in range(190):
    q = os.path.join(newdir, f"n{i}.txt"); open(q, "w").write("new\n"); exp_new.add(rel(q))
for i in range(10):  # created and deleted inside the interval: must not appear
    q = os.path.join(src, f"ephemeral{i}"); open(q, "w").write("x"); os.unlink(q)
# rename one whole folder that none of the above touched
untouched = {os.path.dirname(p) for p in files} - {os.path.dirname(p) for p in pool}
folder = sorted(untouched)[0]
os.rename(folder, folder + "-moved")
exp_dir_ren = (rel(folder), rel(folder + "-moved"))
subprocess.run(["btrfs", "subvolume", "snapshot", "-r", usersv, B], check=True, capture_output=True)

t0 = time.time()
send = subprocess.Popen(["btrfs", "send", "--no-data", "-q", "-p", A, B], stdout=subprocess.PIPE)
dump = subprocess.run(["btrfs", "receive", "--dump"], stdin=send.stdout, capture_output=True, text=True)
send.wait(); el = time.time() - t0
lines = dump.stdout.splitlines()
open(f"/opt/proof/results/07-send-dump-{tag}.txt", "w").write(dump.stdout)

def path_of(l):
    # format: "<op>  ./<subvol>/<path>  key=value ..."
    parts = l.split()
    p = parts[1]
    return p.split("/", 2)[2] if p.count("/") >= 2 else p

ops = {}
for l in lines:
    op = l.split()[0]
    ops[op] = ops.get(op, 0) + 1
unlinked = {path_of(l) for l in lines if l.startswith("unlink")}
renames = {}
for l in lines:
    if l.startswith("rename"):
        p = path_of(l); to = l.split("dest=")[1].split()[0]
        renames[p] = to.split("/", 2)[2] if to.count("/") >= 2 else to
# A file rename can also come as "link NEW dest=OLD" followed by "unlink OLD".
linked = {}
for l in lines:
    if l.startswith("link"):
        new = path_of(l); old = l.split("dest=")[1].split()[0]
        linked[old] = new
for old, new in linked.items():
    if old in unlinked and old not in renames:
        renames[old] = new
link_style = sum(1 for o in linked if o in unlinked)
unlinked = unlinked - set(linked)  # what remains are true deletions
written = {path_of(l) for l in lines if l.split()[0] in ("write", "update_extent", "truncate", "utimes")}
created_paths = set(renames.values()) | {path_of(l) for l in lines if l.split()[0] in ("mkfile",)}

def unesc(s): return s.replace("\\ ", " ")
missing_del = {p for p in exp_del if p not in unlinked}
missing_ren = {a for a, b in exp_ren.items() if renames.get(a) != b}
missing_mod = {p for p in exp_mod if p not in written}
missing_new = {p for p in exp_new if p not in created_paths}
dir_ok = renames.get(exp_dir_ren[0]) == exp_dir_ren[1]
ephemeral = [l for l in lines if "ephemeral" in l]
print(f"dump lines={len(lines)} seconds={el:.2f} op counts={ops}")
print(f"file renames reported as link+unlink pairs: {link_style}")
print(f"deletions: expected {len(exp_del)}, missing {len(missing_del)}")
print(f"renames: expected {len(exp_ren)}, missing/wrong {len(missing_ren)}  e.g. {sorted(missing_ren)[:2]}")
print(f"modified: expected {len(exp_mod)}, missing {len(missing_mod)}  e.g. {sorted(missing_mod)[:2]}")
print(f"created: expected {len(exp_new)}, not found as final path {len(missing_new)}  e.g. {sorted(missing_new)[:2]}")
print(f"folder rename {exp_dir_ren}: {'reported' if dir_ok else 'NOT reported as one rename'}")
print(f"ephemeral (created+deleted in interval) lines: {len(ephemeral)}")
print("sample:", *lines[:12], sep="\n  ")
