# T1729: the compositor with and without the library's fences

Two builds from one tree: `old` draws with fences and waits, `new` without. Unpack, then:

    ./run.sh

About eight minutes. No root, nothing installed, no screen, session or setting touched: each run is
a compositor of the pack's own that draws with this machine's card into a picture at 120 Hz. Close
what else is heavy, keep the machine on mains power, and leave it alone while it runs.

Send back the folder `out/`. It is not to be made public.

- `report.txt`: for each scene (windows, blurs, screen width) and each build, the compositor's own
  time of a pass, up to handing it to the card (middle, 99 of 100, longest; the card's work after it
  is in the next line's "to the card's fence"), the passes over three times the middle one and how many passes
  apart they came, CPU a pass, and the card's own time where it tells it.
- `*-old.png`, `*-new.png`: the last picture of each. The report says whether they are the same.
- A scene that could not be measured is named as `NOT MEASURED`.

The card's time is read in runs of its own, since its timer hands work to the card too.
