# The line between two people: what the compositor and the account service say

A proposal of T2315 for [several-people.md](several-people.md), section 3 (its piece 5; piece 4 is the base's, which has
agreed to it). The compositor's half is built (T2315, `src/between.rs`), and the service's for two people who are signed
in, off in every image (T1940, `os/accounts/src/between.rs`). **(R)** is read in the source of before. **(B)** marks what
the service does otherwise than this page said before, or more exactly; it changes no line that the compositor says or
hears. The same lines are in spec 26, section 18.4, with what of them the service has not made yet; this page has the
reasons, and what a compositor does by itself at each word. Mei is in front, locked; Tom is behind, or not signed in. The
**service** is the account service.

## One connection, as today

- **It is the one for password checks,** `/run/rouge/accounts-check`, and the `check` on it stays as it is. The greeter
  says the same lines, without `check`, on one connection to `/run/rouge/greet` that it keeps. `list` and `signin` stay,
  so it may hold 6 connections (4 today, R). It opens that one once its `list` is answered, and ends it at a `ready`
  without `people`: a service of today lets go of a connection on which nothing is asked (R).
- **One that is lost** is opened again after 5 s at most (60 s today, R).
- **The compositor asks for one thing at a time,** a check or a change. Each ends with one `answer`. A check's line and
  its bytes go out in one write (R), and nothing else is written there until they are gone.
- **Whoever gives up what they asked for ends the connection,** as today, and opens the next. So a late "right" has no
  way in. Escape, a sleep and a limit do it to both. Leaving the front does it to a check and not to a change.
- **The service's three words** (`say`) come at any moment, during a check too. They are no answer to anything.
- **An answer to a word belongs to the session, not to the connection.** It may come on the next one, after `people`, as
  long as it is still true. `will_open` never does: the `open` has lapsed with its connection. Nor does a `drawn` for a
  picture that was not there yet as the connection ended. `setting_up` and `shown` do not once the session is behind
  another, and nothing but `locked` does after a sleep. `done` and `back` are for the connection that asked: where that has ended, nobody is told.
- **A pick, or the word `lock`, during a check** ends it. `change`, or `locked`, goes over the next connection.
- **What the service needs for this** [OS]: to write a word, each line whole, while that connection's thread is at a
  check; and to read `drawn`, `will_open`, `locked`, `setting_up`, `shown` and `no` while a change runs.

| Way | Why not |
| --- | --- |
| A second connection for the words and the change | Nothing says which came first, `lock` on one or `right` on the other. Two places for each session, of 32 in all (R) |
| Checks with a number, on a connection that never ends | The service would have to read while it checks, which it does not (R): up to 30 s. A late "right" would be kept out by a comparison, not by having no way in |

## The lines

Neither side says a new line before the other has said `people`. `1` is the version of this page. Version 2 is this page
and the question for an administrator (T2380, `src/administrator.rs`), whose lines are in
`test/administrator-lines.jsonl`; it is what the compositor says.

- **Tom is behind:** Mei's compositor says `change` and hears `changing`. Tom's hears `get_ready` and says `drawn`. It
  is brought forward, and says `setting_up` and `shown`. Mei's hears `done`.
- **Tom has signed in at the greeter:** his hears `open` and says `will_open`. Then as above, from "brought forward" on.

| The service says | When, and what the compositor does |
| --- | --- |
| `{"answer":"ready","people":1,"others":true}` | Today's first line, with two more fields. `others`: the service makes the changes. Without it nobody else is offered or asked for. **(B)** Where the image has changes switched off, the line is `{"answer":"ready"}` as before, and none of the words on this page is said or taken |
| `{"step":"changing","change":41}` | The `change` is taken. The field has been gone since the press, with nothing in its place, and keys are dropped but Escape. After 1.5 s it says "One moment…". A number that is not higher than all before ends the connection |
| `{"answer":"done","change":41}` | The other's first frame was shown |
| `{"answer":"back","change":41,"reason":"silent"}` | Given up after `changing`; Mei is in front, still or again. **(B)** Not where a third session has come forward meanwhile: that one is left there. `silent`: "Tom's desktop does not answer". `start` (the greeter was not ready), `sleep`, `error`, and a connection that is lost: "Cannot change now" |
| `{"answer":"busy"}` | Another change runs: "Try again in a moment.", and the field is back. **(B)** Also while a sign-in is under way. A compositor asks once and waits for the answer: what a second `change` meanwhile gets, and when, is not promised |
| `{"answer":"unavailable","reason":"memory"}` | Not begun. `memory`: section 9's sentence. `closing`: "Signing out…", with the clock. `account`, `sleep`, `error`: "Cannot change now". **(B)** `account`: nobody has that name, or it is one's own. **(B)** `memory` is said to a `signin` at the greeter, not to a `change`: a sign-in beside somebody who has a desktop needs 1.5 GiB available, so a computer with 2 GB of memory never gets a second desktop beside the first |
| `{"say":"get_ready","change":41,"picked":true}` | Before a session is brought forward. The lock program draws a new picture. `picked`: keys count right after the first frame. To the greeter also `"user":"tom"`, if somebody was chosen. Until they are in its list nobody is chosen; without `user`, or with the next change, that ends |
| `{"say":"open","change":41}` | After a sign-in at the greeter, before that session is brought forward: it opens as it comes to the front |
| `{"say":"lock","change":41}` | Be locked. What `get_ready` and `open` gave is gone. To the one in front where nobody asked (a sign-out), and to the other when a change is given up. **(B)** That one hears it before the one who asked hears `back`, also while it is in front itself. **(B)** It is said once. Where the connection ends before it is read, what those two gave ends with that, and a desktop that is open is locked as it leaves the front. So the service goes on without `locked` then |

| The compositor says | When, and what the service does |
| --- | --- |
| `{"op":"people","version":2,"shown":true}` | First on each connection, **(B)** and once: after anything else, or a second time, it is answered `unavailable`, `request`, and the connection ends. `shown`: it is in front, with a frame of its on a screen, or none is lit. For a service that has just started |
| `{"op":"change","user":"tom"}` | Locked, after a press that it saw. The service takes it only from the session that is in front by the login service. **(B)** Any other hears `unavailable`, `error`, after 1 s, whomever it asks for. Refused at once, whoever asks: one's own name, or one that no account can have (`account`), and at the greeter a `change` without `user` (`error`). By the sign-in name, as in `signin`. Without `user`: the greeter. The service chooses between Tom's locked screen and the greeter with Tom chosen. If the connection ends before that is brought forward, the change is taken back; after that it goes on, as a `signin` does (R) |
| `{"op":"drawn","change":41}` | To `get_ready`: the new picture is there, or the cover will be shown. It can be brought forward |
| `{"op":"will_open","change":41}` | To `open`: taken. Only then is the session brought forward, so that the word is not overtaken |
| `{"op":"locked","change":41}` | To `lock`: nothing of the desktop is on a lit screen |
| `{"op":"setting_up","change":41}` | It is in front and sets up the screens. Again after each screen and each new try |
| `{"op":"shown","change":41}` | Its first frame is on a screen, or no screen is lit. **(B)** It counts only once the service has brought it forward, and with nobody or a third session in front it comes to `back`, `error`. `STATUS=shown N` (T1934) stays beside it |
| `{"op":"no","change":41}` | To a word that does not fit its state: refused, nobody has to wait |

- **A field that one does not know is passed over, a line that one does not know ends the connection,** on both sides,
  as today (R). So a new line needs a higher version, and each side keeps to the lower of the two.
- **An unknown reason** is "Cannot change now". The cover shows a clock for `changing` (after 1.5 s), `busy` and `closing`, `!` for the rest. Where
  there is no field the sign stands alone in its place.
- Every line fits the limits: 256 bytes to the compositor (R), and **(B)** 256 to the service, its end included (64
  before). An account's name has 31 at most (R, `valid_name`). A longer one is nobody's: the service answers
  `unavailable`, `account`. A longer line is answered `unavailable`, `request`, and the connection ends; the first line
  on the greeter's socket ends it without an answer. No name goes into a log.

## The numbers

- The service gives them, each higher, also after a restart of its own: the microseconds since the start-up will do.
- **The compositor drops a word with a lower number than the highest it has heard,** without an answer. A higher one
  ends what `get_ready` and `open` of a lower one gave. **The service drops** any but the running change's, and what
  comes from another session than the one that is brought forward **(B)**. `locked` counts from the one that was told
  `lock`, with that lock's number, whatever runs.
- `setting_up` and `shown` carry the highest number heard. With none heard they are not said, and the service goes by
  `STATUS=shown N`.
- **`open` counts once.** It lapses at `lock`, at a sleep and with its connection, and so does `picked`. A second one
  with the same number, or one after such an end, is `no`. So is one after a `no`, and one whose change had any word
  while a sleep was near.

## Every state

"No" is refused with `no`. The row of a sleep goes before all others.

| The compositor is | Asks for somebody else | `get_ready` | `open` | `lock` |
| --- | --- | --- | --- | --- |
| In front, open | Never | No | No | Locks, as by the key; `locked` once it is shown |
| Locking, or opening | Never | No | No | Locking goes on, opening is locked at once; `locked` once it is shown |
| Locked | After a press | No | No | `locked` |
| Checking a password | After a press; ends the check | No | No | Ends the check; `locked` |
| Waiting for its `change` | Not sent again: "One moment…" | No | No | `locked`; the `change` stands |
| Behind | Never | `drawn` | `will_open`, once | `locked` at once |
| About to sleep, or asleep | Never. One that waits is given up | No | No. One that was taken lapses | Locked. It owes no answer |
| Dark, or a screen is held (T2261) | The press that lights it asks for nothing | By its row above | By its row above | The same. No dark screen is waited for. A held one is for `locked`: a monitor that comes back may still show its last frame |
| The greeter | After a press, for one who is signed in. Ends a `signin` | `drawn`, in front too | No | `locked` at once |

- **`step`, `done` and `back`** count while a `change` waits, in front or behind. Else they end the connection. Why it
  came to nothing is shown only by the one in front: behind, nobody is there to read it, and later it is long over.
- **A sleep ends a change for everyone,** as if it was given up. The one in front stays locked, with an empty field; the
  one that got ready goes back to rest, the greeter too. The service says `back`, `sleep`, before it lets the computer
  sleep. After the wake nobody is brought forward but by a new press.
- **If the one in front ends** while the other gets ready, the greeter comes, and not the other one.
- **Brought to the front without `picked`** (Mei again, the greeter after a session's end), a screen has no field and
  takes no key until a press on it or Escape. One that is brought back gets no `get_ready`, and is not waited for. A
  person's compositor that starts in front, after a crash, takes keys. A greeter waits for `get_ready`, which the
  service says on its first `people`, whoever started it: with `picked` if nobody is signed in, or if it was picked. It
  waits 2 s at most, so this is no promise that it never takes a key before that word.
- **A greeter in front that hears no `get_ready`** takes keys 2 s after its own `people`, or after its list where nobody
  answers the other connection: nobody else's screen can be meant. One that comes after that empties the field and says
  who is picked, as always. The 2 s are not begun anew by a connection that is lost.
- **A greeter that is in front as it is picked** takes keys once what is seen is new: the lock program's next picture, or
  the cover with who was picked, which comes after 1 s if the program does not draw. `drawn` is said then.
- **A press counts only while keys do.** Else one on the lock program does nothing but bring the field. One from before a
  sleep, or before another session was in front, is over, and so is a menu.

## The limits

| From, to | Limit | Whose clock | Past it |
| --- | --- | --- | --- |
| The press, to `changing` or an answer, with a new connection if one is needed | 1 s | Compositor in front | It ends the connection: "Cannot change now" |
| `changing`, to "One moment…" | 1.5 s | Compositor in front | The sign, on the cover and by the lock program |
| `changing`, to `done` or `back`, as long as it is in front, and anew when it is again | 15 s | Compositor in front | The same. The service takes the change back |
| `get_ready`, to the lock program's picture | 1.5 s | Compositor behind | `drawn`, with the cover |
| `drawn`, to the front | 15 s | Compositor behind | It rests again, and `picked` has lapsed. If it comes to the front later, its old picture is not shown |
| **(B)** `change`, to the switch: all that comes before it (not from `changing`) | 12 s | Service | `back`. So the service's end comes before the 15 s |
| `get_ready`, to `drawn` | 2 s | Service | Not brought forward at all: `back`, `silent` |
| The greeter's start, to its `drawn` | 10 s | Service | `back`, `start`. **(B)** One that was started for the change has until the end of these 10 s, not 2 s from its `get_ready` |
| A greeter's `people`, in front, to `get_ready` | 2 s | Greeter | It takes keys |
| `open`, to `will_open` | 1 s | Service | Brought forward all the same. At worst the password is asked again |
| Brought forward, to `setting_up` | 3 s | Service | The one before is brought back: `back`, `silent` |
| `setting_up`, to the next one or `shown` | 10 s | Service | The same |
| **(B)** Brought forward, to `shown`: all the `setting_up`s together | 60 s; 20 s after a `signin` | Service | The same; after a `signin` it has failed |
| **(B)** Brought forward, and its session ends | 0.1 s | Service | The same, with `error` |
| **(B)** A change given up once the switch was asked for, to `back` | 2 s, and 2 s more for the switch back | Service | The switch may still be on its way: the service waits for it and undoes it. `back` is said once Mei is in front, or at the end of this. After a crash she is brought back with her new session. Where she has none any more, the greeter comes, within 10 s |
| **(B)** `showing` of a `signin`, to its answer | 63 s | Greeter | It says that the sign-in failed. Where systemd or the login service hang to their own limits, the service can take a few seconds longer: it then takes the sign-in back after that word |
| **(B)** A line of the service's, to its being taken | 1 s | Service | It ends the connection |
| `lock`, to `locked` (the move takes 1.2 s), at a sign-out. **(B)** For a change that is given up it is not waited for | 3 s | Service | It goes on, also where the connection ends instead: leaving the front locks in any case (R) |

## With only one new half

- **A service of today, a new compositor:** no `people` in `ready`. It says none of this, offers nobody else, and takes
  keys as today.
- **A new service, a compositor of today:** it passes over the field (R) and never says `people`. The service says no
  word to it and goes by `STATUS=shown N` with 3 s. One that has not said `people` 2 s after its unit's READY counts as
  such. Ours says it as soon as it hears `ready`, which is before READY where the service answers at once. One started
  with `--start open` never does: leaving the front does not lock it (R).
- **The permission file** is written at a session's start where changes are switched off. The first word with a number
  ends it, so a session opens by one of the two and never twice. **(B)** Where they are switched on it is not written: a
  desktop that never says `people` asks for the password once more.
- **Its reader stays until no image is without the change between people** (T2507). The service's half has a switch,
  and with that off the file is still what opens a desktop after a sign-in. So both halves on `main` are not enough
  to take `Permit` from the compositor: first the switch is on in every image, or gone.

## What this leaves open

- **A known limit (B):** where the other is signed out in the seconds after a switch, the greeter comes in place of the
  locked screen of the one who asked. Their desktop stays open and locked behind it, and they pick themselves there.
- **A known limit (B):** where the service ends in the seconds after a switch and the other's desktop hangs before its
  first frame, the screen stays black: nobody brings back the one who asked.
- **Where a person's locked screen has the others' names and pictures from** (T2316): a file beside the service's list,
  as the base has it. [OS]
- **The greeter's `list` and `signin`** get their client in the compositor with T2326.
