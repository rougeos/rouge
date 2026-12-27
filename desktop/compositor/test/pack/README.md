# The speed trial of the desktop's drawing

How long the compositor takes for a picture on a real machine, with windows that draw on the card
as apps do (T1753). Unpack the pack that `job.sh` makes, then:

    ./run.sh

    ./run.sh --sharing

Under ten minutes the first, about five the second. No root, nothing installed, no screen, session or setting touched: each run is
a compositor of the pack's own that draws with this machine's card into a picture at 120 Hz. Close
what else is heavy, keep the machine on mains power, and leave it alone while it runs.

Send back the folder `out/`. It is not to be made public.

The windows draw by OpenGL ES into buffers made on the card (`examples/probe/card.rs`), at the
screen's scale, in a format and layout that the compositor's linux-dmabuf feedback offers. Where
that cannot be had the report says `THE CARD'S WAY COULD NOT BE HAD` and why, and the scene is not
measured. No hosted machine has a card, so the card's way is measured on a real machine only.
`./run.sh --windows shm` hands over shared memory instead, which the compositor copies.

`report.txt`, for each scene (windows, blur, screen width; a window that never changes; nothing
changing at all):

- the compositor's own time of a pass, up to handing it to the card;
- the time to the card's fence;
- the desktop's own work on the card, by the card's timer, in a run of its own (the timer hands
  work to the card too);
- what an app's picture takes the card, by the client's own timer;
- each picture over twice the middle one, and what was going on. A card's or a processor's speed
  is read only where the system tells it without root.

`./run.sh --sharing` reads what the blurs' shared steps are worth: one, three and eight blurred
strips over a window that draws, each blur on its own and with the steps shared, by turns
(`sharing.txt`). With one strip there is nothing to share: those scenes are the control (no blur
in shared steps in either turn), not a result. "On its own" is today's compositor with the sharing off, not the build from before
it.

One pass in several hundred waits for the graphics driver, on each of the machines read so far, and
how often goes by the number of hand-overs.

The last scene reads what the trial's own telling of the fence costs, with and without.

`./run.sh --cut` reads what drawing what is behind a blur at half size saves (T1803; blur.rs,
`HALF_BEHIND`): three and six windows as ours with the dock, all drawing, at both sizes, each by
turns off, on, on, off, with the card's time (one timer and each step) and the passes' times.
About three minutes. It writes `out/cut.txt` and `out/cut.json`. Read the card's figures and the
short passes; a run where the switch did not take says `NOT AS MEANT`.

