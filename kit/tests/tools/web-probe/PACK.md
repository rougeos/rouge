# The web view's reading pack

What a web page's frame costs on a real machine (T1660; `kit/docs/proposals/web-view-frames.md`).

Unpack it in an empty folder, in a session of your own user (a text console or a desktop
terminal), and run:

    python3 -I run-linux.py reading

No root, about three minutes. It opens no window on your screen: it starts a compositor of its own
with a screen that is not there, on the machine's graphics card, and a test page from the pack.
Send back `web-view-reading.txt`, the one file it writes. The file names no card and no driver by
purpose (the number behind `modifier` tells whose the card is); read it before you send it.

Each line of frames ends with their size. At 2560x1600 a doubled page is 2528x1512; 1264x756 means the engine
painted one pixel a point (seen with frames from the processor), and the figures are for a quarter of the pixels.

It counts, at 2560x1600 and 5120x2880, with the engine asked for 60 and for 120 pictures a second:

- whether the engine can run at all: the memory page against the library's alignment, and
  libraries that are missing;
- which of the engine's settings hands frames over on the card (dmabuf), and in which format;
- the frames a second that came, the buffers the engine reuses and how soon, and how many were new to us
  (after the first moments that number must stand still);
- the time from the engine's frame to our submit and to the card being done with it;
- the processor's time and the memory, and the time from a wheel notch to the next frame.

## The engine in a program of its own

    python3 -I run-linux.py compare

About six minutes, no root, no window on your screen. It sets the engine in the app's process (old)
against the engine in a program of its own (new), in turns, and writes `web-view-compare.txt`: that
one file is sent back. It counts, for a moving page at 60 and 120 pictures a second and a screen of
120 Hz, the time from a picture handed over to the start of our next drawing, that drawing's wait for a
buffer of the screen's, and to its submit; and the time from one move or key on a page at rest to the
picture that shows it, 300 of each. Its last line says how long it took.

**What it writes stays private.** No name, id or figure of a real machine goes into a file of the
repository, a log or a hosted job.

The engine's binaries are the Chromium Embedded Framework's official minimal build, stripped, under
the BSD license (`cef/LICENSE.txt`).
