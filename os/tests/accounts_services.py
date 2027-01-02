"""accounts_services.py: the parts of the accounts test for services: SV, AN, RP, AD, DT and SP. Part of
accounts.py, which lists its files."""
import os
import time
import traceback

from accounts_lib import *  # noqa: E402,F401,F403


# --- Flatpak (spec 03 sections 4 and 9, spec 04 section 9.3) ---------------------

SG = os.path.join(HERE, "service-guest.py")


SV_BEFORE = ["SV1", "SV2", "SV3", "SV4", "SV5", "SV6", "SV7", "SV9", "SV10", "SV12", "SV16", "SV17", "SV18"]
SV_AFTER = ["SV8", "SV15", "SV13", "SV14", "SV11"]
SV_TITLES = {
    "SV1": ("Starts hardened", "runs as its fixed user 850 (all four IDs) with no capability, no new privileges and a "
            "syscall filter; systemd-analyze security at most 1.0; its state folder in the machine area, 0700, its user's"),
    "SV2": ("Answers the callers it should", "each reply whole and exact: a user's process counts 'user' n then n+1, a "
            "second user counts 1 apart, root counts, Reset empties every counter (the user and the second user at 1 "
            "again)"),
    "SV3": ("Refuses the callers it should", "a system unit with an account of its own and one as nobody, the user asking for root's call, and a caller with one "
            "sign of an app and not the other (in a Flatpak-named scope but in no sandbox; in a sandbox but in no scope) get "
            "NotAllowed, each with the service's own log line saying why; fails if SV2, the control, failed"),
    "SV4": ("A forged control group gains nothing", "a user's process that moved itself into session.slice and into a scope "
            "named after a system app (the move seen to succeed) is still 'user' and still refused root's call (logged "
            "twice); fails if SV2 failed"),
    "SV5": ("The per-user half keeps its state and secret in the user's folder", "rouge-example-user succeeds; "
            "~/config/xdg/state/rouge-example and its secret and reply, 0700 and 0600, the user's; the reply whole, both "
            "MACs recomputed and equal; the folder's root unchanged; the unit has LimitCORE=0, no privileged or resource "
            "call allowed, no After= on the system socket"),
    "SV6": ("A restart and six kills in a row keep the state and the secret", "each command succeeds, the main PID is a new one after the restart and after the kills, the "
            "count goes on by one each time, the secret's SHA-256 is the same"),
    "SV7": ("Stopped, it leaves nothing", "stop succeeds; inactive; no control group, no credentials folder, no process of "
            "user 850; the socket's folder holds exactly the socket, which stays active and starts it again"),
    "SV8": ("The state survives a start of the machine", "the count goes on after a reboot; the secret's SHA-256, carried "
            "by the host across the reboot, is the same; owner and modes kept; the socket active"),
    "SV13": ("The machine area's folders have their limits", "shared/ 4 MiB, crash/ 6 MiB, services/ 6 MiB, "
             "shared/bluetooth/ 2 MiB, shared/networkmanager/ 1 MiB, shared/networkmanager-state/ 256 KiB and the skeleton's folder 1 MiB, each filled until "
             "a write fails with 'Disk quota exceeded'; with all of them full an account is made, renamed and given a "
             "new password; a folder with room again is written and the service answers"),
    "SV14": ("An earlier image's area gets the limits with nothing lost", "the folders made plain and the quotas off, "
             "as before T916; a start killed with a copy made and one killed just after an exchange each leave every "
             "entry as it was; the next start gives every folder its limit, with owners, modes, times and contents the "
             "same"),
    "SV9": ("A real Flatpak sandbox", "an app whose id holds a '-' (its scope's name has \\x2d): by default it sees no "
            "socket; given the socket's folder (the flag on the command line and, since the Flatpak ceiling of T277, "
            "a grant file of that app's that allows it: a flag alone no longer widens a sandbox), it makes a real "
            "Count() call with the service's own client and is refused as a sandbox of that app (the reply and the "
            "service's log line); given the whole host (flag and grant), it reaches the socket and the service logs "
            "it as a sandbox of that app; the app and its remote removed after"),
    "SV10": ("A person whose folder is not mounted gets nothing written", "signed out (the mount point root's, 0700, empty) "
             "and never signed in (no folder): their manager, started by root, runs the per-user half, which fails "
             "with 238 (STATE_DIRECTORY), and the folder is as it was, hidden names included (absent stays absent); a "
             "person's manager gets XDG_STATE_HOME and XDG_CACHE_HOME and none of the session's other variables; "
             "root's, 999's and 60001's none, 60000's the two; the manager reads no unit from the folder: no "
             "XDG_CONFIG_HOME or XDG_DATA_HOME, its unit path there only places that cannot exist, a drop-in planted in "
             "~/config/xdg/config/systemd/user has no effect after a restart of the manager while the same in "
             "/run/user/UID/systemd/user does (the control); fails if SV5 failed"),
    "SV11": ("No machine area, no service", "the area proven mounted, then unmounted (each umount's status checked); "
             "with the area's service active but nothing mounted, failing, and masked: each time the socket is started "
             "and listening, a call is made, the service's start job is seen to fail in its journal (its assertion; "
             "its dependency), the service has no process and was not restarted, and /var/lib/rouge/area (in "
             "memory) is as it was; SV8 is the control"),
    "SV12": ("One user's connections cannot lock root out", "one user opens and closes connections from four processes "
             "for 20 s (at least 2000); root calls Count() every 50 ms meanwhile and is served every time; the service "
             "never has more tasks than its fixed number of threads (37) and never meets TasksMax= (pids.events); "
             "fails if SV2 failed"),
    "SV15": ("The partition's metadata has its room, and keeps it", "after the restart: the test disk was "
             "made with it, so at the first start rouge-metadata-room.service ran, before the account service started, "
             "and found nothing to do, as at this start; the metadata's total on the test disk is what the rule says for its size, no "
             "filler is left, and btrfs's own taking back of metadata chunks is off (spec 26 section 10)"),
    "SV16": ("No lock of the system's that a person can hold", "every file under /run that a signed-in user can open and "
             "does not own, when its name says lock or a lock is held on it: none; of three made for the test, the two "
             "that can be opened are seen"),
    "SV17": ("A service that cannot start costs little and comes back", "its start made to fail by a drop-in and the "
             "socket called without pause for a minute: no call is answered, at most 30 starts and 10 s of processor "
             "time over the idle machine's; the reason taken away, one call is answered, the socket never stopped"),
    "SV18": ("A start stopped before the program costs little", "by an assert, then by a required unit that fails, the "
             "socket called without pause for 20 s: at most 40 tries and 5 s of processor time over the idle machine's; "
             "the reason taken away, a call is answered; the machine area's unit is paced the same way"),
}


def part_sv():
    """SV1 to SV18: the skeleton of a service (os/docs/service.md, task
    T213), as a service of another team's must be tested. Four people: two
    signed in with their service managers running, one signed in once and
    out again, one never; os/tests/service-guest.py does the checks (each
    result passes only when all its checks ran and held, and with its
    control), then the machine starts again and the state is checked once
    more, and last the machine area is taken away. Every setup step's
    status is checked; a harness error is recorded against its phase."""
    t0 = time.time()
    b = Box("SV")
    phase = "SV-setup"
    try:
        b.boot()
        b.run("mkdir -p /run/sv && chmod 755 /run/sv", check=True)
        b.push(SG, "/run/sv/sg.py")
        b.push(FG_REPO, "/run/sv/flatpak-repo.sh")
        b.run("chmod 644 /run/sv/sg.py /run/sv/flatpak-repo.sh", check=True)
        made = b.ag("setup", "u1", "u2", "u3", "u4").get("result", {})
        if not all(isinstance(made.get(u), dict) and made[u].get("uid") for u in ("u1", "u2", "u3", "u4")):
            raise RuntimeError(f"setup: {made}")
        for u, how in (("u1", "in"), ("u2", "in"), ("u3", "in"), ("u3", "out")):
            r = b.ag("prep", u, how).get("result", {})
            if r.get("ok") is not True:
                raise RuntimeError(f"prep {u} {how}: {r}")
        b.run("for u in u1 u2; do loginctl enable-linger $u; done; "
              "for u in u1 u2; do timeout 60 systemctl -M $u@ --user is-system-running --wait; done", timeout=150, check=True)
        phase = "SV-before"
        rc, out = b.run("python3 -I /run/sv/sg.py before u1 u2 u3 u4 2>/run/sv/sg.err", timeout=900)
        if rc != 0:
            raise RuntimeError(f"{phase}: the guest script ended with {rc}")
        res, carry = sv_take(out, SV_BEFORE, phase)
        for tid, passed, evidence in res:
            record(tid, *SV_TITLES[tid], passed, evidence)
        if not (isinstance(carry.get("secret"), str) and len(carry["secret"]) == 64 and isinstance(carry.get("next"), int)):
            raise ValueError(f"{phase}: nothing to carry across the reboot: {carry}")
        phase = "SV-after"
        b.poweroff()
        b.boot()
        b.run("mkdir -p /run/sv && chmod 755 /run/sv", check=True)
        b.push(SG, "/run/sv/sg.py")
        b.run("chmod 644 /run/sv/sg.py", check=True)
        rc, out = b.run(f"python3 -I /run/sv/sg.py after u1 {carry['secret']} {carry['next']} 2>/run/sv/sg.err", timeout=900)
        if rc != 0:
            raise RuntimeError(f"{phase}: the guest script ended with {rc}")
        res, _ = sv_take(out, SV_AFTER, phase)
        for tid, passed, evidence in res:
            record(tid, *SV_TITLES[tid], passed, evidence)
    except Exception:  # noqa: BLE001
        err = ""
        if b.v:
            _, err = b.run("tail -c 3000 /run/sv/sg.err", timeout=60)
        record(phase, f"Service skeleton, {phase[3:]} (harness error)", "-", "error", traceback.format_exc() + "\n" + err)
        b.poweroff()
        return
    record("SV-time", "Part SV's cost", "recorded", True, f"{time.time() - t0:.0f} s, two boots included")
    b.poweroff()


AN_TITLES = {
    "AN1": ("Starts at its first call, hardened", "as its fixed user 856, with no capability, no new privileges and a syscall "
            "filter; systemd-analyze security at most 1.0; 37 threads and no room for another; its folder in the machine "
            "area, 0700, with a declared limit of 1 MiB"),
    "AN2": ("Each person has their own answers", "with two people signed in: what one saves the other's calls do not have; "
            "the question alone is answered once; a switch drawn before a change, or before the app was removed, changes "
            "nothing (Changed); all of it is there in the next process after a kill; "
            "an app chosen for a kind of link is that person's alone, and goes when it is forgotten"),
    "AN3": ("Calls at once, and a person who takes all their places", "nobody can list or read the service's folder; of two "
            "switches at the same moment, drawn alike, one is kept and the other gets Changed; a person's fifth connection is "
            "closed without an answer while another person is served, and the first is served again after it; stopped, the "
            "service starts again at the next call"),
    "AN4": ("Refuses everyone but the person's own programs", "root, a service of the system, and a program in an app's scope "
            "and sandbox that was given the socket get NotAllowed; the person, in the same run, an answer"),
    "AN5": ("The answers follow the folder", "nothing for a person whose folder is closed; the same answers when it is open "
            "again, also when the first opening is still held by a program (both are there at once, on one file system)"),
    "AN6": ("A power cut leaves the old answers or the new", "cut during saves that follow each other: the file is read, its "
            "revision is not before the last one answered, the answer is the one that belongs to it, nothing is left of a save "
            "that was cut, and the next save goes on"),
    "AN7": ("A removed account's answers are gone", "its file goes at the first call after a start; a new account with the same "
            "number has none, not even with an old file put back"),
    "AN8": ("An app's answers go with it", "with rouge-apps and a small signed repository: a yes is gone after a removal, "
            "after an install of the app that was not there, and at the service's start for an app that was removed by the "
            "flatpak command; what is installed keeps its answer, and so does an app of the system's own; from inside "
            "rouge-apps.service there is no way to the answers' socket, from outside there is"),
    "AN9": ("A change is told in /run", "fifty saves by the person, and at each reply their file has its revision already; "
            "another person cannot read, write or remove it, nor can the person write it; a refused call leaves it as it is; "
            "after a kill the folder is the same one, the file from before is gone and the next answer has one with the true number; with no room for the file two "
            "saves are kept, with one line in the journal, and the next call writes it; it goes at the sign-out and stays "
            "gone when the account is removed"),
}


def part_an():
    """AN1 to AN9: rouge-answers (os/services/answers, task T1733), with two
    people signed in and a third who is removed. The machine is cut while one
    of them saves, and started again."""
    t0 = time.time()
    b = Box("AN")
    phase = "AN-first"

    def guest(args, timeout=600):
        b.run("mkdir -p /run/an && chmod 755 /run/an", check=True)
        b.push(os.path.join(HERE, "answers-guest.py"), "/run/an/an.py")
        b.push(FG_REPO, "/run/an/flatpak-repo.sh")
        b.run("chmod 644 /run/an/an.py", check=True)
        rc, out = b.run(f"python3 -I /run/an/an.py {args} 2>/run/an/err", timeout=timeout)
        if rc != 0:
            raise RuntimeError(f"{args}: the guest script ended with {rc}: {out[-2000:]}")
        return out

    def take(out, want):
        for tid, passed, evidence in sv_take(out, want, phase)[0]:
            record(tid, *AN_TITLES[tid], passed, evidence)

    try:
        b.boot()
        take(guest("first"), ["AN1", "AN2", "AN3", "AN4", "AN5", "AN9"])
        phase = "AN-apps"
        take(guest("apps"), ["AN8"])
        phase = "AN-cut"
        revision = last_json(guest("saves 200"))["revision"]
        b.power_cut()
        b.boot()
        take(guest(f"second {int(revision)}"), ["AN6", "AN7"])
    except Exception:  # noqa: BLE001
        err = ""
        if b.v:
            _, err = b.run("tail -c 3000 /run/an/err", timeout=60)
        record(phase, "What each person said an app may do (harness error)", "-", "error", traceback.format_exc() + "\n" + err)
        b.poweroff()
        return
    record("AN-time", "Part AN's cost", "recorded", True, f"{time.time() - t0:.0f} s, two boots included")
    b.poweroff()


RP_TITLES = {
    "RP1": ("An app's first start waits for the person's answer", "our Flatpak, rouge-permissions, rouge-answers and rouge-apps, with a ceiling that "
            "has the two ask lines and a dialog that the test plays: the question names the app, its source, who confirmed it and what it asks for; a yes "
            "gives the person's folder, a no does not, and neither is asked again; closed, the app ends with 193 and is asked about anew; one that asks for "
            "nothing is a question only when nobody confirmed it; a family of names counts for the name itself, and a token that is none is left out; rouge-apps is started for the "
            "question, and where it cannot be, the question says what is not known"),
    "RP2": ("An update that asks for more", "only what is new is asked; closed, the app starts with what it had and the next start asks again; a build that asks for nothing new asks nothing"),
    "RP3": ("Nobody to ask", "a dialog that does not show the question, none at all, rouge-permissions stopped, and one that says nothing: after 10 seconds an "
            "app that was never asked about ends with 194, and one that was starts with what it had; with ROUGE_START_WITHOUT_QUESTIONS=1, or a service that refuses, the same at once"),
    "RP4": ("What was answered cannot be read, and who has no answers", "rouge-answers stopped, silent for 5 seconds, and its file damaged: the app starts "
            "without what is asked about, and says so; root and a service are never asked and get nothing of it; another person's yes gives nothing"),
    "RP5": ("Two starts, a removal and a new install", "two starts of one app share one question; an app that is removed while its question stands ends with "
            "195 and the question is taken down; a new install of an app has none of its old answers, nor one that was given to a question about another install"),
    "RP6": ("Other ways to start an app", "a copy that a running app asks the Flatpak portal for is never asked about: after an update it has what the app has, after a removal nothing, also when the app "
            "was installed anew; one of the newest build is a start like any other, and of the same install; an app that says the portal's word for a copy itself, in each "
            "place that the call lets it write, gets no more than it has and starts no other app; a call on the bus "
            "whose caller gave up opens the app once, after the answer; an app's own exit status is left as it is; the variable reaches neither the app nor what it starts, and only its value 1 counts"),
    "RP7": ("What an ordinary start pays", "40 starts with nothing to ask: the call to rouge-answers takes at most 10 ms in the middle one"),
    "RP8": ("What an app is said to have", "flatpak info and rouge-apps count the yes, and rouge-apps says so when the answers cannot be read, which words an app declares, and which app has its first question still to come; the command line gives nothing that was not answered; without the ask "
            "lines neither service is asked"),
    "RP9": ("Whether it is the person", "an app that declares polkit is asked about it, the switch on also where nobody confirmed the maker; after a yes it "
            "reaches polkit's list and question and no other method; after a no, in the dialog or later, it has no system bus at all; one that does not "
            "declare it has no line and nothing; an update that declares it asks again"),
}


def part_rp():
    """RP1 to RP9: a start that waits for the person's answer (our Flatpak's
    patch 0014, os/services/permissions; task T1733), with two people signed
    in and a ceiling of the test's in the place of the image's."""
    t0 = time.time()
    b = Box("RP")
    try:
        b.boot()
        b.run("mkdir -p /run/rp && chmod 755 /run/rp", check=True)
        b.push(os.path.join(HERE, "permissions-guest.py"), "/run/rp/rp.py")
        b.push(FG_REPO, "/run/rp/flatpak-repo.sh")
        b.run("chmod 644 /run/rp/rp.py", check=True)
        rc, out = b.run("python3 -I /run/rp/rp.py all 2>/run/rp/err", timeout=900)
        if rc != 0:
            raise RuntimeError(f"the guest script ended with {rc}: {out[-2000:]}")
        for tid, passed, evidence in sv_take(out, list(RP_TITLES), "RP")[0]:
            record(tid, *RP_TITLES[tid], passed, evidence)
    except Exception:  # noqa: BLE001
        err = ""
        if b.v:
            _, err = b.run("tail -c 3000 /run/rp/err", timeout=60)
        record("RP", "A start that waits for the person's answer (harness error)", "-", "error", traceback.format_exc() + "\n" + err)
        b.poweroff()
        return
    record("RP-time", "Part RP's cost", "recorded", True, f"{time.time() - t0:.0f} s, a boot included")
    b.poweroff()


ADG = os.path.join(HERE, "audio-dsp-guest.py")
AD_IDS = ["AD1", "AD2", "AD3"]
AD_TITLES = {
    "AD1": ("No-profile clean no-op and service hardening", "rouge-audio-dsp user/group 853 with no home, nologin shell, "
            "no other group membership in /etc/group, and empty SupplementaryGroups in systemctl show; systemd hardening "
            "properties set (including RestartSteps=5, RestartMaxDelayUSec=30s, StartLimitIntervalUSec=0, and prlimit64 "
            "in SystemCallFilter); systemd-analyze security <= 1.0; exits 0 with no-profile log under "
            "PrivateDevices=yes + DevicePolicy=closed; real unit exits 0 without restart or leftover processes"),
    "AD2": ("Synthetic profile validation and fail-closed kernel_guard checks", "valid synthetic alsa_volume_lock "
            "profile matches this VM with --check-profile and fails cleanly (exit 1, single clear error line) when run "
            "against a missing ALSA card; kernel_guard.kind=none, invalid lease timing, positive safe_gain_db, unknown "
            "JSON field, symlinked profile, missing max_gain_db, shallow safe_gain_db, and duplicate machine profiles "
            "are all refused"),
    "AD3": ("Installed footprint and clean state", "binary at /usr/libexec/rouge-audio-dsp/rouge-audio-dsp is 0755 root:root "
            "(exact size recorded); no maker profiles exist under /usr/share/rouge-audio-dsp/ or "
            "/usr/share/rouge/variants/*/audio-dsp/; temporary test directory removed"),
}


def part_ad():
    """AD1 to AD3: generic VM verification of rouge-audio-dsp (T316, T324
    stage C1a) on the TEST image. Single boot, no network."""
    t0 = time.time()
    b = Box("AD")
    b.netdev = ",restrict=on"
    try:
        b.boot()
        b.run("mkdir -p /run/ad && chmod 755 /run/ad", check=True)
        b.push(ADG, "/run/ad/ad.py")
        b.run("chmod 644 /run/ad/ad.py", check=True)
        rc, out = b.run("python3 -I /run/ad/ad.py 2>/run/ad/ad.err", timeout=180)
        if rc != 0:
            raise RuntimeError(f"AD: the guest script ended with {rc}")
        res, _ = sv_take(out, AD_IDS, "AD")
        for tid, passed, evidence in res:
            record(tid, *AD_TITLES[tid], passed, evidence)
        b.crashscan("0")
    except Exception:  # noqa: BLE001
        err = ""
        if b.v:
            _, err = b.run("tail -c 3000 /run/ad/ad.err", timeout=60)
        record("AD", "Speaker protection service (harness error)", "-", "error", traceback.format_exc() + "\n" + err)
        b.poweroff()
        return
    record("AD-time", "Part AD's cost", "recorded", True, f"{time.time() - t0:.0f} s, one boot")
    b.poweroff()


# --- Only the system's programs outside a sandbox (D413, task T276) ---------------

SPG = os.path.join(HERE, "system-programs-guest.py")
SP_IDS = ["SP1", "SP2", "SP3", "SP4", "SP5", "SP6"]
SP_TITLES = {
    "SP1": ("The rule is loaded, logging, and the system trips it nowhere", "its two units active, its state log, and "
            "no line in the journal from the start of the machine through a person's sign-in and a desktop session with apps "
            "open; what the loader took at this start is in the evidence"),
    "SP2": ("Log only: everything runs, and what is not the system's is written", "a copy of a program in every place "
            "a person can write, the loader given a program, a preload, a memfd, a file mapped as code or made into "
            "code, a script by its path, each run, and the journal names them with their folders"),
    "SP3": ("Refuse: outside a sandbox only the system's files run", "every way of SP2 refused, a copy run by root "
            "too; anonymous memory, scripts given to the image's shell, and the known ways past (a mount namespace "
            "made by hand) still run"),
    "SP4": ("Refuse: Flatpak apps and containers work as before", "an app installs and runs and runs a program from "
            "the person's files inside; a container runs what it made, in the project's folder too; the same files "
            "are refused outside"),
    "SP5": ("The journal's lines", "one for a file however often it is tried; no line forged by a name; a limit, "
            "with what was dropped said"),
    "SP6": ("A stop, a start, and a rule that does not load", "a stop leaves nothing pinned and nothing written, a "
            "start or restart brings the unit's state back, an incomplete load is done anew; a load without its "
            "rights is one line saying it is not enforced, programs run, and it loads again"),
}


def part_sp():
    """SP1 to SP6: outside a sandbox only the system's programs run (D413,
    os/docs/system-programs.md), in both states; only this machine is ever
    set to refuse. No outside network: the Flatpak app and the container
    are made from the image's own programs."""
    t0 = time.time()
    b = Box("SP")
    b.netdev = ",restrict=on"
    try:
        b.boot()
        b.run("mkdir -p /run/sp && chmod 755 /run/sp", check=True)
        b.push(SPG, "/run/sp/spg.py")
        b.push(FG, "/run/sp/fg.py")
        b.push(FG_REPO, "/run/sp/flatpak-repo.sh")
        b.run("chmod 644 /run/sp/spg.py /run/sp/fg.py /run/sp/flatpak-repo.sh", check=True)
        made = b.ag("setup", "u1").get("result", {})
        if not (isinstance(made.get("u1"), dict) and made["u1"].get("uid")):
            raise RuntimeError(f"setup: {made}")
        r = b.ag("prep", "u1", "in").get("result", {})
        if r.get("ok") is not True:
            raise RuntimeError(f"prep u1: {r}")
        b.run("loginctl enable-linger u1 && timeout 60 systemctl -M u1@ --user is-system-running --wait",
              timeout=90, check=True)
        rc, out = b.run("python3 -I /run/sp/spg.py u1 2>/run/sp/spg.err", timeout=1500)
        if rc != 0:
            raise RuntimeError(f"SP: the guest script ended with {rc}")
        res, _ = sv_take(out, SP_IDS, "SP")
        for tid, passed, evidence in res:
            record(tid, *SP_TITLES[tid], passed, evidence)
        b.crashscan("0")
    except Exception:  # noqa: BLE001
        err = ""
        if b.v:
            _, err = b.run("tail -c 3000 /run/sp/spg.err", timeout=60)
        record("SP", "Only the system's programs (harness error)", "-", "error", traceback.format_exc() + "\n" + err)
        b.poweroff()
        return
    record("SP-time", "Part SP's cost", "recorded", True, f"{time.time() - t0:.0f} s, one boot")
    b.poweroff()


# --- Confined on-device dictation service (T2621) ---------------------------------

DTG = os.path.join(HERE, "dictation-guest.py")
DT_IDS = ["DT1", "DT2", "DT3", "DT4"]
DT_TITLES = {
    "DT1": ("Identity, hardening, and generic no-profile status",
            "rouge-dictation user/group 863 with no home and nologin shell; rouge-accel group 846 with zero static "
            "members in /etc/group; /run/rouge-dictation/socket mode 0666; systemd unit hardening properties and "
            "systemd-analyze security <= 1.5; no maker dictation profile on generic TEST image; root and active "
            "seat0 person ann receive available=false, accelerator='none', models=[]"),
    "DT2": ("Caller refusal matrix on the booted image",
            "active seat0 person ann succeeds as control; second signed-in person bob (background session), "
            "non-root transient system unit (nobody), and a real offline Flatpak app running as ann even when "
            "granted /run/rouge-dictation are all refused with com.rougeos.Dictation.NotAllowed; fails if DT1 failed"),
    "DT3": ("Audio descriptor that never ends and worker cleanup",
            "oversized regular file and endless-writer pipe FD are rejected promptly with audio_oversized; silent "
            "stalled pipe FD times out cleanly with audio_timeout; client disconnect mid-job SIGKILLs and reaps the "
            "worker subprocess promptly leaving zero leftover workers and NRestarts=0; follow-up GetStatus succeeds"),
    "DT4": ("The models' place after a restart",
            "/var/lib/rouge/machine/models/dictation (root, 0755) is on the machine's subvolume; a file with "
            "fs-verity and one without, put there before a restart, are there after it with the same digest and "
            "none; the running service sees the folder at /var/lib/rouge/models/dictation, read-only; the digest "
            "can be asked for as rouge-dictation under the unit's call filter (no model file is read: this "
            "computer has no accelerator)"),
}


def part_dt():
    """DT1 to DT4: generic VM verification of rouge-dictation (T2621) on the
    TEST image. Two boots (DT4 is about what a restart keeps), no outside network, two signed-in people (ann
    active on seat0, bob in a background session) plus offline Flatpak repo."""
    t0 = time.time()
    b = Box("DT")
    b.netdev = ",restrict=on"
    try:
        b.boot()
        b.run("mkdir -p /run/dt && chmod 1777 /run/dt", check=True)
        b.push(DTG, "/run/dt/dt.py")
        b.push(FG_REPO, "/run/dt/flatpak-repo.sh")
        b.run("chmod 644 /run/dt/dt.py /run/dt/flatpak-repo.sh", check=True)
        made = b.ag("setup", "ann", "bob").get("result", {})
        if not all(isinstance(made.get(u), dict) and made[u].get("uid") for u in ("ann", "bob")):
            raise RuntimeError(f"setup: {made}")
        for u in ("ann", "bob"):
            r = b.ag("prep", u, "in").get("result", {})
            if r.get("ok") is not True:
                raise RuntimeError(f"prep {u}: {r}")
        rc, out = b.run("python3 -I /run/dt/dt.py run ann bob 2>/run/dt/dt.err", timeout=600)
        if rc != 0:
            raise RuntimeError(f"DT: the guest script ended with {rc}")
        res, _ = sv_take(out, DT_IDS[:3], "DT")
        for tid, passed, evidence in res:
            record(tid, *DT_TITLES[tid], passed, evidence)
        b.run("python3 -I /run/dt/dt.py place-write", timeout=120, check=True)
        b.crashscan("0")
        b.poweroff()
        b.boot()
        b.run("mkdir -p /run/dt && chmod 1777 /run/dt", check=True)
        b.push(DTG, "/run/dt/dt.py")
        b.run("chmod 644 /run/dt/dt.py", check=True)
        rc, out = b.run("python3 -I /run/dt/dt.py place-check 2>/run/dt/dt.err", timeout=300)
        if rc != 0:
            raise RuntimeError(f"DT: the check after the restart ended with {rc}")
        res, _ = sv_take(out, DT_IDS[3:], "DT")
        for tid, passed, evidence in res:
            record(tid, *DT_TITLES[tid], passed, evidence)
        b.crashscan("0")
    except Exception:  # noqa: BLE001
        err = ""
        if b.v:
            _, err = b.run("tail -c 3000 /run/dt/dt.err", timeout=60)
        record("DT", "Dictation service (harness error)", "-", "error", traceback.format_exc() + "\n" + err)
        b.poweroff()
        return
    record("DT-time", "Part DT's cost", "recorded", True, f"{time.time() - t0:.0f} s, two boots")
    b.poweroff()
