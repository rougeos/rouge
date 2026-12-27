# What a second picture costs (T2131, a trial that never lands)

Somebody is shown a window or the screen: the compositor then draws a second picture beside the
screen's own. This pack reads what that costs on a real machine's card, and what the screen's own
frames lose by it. Unpack it and run:

    ./run.sh

About four minutes. No root, nothing installed, no screen, session or setting touched: each run is
a compositor of the pack's own that draws made-up windows in flat colors with this machine's card
into a picture of 3840 x 2160 at 120 Hz. Close what else is heavy, keep the machine on mains power,
and leave it alone while it runs.

It prints one line a case. Send back the folder `out/`. It is not to be made public.

The kinds: one window by itself; the screen as a copy of its finished frame; the screen drawn again
from its elements. Each at its whole size and at half, then by the rules of the plan (begun only if
it fits before the next pass, half the size where it takes the card over 3 ms). Two more are for an
app that cannot take the card's own buffers: copied by another thread out of a buffer laid out in
lines, and written out by the card and copied by the compositor's own thread.

There is no monitor in it: whether a picture is on the glass later is not read, only whether the
card was done in time for the refresh.
