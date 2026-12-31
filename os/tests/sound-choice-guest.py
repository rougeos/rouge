#!/usr/bin/env python3
"""Integrity G24 (task T2477): outputs and inputs have names that people know
(os/files/sound/rouge-output-names.lua), the identifiers that apps keep are not changed by that, and a digital output, of which nobody knows whether anything is
connected, is not taken while a screen is connected (os/files/sound/rouge-output-choice.lua). And the speakers and a screen of one card are both outputs
(os/files/sound/rouge-outputs-together.conf, T2478).

Run as the signed-in person in the TEST image, beside their sound servers:

    sound-choice-guest.py CARD       CARD is the made-up sound card (os/files/sound-card)

It prints one line of JSON.

For the names the machine has three sound cards of QEMU's: one with a line out, one with a line out and a line
in, one with speakers and a microphone. Only the session manager's own monitor names their outputs and inputs.
QEMU has no screen, headphones or digital socket: for those the image's naming library is asked, in a
process of WirePlumber's own (wpexec), about a made-up card's sockets. The test hands it what the monitor
would, the chip's long name; the monitor's own call of the library is what the real cards show. For the choice the machine has no socket to plug into, so the machine's card is turned
off for these steps and two cards are made up, one with a digital output and one with a screen's. An output
that gives no sound stands for each, with the numbers that the session manager gives such outputs, raised so
that each is above any real output of the machine.
"""
import json
import os
import re
import select
import subprocess
import sys
import tempfile
import time

DIGITAL, SCREEN = "g24-digital", "g24-screen"
checks, seen = {}, {}
cards, outputs, turned_off = [], [], []


def run(*cmd):
    """The command's answer. What it says beside it (pactl's line about a cookie, say) is kept apart."""
    p = subprocess.run(cmd, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=20)
    if p.stderr.strip():
        said = seen.setdefault("said beside an answer", [])
        if (line := f"{cmd[0]}: {p.stderr.strip()[:200]}") not in said:
            said.append(line)
    return p.stdout.strip()


def card(name, *sockets):
    p = subprocess.Popen([sys.argv[1], name, *sockets], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
    cards.append(p)
    if not select.select([p.stdout], [], [], 10)[0] or not (number := p.stdout.readline().strip()):
        raise RuntimeError(f"the card {name} did not come")
    return p, number


def output(name, device, place, number):
    run("pw-cli", "create-node", "adapter", f"{{ factory.name=support.null-audio-sink node.name={name} "
        f"media.class=Audio/Sink audio.position=[FL FR] priority.session={number} device.id={device} "
        f"card.profile.device={place} object.linger=true }}")
    outputs.append(name)


def taken(wanted, seconds=8):
    """The output that is taken by itself, once it is `wanted` or the time is over."""
    end = time.monotonic() + seconds
    while (now := run("pactl", "get-default-sink")) != wanted and time.monotonic() < end:
        time.sleep(0.1)
    time.sleep(0.5)
    return run("pactl", "get-default-sink")


def step(name, wanted):
    seen[name] = got = taken(wanted)
    checks[name] = got == wanted


def plug(card_, place, word):
    card_.stdin.write(f"{place} {word}\n")
    card_.stdin.flush()


# What a kind reads as (os/files/sound/rouge-output-names.lua).
TEXTS = {"headphones": "Headphones", "line-out": "Line Out", "speakers": "Speakers", "digital-output": "Digital Output",
         "digital-input": "Digital Input", "microphone": "Microphone", "headset-microphone": "Headset Microphone",
         "line-in": "Line In", "screen": "Screen", "built-in": "Built-in Audio"}


def nodes():
    """The outputs and inputs of the machine's sound cards, as the session manager's monitor made them."""
    all_ = [(o.get("info") or {}).get("props") or {} for o in json.loads(run("pw-dump") or "[]")]
    return {p["node.name"]: p for p in all_
            if p.get("media.class") in ("Audio/Sink", "Audio/Source") and p.get("device.api") == "alsa"}


def all_nodes(count=5, seconds=15):
    """The same, once there are `count` of them and no more come."""
    end = time.monotonic() + seconds
    before = None
    while True:
        now = nodes()
        if (len(now) >= count and now.keys() == before) or time.monotonic() > end:
            return now
        before = now.keys()
        time.sleep(0.5)


def restart_session_manager(without_our_names):
    """WirePlumber anew, with or without the folder that holds its changed script for sound cards."""
    folder = f"{os.environ['XDG_RUNTIME_DIR']}/systemd/user/wireplumber.service.d"
    drop_in = f"{folder}/zz-g24.conf"
    if without_our_names:
        os.makedirs(folder, exist_ok=True)
        with open(drop_in, "w") as f:
            f.write("[Service]\nEnvironment=WIREPLUMBER_DATA_DIR=/usr/share/wireplumber\n")
    else:
        os.remove(drop_in)
    run("systemctl", "--user", "daemon-reload")
    run("systemctl", "--user", "restart", "wireplumber.service")
    # systemd counts the starts in ten seconds; the tests after this one have their own.
    run("systemctl", "--user", "reset-failed", "wireplumber.service")


def names():
    """The names of what the machine's own sound cards give (T2477)."""
    ours = all_nodes()
    cards_ = [p for o in json.loads(run("pw-dump") or "[]")
              if (p := (o.get("info") or {}).get("props") or {}).get("media.class") == "Audio/Device"
              and p.get("device.api") == "alsa" and p.get("device.bus") == "pci"]
    seen["sets of the machine's cards"] = [p.get("device.profile-set") for p in cards_]
    checks["the machine's sound cards are given our set of settings"] = bool(cards_) and all(
        p.get("device.profile-set") == TOGETHER for p in cards_)
    out = [p for p in ours.values() if p["media.class"] == "Audio/Sink"]
    into = [p for p in ours.values() if p["media.class"] == "Audio/Source"]
    seen["names"] = [(n, p.get("node.description"), p.get("rouge.sound.kind"), p.get("rouge.sound.number"))
                     for n, p in ours.items()]
    checks["the sound card's output has a name people know"] = bool(out) and all(
        (kind := p.get("rouge.sound.kind")) in TEXTS
        and p.get("node.description") == " ".join(str(x) for x in (TEXTS[kind], p.get("rouge.sound.number")) if x)
        for p in out)
    checks["inputs are called by their sockets"] = sorted(
        p.get("node.description", "") for p in into) == ["Line In", "Microphone"]
    checks["two outputs of one kind are told apart"] = sorted(
        p.get("node.description", "") for p in out) == ["Line Out", "Line Out 2", "Speakers"]
    restart_session_manager(without_our_names=True)
    try:
        theirs = all_nodes(len(ours))
    finally:
        restart_session_manager(without_our_names=False)
    again = all_nodes(len(ours))
    seen["without our names"] = [(n, p.get("node.description")) for n, p in theirs.items()]
    seen["and with them again"] = [(n, p.get("node.description")) for n, p in again.items()]
    # The names read otherwise without the script, or the two lists say nothing.
    checks["the identifiers that apps keep are the same without our names"] = (
        bool(ours) and ours.keys() == theirs.keys() == again.keys()
        and all(ours[n].get("node.description") != theirs[n].get("node.description") for n in ours))


# Asks the image's library for a name, as the monitor does (os/files/sound/patches), and says what it got.
ASK = """
local names = require ("rouge-output-names")
local om = ObjectManager { Interest { type = "device", Constraint { "device.name", "=", "g24-kinds" } } }
om:connect ("installed", function ()
  for device in om:iterate () do
    for place = 1, 3 do
      local node = { ["node.name"] = "g24-" .. place, ["api.alsa.pcm.stream"] = "playback",
          ["device.profile.name"] = "made-up", ["alsa.name"] = "HDMI 0",
          ["node.description"] = "Some Chipset Audio Engine Digital Stereo" }
      names.give (device, place, node, {})
      io = nil
      Log.warning ("g24-name " .. place .. "=" .. node ["node.description"])
    end
  end
  Core.quit ()
end)
om:activate ()
"""
SCREEN_NAME = "Made-Up Screen 27"


def kinds():
    """The names of the sockets that QEMU's cards do not have."""
    one, _ = card("g24-kinds", "1:headphones:yes:9900:Headphones / Kopfhoerer", "2:spdif:unknown:0:S/PDIF",
                  f"3:hdmi:yes:5900:HDMI / DisplayPort|{SCREEN_NAME}")
    with tempfile.TemporaryDirectory() as d:
        with open(f"{d}/ask.lua", "w") as f:
            f.write(ASK)
        p = subprocess.run(["wpexec", f"{d}/ask.lua"], stdin=subprocess.DEVNULL, capture_output=True, text=True,
                           timeout=20, env={**os.environ, "WIREPLUMBER_DEBUG": "2"})
    one.kill()
    one.wait()
    got = dict(l.split("g24-name ", 1)[1].split("=", 1) for l in (p.stdout + p.stderr).splitlines()
               if "g24-name " in l)
    got = {place: name.split("\x1b")[0].strip() for place, name in got.items()}
    seen["kinds"] = got or (p.stdout + p.stderr)[-1500:]
    checks["headphones and a digital output are called so"] = (
        got.get("1") == "Headphones" and got.get("2") == "Digital Output")
    checks["a screen's output has the screen's own name"] = got.get("3") == SCREEN_NAME


TOGETHER = "rouge-outputs-together.conf"
def together():
    """A connected screen is in the list beside the speakers of the same card (T2478). QEMU has no screen: the
    machine's card is read with made-up names for its devices, which give no sound: an analog output, an input,
    a digital output and two screens. The image's own set of settings is asked for them."""
    args = '@args [ CARD DEV ] @args.CARD { type string default "0" } @args.DEV { type integer default 0 }'
    with tempfile.TemporaryDirectory() as d:
        with open(f"{d}/asound.conf", "w") as f:
            f.write("</usr/share/alsa/alsa.conf>\npcm.fake0 { type null }\npcm.fake1 { type null }\n")
            for name in ("front", "iec958"):
                f.write(f"pcm.!{name} {{ {args} type null }}\n")
            f.write(f'pcm.!hdmi {{ {args} type empty slave.pcm {{ @func concat strings [ "fake" $DEV ] }} }}\n')
            for name in ("surround21", "surround40", "surround41", "surround50", "surround51", "surround71",
                         "a52", "dca", "dcahdmi"):
                f.write(f"pcm.!{name} {{ {args} type empty slave.pcm nothing }}\n")
        # PipeWire's own tool reads the card as the session manager would, and needs no sound server.
        with open(f"{d}/said", "w+") as said:
            p = subprocess.Popen(["spa-acp-tool", "-c", "0", "-p", f'{{ device.profile-set = "{TOGETHER}" }}'],
                                 stdin=subprocess.PIPE, stdout=said, stderr=said, text=True,
                                 env={**os.environ, "ALSA_CONFIG_PATH": f"{d}/asound.conf"})
            try:
                # One line at a time: the tool loses what comes with it in one read.
                p.stdin.write("list-profiles\n")
                p.stdin.flush()
                time.sleep(3)
                p.stdin.write("quit\n")
                p.stdin.flush()
                p.wait(timeout=20)
            finally:
                p.kill()
                p.wait()
            said.seek(0)
            all_said = said.read()
    got = re.findall(r'name:"((?:output|input):[^"]+)"', all_said)
    seen["settings of a made-up shared card"] = got or all_said[-1500:]
    wanted = {"output:analog-stereo", "output:iec958-stereo", "output:hdmi-stereo", "output:hdmi-stereo-extra1",
              "input:analog-stereo"}
    checks["speakers and screens of one card are outputs at the same time"] = any(
        set(name.split("+")) == wanted for name in got)


def set_aside():
    """The machine's own card gives no output for the steps of the choice: its line out would, rightly, come
    before a digital output."""
    for one in json.loads(run("pactl", "-f", "json", "list", "cards")):
        if one["name"].startswith("alsa_card."):
            turned_off.append((one["name"], one["active_profile"]))
            run("pactl", "set-card-profile", one["name"], "off")


def judge():
    names()
    kinds()
    together()
    set_aside()
    board, board_id = card("g24-board", "5:spdif:unknown:0:Digital Output (S/PDIF)")
    gpu, gpu_id = card("g24-gpu", "4:hdmi:yes:5900:HDMI / DisplayPort")
    output(DIGITAL, board_id, 5, 2736)
    step("alone, the digital output is taken", DIGITAL)
    output(SCREEN, gpu_id, 4, 2696)
    step("a connected screen comes before it", SCREEN)
    plug(gpu, 4, "no")
    step("the screen is unplugged: the digital output again", DIGITAL)
    plug(gpu, 4, "yes")
    step("and plugged in again: the screen", SCREEN)
    run("pactl", "set-default-sink", DIGITAL)
    step("the person's choice of the digital output wins", DIGITAL)


def main():
    try:
        judge()
    except Exception as e:  # noqa: BLE001
        checks["harness"] = False
        seen["failed"] = f"{type(e).__name__}: {e}"
    finally:
        run("wpctl", "clear-default")
        for name in outputs:
            run("pw-cli", "destroy", name)
        for p in cards:
            p.kill()
            p.wait()
        for name, profile in turned_off:
            run("pactl", "set-card-profile", name, profile)
    print(json.dumps({"checks": checks, "seen": seen}))


if __name__ == "__main__":
    main()
