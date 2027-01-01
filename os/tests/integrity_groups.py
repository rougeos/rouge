#!/usr/bin/env python3
"""Which integrity test runs in which CI job, and the merge of their results.

integrity.yml runs the tests of os/tests/integrity.py as parallel jobs, one
per group below, then one verdict job. Every test in integrity.TESTS must be
in exactly one group: a test in no group would never run, so `plan` refuses
it (and integrity.py runs the groups' tests, in this order, when run alone).
Adding a test is one line in GROUPS, with its note above it (and in NEEDS if it needs a disk that
not every job makes; in NO_TEST_DISK if it does not need the TEST disk).

    integrity_groups.py plan [--only T1,T2] [--half all|test|product]
        Print the job matrix (JSON) for the tests asked for (by default all but
        those of BY_NAME).
    integrity_groups.py merge --out DIR [--only T1,T2] [--half ...] GROUPDIR...
        Merge the groups' results into DIR/results.json and DIR/results.md;
        exit non-zero if a test asked for was run by no group or by two, or
        if any result is not pass or recorded.

A base run calls integrity.yml twice (task T320): the groups that boot only
the TEST image (half "test") as soon as the TEST image exists, and the
groups that also need a product image (half "product": a test of theirs
NEEDS product or nvidia) once the job that composes the product images has
ended. --half keeps the groups of one half; the default, all, keeps every
group (a run by hand). The once-per-run checks go to one group of the whole
selection, so to one half only.

A group's job spends 5 to 8 minutes preparing the runner, sealing and
installing, and more where it seals more than one image. Keep a job under
about 15 minutes, preparation included: split a group that grows past it
(T1491).
"""
import argparse
import json
import os
import sys

# Run order within a group matters: B0 records the baseline that E1 and T10
# compare with, so B0 comes first in its group, before them.
GROUPS = {
    # One test a line, its note above it, so that two branches that each add a
    # test touch no line in common (task T1389).
    #
    # Seconds of tests and whole job in base run 50204125586 (task T084),
    # before SL1 and SL2 moved from tamper-2 to boot to even the jobs out.
    # 342 s of tests and 274 s; it also needs the image B disk.
    "boot": [
        # The untouched disk: the baseline.
        "B0",
        # Start-up: nothing waits for the network and only our units are enabled;
        # the timings are recorded.
        "S1",
        # State kept or lost across a reboot (spec 21's T9).
        "E1",
        # A tamper test, numbered as in spec 21 section 9.1.
        "T10",
        # Update and factory reset; also records U2.
        "U1",
        # The places a sign-in starts things from, against the list (T2150): one
        # start and one account.
        "G33",
        # What the image holds of fcitx5, and Korean typed with it in the
        # desktop's limits (T2308): one start and one account.
        "G37",
    ],
    # Split from boot (T1491): 393 s of tests in base run 51564142537.
    "sleep": [
        # A sleep cycle.
        "SL1",
        # A sleep that gets stuck.
        "SL2",
        # The ESP's check hung, failed, and the ESP dirty after a reset (T308);
        # records S2, S3 and S4: three starts and a reset, 114 s in run 50810699013.
        "S2",
        # The computer's own language, keyboard, time zone and name, over a
        # restart and through power cuts (T863); records CA1 to CA4: six
        # starts, 130 s in run 51371718409, before CA4. Here and not in boot, which took
        # 12.2 minutes against this group's 10.5 in run 51909624100.
        "CA1",
        # Idle sleep's system half (D166, D430): one start, about four and a half minutes,
        # three and a half of them waiting.
        "G23",
        # The translator for 32-bit programs, off, on and off again (T2408):
        # one start, under a minute of test.
        "G40",
    ],
    # An update from main's image, and the machine area's migration (T260).
    "update": [
        # An update from main's image keeps the machine area and an account:
        # a job of its own, as it seals two images more and installs main's
        # (T1491: 94 s of tests after 11 to 17 minutes of preparation).
        "U3",
    ],
    "machine": [
        # The machine area through machine-secret, and its migration.
        "MS1",
        # A variant's keeper through the hook.
        "MS2",
        # A keeper that crashes leaves no core dump (T362): one boot, a crash
        # with and without machine-secret.
        "MS3",
        # BT1 to BT3 (T896): a Bluetooth device stays paired over a restart, one
        # that was only near is not remembered, and Bluetooth works without the
        # machine area. Three starts, 81 s in run 51381556377.
        "BT1",
        # BT4 (T2246): a person's session and BlueZ: one start, with a
        # session, 84 s in run 52201283471.
        "BT4",
        # BS5 (T2252): the questions of a pairing between two virtual controllers:
        # one start, ten pairings.
        "BS5",
        # BS1 to BS4, BS6 to BS13 (T2252): the service rouge-bluetooth.
        "BS1",
        # NW1 to NW3 (T897): a cable works by itself from the first start, a Wi-Fi
        # network joined once is joined again after a restart with nobody signed
        # in, and the cable works without the machine area. Three starts, 75 s in
        # run 51490033752.
        "NW1",
        # UPower's battery history over a restart, and with no machine area
        # (T1537): three starts.
        "BH1",
        # A restart while a person is signed in closes their folder in time
        # (T878): two starts, 54 s in run 51476908076.
        "LV1",
        # The clock service stops at once though its lookup gets no answer
        # (T1193): one boot.
        "CK1",
        # The compositor's word before a sign-out, and at a restart (T1223):
        # two starts.
        "LV3",
    ],
    # The product images only, no TEST disk; 157 s, job 793 s (before PD).
    "product": [
        # The product image; also records P1, P2 and P3 (its own start, and
        # one more for P2: about half a minute).
        "P0",
        # The image rouge-nvidia.
        "PN",
        # The product image refuses the development door.
        "PD",
    ],
    # 989 s of tests, job 1310 s.
    "tamper-1": [
        # Tamper tests of spec 21 section 9.1.
        "T1",
        "T4",
        "T2",
        "T8",
        # The fs-verity reproduction.
        "V1",
        # The record of each sleep, and the wake list (D166): three starts.
        # Here and not in sleep, which took 11.5 minutes without it (run
        # 51753638440) against this group's 9.4, to keep both under 15.
        "SR1",
        # The service rouge-leave, called by two people at one screen (T878):
        # two starts, 165 s in run 51485400818. Here and not beside LV1 in
        # machine: 14.8 minutes in run 51909624100 against this group's 11.4.
        "LV2",
    ],
    # 762 s; this job also checks that sealing is deterministic.
    "tamper-2": [
        # Tamper tests of spec 21 section 9.1.
        "T3",
        "T7",
        "T5",
        "T6",
        # A sleep that hangs, and a power cut.
        "SL3",
        # A power cut does not count as a failed try on the TPM (T1548): four
        # starts and three cuts, 67 s in run 51780172959. Here and not in
        # machine, which took 16.2 minutes with it.
        "TT1",
        # A person's own language and keyboard in their session (T1776): one
        # start. Here and not in graphics, which took 15.0 minutes against
        # this group's 12.2 in run 52011029286.
        "G25",
    ],
    "graphics": [
        # Anvil and the test clients on a virtual screen; records G1 and G2.
        "G1",
        # A signed-in user's session with ours (spec 34); records G3, G4, G5, G24, G31 and G39.
        # And G32: what the portal's front end set for an app's connection stands
        # (T2057), beside G24's sound servers; about 5 s.
        # And G36: only the desktop reaches an app's menu (T2367).
        # And G39: the microphone and the person's answers (T2299); about two minutes.
        # And G47: the screen reader's voice (T2423); under a minute.
        # And G48: the reader speaking through it (T2423); about a minute.
        "G3",
        # Anvil in a user's session, by option.
        "G6",
    ],
    # Split from graphics (T1491): 470 s of tests in base run 51564142537.
    "play": [
        # The play set and the painter in a session with ours (T299). The same
        # machine records, after G7: Files (G8, T519), kit-system (G9, T571),
        # a sandboxed app's launch to Files (G10, T591), the picture helper
        # (G11, T675), what an app of the image starts (G12, T657), who may set
        # the keyboard's light (G13, T896), the picture of the song that plays
        # (G14, T882), the power modes (G15, T899), that only the system
        # changes the networks (G16, T897), rouge-power (G17, T601), a
        # sandboxed app that keeps the screen on (G18, T1119), and what our
        # compositor offers and keeps there (G19, T426), and what it offers against the list in the
        # repository (G21, T611), and our services' locks against their unit files (G22, T1692); the image's own apps and their names (G34, T515, T2851);
        # a web link from a sandboxed app (G46, T2055).
        "G7",
        # The sign-in screen and its helper (T1306): two boots.
        "G20",
    ],
    # A new computer into its setup, over a power cut, to the sign-in screen
    # (T1757): three starts, a job of its own (T1491).
    "setup": [
        "G26",
        # The same with the setup's own operation in the stand-in's place, and
        # the account service killed under it (T1817): four starts.
        "G30",
        # Apps' setup program walked by the keyboard, with no network and with a cable
        # (T2944): two computers, each started twice; not yet timed.
        "G52",
        # The sign-in screen's look over its plain cover, and that all works without
        # the program that draws it (T2398): one start, three sign-ins.
        "G44",
        # Sound and voice at first setup and the sign-in screen, only while asked
        # (T2650): one start, two screens and a sign-in.
        "G50",
    ],
    # External disks, plugged in and pulled out (T2034): a trial, one boot.
    "disks": [
        "G29",
    ],
    "people": [
        # Two people signed in at once (T1980): one boot.
        "G27",
        # A sandboxed app asks whether it is you, with a stand-in for the desktop (T2530): one boot.
        "G49",
        # What wakes a computer that does nothing (T2279): one boot, about 70 s of it waiting.
        "IW1",
        # How often our services wake with a person signed in (T2279): one boot, about 3 minutes, waiting.
        "IW2",
        # What an app of one of them can learn about the other's programs (T1983): one boot.
        "G28",
        # The network of a person's apps and containers (T2143): one boot.
        "G35",
        # What an app finds on the home network (T2333): one boot.
        "G41",
        # A desktop that hangs is ended by its unit's watch and starts again, locked
        # (T2442): one start, about three minutes, most of them waiting for the watch.
        # Here and not in graphics, which took 14.1 minutes against this group's 9.2 in
        # run 52310576446.
        "G42",
        # The system menu by the keys and by the pointer, and Restart in it (T2200): two starts.
        "G43",
    ],
    # The question that an app's first start waits for (T1733): two starts and
    # three sessions.
    "questions": [
        "G38",
        # From one person's locked screen to the other's, with two real desktops
        # (T1940): one start. Here and not in people, which G42 has made long.
        "G45",
        # An app's Open and Save, answered by Files (T2950): one start, a session and
        # about twenty dialogs.
        "G53",
    ],
    "memory": [
        # The memory guarantees: one boot of a 4 GiB machine, a few minutes.
        "M1",
        # The memory guard only watching and pausing (T1308): one boot of
        # a 4 GiB machine.
        "MG1",
        # Memory runs out under the desktop (T1622): one boot of a 4 GiB
        # machine; not yet timed.
        "MG2",
        # The development door (also records D2): two starts of the dev image.
        "D1",
        # The dev image with no TPM (T260): four starts.
        "D3",
        # Node (T231): one boot.
        "N1",
        # The font preferences and caches (T373).
        "F1",
        # An app of ours from a signed repository (T245): one boot; records DL1
        # to DL5.
        "DL1",
    ],
    # The web engine's extension (T1662): one boot. Needs the repository of
    # web-engine.yml, whose job alone runs this group (half web).
    "webengine": [
        "DL6",
    ],
    # The computer's networks over virtual radios (T898). Most of their time is
    # waiting, so each is a group of its own.
    "network": [
        # What is said when a network is joined, left, or cannot be joined: one
        # start, 871 s in run 52056953676. A measurement: see BY_NAME.
        "NW0",
    ],
    "network-calls": [
        # The network service: its file, each end of a join, who may call, and
        # passwords (records NW4 to NW7): one start.
        "NW4",
        # A network saved by the setup of a new computer, before there is an
        # account: two starts, 97 s in run 52134773152.
        "NW18",
    ],
    "network-cable": [
        # A cable under systemd-networkd, which the image does not start yet
        # (T2345): one start.
        "NC1",
    ],
    "network-cable-slow": [
        # The same with a switch and a server that are slow: mostly waiting,
        # one start.
        "NC2",
    ],
    "network-cable-odd": [
        # The same with odd and damaged answers, and with networkd killed under
        # load (records NC4, NC10b and NC11): one start.
        "NC4",
    ],
    "network-cable-away": [
        # A router away for 3 minutes, with the service's own units: one start.
        "NC12",
    ],
    # C1 asks for 20 late ports before the cable is the default: four starts of
    # five, side by side (T2345). By name only, as [integrity:C1A,C1B,C1C,C1D].
    "network-cable-late-a": [
        "C1A",
    ],
    "network-cable-late-b": [
        "C1B",
    ],
    "network-cable-late-c": [
        "C1C",
    ],
    "network-cable-late-d": [
        "C1D",
    ],
    "network-online": [
        # Whether a network wants a sign-in page (T751), against a network of
        # the test's own (records NW19 to NW23, NW25): one start.
        "NW19",
    ],
    "network-rules": [
        # Whose the saved networks and the switch are, over a restart (T2344):
        # two starts, 208 s in run 52288867122.
        "NW26",
    ],
    "network-life": [
        # The same through restarts, a sleep and a sign-out, and with special
        # names (records NW8 and NW9): one start.
        "NW8",
        # The Wi-Fi helper under its own user, through restarts, the switch and a
        # sleep (T2201): one start, 136 s in run 52182905194.
        "NW24",
    ],
    "network-quiet": [
        # The same when nobody looks, under a flood, for the apps' service, and
        # without the machine area, and with 300 networks (records NW10, NW13,
        # NW14, NW16 and NW17): three starts.
        "NW10",
    ],
    # PC (records PC, PA, PE): five starts of TEST, eight of the product, 295 s
    # in base run 50915238670. A group of its own since T320: it needs the
    # product image, which comes later than the TEST image, and in memory it
    # held that whole group back.
    "credentials": [
        # What reaches the product image from outside its signed UKI (T218).
        "PC",
    ],
}

# What a test needs beyond the sealed, installed TEST disk; the job makes it
# only when a test of its group needs it.
NEEDS = {"P0": "product", "PN": "nvidia", "PD": "product", "PC": "product", "U1": "imageb", "U3": "imageb imageold", "DL1": "apprepo", "DL6": "apprepo webrepo"}

# Tests that run only when they are asked for by their name or their group's:
# NW0 measures and judges nothing, and C1A to C1D are made once, not at every
# build.
BY_NAME = {"NW0", "C1A", "C1B", "C1C", "C1D"}

# The results a test must give, where one that is missing would otherwise go
# unseen: the verdict fails without it (T1308).
RECORDS = {"MG1": ("MG1",), "MG2": ("MG2",), "DL1": ("DL1", "DL2", "DL3", "DL4", "DL5"), "DL6": ("DL6", "DL7", "DL8", "DL10")}

# Tests that boot no installed TEST disk of this run: those of the product
# images (with P0, P1 and P2; task T084), and U3, which boots main's image and
# seals this run's only as image B (T1491). A group made only of these does
# not seal or install the TEST image.
NO_TEST_DISK = {"P0", "PN", "PD", "U3"}

# The group whose job also does the once-per-run checks (sealing twice for
# determinism, lint of the sealed image, the disk layout); if it is not asked
# for, the first group asked for that has a TEST disk.
ONCE = "tamper-2"

HALVES = ("all", "test", "product", "web")


def half_of(group):
    """The half of a base run whose integrity call runs this group: product
    when a test of it needs a product image; web when one needs the web
    engine's repository (web-engine.yml); else test."""
    needs = {n for t in GROUPS[group] for n in NEEDS.get(t, "").split()}
    if "webrepo" in needs:
        return "web"
    return "product" if needs & {"product", "nvidia"} else "test"


def order():
    return [t for ts in GROUPS.values() for t in ts]


def check(tests):
    """Every test in exactly one group, and no group names an unknown test."""
    seen = order()
    errors = [f"{t} is in {seen.count(t)} groups" for t in sorted(set(seen)) if seen.count(t) > 1]
    errors += [f"{t} is in TESTS but in no group, so it would never run" for t in tests if t not in seen]
    errors += [f"{t} is in a group but not in TESTS" for t in seen if t not in tests]
    return errors


def selected(only):
    if not only:
        return [t for t in order() if t not in BY_NAME]
    asked = [t.strip() for t in only.split(",") if t.strip()]
    unknown = [t for t in asked if t not in order()]
    if unknown:
        sys.exit(f"unknown test IDs: {', '.join(unknown)}")
    return [t for t in order() if t in asked]


def plan(only, half="all"):
    from integrity import TESTS
    errors = check(list(TESTS))
    if errors:
        sys.exit("integrity groups: " + "; ".join(errors))
    want = selected(only)
    if not want:
        sys.exit("no test selected")
    include = []
    for g, ts in GROUPS.items():
        ts = [t for t in ts if t in want]
        if ts:
            include.append({"group": g, "tests": ",".join(ts),
                            "needs": " ".join(sorted({NEEDS[t] for t in ts if t in NEEDS})), "once": False,
                            "testdisk": any(t not in NO_TEST_DISK for t in ts)})
    # The once-per-run checks seal and install the TEST image.
    once = next((i for i in include if i["group"] == ONCE),
                next((i for i in include if i["testdisk"]), include[0]))
    once["once"] = True
    once["testdisk"] = True
    if half != "all":
        include = [i for i in include if half_of(i["group"]) == half]
        if not include:
            sys.exit(f"no test of the {half} half selected")
    return {"include": include}


def tests_of(only, half="all"):
    """The tests asked for that the groups of this half run."""
    return [t for t in selected(only) if half == "all" or half_of(group_of(t)) == half]


def group_of(test):
    return next(g for g, ts in GROUPS.items() if test in ts)


def merge(out, only, dirs, half="all"):
    want = tests_of(only, half)
    runs = {}      # test -> [(group dir, seconds, number of results)]
    results = []
    for d in dirs:
        rdir = os.path.join(d, "results")
        tf = os.path.join(rdir, "tests.json")
        if os.path.exists(tf):
            for t in json.load(open(tf)):
                runs.setdefault(t["test"], []).append((os.path.basename(d), t["seconds"], t["results"]))
        rf = os.path.join(rdir, "results.json")
        if os.path.exists(rf):
            results += json.load(open(rf))
    problems = []
    for t in want:
        n = len(runs.get(t, []))
        if n != 1:
            problems.append(f"{t} was run by {n} jobs (must be exactly one)")
    got = {r["id"] for r in results}
    problems += [f"{i} gave no result" for t in want for i in RECORDS.get(t, ()) if i not in got]
    for t in runs:
        if t not in want:
            problems.append(f"{t} was run but not asked for")
    rank = {t: i for i, t in enumerate(order())}
    results.sort(key=lambda r: rank.get(r.get("test"), len(rank)))  # stable: keeps each test's own order
    # As integrity.py does within one job: a tamper test passes when the
    # system refuses to run, which means nothing if the untouched disk (B0)
    # does not run either. B0 may be in another job than the tamper tests.
    base = [r for r in results if r["id"] == "B0"]
    if base and base[0]["result"] != "pass":
        for r in results:
            if r["id"].startswith("T") and r["result"] == "pass":
                r["result"] = "inconclusive"
                r["evidence"] = "B0 (the untouched disk) did not pass, so a refusal proves nothing.\n" + r["evidence"]
    os.makedirs(out, exist_ok=True)
    with open(os.path.join(out, "results.json"), "w") as f:
        json.dump(results, f, indent=2)
    with open(os.path.join(out, "results.md"), "w") as f:
        f.write("| Test | Result | What | Pass criterion |\n| --- | --- | --- | --- |\n")
        for r in results:
            f.write(f"| {r['id']} | **{r['result']}** | {r['title']} | {r['criterion']} |\n")
        f.write("\n### Time per test\n\n| Test | Job | Seconds | Results |\n| --- | --- | --- | --- |\n")
        for t in want:
            for g, s, n in runs.get(t, []) or [("none", "-", "-")]:
                f.write(f"| {t} | {g} | {s} | {n} |\n")
        if problems:
            f.write("\n### Problems\n\n" + "".join(f"- {p}\n" for p in problems))
        for r in results:
            f.write(f"\n### {r['id']}: {r['title']} ({r['result']})\n\n```\n{r['evidence']}\n```\n")
    bad = [r for r in results if r["result"] not in ("pass", "recorded")]
    for p in problems:
        print(p)
    print(f"{len(results)} results from {len(dirs)} jobs, {len(bad)} failed, errored or inconclusive, {len(problems)} problems")
    return 1 if bad or problems else 0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("command", choices=["plan", "merge"])
    ap.add_argument("--only", default="")
    ap.add_argument("--half", default="all", choices=HALVES)
    ap.add_argument("--out")
    ap.add_argument("dirs", nargs="*")
    a = ap.parse_intermixed_args()
    if a.command == "plan":
        print(json.dumps(plan(a.only, a.half)))
        return 0
    if not a.out:
        sys.exit("merge needs --out")
    return merge(a.out, a.only, a.dirs, a.half)


if __name__ == "__main__":
    sys.exit(main())
