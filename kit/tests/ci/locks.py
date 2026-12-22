"""The three Cargo workspaces stay apart (T570): kit's (Cargo.lock), the compositor's
(desktop/compositor/Cargo.lock) and the system helper's (system/Cargo.lock) hold no path
dependency in common, and zbus and Tokio are in the helper's lock only. Run from kit/ by the unit
job's cargo-lock stage. One PASS or FAIL line."""
import tomllib, sys

LOCKS = {"kit": "Cargo.lock", "compositor": "../desktop/compositor/Cargo.lock", "system": "system/Cargo.lock"}
packages = {k: tomllib.load(open(p, "rb"))["package"] for k, p in LOCKS.items()}
own = {k: {p["name"] for p in ps if "source" not in p} for k, ps in packages.items()}
names = {k: {p["name"] for p in ps} for k, ps in packages.items()}
problems = [f"{a} and {b} both hold {sorted(own[a] & own[b])}" for a in LOCKS for b in LOCKS if a < b and own[a] & own[b]]
problems += [f"{k}'s lock holds {c}" for k in ("kit", "compositor") for c in ("zbus", "tokio") if c in names[k]]
problems += [f"the helper's lock does not hold {c}" for c in ("zbus", "tokio") if c not in names["system"]]
print(f"FAIL locks: {'; '.join(problems)}" if problems else
      f"PASS locks: kit {len(names['kit'])}, compositor {len(names['compositor'])}, system {len(names['system'])} crates; no path dependency shared; zbus and tokio in system's only")
sys.exit(1 if problems else 0)
