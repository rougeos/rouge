#!/usr/bin/env python3
"""Boot-integrity tests for a sealed TEST image (spec 21 section 9.1).

Run as root on an x86_64 Linux host with KVM, QEMU, OVMF, swtpm, qemu-nbd,
fsverity and sbsigntool. Each test starts from a copy-on-write overlay of
one freshly installed disk, changes something on it offline, boots it, and
compares what happens with a pass criterion written before the test.

    os/tests/integrity.py --disk A.raw --keys KEYDIR --dump rootfs.dump.zst \
        --uki-cmdline FILE --tools TOOLS_DIR --out OUTDIR [--image-b OCI_DIR]
        [--only T1,T2] [--product-disk P.raw] [--product-nvidia-disk N.raw]

KEYDIR holds the throwaway test keys (os/tools/test-keys): their
certificates are enrolled in the firmware; a second, attacker key is made
here. Results go to OUTDIR/results.json and OUTDIR/results.md; each test's
serial console log to OUTDIR/serial-<id>.log.

The tests and what they share are in integrity_*.py beside this file, which keeps TESTS and main:
  integrity_lib.py: what integrity.py's tests share: the arguments, the
    results, record(), and the disk and machine helpers.
  integrity_boot.py: the start, the tamper tests, updates and the product
    images.
  integrity_sleep.py: sleep, and the rest of the group that bears its name.
  integrity_machine.py: the machine area and what is kept in it, and the
    ways a computer is left.
  integrity_network.py: the network.
  integrity_session.py: a person's session: graphics, the setup, two people,
    external disks.
  integrity_play.py: the play set and the sign-in screen.
  integrity_links.py: a web link from a sandboxed app.
  integrity_questions.py: the question at an app's first start.
  integrity_dev.py: the development door.
  integrity_memory.py: the memory guarantees, Node, fonts and the app
    repository.
  integrity_credentials.py: what reaches the product image from outside its
    signed UKI.
"""
import argparse
import functools
import os
import shutil
import sys
import tempfile
import time
import traceback

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tools"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import vmtest  # noqa: E402
from integrity_groups import GROUPS, NO_TEST_DISK, selected  # noqa: E402  (which CI job runs which test; also the run order)
import person_times  # noqa: E402
import integrity_lib  # noqa: E402
import integrity_boot  # noqa: E402
import integrity_sleep  # noqa: E402
import integrity_machine  # noqa: E402
import integrity_network  # noqa: E402
import integrity_session  # noqa: E402
import integrity_links  # noqa: E402
import integrity_play  # noqa: E402
import integrity_questions  # noqa: E402
import integrity_dev  # noqa: E402
import integrity_memory  # noqa: E402
import integrity_credentials  # noqa: E402
import integrity_dialogs  # noqa: E402
from integrity_lib import *  # noqa: E402,F401,F403
from integrity_boot import *  # noqa: E402,F401,F403
from integrity_sleep import *  # noqa: E402,F401,F403
from integrity_machine import *  # noqa: E402,F401,F403
from integrity_network import *  # noqa: E402,F401,F403
from integrity_session import *  # noqa: E402,F401,F403
from integrity_play import *  # noqa: E402,F401,F403
from integrity_questions import *  # noqa: E402,F401,F403
from integrity_dev import *  # noqa: E402,F401,F403
from integrity_memory import *  # noqa: E402,F401,F403
from integrity_credentials import *  # noqa: E402,F401,F403
from integrity_dialogs import *  # noqa: E402,F401,F403
from integrity_lib import _login_and_check  # noqa: E402

# The files that share() reaches.
MODULES = (
    integrity_lib, integrity_boot, integrity_sleep, integrity_machine, integrity_network,
    integrity_session, integrity_links, integrity_play, integrity_questions, integrity_dev, integrity_memory, integrity_credentials,
    integrity_dialogs)


def share(name, value):
    """Gives NAME this value here and in every file of the test that has it.
    The test is several files, each with its own names: a plain assignment in
    one is not seen in the others. What replaces one of them from outside
    (os/tools/mac-vm) does it with this."""
    for m in MODULES:
        if name in vars(m):
            setattr(m, name, value)
    globals()[name] = value


# A is the arguments' name in every file: one that means something else by it
# would lose its own (G46, 2026-12-29).
assert not [m.__name__ for m in MODULES if vars(m).get("A") is not None], "a file of the test has an A of its own"

TESTS = {"B0": t_baseline, "S1": t_startup, "P0": t_product, "PN": t_product_nvidia, "E1": t_transient, "T1": t1, "T2": t2, "T3": t3, "T4": t4,
         "T5": t5, "T6": t6, "T7": t7, "T8": t8, "T10": t10, "U1": t_update, "V1": t_verity_repro,
         "SL1": t_sleep_normal, "SL2": t_sleep_stuck, "SL3": t_sleep_hang_power_cut,
         "SR1": t_sleep_record,
         "G23": t_idle_sleep,
         "G25": t_own_language,
         "M1": t_memory, "MG1": t_memory_guard, "MG2": t_memory_question}
TESTS["G1"] = t_graphics  # graphics in the TEST image (task T069); records G1 and G2
TESTS["G3"] = t_session  # a signed-in user's graphical session (task T208, spec 34); records G3, G4 and G5
TESTS["G42"] = t_desktop_watch  # a desktop that hangs is ended by its unit's watch and starts again locked (task T2442)
TESTS["G44"] = t_sign_in_look  # the sign-in screen's look over its plain cover (task T2398)
TESTS["G45"] = t_two_desktops  # from one person's locked screen to the other's, with two real desktops (task T1940)
TESTS["G53"] = t_file_dialogs  # an app's Open and Save, answered by Files (task T2950)
TESTS["G50"] = t_screen_voice  # sound and voice at first setup and the sign-in screen, only while asked (task T2650)
TESTS["G6"] = t_session_anvil  # the TEST compositor in a user's session, by option (tasks T240, T301; spec 34)
TESTS["G29"] = t_external_disks  # external disks through the service rouge-disks (task T2034)
TESTS["G20"] = t_greeter  # the sign-in screen (task T1306)
TESTS["G26"] = t_setup  # the first start's setup (task T1757)
TESTS["G30"] = t_first_account  # the setup's own operation against the account service (task T1817)
TESTS["G52"] = t_setup_walk  # the setup program walked by the keyboard (task T2944)
TESTS["G27"] = t_two_people  # two people signed in at once (task T1980)
TESTS["G49"] = t_reauth  # a sandboxed app asks whether it is you (task T2530)
TESTS["G28"] = t_app_view  # what an app of one person can learn about another's programs (task T1983)
TESTS["G35"] = t_person_net  # the network of a person's apps and containers (task T2143)
TESTS["G41"] = t_home_devices  # what an app finds on the home network (task T2333)
TESTS["G33"] = t_start_places  # the places a sign-in starts things from (task T2150)
TESTS["G38"] = t_first_question  # the question at an app's first start, on the desktop (task T1733)
TESTS["G37"] = t_typing  # what the image holds of fcitx5, and Korean typed with it (task T2308)
TESTS["G43"] = t_system_menu  # the system menu, by the keys and by the pointer (task T2200)
TESTS["G40"] = t_translate_32  # the translator for 32-bit programs: off until its unit is started (task T2408)
TESTS["IW1"] = t_idle_wakes  # services that look for a missing folder every 4 s (task T2279)
TESTS["IW2"] = t_idle_wakes_person  # how often our services wake with a person signed in (task T2279)
TESTS["G7"] = t_play  # the play set and the painter in a session with ours (task T299); records G7, G8 (Files, T519), G9 (kit-system, T571) G10 (a sandboxed caller, T591), G11 (the picture helper, T675), G12 (what an app of the image starts, T657), G14 (the picture of the song that plays, T882) G21 (what the compositor offers, T611) G22 (our services' locks, T1692) G34 (the image's own apps, T515) and G46 (a web link from a sandboxed app, T2055)
TESTS["D1"] = t_dev  # the development door (task T216); records D1 and D2
TESTS["D3"] = t_no_tpm  # the dev image with no TPM: the machine ID and the waits (task T260)
TESTS["CK1"] = t_clock_stop  # the clock service does not hold a shutdown (task T1193)
TESTS["MS2"] = t_keeper_hook  # a hardware variant's keeper through the hook (task T260, stage 4)
TESTS["LV1"] = t_leave  # a restart while a person is signed in and working (task T878)
TESTS["LV2"] = t_leave_service  # the service rouge-leave, called by two people at one screen (task T878)
TESTS["LV3"] = t_ending  # the compositor's word before a sign-out, and at a restart (task T1223)
TESTS["MS3"] = t_keeper_dump  # a keeper that crashes leaves no core dump (task T362)
TESTS["MS1"] = t_machine_secret  # the machine area through machine-secret, its migration (task T260)
TESTS["U3"] = t_update_from_old  # an update from main's image keeps the area and an account (task T260)
TESTS["PC"] = t_product_credentials  # what reaches the product from outside its signed UKI (task T218); records PC, PA and PE
TESTS["PD"] = t_product_dev_door  # the product refuses it
TESTS["N1"] = t_node  # Node from source in the TEST image (task T231); records N1, AT1 (only a parent may attach to a running program), KR1 (the kernel's log and modules by a socket), KX1 (the running kernel stays) and DM1 (devices are held to their own memory)
TESTS["F1"] = t_fonts  # the image's font preferences and font caches (task T373)
TESTS["DL1"] = t_delivery  # an app of ours on the shared framework, from a signed repository (task T245); records DL1 to DL5
TESTS["DL6"] = t_web_delivery  # the web engine as an extension of its own (task T1662); records DL6, DL7 and DL8
TESTS["BT1"] = t_bluetooth  # paired Bluetooth devices are kept (task T896); records BT1, BT2 and BT3
TESTS["BT4"] = t_bluetooth_sound  # what a person's programs may ask of BlueZ (task T2246)
TESTS["BS5"] = t_bluetooth_questions  # which pairing questions the virtual controllers ask (task T2252)
TESTS["BS1"] = t_bluetooth_service  # the service rouge-bluetooth (task T2252); records BS1 to BS4 and BS6 to BS13
TESTS["CA1"] = t_computer  # the computer's language, keyboard, time zone and name (task T863); records CA1 to CA4
TESTS["NW1"] = t_network  # the network (task T897): the cable, Wi-Fi over a restart, and no machine area; records NW1, NW2 and NW3
TESTS["S2"] = t_esp_check  # a check of the ESP that hangs, fails or finds it dirty (task T308); records S2, S3 and S4
TESTS["BH1"] = t_battery_history  # UPower's history is kept in the machine area (task T1537)
TESTS["NW0"] = t_network_answers  # what is said when a network cannot be joined (task T898)
TESTS["NW4"] = t_network_service  # the service rouge-network (task T898): its file, the ends of a join, who may call, passwords; records NW4 to NW7
TESTS["NW19"] = t_network_online  # whether a network wants a sign-in page (task T751); records NW19 to NW23, NW25
TESTS["NW8"] = t_network_life  # the same through restarts, and with special names; records NW8 and NW9
TESTS["NW24"] = t_network_helper  # the Wi-Fi helper under its own user (task T2201), through restarts, the switch and a sleep
TESTS["NW26"] = t_network_rules  # whose the saved networks and the switch are, and the address a network sees (task T2344)
TESTS["NW10"] = t_network_quiet  # the same when nobody looks, without the machine area, and under a flood; records NW10, NW13, NW14 and NW16
TESTS["NW18"] = t_network_setup  # a network saved by the setup of a new computer, before there is an account
TESTS["NC1"] = t_cable  # a cable under systemd-networkd, which the image does not start yet (task T2345); records NC1, NC5 to NC10
TESTS["NC2"] = t_cable_slow  # the same with a switch and an address server that are slow
TESTS["NC4"] = t_cable_odd  # the same with odd and damaged answers, and networkd killed under load; records NC4, NC10b and NC11
TESTS["NC12"] = t_cable_away  # the service's half on a cable whose router is away for 3 minutes, beside a second computer
for _t in ("C1A", "C1B", "C1C", "C1D"):  # five each of the 20 late ports of C1, by name only (task T2345)
    TESTS[_t] = functools.partial(t_cable_late, _t)
TESTS["TT1"] = t_tpm_tries  # a power cut is not a failed try on the TPM (task T1548)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--disk", help="the sealed TEST image installed; needed by every test but P0 and PN")
    ap.add_argument("--product-disk")
    ap.add_argument("--product-nvidia-disk", dest="product_nvidia_disk", help="rouge-nvidia, sealed with the product's keys (D142)")
    ap.add_argument("--product-nvidia-absent", dest="product_nvidia_absent", help="why there is no rouge-nvidia to test (recorded as PN)")
    ap.add_argument("--keys", required=True)
    ap.add_argument("--product-keys", dest="product_keys", help="the product image's own keys (D107); default: --keys")
    ap.add_argument("--dump")
    ap.add_argument("--uki-cmdline")
    ap.add_argument("--tools", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--image-b-disk", dest="image_b_disk")
    ap.add_argument("--app-repo-disk", dest="app_repo_disk", help="the disk with delivery/repo.bst's repository (DL1)")
    ap.add_argument("--stock-platform", dest="stock_platform", action="store_true",
                    help="DL1 to DL5 on the stock Freedesktop Platform from Flathub, a download (not for CI)")
    ap.add_argument("--old-disk", dest="old_disk", help="the TEST image of the newest green base run on main (U3)")
    ap.add_argument("--kernel", default="fdsdk")
    ap.add_argument("--cold-file", default="/usr/bin/dmidecode")
    ap.add_argument("--only")
    share("A", ap.parse_args())
    person_times.install(vmtest)
    vmtest.VM.login = _login_and_check
    order = selected(A.only)
    if any(t not in NO_TEST_DISK for t in order) and not (A.disk and A.dump and A.uki_cmdline):
        ap.error("--disk, --dump and --uki-cmdline are needed by every test but " + ", ".join(sorted(NO_TEST_DISK)))
    A.image_b = bool(A.image_b_disk)
    os.makedirs(A.out, exist_ok=True)
    A.work = tempfile.mkdtemp(prefix="rouge-it-work-", dir="/var/tmp")
    person_times.disk(A.work)
    A.enrolled_vars = vmtest.enrolled_vars(A.keys, os.path.join(A.work, "vars-enrolled.fd"))
    sh("modprobe", "nbd", "max_part=8")
    for t in order:
        t0 = time.time()
        share("CURRENT", t)
        try:
            TESTS[t]()
        except vmtest.NotRead as e:
            record(t, f"{t} (not read)", "-", "inconclusive", str(e))
        except Exception:
            record(t, f"{t} (harness error)", "-", "error", traceback.format_exc())
        found = [(b, c) for b, c in CYCLES.items() if c[0] == t and c[2]]
        if found:
            record(f"{t}-OC", f"An ordering cycle at a start in {t}",
                   "No start has an ordering cycle in its journal (systemd drops a job to break one)", False,
                   "\n".join(f"boot {b} ({c[1]}):\n{c[2]}" for b, c in found))
        TIMES.append({"test": t, "seconds": round(time.time() - t0), "results": sum(r["test"] == t for r in RESULTS)})
        write_results()
        print(f"-- {t} took {time.time() - t0:.0f} s", flush=True)
    shutil.rmtree(A.work, ignore_errors=True)
    # The waits of this job's machines, judged (T1136): one result per job.
    share("CURRENT", "PT")
    job = next((g for g, ts in GROUPS.items() if set(order) <= set(ts)), "all")
    record(f"PT-{job}", f"No start, sign-in, sign-out, restart or shut-down was slow or hung in job {job}",
           person_times.CRITERION, *person_times.report(A.out))
    write_results()
    # A tamper test passes when the system refuses to run; that means
    # nothing if the untouched disk does not run either.
    base = [r for r in RESULTS if r["id"] == "B0"]
    if base and base[0]["result"] != "pass":
        for r in RESULTS:
            if r["id"].startswith("T") and r["result"] == "pass":
                r["result"] = "inconclusive"
                r["evidence"] = "B0 (the untouched disk) did not pass, so a refusal proves nothing.\n" + r["evidence"]
        write_results()
    # Anything but pass or recorded fails the job: a run whose boots all
    # panicked must not come out green (integrity run 48912769216).
    bad = [r for r in RESULTS if r["result"] not in ("pass", "recorded")]
    print(f"{len(RESULTS)} results, {len(bad)} failed, errored or inconclusive")
    if bad:
        sys.exit(1)


if __name__ == "__main__":
    enabled_here() if sys.argv[1:] == ["enabled"] else main()
