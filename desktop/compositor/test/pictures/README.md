# What the windows' pictures cost at a shutdown

A trial (T426, step 6), nothing of it is for `main`. The desktop has one second as the computer
shuts down. This reads how much of it the pictures of 1, 5 and 20 windows take: the copy out of the
graphics card, the packing, the writing with its sync, and all of it together as it would be built.

Unpack the pack that `job.sh` makes, and as the person who is signed in:

    ./run.sh

About three minutes. No root, nothing installed; no screen, session or setting is touched. It draws
with this machine's card into pictures of its own, and writes into a folder of its own in the person's
cache folder, at most 100 MB at a time and about 2 GB in all, and removes it at the end. Close what else is heavy, and keep the
machine on mains power.

Send back `out/report.txt`, by message only. It names the card and the processor, and no person,
path or serial number.

Each line has the first round, the middle one and the worst, in milliseconds. The first counts most,
since a shutdown has only one. Every round comes after a moment of rest, so that the card and the
processor have gone slow again as they would have.
