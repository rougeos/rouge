# What a second picture costs (T2131, a trial that never lands)

Somebody is shown a window or the screen: the compositor then draws a second picture beside the
screen's own. This pack reads what that costs on a real machine's card, and what the screen's own
frames lose by it. Unpack it and run:

    ./run.sh

About two and a half minutes. No root, nothing installed, no screen, session or setting touched: each run is
a compositor of the pack's own that draws made-up windows in flat colors with this machine's card
into a picture of 3840 x 2160 at 120 Hz. Close what else is heavy, keep the machine on mains power,
and leave it alone while it runs.

It prints one line a case. Send back the folder `out/`. It is not to be made public.

This is the second round. The first read every kind of picture. This one reads the way for an app that
cannot take the card's own buffers (written out by the card, copied by the compositor's own thread) by
the rules of the plan, and puts "nothing is shown" between the turns, so that what a turn leaves behind
is not taken for the cost of the next.

There is no monitor in it: whether a picture is on the glass later is not read, only whether the
card was done in time for the refresh.
