# The lock screen and the sign-in screen

Design for task T1276. Nothing here is built. The look is settled and not open:
[kit/design/lock-screen.md](../../../../kit/design/lock-screen.md), section 4, "D, as the owner settled it". This page
says what stands behind it.

Claims are marked **(R)** read in our source or specs, **(M)** measured, where is said, **(D)** read in public
documentation (Sources), **(E)** an estimate or a judgment. What has no mark is proposed here. **[OS]** marks what the
base system's side builds or has told us, agreed with its coordinator on 2026-12-24.

## 1. In short

- **Locked is a state of the compositor.** The program that draws the lock screen cannot unlock it, and the screen is as
  locked without it: a plain color, dots for the password, and the password still works.
- **The compositor takes the password itself,** in memory that it zeroes. The drawing program is told how many dots to
  draw, never what was typed. JavaScript never has the text.
- **One program draws both screens.** Before a sign-in it runs under a compositor of its own, as a system user that can
  do nothing else; in a session it runs under the person's compositor.
- **Every compositor starts locked.** Only the first one of a session may open by itself, once, because the sign-in has
  just happened. After a crash the password is asked for.
- **The compositor becomes the main program of the session's own system unit,** which the person's files cannot change.
  Today it is a unit of the person's own service manager. [OS]
- **The next picture is ready before the last one goes,** at a sign-in and at a sign-out, so no black and no text
  console is seen in between. A trial shows that the change itself works, and that our compositor must first learn to
  get ready behind another session (section 3).
- **The account service gets one new request,** "is this my password?", which opens nothing, over a connection that only
  the compositor has. One count of wrong ones serves signing in and unlocking. [OS]
- **Several people can be signed in at once in the first version** ([D252](../../../../decisions/D252-a-second-person-signs-in-beside-the-first.md)).
  This page was written for one at a time. What changes is in [several-people.md](several-people.md).
- **The owner has answered the five questions** (section 13).

Words used below: the **cover** is what the compositor draws by itself while locked. The **lock program** is the program
that draws the approved look. The **greeter** is the session before anyone has signed in.

## 2. What exists

| Part | Today |
| --- | --- |
| The compositor | No lock (R, `src/feed.rs`). Rules for one are written in several places: the feed says no window is focused, no token given before the lock is good after it ([activation.md](../activation.md)), and [several-screens.md](several-screens.md) section 7 |
| The drawing | A prototype over invented people, `kit/apps/prototypes/lock-screen/` (R) |
| The account service | Its socket is root's only. It opens a folder with a password, and has no request that only checks one: `signin` on an open folder checks without opening, on a closed one it opens (R, `os/accounts/src/own.rs`) |
| The session | `rouge-session@USER.service` on virtual terminal 8, started by root, in the test image only (R, spec 34) |
| The sign-in screen | Not built. Spec 34 section 6 weighs three ways and leans to a greeter session |
| Leaving | A service that signs out, restarts and shuts down is written and not on `main` yet (R, T878) |
| The product image | Has no desktop at all yet [OS]. Everything here is built in the test and development images first |
| Sleep | The rule that the lock is on the screen before the machine sleeps is written (spec 22 section 5.5). The compositor does not listen for sleep yet (R, spec 02) |

**What a program of the same person can do** decides much of this page. A program outside a sandbox runs as the person
does, and the base system cannot tell it from the desktop's own programs by that (R, `os/peer`). It is decided that
nothing but the system's own runs outside a sandbox (D413), and that is not enforced yet. So the design does not lean on
it: such a program may be a nuisance here, but gets neither the password nor an open screen.

## 3. The sign-in screen

**The choice: a session of its own,** option A of spec 34 section 6.

- **Who and where.** A system user, `rouge-greeter`, with no folder of a person's and no rights but one: to ask the
  helper below. `rouge-greeter.service` gives it a session of class `greeter` on terminal 1. [OS]
- **What runs in it.** The same compositor binary, which knows it by its session's class: it starts locked and has no
  way to open; starts the lock program and nothing else; has no socket for other programs, no X11, no launcher and no
  control socket.
- **The helper.** A small root program behind a socket that only `rouge-greeter` can open. It stays, and takes one
  sign-in at a time. It signs the person in, starts their session, watches the handover below and passes back what
  happens. It also passes on the list of accounts, less what the screen has no use for (who is an administrator). [OS]
- **It speaks to the account service directly, not through PAM's `auth`.** Our PAM service calls a program that can only
  answer yes or no (R, `/etc/pam.d/rouge-signin`), so a full disk, a damaged folder and a wrong password would look the
  same. The session itself is still opened through PAM, as today.

**What starts it** [OS]: systemd, once the account service answers; a sign-out; a session that ends in any other way, a
crash past its limit included. After a crash of its own it is back at once, and then after pauses that grow to 10 s. It
ends by itself after each sign-in and once a locked screen has come to the front, and does not start at a restart or a
shutdown.

**If its lock program fails twice quickly,** it is started again in a plain form: no moving scene, drawn without the
graphics card. The cover alone is enough to unlock, but not to sign in, where a person has to be chosen.

**What was rejected**

| Way | Why not |
| --- | --- |
| The person's compositor draws the sign-in screen and stays (B) | A process cannot become another user, so the compositor would have to be root |
| A ready-made sign-in daemon (C) | One more root program that the greeter can reach, and it starts sessions in its own way instead of ours |
| No compositor: the lock program on a bare screen | A second way to drive the screen, the keyboard and the pointer, for one program |
| A program of ours in each session as the compositor's parent, instead of the unit below | More code for the same safety |

**Cost:** a second compositor and a second lock program in memory for a few seconds at each change; how much is not
known (section 10). The greeter keeps no compiled drawing programs on the disk, which are worth 0.3 s to the desktop's
program (M, T1046): step 8 measures it here before that is changed. [OS]

### The session's unit runs the compositor [OS]

`rouge-session@USER.service`, a system unit, runs the compositor itself, as the person, in a login session that PAM
opens. systemd goes on starting it again, three times a minute at most, and waiting for its READY. Today the compositor
is a unit of the person's own service manager (R), and what is handed over through that manager reaches whatever the
person's files make of the unit. The greeter is such a unit too, with another user and `--greeter`. It is tried on the
test PC first (T1317), and spec 34 changes with it (T1306).

| What it asks for | Whose |
| --- | --- |
| After a crash the login session is a new one with a new id. The folder, the person's service manager and their apps stay as they are, over three slow starts too | [OS]. Nothing of ours keeps the id over a crash (R) |
| The sign-in screen comes forward only when no other start follows | [OS] |
| What the shell's programs are given comes from the unit and PAM: the language, the time zone, the base folders, the bus (R, `src/shell.rs`, the list) | [OS] |
| No option on the unit that gives it a view of the files of its own: an app compares its caller's with its own before it takes a launch | [OS] |
| The desktop's priority over apps, set where it holds: PAM moves the program into the session's scope, out of the unit's settings | [OS] |
| At a session's end SIGHUP comes together with SIGTERM: it is taken and dropped. Today it counts as a crash (R) | Ours, step 1a |
| The session's id goes into the manager's environment beside `WAYLAND_DISPLAY` | Ours, step 1a |
| The folder for the places of windows is made by the compositor itself | Ours, T426 |

### The handover, without a black screen

**What a trial shows** (step 0, [handover-trial.py](../../test/handover/handover-trial.py); M, on two cards without a
screen on a hosted runner, then on a real card):

- **The change itself is clean, on all three.** The login service takes the card from one compositor and gives it to the
  other within a few milliseconds. The old picture stays until the new one's first frame, and no refresh showed anything
  else. That frame came 6 to 24 ms after the order on the runner, and later on the real card. The wait there was the
  opening of the input devices, which came before the first frame. Now it comes after it (T1324).
- **Our compositor did not get ready behind another session, and has learned it** (step 1a, T1324). At its start it made
  the screen's buffers and asked the card to test its first setting. The card refuses whoever is not in front, the real
  one already at the buffers, and the compositor ended. Now it opens the card, reads what screen there is, makes its
  renderer and its socket, and sets up the screen only when it comes to the front. Its input devices are taken then
  too: those opened behind are dead (E). The real card lets it make its renderer behind (M).
- **If the new one dies at the change, nobody goes back.** Its terminal stays in front with a text console.
- **If the old one ends before the new one's first frame,** the screen shows nothing for a moment: 41 ms on the runner's
  card, longer on the real one. So the greeter ends only after that frame.

**At a sign-in.** The limits of 10 s and 3 s are the helper's. [OS]

| | What happens | Limit | Past it the person sees |
| --- | --- | --- | --- |
| 1 | The password is right, and the folder is opened. The greeter goes on drawing "Checking…" and its background | The service's own answer | Its reason, in words |
| 2 | The session starts behind, on a terminal of its own. Its lock program is given the moment the greeter's background began, and draws the same picture | 2 s from its start | The cover instead, and later a plain fade |
| 3 | The compositor says that it is ready | 10 s from the open folder | "The desktop did not start", in the greeter, which never left. The session is ended |
| 4 | The helper brings the session to the front by its id. The first frame is shown, and the compositor says so | 3 s | The same: the session is ended and the greeter comes back to the front |
| 5 | The greeter ends. The approved move into the desktop plays, in one compositor, the same move as at any unlock | | |

- **Terminals:** the greeter has 1. A session gets the first free one from 8 on, so a second person can sign in while the
  first is still being signed out. [OS]
- **The background can go on where the other one is,** because it is a function of the time alone (R,
  `kit/docs/scenes.md`). A program counts that time from its own first scene today (R): taking the moment from outside
  is new.
- **Not proven:** that the two pictures match. They need the same resolution and scale. A person who has chosen others
  sees one change of mode there. If it cannot be made to match, the fallback is a fade over the plain color.
- **Rejected:** handing the last frame over as a still picture. The background would stop for as long as the session
  takes to come up.

**At a sign-out,** the other way round: the person's compositor locks, the greeter starts behind it and comes to the
front when it is ready. Only then do the session's programs end. [OS]

- **The sign-out waits for the greeter, 2 s at most.** Without that the programs often end sooner than a greeter starts,
  and the screen is dark for a second or two (E). There is no wait at a restart, a shutdown or a forced sign-out, nor
  for a greeter that has already failed. [OS]
- **The session's own unit asks the account service for the greeter** when it ends for good and was in front, after a
  crash too. [OS]
- **"Ready" means two things,** for the greeter and for the person's compositor. In front: the first frame was shown.
  Behind another session: the lock program has drawn. Each compositor also writes a line in the log at its first shown
  frame every time it comes to the front.
- A sign-out that is refused or fails leaves the session locked, and its person unlocks it. Accounts have a state for
  this time, `closing` (D404), so the screen can be used while the folder is still being closed.

## 4. The lock

### The state

| State | On the screen | Keys and pointer |
| --- | --- | --- |
| Open | The desktop | As today |
| Locking | The approved move, 1.2 s; a fade with reduced motion | **To the lock from the first moment** |
| Locked | The lock program's surface over the cover | To the lock |
| Opening | The approved move, 1 s | To the desktop from the first moment |

**Whether it is locked is settled at once by the order. The drawing follows.** Every event in every state:

| Event | Open | Locking | Locked | Opening |
| --- | --- | --- | --- | --- |
| The order to lock | Locking | No change | No change: a program that repeats it could else end every check | Locking: the move turns round where it is (T2220). It shows nothing that the person was not let in to see a moment before |
| Sleep is coming | Locked at once, with the cover. A session that started open stays open where the password cannot be checked | The same | The same. A running check ends, the field is emptied | The same |
| Awake again | | | The first frame is the locked one. Sleep is held again (below) | |
| A screen comes, or lights up | It shows the desktop | Its first frame is the cover, in the very commit that lights it | As in Locking | As in Locking |
| A screen goes | Its windows move | It is no longer waited for. With none lit there is nothing to wait for | As in Locking | |
| The graphics card is lost | The compositor ends and starts again, locked | The same | The same | The same |
| Another terminal comes to the front | Locked at once, unseen | Locked | The field is emptied, a running check ends | Locked |
| Its own terminal comes back | | | The first frame is the locked one | |
| The check says "right" | | Opening | Opening | |
| The check says anything else | | Shown | Shown | |

- **Every check has a number and belongs to one locked stretch.** Sleep, Escape, another person
  chosen, another terminal in front or 45 s (section 6) end it. An answer that comes after that opens nothing.
- **After a wake it opens only once sleep is held again,** so that the next sleep cannot pass it by. It waits 1 s for
  that at most, then opens all the same, says so in the log and goes on asking. A right password is never refused for
  it.
- **The cover is always under the lock program's surface.** The desktop is not drawn at all while Locked, so a surface
  with a hole in it, or none, shows the cover and nothing else.
- **The end of Locking is the compositor's own clock,** whatever the lock program does.
- **On entering:** every client loses the keyboard and the pointer; touches, pens and gestures are cancelled; menus,
  drags and pointer locks end; tokens and presses are forgotten; last pictures of closed windows are dropped; the feed
  says that no window is focused.
- **Another terminal in front counts only once this session has been in front.** So a session that starts behind the
  sign-in screen does not lose its permission to open by it.
- **X11 apps need nothing more.** Their server will be a program of its own and a client like any other (D118); none is
  started today, and the compositor has no X11 code (R, its README and `src/`).
- **"Locked" is said** (to the login service, and to whoever waits for sleep) only once every lit screen has shown a
  frame without the desktop. The login service is told so in its `LockedHint`, which can be late and decides nothing
  ([several-people.md](several-people.md), section 3).

### The program that draws

`desktop/apps/lock`, a program of its own, not a part of the desktop's one program: an error there would take the lock with
it. That is decided (spec 02, D236).

- It is a piece of the shell, declared by a file that only root can write, with a new line `lock = yes`. One piece can
  have it. The compositor starts it, as every piece (R, `src/pieces.rs`).
- **It is told,** over one line to the compositor: the state, the number of characters, Caps Lock, the wait that is
  left, the screen it is on.
- **It can say** three things. "Submit" and "this person is chosen" count only after a press that the compositor saw over
  that program, one for each press, and "submit" never with an empty field, but for somebody who is signed in. Choosing a
  person empties the field, and so does a change of the list that moves the choice. "A menu is open" gives it the arrows, Tab
  and Return, and nothing else: a typed character closes the menu and goes to the password.
- **It has no word for "unlock",** and no letter ever reaches it. Escape is always the compositor's.
- **It runs for the whole session.** Cost: about 134 MB more, which is what a second program of our framework added on a
  hosted runner (M, `kit/docs/proposals/several-surfaces.md`). In return the lock is there when memory is full, and the
  first frame after waking needs no program to start. Starting it at each lock saves that memory and costs about half a
  second of plain color each time (E, from the 419 to 460 ms in which the desktop's program is back after a crash).

### When it fails

| Case | What is seen | What happens |
| --- | --- | --- |
| It dies | The cover, at the next frame | Started again after 100 ms, then twice as long each time, up to 30 s, never given up (R, as every piece today) |
| It hangs | After 1 s without an answer to a line, the cover | After 5 s it is killed and started again |
| It was never there, or its file is missing | The cover | One line in the log |
| It draws nonsense | That nonsense, over the cover | Not noticed. Escape three times shows the cover instead of it, until the next lock |
| The graphics card fails under the lock | As for the desktop today | The compositor ends and is started again, locked |
| The compositor hangs | The last locked frame | Ended by the watchdog that D173 asks for (not built), started again, locked |

**The cover** is a plain color, a padlock and a rounded field with dots, all drawn by the compositor, and three signs
beside the dots: wrong, wait, cannot be checked now. It has no text, because the compositor has no text drawing (R: its
frames' titles come from a program of the shell's). A person at the cover types the password and presses Return, as
always. At the sign-in screen (a session of class `greeter`) the padlock stands alone, with no field, where nobody can
sign in: before the service has been heard, with no account, and while everyone is just being signed out (T2326).
Over the field there is the chosen person's sign-in name, in small letters of ours (it has only `a` to `z`, digits, `_`
and `-`), with `<` and `>` where Left and Right choose somebody. The full name comes with the lock program. So one person
is shown at a time ([several-people.md](several-people.md), section 3). On a session's cover a small sign asks for
somebody else, by a press, or Tab and Return, where the account service can bring them (T2315). It is centered, 24 points
under the field, and keeps its place where there is no field.

**Where the lock program puts the person and the field** (T1618, step 5 takes it over; the owner's choice of
2026-12-26, [lock-screen.md](../../../../kit/design/lock-screen.md), section 4). At the bottom: the line under the field
ends **0.1 of the display's height** above its lower edge, as far as the time starts below the upper one, on every
display. On a display too low for that, the space under the line gives way first, so that the block starts below the
time (the time starts at 0.1 of the height and is 144 pt high); lower still, the block stays on the display and lies over
the time. The controls at the top are drawn over both, so the power button is never covered. The cover, a stand-in,
keeps its field under the middle.

**Typing goes on through all of it.** A lock program that dies in the middle of a password comes back to the right
number of dots.

### After a crash of the compositor

- **Every start is a locked one,** whether the screen was locked before or not. Nothing is written down about it, so
  there is nothing to forge, to lose or to read wrongly. A desktop that crashed has lost its windows anyway, and a
  password after that is fair.
- **The first start of a session may open, once.** The permission is a credential of systemd's: the file `permit` in
  the folder that `$CREDENTIALS_DIRECTORY` names. It says until when it is good. A later start finds the word `none`
  in it. No folder and no file are the same as `none`. [OS]
- **It is read once,** at the compositor's start, and the variable is not given on to what the compositor starts. The
  file can be read for as long as the session runs, so its content is no secret, and is worth nothing after the start.
- **It lapses** at a sleep, at an order to lock, and at the time that the helper writes in it, 25 s after it is
  written [OS]. So a lid closed in the middle of a sign-in wakes to a locked screen.
- **After two quick crashes** the next start leaves out the saved settings of the screens, which may be the reason.
- After the third in a minute the session ends and the greeter comes to the front. [OS]

### Why not the standard lock protocol

`ext-session-lock-v1` also keeps the session locked when its program dies (D). But in it **the program checks the
password and decides when to unlock** (D). We offer it to nobody: no app has a reason to lock the screen, and a second
lock program would be a second place to steal a password from. Its rule on when "locked" may be said is taken over.

## 5. The password's way

**The choice: the compositor collects it.** It sees every key first in any case, and it must be able to take a password
without the lock program (section 4). So there is one way, not two.

**What was rejected:** the framework's own password field. It hands the text to JavaScript at every change (R,
`onChangeText`), and a JavaScript string cannot be zeroed. Keeping the text in the framework's Rust part would mend
that, but not the case where the program is dead.

| Step | Who holds it | For how long | What removes it |
| --- | --- | --- | --- |
| 1. The key press | the kernel's ring of key events for each reader; libinput; the keyboard's state in Smithay | In the ring until later events are written over it, also after it was read | Nothing zeroes these. The ring can hold a whole password as key presses; only root could get at it |
| 2. A dead key or a compose sequence | xkbcommon's compose state in the compositor | until the sequence ends | Reset with the buffer |
| 3. The buffer | the compositor: one fixed block of 1 KiB, locked in memory, made once | until Return, Escape or 60 s without a key | Zeroed then, and at sleep, a change of person, another terminal in front, a sign-out, and in the panic hook |
| 4. The request | the same block. The compositor writes the line that gives the length before the text, and sends both in one piece, without waiting. The connection's thread only connects, and never holds a password | until it is sent | Zeroed after that one try. If the socket does not take the whole at once, it is closed, and the password "cannot be checked now" |
| 5. The socket | the kernel | until the other side reads | Freed, not zeroed. Only root can read it |
| 6. At a sign-in only: the helper | one block | until passed on | Zeroed |
| 7. The account service | one buffer of 1 KiB, locked in memory. The text is brought into one form inside it. No copy as JSON exists [OS] | until the check has ended, mostly about 1 s (section 6) | Zeroed |

- **The compositor and the lock program hold their memory shut:** no core dumps, and no other process of the person may
  read it. Both do it themselves at their start (`PR_SET_DUMPABLE` 0 (D), as the account service does (R)). For the
  compositor its file on the image does it from the first moment too, which can be run but not read; that is being
  tried on the test PC [OS]. Cost: a crash of either leaves a stack trace only if it writes one itself.
- **Only a parent may attach to a program.** That is a requirement of the system, and comes with T905 [OS]. It covers
  the moment before the lock program's own call, since the compositor is its parent. What is left then is root.
- **The memory is only in memory:** swap is compressed memory, never the disk (R, `os/docs/sealing.md`). Hibernation,
  when it comes, writes memory to an encrypted image (spec 22); the buffer is zeroed before it.
- **Editing is small:** add at the end, Backspace, Escape to empty it. There is no caret to move and no selection, and
  nothing can be pasted or copied. The drawn field shows a caret after the last dot.
- **Dead keys and compose** must work in it. Smithay's keyboard code has nothing for them (R, at our pin), so the
  compositor uses xkbcommon's compose tables. The image has them, and its own library loads them (M, on
  the test PC) [OS]. **Only the system's table counts,** the one of the session's language. A person's own `XCompose`
  file does not: the sign-in screen cannot read it, and the same keys are to give the same password at both. Both
  screens are this one compositor, so they differ only where their languages do (step 10).
- **The same text as at the account's creation:** a letter with an accent can be written in two ways. The compositor
  sends what was typed, and the service brings it into one form wherever it takes a password (new). [OS]
- **No input method and no on-screen keyboard** types into it in the first version. The second would be drawn by the
  lock program, which would then know the keys pressed on it: an exception to write down when it is built.

**Never written, and how it is held**

| Place | Held by |
| --- | --- |
| The log | No key, symbol or length is logged, at any log level, in any build |
| Crash reports | No core dump; a panic's message never has the buffer in it |
| The inspect interface, the control socket | Each is on only in a program that is started with it (R). In the test image the control socket is; it tells nothing of the password and gives no picture of the desktop while locked. The lock program's own could tell a number of dots |
| An app's saved state, the clipboard | The lock program saves nothing; the field takes and gives nothing |
| The accessibility tree | The field's name, "Password for Mei Tanaka", and nothing of what is typed, dots included (R, T984) |
| A picture of the screen | None can be taken while locked (section 8). The dots are all there would be |

**What this does not hold against.** An app in full screen can draw an imitation of the lock screen: section 13,
question 5, and [several-people.md](several-people.md), section 3.

## 6. Checking it: the new request [OS]

- **Only the session's compositor is answered.** It opens the connection itself, at every start. The service takes it
  from nobody but the leader of a login session that our own sign-in opened, and for that session's account. So no other
  program can ask here, or use up the lock's tries. A sign-in has the same rule through the helper: the two screens are
  the only places that count a wrong one against the lock.
- **A program of the person's own has another way to ask.** The service tells it whether the person's password is right,
  as Settings needs, with a count of its own and the same waits. The lock's check answers the lock alone.
- **The connection is made on the compositor's connection thread,** with a connect that waits: one that does not is
  refused while the service's queue is full (M, T1305). So the desktop never waits for it.
- **There is a check once the service has said so.** It closes a caller that it does not answer without a word, and
  says `{"answer":"ready"}` to the one that it does [OS]. Being connected alone says nothing: the connection may still
  wait in its queue. The order to lock is taken only while there is a check.
- **One request, with the password and nothing else.** Nobody can ask about somebody else.
- **It opens, mounts and repairs nothing,** and writes only its count of wrong ones.
- **Turns are fair:** at most one check of an account waits, and they are taken in the order they came. Another account
  can cost a person one check.

| Answer | The screen |
| --- | --- |
| Right | Opens |
| Wrong, with the seconds until the next try | "Incorrect password", then the time to wait, if there is one |
| Too early, with the seconds left. Nothing was checked | The time to wait |
| Busy: the service has waited 10 s, because the computer is checking others, or still the one we gave up on | Says that it is still checking, never "incorrect" |
| Not available: the image does not match, a damaged slot, no room in memory. The same if no answer comes in 45 s | Says that the password cannot be checked now, and keeps power |

- **The recovery key works too,** as at a sign-in (R): it is typed in the same field. It is checked without the room
  in memory that a password needs, so it opens the screen also where that is short [OS].
- **It costs a second,** on purpose: 1.03 s on the test PC (M, spec 26), and one check at a time on the whole computer
  (T1178). A quicker check would need a second, cheaper proof of the password in memory, and would
  make guessing cheap too. If it feels slow, its cost is to be reopened.
- **On a small computer it costs more:** with 4 GiB, 3.7 to 3.9 s beside idle apps, and up to 30 s beside busy ones
  until the memory guard exists (M, T1308). That is the longest seen, not a promise.
- **While it runs** the screen says "Checking…", and after 5 s that it takes longer than usual. It stays usable: the
  person can go back with Escape, restart, or pick another person where there is a choice of people.
- **The limit of 45 s is ours, and the only one.** The service waits 10 s at most for the turn, but it cannot stop a
  check that has begun. So it is those 10 s, the longest check seen, and 5 s to spare.
- **The connection is kept between tries.** Giving up closes it, at that limit or when the person goes back: no late
  answer can come then. The next is opened at once, and the service answers one for each session, so the old one is
  closed before.
- **Room in memory** is what is free and what compressed memory can still take, so having none is rare.

**Wrong ones are counted,** for each account, in one count, the same at the lock and at the sign-in screen. So a restart
gives no new tries. [OS]

- **The waits are a Mac's** (the owner, 2026-12-26; D,
  [Apple's table](https://support.apple.com/guide/security/passcodes-and-passwords-sec20230a10d/web)). While one runs
  the service checks no password. A right one sets the count to zero.

  | Wrong ones in a row | 1 to 3 | 4 | 5 | 6 | 7 | 8 | 9 and more |
  | --- | --- | --- | --- | --- | --- | --- | --- |
  | The wait after it | None | 1 minute | 5 minutes | 15 minutes | 1 hour | 3 hours | 8 hours |

- **It never gives up for good.** Somebody who guesses gets three tries a day in the end.
- **The recovery key is checked at any time,** during a wait too: it is known by its form, nobody guesses it, and it is
  what a person has left. [OS]
- **The time to wait is said in words that fit it:** "Try again in 3 hours", "in 2 hours 40 minutes", "in 15 minutes",
  rounded up to the minute, and in seconds in the last minute. No time of day is said, as the date can be wrong. The
  cover has no text: it shows the clock, and not how long.
- **Only the count is stored,** and it is on the disk before the answer is given, so cutting the power saves no try. It
  lies in the machine's own area, which a full disk of the person's does not reach. If it cannot be written all the
  same, the right password still opens, and the count goes on in memory.
- **The waits run on the clock since the start-up,** sleep included, never on the date, which can be wrong. After a
  restart the wait that belongs to the count begins again, one of 8 hours too.

## 7. When it locks

| When | How | Decided? |
| --- | --- | --- |
| The person's order: the menu, a key | The approved move | The key is Control-Command-Q (Ctrl+Super+Q), as on the Mac: the coordinator's choice until the owner has chosen. It is heard with every keyboard layout |
| Sleep, whatever caused it | Before the machine sleeps, with no move | Yes (spec 22) |
| The lid is closed | It means sleep, so the same. Only while a monitor and the charger are both connected does the computer go on, unlocked, as the person sits before the monitor. When either one goes, it sleeps within 5 s, and is locked by that [OS] (to be tried on a laptop in step 6) | Yes (D135, D427) |
| Another program asks through the login service | "Lock" locks. **"Unlock" is ignored,** and said in the log. Nothing of ours uses it [OS] | |
| By itself, after 10 minutes without a touch | The screen dims 15 s before, and any touch stops it. Then it goes dark, and is locked. Each person can change the time or turn it off. An app that keeps the screen on keeps it from locking too; the menu bar shows which one, and it can be stopped there | Yes (the owner, 2026-12-26). Built in step 11 |

**Dark, as step 11 builds it:**

- A screen is switched off by its CRTC alone (ACTIVE), so that it keeps its place, and lit again by the commit of a
  picture drawn then. A locked screen goes dark one minute after the last input, however it was locked.
- Going dark is one commit for all screens. Lighting is a commit for each screen, about 0.1 s each on the card
  tried, one after the other: Smithay commits each surface by itself.
- The first input on a dark screen only lights it. At the lock a key is typed into the password's field as well.
- **A monitor that leaves the bus when dark** (some on DisplayPort) is not taken for a pulled cable (`held_screens.rs`).
  Its screen is kept as it is, windows and all. Lit again, it has 10 s to come back; then, or as the lock opens if
  that is sooner, it goes as an unplugged one. A new monitor waits to be lit while one is kept and the screens are
  dark. **Not covered:** the same monitor under another connector number (some docks) counts as unplugged and
  plugged; its windows go back by the screen's name.
  While one is kept, the main screen stays the main one, though it may be the one away. The cover and the password
  field are on every screen, the lock program is told first of a screen that is there, and opening ends the wait. A
  sleep, and the dark, do not wait for the one away to come to rest. One case is left: a session that could not be
  locked shows its menu bar on the absent screen for up to 10 s.

**Sleep, step by step** (D for the login service's part):

1. The compositor in front holds a "delay" lock on sleep. The service says that sleep is coming and waits for it, 5
   s at most: the default, which our image keeps [OS].
2. On that word the state is Locked at once, from any other: keys and pointer are gone from the apps, the next frame is
   the cover, with the lock program's surface over it if it has one ready.
3. When every lit screen **has shown** that frame, the compositor waits up to 1 s for the lock program's own first
   frame, then stops drawing and lets the machine sleep.
4. It draws again at the word that the machine is awake or, once it has slept, at the first input, whichever comes
   first, so a sleep that was called off leaves no still picture. The first frame is the locked one, and sleep is held
   again.

The screens are put out before the line is let go (T2683; [the README](../../README.md), "A sleep and a wake"). The
line is let go after 2 s at the most, though the frame has not been shown. A session that started open (`--start open`: test images, and the first
setup) is locked by a sleep where the password can be checked then; else it stays open, and the log says so. Step 6
is built without the wait for the lock program's frame, which comes with step 5.

- **The promise, in full:** after a sleep nobody uses the session without the password, always. In a fault (the 5 s are
  gone, the graphics card hangs) an old picture may show for a moment at waking. Step 6's check looks for that over many
  cycles.
- **Two conditions for the lid** [OS]: the compositor never holds the lid itself, and a screen that is off for idleness
  is switched off but keeps its place on the card. Otherwise the login service counts the screens wrongly. Step 11 is
  the first to switch one off for idleness, and it holds the second condition.
- systemd freezes the session during sleep, on every image today [OS]. For Nvidia's driver that is to be turned off
  (spec 22); step 3's "stops drawing" is what holds there.

## 8. While locked

| | |
| --- | --- |
| **Volume, brightness, keyboard light, media keys** | Work. The desktop's program goes on receiving them and acting, as today. What it made of the level is passed on to the lock program, which draws the pill, since nothing of the desktop's program is seen (T2219, [lock-line.md](lock-line.md)). With the lock program dead they work without a pill |
| **Music** | Plays on, and the play key works for whoever stands there. No title, no picture, no buttons on the screen |
| **Battery, network** | Shown. After a press, the network menu shows the names of the networks near by that the computer has saved, and joins one, so whoever stands there can too (T2219). The names are asked for as it opens, and not kept. One whose password did not work is left out, and it cannot be opened on a cable or with Wi-Fi off. **One with no password** is offered, and joined, only while the computer is on no network, by cable or Wi-Fi: it proves nothing, as anybody can put up another of its name, so nobody at the keyboard may move a computer onto it that is on a network. Where it is on none, the computer joins such a network by itself, so there it gives nobody more. The desktop's program asks this again as it joins (`desktop/apps/shell/src/joinAtLock.ts`), whatever was in the list. Of two of one name the one with no password says so. A new network's password is a second secret in the lock program: not in the first version |
| **Notifications** | Collected, silent, not shown |
| **Screen reader, larger text, contrast** | The person's own settings hold. In the greeter the shortcut and the button of spec 04 (H6). The image has no screen reader or voice yet (R, spec 04), so that part waits for them |
| **Keyboard layout** | The menu in the look, for a person with two or more layouts (T2485). The bar always says which is on, so that nobody types a password in another than they think. A lock begins with the account's own, whatever is on in the session, and so it does again after a sleep or another session. Control-Space goes to the next, but never to a typing method. The cover cannot say which is on, so with it on the main screen the account's own holds and the key does nothing. If the layout that is on leaves the list, what was typed in it goes. After the way in the session has again the one that it had |
| **The way back to the desktop** (D84) | Does nothing. There is no app to come back from, and it never opens the lock |
| **Sleep, restart, shut down** | From the menu, without a password, as in the approved look: whoever stands there can hold the power button. The leave service names others who are signed in and asks first (R, its branch). The sign-in screen has Restart and Shut Down (T2455), whose compositor asks that service itself. With anybody signed in it says who of those on it, and nothing happens: an administrator is not asked there yet (D422). It offers neither while somebody signs in, whom the service cannot see before their session is there. **Sign Out is not offered:** anyone walking by could throw away open work. The person is asked once, as open apps are closed. Where an app has work under way or does not close, or others are signed in, the computer stays on and the screen says why without a name; some apps may have been closed by then (T2219) |
| **Memory is full** (D197) | Apps are paused and the person must choose; the names of apps are the session's. A check also needs 512 MB (R). So apps are paused while there is still room for one check, and the choice comes after unlocking. With too little room the service says so without checking or counting, and the lock offers a restart [OS] |

**What does not work while locked**

| | |
| --- | --- |
| Pictures and recordings of the screen | Refused, and running ones get the cover. No protocol for them exists today (R); the rule is for the one that comes. The test tool's own pictures too |
| Windows that open, the portal's dialogs among them | Open under the lock, without the keyboard. They are there after the unlock |
| The launcher, the desktop's shortcuts | Kept from everybody |
| Tokens from before the lock | Not good again, also after it (R, activation.md) |
| A shell surface that asks for the keyboard | Does not get it, unless it is the lock program's |
| Ctrl+Alt+F1 to F12 | Refused, in the product also while it is open. They lead to text consoles. Nobody can sign in there in the product; in the test images root is signed in already [OS] |
| "How long has nobody touched it" | Goes on for the pieces that dim lights. No app is told it (R) |
| Keeping the screen on (D241) | An app's window is not seen, so its wish does not hold |

## 9. Several people

**One desktop session is in front, others can be behind** (D252, [several-people.md](several-people.md)), once its pieces
are in an image. Until then there is one at a time (R, spec 34), and a second person needs the first one's sign-out, or a
restart.

- **On a locked screen everyone is shown, as at the sign-in screen.**
- **At the sign-in screen everyone is shown** who has an account. It tells a stranger the names and how many there are.
  That is decided (D111, with pictures).

| Case | What is seen and done |
| --- | --- |
| One is being signed out while another signs in | The first has a line, "Signing out…", and the second signs in at once. The same person can sign in again too, and waits until the folder is closed (R, D404) |
| A sign-out that failed | The account is still open (R). The screen says so on that person's picture. The person can sign in again; restarting closes it |
| Data that may be lost | The service says it in its answer (R) and nobody shows it. It will keep it with the account, across a restart, until that person's next sign-in, and the screen shows it [OS] |
| A full disk | "There is not enough room to open this account." Others can still sign in |
| A damaged folder, or an image that is not this account's | "This account cannot be opened", with the short code for whoever helps. No try is counted. The words are the service's reasons, never the raw error |
| A new password asked for | Nobody asks for one today. "I forgot my password" with the recovery key is the owner's question already (spec 26 section 15, question 3) and stays there |
| The recovery key | In the same field. Its dots are longer; nothing else differs |
| The account that is shown is removed | The next one of the list is shown with an empty field, or else the one before. What was typed goes, and a sign-in that runs is given up. Known and left: whoever is in the middle of the password as that happens types the rest into the next one's field, as dots, and Return makes it one wrong try. Nobody left: as with no account at all (T2472) |
| No account at all | The first setup, not this screen (T497) |

**Before a sign-in nothing of a person's folder can be read,** since it is encrypted. So the greeter shows the gold and
not a person's own wallpaper. Pictures, languages and keyboard layouts are to come from the account cards (D111); the
service has only names today (R), and gets who signed in last with step 8. The cards have no date [OS]. Until then:
initials and a color made from the name.

**The keyboard has the computer's own layout there, for everyone,** until step 10 brings each person's (T1776). Somebody
who types with another in their session types their password with the computer's at the sign-in screen.

The list changes by itself while it is shown: the helper keeps one request open and hears of each change. [OS]

## 10. How fast

The times under "Goal" are goals until they are measured, 3 s and 1.2 s above all. No text of ours promises them.

| From, to | Goal | What is known | Measured by |
| --- | --- | --- | --- |
| The end of the start-up, to a sign-in screen that takes keys | 1.5 s (E) | With one program of the shell the compositor is ready after about 1.4 s in a virtual machine (M, its README); on the laptop the desktop's program draws first 0.2 to 0.5 s after its start (M, T1046) | The greeter's unit is ready once its first frame is shown; a line of its own in the image's tests (T1136) [OS] |
| Return, to the desktop, at a sign-in | 3 s (E) | Not met by today's parts: opening the folder takes 1.4 s in the middle (M, spec 26), the session's start about 2.9 s on the laptop (M, T1046) | The compositor's log, from the key to the frame, test PC and laptop. The limit is set from the first readings |
| Return, to a desktop that takes keys, at an unlock | 1.2 s (E) | The check alone is 1.03 s (M) | The same |
| Waking, to a lit screen | 1 s (spec 22, P5) | Not measured | First shown frame against the kernel's line of waking, each cycle on the laptop |
| Waking, to keys that count | None lost | The compositor collects from the first key, lit or not | A key sent at once after waking |
| The order, to nothing of the desktop on the screen | 1.2 s; at sleep, the next frame | | Headless check |
| Memory of the greeter, and of the lock program in a session | None yet | About 134 MB for the second (M, section 4) | Test PC |

## 11. What could go wrong with this design

- **The compositor holds more,** and a fault there while locked is a fault in the lock. So the state is one module with
  few ways in, and at Locked the code that draws windows is not reached at all.
- **The look is built on a text field that has the keyboard.** Here the field only looks so. Whether the picture is the
  same is not known; step 5's pictures decide it.
- **The desktop's half of the moves is the compositor's:** growing from 0.94 with a blur, over real windows. Nothing
  draws the desktop as one picture today. Without a graphics card it will be the fade alone.

## 12. The steps

Each lands alone and leaves the image working. The last column is the check that has to be seen failing first. Steps 2,
4 and 8 are read by both outside readers before they land.

| # | What | Fails without it |
| --- | --- | --- |
| 0 | **A trial, nothing lands:** two compositors change places. Done on two cards without a screen and on a real one | It led to step 1a. Section 3's handover stands if that step does |
| 1a | **Ready behind another session** (T1324): the screen is set up when the compositor first comes to the front. With it, SIGHUP is dropped in a session, and the id goes beside `WAYLAND_DISPLAY` | Step 0's file says "READY" and "it stayed behind", and the keyboard works after the change. A session's end is an exit 0 |
| 1b | **The state and the cover,** opened by the test tool only, and the permission of the first start. Until the unit gives one, a session of the test image starts open by an option | Headless, three checks: no key or pointer reaches a client from the order on; the move ends, with nothing of a red window after it; the cover was shown. Then each cell of section 4's table. An old token is refused. Killed while open or locked, it comes back locked. No program that it starts is given the permission's folder |
| 2 | **[OS]** T1178, then the check (T1305) | Right, wrong, busy; from any other program; two accounts in turn; nothing is mounted |
| 3 | **The password in the compositor.** The lock works now, plain: the menu's line and the key appear. On the image it needs the session's unit first (T1317): the service answers the leader of a login session, and only there is that the compositor | A marker typed as the password is in no log and no dump, and another process of the person cannot read it. Dead keys work. A "right" that comes after a sleep, after Escape or after 45 s opens nothing, and one that takes 30 s opens |
| 4 | **[OS]** The count and the waits of section 6 (T1307), before any real person uses any of this | Too early, a restart in between, a power cut right after a wrong one, a full disk, a wrong date |
| 5 | **The lock program,** from the prototype, with real data, the person and the field at the bottom (section 4) | Killed, stopped or missing in the middle of a password: the cover, the dots go on, the unlock works. A letter typed in a menu is in the field, not in the program. Pictures against the approved ones |
| 6 | **Sleep** | Asked to sleep in each of the four states, and while the lock program hangs, it wakes locked. After waking no frame has anything of the desktop, over 200 cycles. Lid closed, then the monitor or the charger pulled out: it sleeps |
| 7 | **What works while locked:** the keys and their pill, battery, network, the power menu (needs the leave service) | One line in the check for each row of section 8. Memory full: needs the guard that pauses apps (T1308) [OS] |
| 8 | **[OS]** The greeter's user, unit and helper; the limits of the handover; the sign-out that waits for it; what `list` keeps (T1306, after 1a). **Ours:** `--greeter`, the plain form | The test image starts to a screen that takes a password, and a desktop comes. The greeter killed ten times is back. A session's compositor that never gets ready, or dies at the change, ends in the greeter with words. Another user cannot open the helper's socket. The lab's capture shows no console between two sessions |
| 9 | **The moves** of the approved look over the real desktop, the sign-in's among them | Pictures at fixed moments; the times of frames on both machines |
| 10 | **[OS]** The account cards. **Ours:** pictures, languages, layouts | The second person's layout holds once they are chosen. With a sign-in screen in another language than the session, a dead key can give another character: each takes the table of its own |
| 11 | **It locks by itself** (section 7). The screen that goes dark for idleness keeps its place on the card | |
| 12 | **[OS]** The product image, with the desktop's own release | |
| 13 | **Several people signed in,** a terminal for each, the others on the locked screen. In the first version (D252), in the ten pieces of [several-people.md](several-people.md) | |

Until step 8 the test image signs in as it does today.

## 13. Questions for the owner

Asked on 2026-12-24 and answered on 2026-12-26 (T1276).

1. **Should the screen lock by itself when nobody has touched the computer for a while?** Yes, after 10 minutes, as
   section 7 has it. The other ways were: only when you ask or when the computer sleeps, or only on battery.
2. **How long should one wait after wrong passwords?** As on a Mac, 8 hours at most (section 6). "We can be strict and
   follow a mac's timing. 8h max sounds reasonable." The pick was milder: five free tries, then 15 minutes at most.
3. **May a second person sign in while the first one's screen is locked?** It is the largest piece of work here.
   Yes, from the first version, which comes later for it (D252). The owner first asked "What are other possibilities
   here?", and chose among three: this one, signing the first person out with a password that allows it, or nothing. The
   pick was the second, with this one right after it.
4. **What may a locked screen show, and what may be done there without the password?** It shows nothing of the session:
   no notifications, no title of the music. Later, a choice in Settings: how many notifications wait and from which
   apps, without their text. Whoever stands there can press Play and join a network that the computer knows.
5. **How do you know that the lock screen is the real one?** By the one key that no app can take and that always leads
   back to the desktop: on a copy it does that, on the real lock screen it does nothing. It is not chosen yet (Q99). The
   other way was a small picture that you choose.
   - The owner adds: "Also, on mac even fullscreen apps still show the menu bar on auto-hide when the cursor is all the
     way to the top. I think we could use the same logic (even for games, it's annoying when some programs prevent you
     from interacting with core OS features)." That is for the design of apps in full screen.

## Sources

- [ext-session-lock-v1](https://wayland.app/protocols/ext-session-lock-v1), the protocol's text.
- [The login service's interface](https://www.freedesktop.org/software/systemd/man/latest/org.freedesktop.login1.html),
  [its settings](https://www.freedesktop.org/software/systemd/man/latest/logind.conf.html) and [inhibitor
  locks](https://systemd.io/INHIBITOR_LOCKS/).
- [prctl, PR_SET_DUMPABLE](https://man7.org/linux/man-pages/man2/PR_SET_DUMPABLE.2const.html).
- Ours: specs 04, 21, 22, 26 and 34; D84, D111, D135, D173, D197, D236, D241, D404, D413.
