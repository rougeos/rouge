# The row's first picture, by part

What takes the first picture of each movement of a screen's row of desktops longer than those after it
(T629), read on a real machine. Unpack the pack that `job.sh` makes, then:

    ./run.sh

About four minutes. No root, nothing installed, no screen, session or setting touched: each run is a
compositor of the pack's own that draws with this machine's card into a picture at 120 Hz. Close what else is
heavy, keep the machine on mains power, and leave it alone while it runs.

Send back the folder `out/`. It is not to be made public.

It is the speed trial's `--row`, with two differences: the build counts its own calls to the card and times the
parts of each pass (T1803's stamps), and windows share their shadows' pictures. Under each scene, "by part"
has the middle first picture against the middle one after it, where the two differ, and how many shadows
were made while the row moved.
