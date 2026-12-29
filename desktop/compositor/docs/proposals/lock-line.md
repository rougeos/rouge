# The line to the program that draws the locked screen: lines for section 4

A proposal of T2218 for [lock-and-sign-in.md](lock-and-sign-in.md), section 4. The code is
`src/lock_program.rs`, its check the step `lock_line`. When this is settled its text moves there and
this file goes.

## What it is

- The piece whose file says `lock = yes`. One has it: a second that asks is not started. It has no
  `feed`, keeps no space, and the session does not wait for it to be ready.
- It inherits a socket, named in `ROUGE_SHELL_LOCK`. Each line is one JSON object.
- No program that it starts has that socket: its launcher marks it close-on-exec before the program runs, takes the
  variable away, and closes the socket where it cannot be marked.
- It draws one layer surface an output, of the output's size. The compositor keeps them apart from
  the desktop's: they have no zone, no keyboard and no place among the windows. Every popup of its is
  dismissed, and a window of its ends it.
- While nobody is to see it, as the screen is open or it is put aside, its frames come once a second,
  as a hidden window's do. It has every frame in the first second after it is told something, for its
  resting picture, and until its first answer.
- Of the compositor's globals it is offered only what it needs to draw and to have the pointer:
  no clipboard, no idle notices, nothing of other apps.

## What it is told

First `{"lock":1}`, the version. Then the whole state each time it changes, with a number:

```json
{"n":7,"stage":"locked","rests":false,"moves":true,"screens":["eDP-1","HDMI-A-1"],"typed":4,"caps":false,"layout":"English (US)","check":"ready","until":null,"keys":0}
```

| Word | Meaning |
| --- | --- |
| `stage` | `open`, `locking`, `locked`, `opening` |
| `rests` | Draw the finished picture without the time, then nothing |
| `moves` | The screen comes and goes with a move: what is in the picture grows and blurs as the screen opens, and comes back as it locks (T2220). False with reduced motion and without a graphics card: then it stays in its place. Either way the compositor fades the whole picture over the desktop, so it is always drawn whole |
| `screens` | The outputs, each to have a surface: first the one that has the time and the person |
| `typed` | How many characters, 13 at most: as many as the field shows |
| `caps` | Caps Lock. Both this and the layout stay as they were while the screen opens: the keys are the apps' then |
| `layout` | What the keyboard types with now, by its name in the keyboard's data |
| `check` | `ready`, `checking`, `wrong`, `wait`, `cannot`. `wait` with no `until`: the service is still busy with another check |
| `until` | When the next password can be tried, in seconds since the machine started, sleeps included. It needs no line for each second, nor for its end: a time that is past is a wait that is over |
| `keys` | How many of the keys below it was told of so far. Nothing is drawn for it |
| `reader` | Whether the screen reader is on (Command-F5, Command-Option-S). Not there where the compositor has no such keys. Nothing is drawn for it |
| `password_set` | Only beside `wrong`, and only where the account service said it: how the password that counts now was set, as it is in [specs/34](../../../../specs/34-session.md), section 2.1. `what`, `time` in seconds since 1970, and `by` (`name`, `display_name`) for an administrator's. It goes with its sign: at the next key, or as somebody else is chosen (T2499) |

Where the account service knows of a change between people, a locked state has four more (T2315;
[between-people-line.md](between-people-line.md)):

| Word | Meaning |
| --- | --- |
| `field` | False: there is no field, and no key counts. Nobody picked this screen, and a press on it or Escape brings the field; or another person is asked for; or, at the sign-in screen, the chosen one is signed in, and Return brings their own locked screen |
| `others` | Somebody else can be asked for, with `choose`. Where it is false nothing of that is shown |
| `change` | Somebody is asked for, and their screen is not there yet. `check` is `ready` at first, and nothing is shown in the field's place. 1.5 s after the service has begun it is `wait`: "One moment…" |
| `why` | Beside `cannot`, of a change that came to nothing: `silent` ("Tom's desktop does not answer", or "The sign-in screen does not answer" where nobody was named), `memory`, and else "Cannot change now". Null for a password. Beside `wait` it is `closing` (they are being signed out), or null: another change runs, or another check. "Try again in a moment" is said for both |

At the sign-in screen, and only there, a state has four more (T2326):

| Word | Meaning |
| --- | --- |
| `people` | Everyone with an account, in the list's order: `user` (the sign-in name), `name` (the full name, or null), `state` as the account service says it (`active`: signed in, with a desktop that can be brought forward; `closing`: just being signed out; **any other, one that is not known too: they sign in with their password**, so that a new word needs no new screen first. `open` is one: the folder is open, with no desktop to bring forward, T2507), `unsaved` (the last sign-out could not save everything) |
| `chosen` | The `user` whose password the field takes. Null: nobody, and then there is no field: there is nobody at all, or, for 2 s at most, who was picked on the screen before is not in the list yet. There is none either while everyone is `closing`, but for a sign-in that runs |
| `step` | Of a sign-in that runs, once the service has said it: `checking`, `starting` (the password was right, the desktop starts), `showing`. Else null |
| `why` | Of a sign-in too. Beside `cannot` and `wait`, where there is a reason: the service's (`memory`, `space`, `closing`, `image`, `repair`, `account`, `error`, `request`), or `desktop` for one that did not start. Else null |

`check` keeps its five words there.

**The whole list is in each state,** and each key that is typed makes one. An ordinary name takes some 100 bytes, so a
hundred people make a state of 10 KB, and the thousand that a computer can have make 100 KB. The longest names there can
be make 1.2 MB. The compositor waits for nothing here: what the program's socket does not take at once ends the program,
and the cover has the screen. The socket holds some 200 KB with the kernel's own setting (calculated, not measured). So
the program reads each state as it comes, before it draws, and takes only the newest.

While the screen is open, nothing that is typed is in it, so typing in an app sends no line.

Two more lines come while it has a menu: `{"key":"down"}` (also `up`, `left`, `right`, `tab`,
`backtab`, `return`) and `{"menu":"closed"}`. A `return` ends the menu, and `closed` follows it: no menu
needs a second one, and at worst one Return is lost to a menu that nobody sees. After each key comes a state with
one more in `keys`, which is answered as any other: so a program that hangs with a menu is seen to.

**A menu, the bar and a question are closed** as a password is checked, as somebody else is asked for, and before the
screen goes dark. So the key that lights it again finds nothing open.

**Tab goes from the password's field to the bar** (T2219). The program is told of that Tab, or `backtab`, and
from there on of the same keys as in a menu, until `{"bar":"closed"}`:

- The first character that is typed is the password's, as if nothing had been, and closes the bar. So the Return
  after it is the password's too.
- Escape goes back to the field, and empties nothing. So does a press of the pointer, a sleep, another person's session, and
  the cover in the program's place.
- Return in the bar, or on something in a menu, counts as a press on the program, for one word (below), wherever
  the pointer is.
- A menu that was opened from the bar: Escape goes back to the bar, and Return on something in it closes both.

After a key for the volume, the screen's light or the keyboard's, one line says how that stands, for the
pill (T2219): `{"level":"volume","at":4375,"muted":false}`, also `"brightness"` and `"keyboard"`, in hundredths
of a percent.

- It is an event and no state: it is not answered, and one that is lost is not told again.
- The desktop's program acts on the key, and says what it made of it. The compositor passes that on within 1 s
  of such a key, for that level, four times a key at most. So nobody is told of a volume that an app changed, but
  for one that changes within that second.
- The key counts only where it was pressed on this locked screen while it was lit, and not after a sleep, another
  person's session, an unlock, or the cover.
- None comes while the program rests or the cover is seen in its place. The key does what it does all the same.

**What was started here without the password** (T2219, `leave.rs`) is in the state while it stands, as `leave`:
`{"what":"restart","is":"asks","closed":false}`. `what` is one of the whole list, `sleep`, `restart` and `shutDown`.

| `is` | Meaning |
| --- | --- |
| `asks` | The question, before a restart or a shutdown: open apps will be closed. The program shows it with its two buttons, and has the keys as in a menu once it has said that it has drawn it: those keys are nobody's before that. It is over with `answer`, Escape, a character that is typed, 10 s without a key of its own, a menu that opens, a check, a dark screen, a sleep, another session, the way in, and the cover |
| `goes` | The desktop's program does it |
| `work` | It came to nothing, as an app has work under way or did not close: the person is to unlock first |
| `people` | It came to nothing, as others are signed in |
| `failed` | It came to nothing |

The last three stand until the next key, or for 10 s. `closed` says that apps were asked to close before that. No
name and no number of anything is told.

**At the sign-in screen** (T2455) there is `restart` and `shutDown` alone, and the compositor asks the leave service
itself, as there is no desktop (`leave_service.rs`):

- The question is the same, with no apps to speak of.
- `goes` is from yes on. As soon as the call itself is out, no key and no press counts, also those on the program.
- `begun`: the computer goes, and nobody can take that back. The program shows the time and what happens, and no
  field, nobody and no bar. It ends with `failed`, by the service's word or after 35 s, a sleep among them.
- `people` has two more with it: `"people":["tom"],"others":1`. Those are the ones who are signed in and on this
  screen, by the sign-in name, each once and ten at most, and how many others there are. Somebody who leaves the
  screen's list while that stands is one of the others from then on.
- `held`: the system has to finish something first. What and whose is not told.

`join` is there after a saved network was chosen here: `goes` while the desktop's program joins it, for 100 s at most,
and `failed` until the next key, or for 10 s. Nothing says which network, and nothing is said of one that was joined.

`layouts` is there for a person with several keyboard layouts (T2485), in every state but one with a question for
an administrator, at rest too:
`{"names":["English (US)","French"],"on":1}`. The account's own is the first, and `on` is the place of the one that is
typed with, whose name `layout` has too. No typing method is among them. (Where the keyboard could be given none of
these, the one that it has is the last, and choosing it does nothing.)

**A question for an administrator** (T2380, `administrator.rs`) is in the state while it stands, as `question`. The
stage is `open` then, and the state's own words are at rest:

```json
{"number":"8123456789","screen":"eDP-1","what":"restart","thing":null,
 "people":[{"name":"Marie","user":"marie","own":false}],"more":0,
 "by":[{"name":"Paul","user":"paul","own":false}],"moreBy":0,"chosen":0,
 "typed":3,"caps":false,"check":"ready","until":null,"why":null,
 "layouts":{"names":["English (US)","French"],"on":0}}
```

- `what` is `restart`, `shutDown`, `forgetNetwork`, `forgetDevice` or `appData`; `thing` is the network's or the
  device's name. `chosen` is a place in `by`.
- `check`, `until` and `why` are as the lock's own, but for the service's reasons in `why`
  (`../../test/administrator-lines.jsonl`).
- `layouts` is as the state's own, which is not there meanwhile; `null` for a person with one alone. It begins with the
  account's own, and Control-Space goes to the next, as on the locked screen. They are those of the person in front,
  whose keyboard it is, whoever's password is wanted: an administrator who types with another reads its name there.
- It is drawn on a surface of its own, on the output that `screen` names. The last part of its namespace is
  `question`, and the compositor dims what is behind it.
- Its answer is that of the state. The person's input is the question's from then on, and counts 0.5 s after the
  picture is on the screen.
- A menu, the bar and `return` are as on the locked screen; the bar's stops are its buttons.

## What it says

| Line | Counts |
| --- | --- |
| `{"drawn":7}` | Its pictures of state 7 are committed, on every output |
| `{"submit":"now"}` | Return. After a press on it, once for each press, and not with an empty field, but for somebody who is signed in |
| `{"choose":"tom"}` | At the sign-in screen: this person is chosen, by the sign-in name. After a press on it, once for each press, and only one of `people`. It empties the field and gives up a sign-in that runs. **On a person's own locked screen**, with `others`: the service is asked to bring that person forward. It empties the field and ends a check. Null is somebody else, who is then picked at the sign-in screen. While `change` is true it counts nowhere |
| `{"menu":"open"}`, `{"menu":"closed"}` | `open` after a press on it, once for each press; else, and while it rests or a password is checked, it is answered with `closed`. After one that comes while it rests it is told a state anew, and is at rest once it has drawn that: the menu may be on the picture before |
| `{"start":"restart"}` | One of the list above. After a press on it, once for each press, and not while a password is checked, or somebody signs in. At the sign-in screen there is no `sleep`. Sleep goes on at once, and the others have the question first |
| `{"join":"7f3a90c2"}` | A saved network, by the network service's id for it: 1 to 64 letters and digits, and anything else ends the program. As `start`, and 5 s after the last one at the earliest. (One with no password is joined only while the computer is on no network: lock-and-sign-in.md, section 8) |
| `{"layout":0}` | The keyboard layout to type with, by its place in the state's `layouts`; one that is not there does nothing, and none does before a state with these `layouts` is drawn. As `start`. It holds until the way in, a sleep or another session, or until the cover is seen on the main screen |
| `{"answer":"yes"}`, `{"answer":"no"}` | To that question. `yes` after a press on it that began when the question was drawn |
| `{"by":1}` | At a question for an administrator: whose password it wants, by the place in `by`. After a press on it, and not while a password is checked. It empties the field. There `submit` and `{"answer":"no"}` count after a press too, and `yes` is no word of it |
| `{"bar":"closed"}` | Tab went past the bar's last stop, or `backtab` before its first: the keys are the field's again. It is not answered |

A press is one of the first button. It counts once. Only one that opened a menu
counts once more as it is let go: the menu opens under a held button, and the item that it is let go over is chosen.
That is so too where it is let go before the menu has said that it is open. It opens no other menu then, and is no
`submit`. Return has no such second time.
It is good for 1 s, counted again from its release, and until the next key, and for
`submit` only while Return does what it did as it was pressed: the same person is chosen, and there is a field as there
was. It is over at a sleep and as another
session comes to the front, and so is a menu (`closed`). While no key counts, a press only brings the field, where
nobody picked this screen, and nothing that needs a press counts. None of these words counts
while the cover is seen instead of the program, and a press on it is over as the cover comes: a button
held on it is let go for it. Any other line, a line with no end, or a `drawn` of a state not told yet
ends the program.

## The first locked frame

The program draws its locked picture, without the time, while the screen is still open, and says so.
So the lock's first frame has the approved picture and the cover does not flash before it. A
picture drawn before the screen was open last is never shown: until the new one is said to be drawn,
the cover is.

With `moves`, the picture at rest while the screen is open is the first one of the move that locks it: grown
and blurred. (Without, it is the locked screen's own.) Where the screen then locks with no move (a sleep, another session in front, dark screens), that one
is not shown either: the cover is, until the program has said that it has drawn itself in its place. A sleep
and the dark wait for it as for any picture at rest, 0.3 s at most.

## A sleep

- "Seen" stays the compositor's own word: nothing of the desktop is on a lit screen.
- The program is told to rest at once. The line on the sleep goes when what is on each screen is its
  resting picture or the cover.
- After 0.3 s without that, the cover is put on the screen and the line goes. The cover stays until
  the sleep is over, whatever the program answers. The limit of 2 s for a screen that takes no frame
  stays as it is.
- It rests until the sleep is over, also where the person does something in between: the key for the
  sleep is let go after the word of it.
- So the picture that a sleep leaves, which is the first thing seen at the wake, never has an old
  time on it.
- **The screens go dark** (T2205) the same way: the program is told to rest as it is due, and it is
  dark once what is on each screen may stay there, or after 0.3 s with the cover. It rests while they
  are dark, so a sleep that comes then waits for nothing. It is told again as they are lit.
- The click that lights them is not the program's. A key that does is typed, as at the cover.
- **Another person's session is in front** (T2315): it rests as well. Shortly before this one comes to the front it is told
  a state with `rests` false, still behind. It has 1.5 s to draw that and to say so; else the cover comes to the front. If nobody is brought forward within 15 s it
  is told to rest again.

## When it fails

As the page's table has it, with these numbers:

- **It hangs:** the cover once a state has not been drawn 1 s after it was told, ended after 5 s.
  Answers to older states do not make it younger. Nobody looks while the screen is open or another
  session is in front, and it is asked for an answer with the next state.
- **It is behind with a choice:** at the sign-in screen, where another person is chosen and a character is typed before it
  has drawn who, the cover at once, until it has. So a password is never typed under the name of another.
- **It has just started:** 30 s instead of 5 s until its first answer. The cover is there meanwhile.
- **It does not read:** a line that its socket does not take whole ends it.
- **Escape three times** within 2 s shows the cover until the next lock.

## What this leaves open

- A program that stands still while nothing is sent to it is noticed only at the next state: a typed
  character, a sleep. Until then its clock may be old.
- A menu's letters: one that is typed goes to the password, so a menu has no type to select.
