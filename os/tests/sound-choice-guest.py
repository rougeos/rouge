#!/usr/bin/env python3
"""Integrity G24 (task T2477): the output of the machine's sound card has a name that people know
(os/files/sound/rouge-output-names.lua), and a digital output, of which nobody knows whether anything is
connected, is not taken while a screen is connected (os/files/sound/rouge-output-choice.lua).

Run as the signed-in person in the TEST image, beside their sound servers:

    sound-choice-guest.py CARD       CARD is the made-up sound card (os/files/sound-card)

It prints one line of JSON.

For the names the machine has a sound card with a line out (QEMU's), as only the session manager's own
monitor names outputs. For the choice the machine has no socket to plug into, so the machine's card is turned
off for these steps and two cards are made up, one with a digital output and one with a screen's. An output
that gives no sound stands for each, with the numbers that the session manager gives such outputs, raised so
that each is above any real output of the machine.
"""
import json
import select
import subprocess
import sys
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


def card(name, socket):
    p = subprocess.Popen([sys.argv[1], name, socket], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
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


def names():
    """The outputs of the machine's own sound card, as the session manager's monitor made them (T2477)."""
    end = time.monotonic() + 10
    while True:
        all_ = [(o.get("info") or {}).get("props") or {} for o in json.loads(run("pw-dump"))]
        found = [p for p in all_ if p.get("media.class") == "Audio/Sink" and p.get("device.api") == "alsa"]
        if found or time.monotonic() > end:
            break
        time.sleep(0.2)
    seen["names"] = [(p.get("node.description"), p.get("rouge.sound.kind"), p.get("rouge.sound.number")) for p in found]
    checks["the sound card's output has a name people know"] = bool(found) and all(
        kind in TEXTS and name == (f"{TEXTS[kind]} {number}" if number else TEXTS[kind])
        for name, kind, number in ((p.get("node.description"), p.get("rouge.sound.kind"), p.get("rouge.sound.number"))
                                   for p in found))


def set_aside():
    """The machine's own card gives no output for the steps of the choice: its line out would, rightly, come
    before a digital output."""
    for one in json.loads(run("pactl", "-f", "json", "list", "cards")):
        if one["name"].startswith("alsa_card."):
            turned_off.append((one["name"], one["active_profile"]))
            run("pactl", "set-card-profile", one["name"], "off")


def judge():
    names()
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
