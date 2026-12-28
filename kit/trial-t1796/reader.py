"""Run in a terminal: fills it with one word, then writes down what arrives (a trial, T1796)."""
import os
import signal
import sys
import termios
import tty

out = open(sys.argv[1], "a", buffering=1)
signal.signal(signal.SIGINT, lambda *_: out.write('"INT"\n'))
tty.setcbreak(0, termios.TCSANOW)
sys.stdout.write("\x1b[2J\x1b[H" + "COPYME " * 600)
sys.stdout.flush()
out.write('"ready"\n')
while True:
    got = os.read(0, 4096)
    if not got:
        break
    out.write('"' + got.decode("utf-8", "replace").encode("unicode_escape").decode() + '"\n')
