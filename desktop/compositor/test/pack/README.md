# The speed trial of the desktop's drawing

How long the compositor takes for a picture on a real machine, with windows that draw on the card
as apps do (T1753). Unpack the pack that `job.sh` makes, then:

    ./run.sh

    ./run.sh --sharing

    ./run.sh --ours

Under ten minutes the first, about five each of the others. No root, nothing installed, no screen, session or setting touched: each run is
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
(`sharing.txt`). The strips are not the same at the two screen sizes (300x560 pixels and 800x1120),
so the two sizes are not to be compared. With one strip there is nothing to share: those scenes are the control (no blur
in shared steps in either turn), not a result. "On its own" is today's compositor with the sharing off, not the build from before
it.

`./run.sh --ours` reads, at 5120x2880 mostly, the trial's plain windows against windows as our apps
make them (content said to be opaque, a glass strip with our material at the left), by turns, with
what each window had left out as covered and, where there is a blur, each step of the card's work
(`ours.txt`); and for the eight blurred strips of `--sharing`, each step's time and the size of the
shared picture.

`./run.sh --third` (about five minutes) reads windows as ours with the dock: with only the front one
drawing, and with all drawing, by turns without and with what is behind a blur drawn at half size at
once (a test word of this branch's compositor alone); our processor time for the blurs, by part;
and whether the step timers can be believed where blurs share their steps (`third.txt`).

One pass in several hundred waits for the graphics driver, on each of the machines read so far, and
how often goes by the number of hand-overs.

`./run.sh --fourth` (under four minutes) reads each pass by its own stamps (src/stamps.rs):
wall and processor time of the thread, of each part of the pass and of the blurs; every kind of
call to the card with its time, inside the pass and between passes, counted by a copy of Smithay
made for this build alone (test/stamps); render passes as those calls show them (a driver may join
or split them otherwise). The long passes (over 1.2 ms past the middle one) are set against the
others, with how far apart they are (`fourth.txt`; each pass in `fourth.json`). The everyday scene
at both screen sizes, three and six windows all drawing, one window with no blur, and the everyday one
once more with a second compositor drawing on the card beside it. One run with the stamps off is
in it: the counting calls are in the build all the same.

`./run.sh --cores` (about two and a half minutes) says first whether the whole speed for the
thread that draws was had (T1591: what was asked, read back from the kernel, and what is in
effect), then reads the everyday scene and three windows all drawing with fixed work before and
after each pass, outside the pass's own time: arithmetic that stays in the registers, whose time
goes with the core's clock alone, and a walk through 64 KB of the thread's own, twice, the first
slow where the caches lost it. Short passes, long ones in which the sync is the slow call and the
other long ones are told apart (`cores.txt`). The everyday scene at 5120x2880 also runs without
the work, to see what it changes.

The last scene reads what the trial's own telling of the fence costs, with and without.
