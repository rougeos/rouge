"""The three Cargo workspaces stay apart (T570): kit's (Cargo.lock), the compositor's
(desktop/compositor/Cargo.lock) and the system helper's (../desktop/system/Cargo.lock) hold no path
dependency in common, and zbus and Tokio are not in kit's: no app's process holds them. The helper
is where they are for an app; the compositor has them for one thing, to hear from the login service
that the machine stops, on a thread of its own (login.rs; T426). Run from kit/ by the unit-rust job's
cargo-lock stage. One PASS or FAIL line."""
import tomllib, sys

LOCKS = {"kit": "Cargo.lock", "compositor": "../desktop/compositor/Cargo.lock", "system": "../desktop/system/Cargo.lock"}
packages = {k: tomllib.load(open(p, "rb"))["package"] for k, p in LOCKS.items()}
own = {k: {p["name"] for p in ps if "source" not in p} for k, ps in packages.items()}
names = {k: {p["name"] for p in ps} for k, ps in packages.items()}
problems = [f"{a} and {b} both hold {sorted(own[a] & own[b])}" for a in LOCKS for b in LOCKS if a < b and own[a] & own[b]]
problems += [f"kit's lock holds {c}" for c in ("zbus", "tokio") if c in names["kit"]]
problems += [f"the helper's lock does not hold {c}" for c in ("zbus", "tokio") if c not in names["system"]]
print(f"FAIL locks: {'; '.join(problems)}" if problems else
      f"PASS locks: kit {len(names['kit'])}, compositor {len(names['compositor'])}, system {len(names['system'])} crates; no path dependency shared; zbus and tokio not in kit's")
sys.exit(1 if problems else 0)
