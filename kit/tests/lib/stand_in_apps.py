"""A program that stands for an installed app which is given files: it records which app got which path, and
what the file held then. A desktop entry's Exec names it with the app's name (`Exec={receiver} Viewer %F`)."""
import shlex
import time

from driving import wait_for

RECEIVER = """#!/bin/sh
name=$1
shift
for file; do
  printf '%s\\t%s\\t%s\\n' "$name" "$file" "$(cat -- "$file")" >>{log}
done
"""


def receiving(root):
    """The program, in the folder `root`, and the file that it records in."""
    log = root / "received"
    log.touch()
    receiver = root / "receive"
    receiver.write_text(RECEIVER.format(log=shlex.quote(str(log))))
    receiver.chmod(0o755)
    return receiver, log


def received(log):
    return [line.split("\t") for line in log.read_text().splitlines()]


def after(log, count, tries=40):
    """What was received past `count` lines, once something was."""
    wait_for(lambda: len(received(log)) > count, tries)
    # A second handover would follow at once. Give it the time to show.
    time.sleep(0.8)
    return received(log)[count:]
