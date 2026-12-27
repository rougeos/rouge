# The looks on the image (T2213)

Four times that only a machine with a graphics card can say, on the TEST image: the launcher's first
picture with and without the kept drawing programs (T1046), an app's start to its first content (T590),
how evenly frames reach the screen under a blurred bar and behind an open menu (T061), and the menu in a
surface of its own where the image has it (T535).

The base system's coordinator runs it, on the test PC, as root, with every app closed, the screen on and
nobody at the keyboard:

    mkdir looks-run && tar -xzf looks-x86_64.tar.gz -C looks-run && cd looks-run/looks && python3 -I run.py

Under five minutes. The result is `out/result.txt`. It refuses before it touches anything when an app is
open, the screen is off or locked, or somebody else is signed in. After a run that was killed or cut off:
`python3 -I run.py restore`. What it changes is at the head of `run.py`.

`launcher_lab.py` in the pack is a copy of `../launcher_lab.py`; `app/dist/` is `app/app.tsx` built by
`kit-react build` at the commit of the image's desktop, which `commit` names.

`trial.py` tries the pack under our compositor without a screen, in a hosted job.
