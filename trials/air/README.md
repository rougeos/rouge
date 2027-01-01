# The apps batch on an installed computer

Checks the first-party apps of images 40 to 42 on a real computer, over ssh, in an account made for tests.
It gives input through devices of its own (uinput), so it acts on whatever is in front: before every
press and key it asks whether the test account's session is in front and unlocked, and stops if it
is not or if nothing answers. Nothing plays a sound, and no setting of the computer is changed.

## What must be there before

- A TEST image (the session's compositor needs its control socket), python3 and root over ssh with a
  key. The computer is on the network: parts b and d download (and h, run without b).
- Two files, made by whoever owns the computer:
  - `/run/rouge-apps-test-account`: root's, not writable by others, the account's name (`qa`) and a
    newline;
  - `/run/rouge-apps-test-password`: root's, mode 0600, a random password. It is read there and
    never brought back or printed.
- Nobody else has a session with a screen: no other account is signed in.
- One screen, a US keyboard layout. Any size and scale; either shortcut key.
- The account `qa` is made by `account-open` where it is not there yet (administrator, at most 32 GB).
  The environment checks want an account made for this run: a second first environment is not made
  in the same sign-in.

## The command

From a computer with this folder, with `AIR_HOST` and `AIR_KEY` set:

    python3 -B trials/air/run.py --account qa all

`all` is `account-open a b f c d e h clean`. The sleep check is not in it (below). Parts can be named
one by one.

| Part | What it does | About |
| --- | --- | --- |
| account-open | makes, signs in and shows the account's session | 10 s |
| a | each app starts: time to a window, memory, journal, crash, Quit | 140 s |
| b | Developer Mode, the environment's download, Terminal: shell, tabs, menus, size | 80 s and the download |
| f | Task Manager's figures, Quit and Force Quit of Notes | 30 s |
| c | Files: Trash and Undo, windows after Quit, Open Folder from the dock | 100 s |
| d | Notes takes typing; Software installs, opens and removes Pixelorama | 90 s |
| e | Settings against the system: battery, Wi-Fi, Bluetooth, sound outputs, environments, Back | 90 s |
| h | Preview (PNG, JPEG, a PDF of three pages, damaged files, two windows); Cosmos; ten quick picks in Task Manager; Developer Mode off under an open shell, and on again | 5 min, the download included |
| clean | takes away what the parts made and lists what is left | 5 s |
| account-close | signs the account out and wipes it | 5 s |

The times are a virtual machine's. A part has its own time limit.

A computer with no battery, Wi-Fi, Bluetooth or sound output gets `SKIP` with the reason.

Known on image 40, as failures: Software ignores Quit by keys (T3035) and Files opens one window
after Quit (T3033), both until image 41. From image 42, Open Folder on a dock card works by Return
(T3048), and after Quit the front window and a folder asked for are in front (T3033, T3057); before
it those lines fail.
Task Manager drops a selection made just after an app's start and says nothing (T3067, known until
desktop 93).

Part h needs Preview (image 40 on) and, for Command-Q there, image 41. Files opens documents from
image 42; before that h opens them from the dock's Downloads card and says so (`SKIP`). Its ten
quick picks must all stay from desktop 93 on. Its two pages for Cosmos are served to the computer
itself (127.0.0.1:8767) by a unit of the test account, and a name that cannot resolve stands for no
network: the computer's network is never touched. Task Manager's rows are pressed
where a fresh read puts them, and judged by the name of the row that is then selected. No line holds the name of a network or of a Bluetooth device; pictures can show one.

### Sleep

    python3 -B trials/air/run.py --account qa account-open sleep clean

`sleep` leaves Terminal running a command, and Files and Notes open, and prints `READY FOR SLEEP`.
Nothing here makes the computer sleep: whoever owns it does, wakes it, and then makes the file the
line names (`--go FILE` to choose it) or presses Return, within ten minutes. The second half waits
for the computer to answer, opens the test account's own lock with its password where the wake left
it (no other account's: it stops there), and checks the windows with their sizes and places, the
command and its time, the note's words, Files, typing, the network and the clock.

With `--sleep-by login` (the sleep is asked of the login service, `systemctl suspend`), a screen that
is not locked after the wake is a failure (T2204). Without it, how the screen stood is only said: a
sleep written straight to the kernel passes the login service by.

## Stopping it by hand

Any of these ends the run, releases every key and takes the input devices away:

- Control-C where `run.py` runs (or a lost connection);
- locking the screen, or bringing another session or a console in front, on the computer;
- over ssh as root: `pkill -f /run/rouge-air/code/main.py`.

After a stop no further part starts. `clean` gives no input and can always be run.

## Where the results are

On the computer that runs `run.py`, in `build/air/<time>/` of the checkout (or `--out DIR`):
`run.log` with every line, and the pictures of the test account's session as they are taken. A line
is `CHECK pass|FAIL|SKIP name | detail`, a part ends with `PART name | counts`, the run with a
`RESULT` line for each part. Exit status 0: all held; 1: a check failed; 3: stopped.

## What is left behind

After `clean`: the account `qa` with its apps' empty data, until `account-close` (which wipes it; the
last administrator of a computer is never wiped, and that is a `SKIP`). The two files under `/run`
stay until their owner removes them or the computer restarts. `/run/rouge-air` is removed after a run
that ran `clean` and was not stopped.
