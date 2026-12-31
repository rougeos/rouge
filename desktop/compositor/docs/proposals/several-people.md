# Several people signed in at once

Design for task T1939. Nothing here is built. That a second person signs in beside the first, from the first version, is
[decided (D252)](../../../../decisions/D252-a-second-person-signs-in-beside-the-first.md) and not weighed again. The
page continues step 13 of [lock-and-sign-in.md](lock-and-sign-in.md), "the lock page" below. The look is settled:
[lock-screen.md](../../../../kit/design/lock-screen.md), section 4, "D, as the owner settled it".

## 1. What a person sees

Mei is signed in. Tom wants to use the computer.

- **Mei's screen is locked,** by her, or by itself after ten minutes. It shows her name, and at the top right the small
  pictures of everyone who has an account.
- **Tom presses his picture.** The background turns into his color, and his name and his password field are there. If he
  is not signed in yet, this takes a moment longer.
- **He types his password and his desktop comes,** as at any sign-in. Mei's stays as she left it, locked, behind his.
- **To go back it is the same.** Mei presses her picture and types her password. Her windows are where they were.
- **There is no other way** from one person to another, and it always takes the password of the one who comes.
- **Mei's downloads, builds, backups and agents go on behind.** Her camera, her microphone and
  her sound stop (D265).
- **Neither learns what the other has open.** Tom sees that Mei is signed in, and nothing of what she does.
- **Restarting the computer while Mei is signed in asks for an administrator,** as decided (D422).
- **An app of Mei's could draw a false locked screen.** Tom makes sure with one key, Control-Command-Q, before he types.
- **There is no fixed number of people.** When memory is too short for one more desktop, the screen says so before Tom
  types anything.

**The owner has answered the two questions** of section 14 as they were picked (2026-12-28,
[D265](../../../../decisions/D265-the-sound-of-a-desktop-behind-stops.md)): the sound of a desktop behind stops, and an
administrator may sign another person out.

## 2. Marks and words

Claims are marked **(R)** read in our source or specs, **(M)** measured, where is said (**(M, T1940)**: the base
system's trial on 2026-12-27, two people signed in on an image in a virtual machine, without the lock program), **(D)**
read in public documentation (Sources), **(E)** an estimate or a judgment. What has no mark is proposed here. **[OS]**
marks what the base system's side builds or finds out, agreed with its coordinator on 2026-12-27.
**In front** is the one session that has the screen. The others are **behind**. The **cover** (what the compositor draws
by itself while locked), the **lock program** and the **greeter** (the session before anyone has signed in) are the lock
page's words. The **service** is the account service.

## 3. The change from one person to another

### The rule

**A password is typed only into the chosen person's own locked screen, or into the greeter if they have no session.**

- **A pick opens nothing.** It changes which locked screen is in front. A session opens at the word "right" on its own
  check, or at the service's word "open" after a sign-in at the greeter (below).
- **The one behind learns that it was picked from the service,** never from the compositor in front.
- **The person types with their own keyboard layout, language and screen reader,** and no password passes through
  another person's programs, as long as the locked screen is a real one ("A copy of the locked screen", below).
- **Every locked screen shows the same row of pictures,** so a wrong pick is soon undone.

### Picture by picture

| | On the screen. Mei is in front, locked; Tom is signed in, behind | What happens | Limit | Past it |
| --- | --- | --- | --- | --- |
| 1 | Mei's locked screen. Tom's picture is pressed | Her lock program says "this person is chosen". Her compositor takes it only after a press that it saw, empties the field, ends a check, and asks the service | 1 s | "Cannot change now", on Mei's screen. "One moment…" while another change runs |
| 2 | Her background turns into Tom's color in 0.6 s, with his name and picture. No field yet | The service tells Tom's compositor to get ready. His lock program draws a new picture: its last one may be hours old, clock and all | 2 s | His cover comes instead |
| 3 | The same picture | The service brings Tom's session to the front. His compositor answers "I am setting up the screens", and then that its first frame is shown (`shown N`, T1934) | 3 s for the answer | Mei's session is brought back, and says "Tom's desktop does not answer" |
| 4 | Tom's locked screen. The field is there as soon as keys count, right after the first frame. A wallpaper of his own comes now, by the approved change of 0.6 s | Mei's compositor has given up the screen and is locked, whatever it was before | | |
| 5 | **Right:** the approved move into his desktop | His compositor opens | | |
| | **Wrong:** "Incorrect password", and he stays here | His count goes up, nobody else's. While he has to wait, others can still be picked | | |

**If Tom is not signed in,** the service first looks whether there is room for one more desktop (section 9). Then the
greeter starts behind, with Tom chosen. Mei's lock program draws his color meanwhile, and after 1.5 s "One moment…". A
greeter that is not ready after 10 s is "Cannot change now". It comes to the front with the field, and at the right
password Tom's session takes over, by the lock page's table. A sign-in that is given up while the session gets ready is
taken back. From the greeter, somebody who is signed in is reached by the same steps 2 and 3.

### Why no other picture can come in between

- **The pictures before and after the change are locked ones,** and a locked compositor draws no desktop at all (R).
- **The old picture stays until the new one's first frame** (M, step 0 of the lock page, on three cards). That came 6 to
  24 ms after the order on a hosted runner, 42 ms in a virtual machine (M, T1306).
- **Both can draw the picture handed over:** the gold in the chosen person's color, at the same moment of the scene's
  own time. A wallpaper is in its person's folder, and only their own side shows it.
- **Two arrangements of screens may differ.** Then the change of mode can be seen; for how long, piece 9 tells.
- **Keys pressed during the change are dropped,** never kept by the side that leaves.

### One place changes who is in front [OS]

- **The account service alone does it, one change at a time.** The compositor in front asks it, and so do the greeter,
  the unit of a session that ends, and the leave service. Each change has a number that comes back in every answer, and
  an old number is dropped. Whoever asks while one runs is told "One moment…", and not put in a queue.
- **One exception:** when the service does not answer, the program for the computer's start (`rouge-screen`) may bring
  its own terminal to the front. Never while it does answer.
- **After a restart** it first reads who is in front, and whether that one has shown a frame. Then it takes requests.
- **Who is believed:** a compositor asks on its connection for password checks, where only the leader of a login session
  that our sign-in opened is answered (R, `os/accounts/src/check.rs`). So the request itself says that this session is
  locked. The service says three things there: "get ready", "lock" and "open".

**"Open" is for a sign-in at the greeter,** so that nobody types a password twice. Every compositor starts locked. Right
before the service brings the session to the front it says "open", once, with the change's number, to the process that
it has checked: a session that it has just started, or one that runs already and whose person has just signed in at the
greeter. A compositor takes it only while it is behind, and it lapses at "lock", at a sleep and with the connection.
After a crash nobody says it. It replaces the permission file of the lock page, and needs no time limit.

### When it is slow, or fails

| Case | What Tom finds |
| --- | --- |
| His compositor crashed and is back | His locked screen. **His windows are gone, and what an app had not saved may be lost** (R, spec 34) |
| It crashed past its limit, or its start failed | He is no longer "Signed in". The greeter comes, and he signs in again |
| It hangs | Step 3's limit: back to Mei, with words. The watch on its unit ends it after 5 minutes, and it starts again, locked, without his windows. It watches only those that say that nobody is there (R, spec 34), so one behind says it at once |
| It dies at the very change | For a moment his empty terminal (M, the lock page). The service watches his unit, and Mei is back at once |
| His folder is still being closed | "Signing out…", as in the lock page (D404) |

- **A slow screen is no failure.** After "I am setting up the screens" a session has 10 s (E) for its first frame, and
  10 s more with each further word. "No screen is lit" counts as a frame. Only one gone silent is sent back.
- **A screen that comes without being picked takes no key,** and shows no field, until a press on it or Escape: the one
  that comes back, and the greeter after a session's end. So the rest of a password never lands in another's field.
- **Going back looks for the person, not for the old session,** which may have a new id after a crash. If they have
  none, the greeter comes. If that fails, the service says so in words on the terminal itself, and tries the greeter
  again and again, 10 s apart at most. [OS]
- **When the session in front ends,** by a sign-out or a crash past its limit, the greeter comes, with the others shown
  as "Signed in". Never another person's locked screen. The end of a session behind changes nothing. [OS] Today the
  screen stays black while another person is signed in (M, T1940). That is closed with piece 3, before anybody is
  offered a second sign-in.

### Sleep in the middle of a change

1. The service holds sleep up while a change runs. A compositor does from its first frame on, and not behind. [OS]
2. At "about to sleep" a change whose new one has shown its first frame is done. Any other is given up: who was in front
   before is brought back, and a sign-in under way is taken back. No request is taken.
3. The one in front does what the lock page says for a sleep, and the service lets go. What did not fit in the 5 s that
   the login service waits is finished at waking, before any request.

### When the lock program is gone

The cover needs a way to another person too. Its look is not designed.

- **On a session's cover** a small sign under the field, drawn by the compositor. A press on it, or Tab and then
  Return, asks for the greeter.
- **On the greeter's cover** one person at a time, first the one who was picked: the sign-in name, in small letters of
  ours (T2326). Nothing that a service hands over is drawn there. The arrows or the sign go to the next. For
  somebody who is signed in Return brings their own locked screen; for others the field is there. That is the least that
  lets anybody in.

### "Locked", said to the login service

The login service keeps a hint for each session, `LockedHint` (D). Our compositor sets it (R, T2313). It is for
whoever wants to know. A change rests on the compositor's own word: the request above, or, where nobody asks, "locked"
as the answer to "lock". And a compositor that leaves the front locks itself in any case (R).

**It can be late, and never decides anything.** The compositor hands each word to a thread of its own and waits for
nothing. So in both directions the hint is behind by the length of a call on the bus: a frame of the desktop may be on
the screen before the login service has heard that the lock opened. A login service that does not answer is asked again
on a new connection after 10 s and told the newest word, as is one that starts again.

| | The hint |
| --- | --- |
| **Set** | Once every lit screen has shown a frame with the cover or the lock program alone (R, `Lock::is_said` knows this). Behind, or with no screen lit, at once |
| **Taken back** | At "right" or "open", before the first frame with anything of the desktop. By nothing else |
| **A screen is plugged in** | While locked the hint stays: the new screen's first frame is the cover, in the commit that lights it. While locking it waits for that frame too |
| **The compositor dies** | The hint goes with its login session. The new session counts as not locked until its own first locked frame was shown |
| **The greeter** | Nothing is said: the login service takes no such hint from a session of the greeter's class |

**A restarted compositor has nothing of the old hint to set right.** The session's unit opens PAM anew, so a restart
after a crash is in a **new** login session with a new id ([spec 34](../../../../specs/34-session.md), section 3), and
the hint is a session's.

### A copy of the locked screen

A full-screen app of Mei's can draw a locked screen with Tom's name and a field. The lock page names this as a limit
(sections 5 and 13). It weighs more here, before somebody else's programs.

- **What helps is a key that the compositor hears before any app:** Control-Command-Q, which locks. No app gets it, and
  none can ask for it (R, `src/state.rs`). On a copy the real locked screen comes. On a real one nothing happens.
- **It has to be heard with every keyboard layout,** and while the password cannot be checked: then it leads to the
  desktop, out of any full screen (piece 5).
- **The owner's answer was the key that always leads back to the desktop** (the lock page, question 5; D84). It would do
  too, but is not chosen (Q99) nor built (T107).
- **What a person has to know:** where somebody else was at the computer, press it before the password. It is told where
  an account is added and at a first sign-in. A locked screen cannot tell it: a copy would not.
- **What stays a limit:** who does not press it can be deceived, and a keyboard may lack the key. A secret picture would
  not help, as anybody can pick Tom and see it.

### No second way

- **Ctrl+Alt+F1 to F12 are refused in the product, locked or not.** They would lead from one person to another without
  the table above. In the test images they stay, for the test account.
- **The right to change sessions is closed to everybody but the service,** with piece 3. [OS]
- **The terminal's file is not the person's while their desktop runs,** with piece 3 too. [OS]

## 4. What belongs to whoever is in front

The login service moves the permission of a device from one person to the other when the session in front changes (R,
spec 04). What that does was tried on an image (T1940), but for a camera and Bluetooth headphones: those need real
hardware, with piece 7.

| | Whose | What takes it from the one behind | What an app behind sees |
| --- | --- | --- | --- |
| The screens | In front | The login service pauses the card (D, R) | "Not being shown" (section 6) |
| Drawing with the card | Everybody | Nothing. An agent's desktop needs it | It goes on, and a program started behind can open the card for drawing (M, T1940) |
| Keyboard, pointer, touch | In front | The login service mutes them (D) | It lost them at the lock |
| Arrangement and scale of the screens | Each person's own | Each compositor sets its own when it comes to the front | No change until the return |
| Camera, microphone | In front | The person's own sound server lets go of every device. A sandboxed app gets them only from that server (D190, T1740) [OS] | The same as when a camera is unplugged |
| Speakers | In front (D265) | The same: 0.05 s after the change its server lets go, and after 0.11 s the other's has them (M, T1940) | Its sound goes nowhere, and a player goes on into silence (M, T1940). So the desktop's own program pauses the players it knows as it goes behind, as the media key does (T2489). It starts none again. One that cannot pause goes on into silence |
| Bluetooth headphones | In front | The sound server's manager gives them up when its session is not in front (D) [OS] | As the speakers |
| Brightness, Bluetooth keyboards and mice, printers, Wi-Fi | The computer's | Nothing | Nothing |
| A USB stick | Whoever opened it. A new one goes to whoever is in front | Nothing. The other can neither open nor eject it without an administrator's password (M, T1940) | It keeps its files open |
| A security key | In front | The login service, with the change | No app gets one directly. A browser will have a way of its own first [OS] |
| A fingerprint reader | Not used yet | | Later a finger counts only for whose locked screen is in front |

**The camera, the microphone and the speakers come back when a session is opened, not when its locked screen comes**
[OS]. Else Tom's apps would have the camera before he has typed anything. The sound server's manager waits for
`LockedHint` (piece 1). What the login service hands over itself, a security key, comes with the change. A session that
locks and stays in front keeps what it was using, so a call goes on.

**An app gets these from the person's sound server alone, and a server that does not let go in 2 s is started again.**
[OS]

## 5. What a desktop behind may go on doing

| | Behind | On a Mac, from Apple's public pages, which are old and say little |
| --- | --- | --- |
| Music, a film | Its sound stops (D265) | Apple leaves it to each app to stop its sound (D). A writer on Macs says that none is heard (D, 2023) |
| A call | The hard case, below | Not known |
| Downloads, backups, updates of apps, a build in a dev environment | Go on | "Processes in a switched-out login session continue running as before" (D) |
| An agent at work, on its hidden desktop too | Goes on: "As long as the user is logged in, they can act" (D437) | Nothing like it |
| Notifications | Collected, silent, there at the return | Not known |
| A new window, or a dialog that asks something | Opens under the lock, and waits | Apps "do not receive input from the keyboard and mouse" (D) |

**A call that goes on while somebody else sits there.** Mei is in a call, and Tom picks himself. Her camera and her
microphone stop until she is back at her desktop: they would show and record Tom, who has agreed to nothing. The call
stays connected, and the others in it see and hear nothing of her. Tom does not hear them (D265). Nobody is
warned: Tom is told nothing of a call.

**The person in front should not feel what goes on behind.** [OS]

- **Everything of the person behind gets a smaller share of the processor,** their compositor too. A smaller share for
  their apps alone does nothing against another person's programs (M, T1940). With a fifth of the usual weight, and both
  keeping every processor busy, 2.0 processors each became 3.3 in front and 0.66 behind.
- **It is raised again as the first step of a change,** before "get ready", so that the change is not slow for it.
- **It counts only while the processor is full.** Otherwise what is behind runs as fast as ever.
- **A smaller share of the disk** showed no effect in the virtual machine. It is measured again on real hardware.

## 6. What a desktop behind costs

**The compositor knows from the login service,** which pauses its card. That is what locks it today (R, `Away`).

| | Today | To be |
| --- | --- | --- |
| Pictures for the screen | None (R, `render_udev` returns at once) | The same |
| An agent's hidden desktop | Not built (T1927) | Drawn, and only that |
| Apps that wait for the word to draw the next picture | Once a second, all in one wake-up (R, `src/unseen.rs`, T2314) | The same |
| Apps are told that they are not shown | Yes, `suspended` of the public window protocol (D; R, T2314) | The same |
| The desktop's own program: the bar's clock, the dock | Told that the screen is locked, as it is behind (R, T1781), and the same word once a second (R, T2314) | The same. It goes on collecting notifications |
| The request for a fast processor clock | Given back 0.3 s after the last picture (R, `src/speed.rs`) | The same. Not asked for by a hidden desktop's pictures |
| "Nobody is there" | Said as it leaves the front, and taken back as it returns (R, T2314) | The same |

**Why once a second and not never:** some programs do everything in one thread, their downloads too, and stand still
while they wait for the word. An app that listens to `suspended` does not ask, and costs nothing.

**What it holds in memory,** before any app: about 0.5 GB (E). That is 276 MB for the desktop's parts as one program (M,
D236), about 134 MB for the lock program (M, the lock page) and the compositor. The lock program stays loaded, as a
start could fail when memory is full. Without it a second desktop took 350 to 400 MB, and about 540 MB with its first
apps (M, T1940), which fits. **What the card's memory holds is not known.** One picture of a 2560 by 1600 screen is 16
MB (R), and several are kept. Nothing is freed until a figure shows that it matters.

| To measure | How | Where |
| --- | --- | --- |
| Pictures and wake-ups of a compositor behind, with ten apps, some drawing all the time | Its own counters and the kernel's, over a minute | Hosted machine |
| Memory of one, two and three desktops at rest | The sum for each person's slice | Image, then the test PC |
| Memory of the card, for each program | The kernel's per-program figures (`drm-resident-`, `drm-shared-`; D) | Test PC and laptop |
| Power, with and without a second desktop at rest behind | The laptop's battery, over half an hour each | Laptop |
| From the press on a picture to a field that takes keys. Goals (E): 1 s for somebody who is signed in, else 2 s. The part from the order to the first frame took 0.33 s, nearly all of it in the change of terminal (M, T1940) | The two compositors' logs, on one clock | Image, then real machines |

## 7. When memory runs out

This answers C12 of [spec 32](../../../../specs/32-guarantees-base-system.md). Pausing itself is not switched on yet (R,
T1308, T1622).

1. **Apps of the people behind are paused first,** the largest first, and an agent at work last: it is what they left
   running on purpose. Nobody is asked, and nobody is told.
2. **Then those in front,** and the person in front gets the dialog of D197. It lists their own apps. All of the others
   is one line, "Another person on this computer", with a size (R, spec 32), and cannot be ended from there.
3. **Nothing is ended without an answer** (D173), behind either.

**Today the guard pauses everybody's apps at once,** the largest first, whoever is in front (R, `os/memory-guard`). It
pushes out the memory of those behind first. Step 1, and that apps go on by themselves at a return (below), are not
built. [OS] The question, its one line for the others, and nothing of it at a locked screen are (T2487, T2317).

**Pausing alone frees nothing:** 206 MB were in use before, and 15 s after (M, T1940). It only stops an app from growing.
For room, the system also has to push the memory of a paused app into the compressed part (T1622). [OS]

- **What the other finds:** at their return their apps go on by themselves as far as there is room, the one last used
  first. Else they get the same dialog, about theirs.
- **A locked screen offers no app to end and names none** (R, spec 32).
- **Somebody who is signed in is never told "not enough memory"** at their return (section 9).

## 8. The computer as a whole

| | What happens |
| --- | --- |
| **Restart, shut down** | From the menu or a locked screen, with somebody else signed in: "Mei is signed in", and an administrator's password (D422). Unsaved work of the others is lost. From a locked screen the greeter comes and asks, so that no administrator's password goes through another person's programs |
| **Sleep, a closed lid** | Everybody's programs stop. The people behind are locked already. At waking the one who was in front is there, locked, also when a change was under way (section 3) |
| **Falling asleep by itself** | Counted by who is in front: the ones behind say "nobody is there" all the time. An agent at work behind keeps the computer awake as one in front does (D430), on battery too: limits exist only for a closed lid so far (spec 22, section 5.3) |
| **An update that waits for a restart** | Anybody signed in can install it (D112). The restart follows the first row |
| **A full disk** | The free space is divided between the people signed in, and again at each sign-in and sign-out (R, D155). So Mei's shrinks as Tom signs in, and a full folder of his does not fill hers. With no room for one more: "There is not enough room to open this account", as in the lock page |
| **Backups** | Go on every hour for everybody signed in (R, spec 20). Trouble with one is told to its own person |
| **Time is up** (spec 41) | The child's desktop locks, and their own locked screen says why. Others can be picked there. Their own password opens nothing until there is time again: a new answer of the service, `until` [OS]. No change of session is needed. It waits for the owner's answer on T1899 |

## 9. How many at once: no number of ours

| What limits it | How many |
| --- | --- |
| Terminals | Linux has 63 (D). From 8 on, that is 56 desktops |
| The service's connections for password checks | 32, one for each session (R, `THREADS`) |
| Memory | The real limit: about 0.5 GB for a desktop (E), its apps, and what is kept free (below) |

- **It is said at the sign-in of one more person, before the password:** "There is not enough memory until someone signs
  out or closes apps." It names nobody and no app, and is one line on a small screen in every language. It comes from a
  reading of memory at that moment, never from counting people. [OS]
- **From the second sign-in on room is kept free,** and not looked for when it is needed: for the greeter, one password
  check, one change, and an administrator who signs somebody out. That is about 0.8 GB (E): a check asks for 576 MB (R,
  spec 32), and the rest is the greeter. [OS]
- **A third person on a computer with 8 GB:** three desktops and that room are about 2.3 GB (E), so the apps decide.
  Where the line is, is not known.

## 10. What one person can learn of the other

| | Seen by the other |
| --- | --- |
| Name, picture, color | Yes: the approved look, D111 |
| **That somebody is signed in,** or signing out | Yes, by anybody who stands there, at the greeter too. By looking again one learns when Mei comes and goes, but not since when. It is so on purpose: it says whose work a restart would end (D422) |
| Their own wallpaper, larger text, contrast, screen reader | Once that person is picked. On purpose: it is their own screen, and they type there |
| That something behind uses much memory, that an agent keeps the computer awake | One line, "Another person on this computer", where memory runs out or the reason is shown (R, spec 32) |
| Their wait after wrong passwords | Once that person is picked. Whoever types wrong ones for them makes them wait, 8 hours at most: the owner's choice (T1276). The recovery key opens at once |
| Number or names of apps, windows, files; the title of the music, that music plays | No |
| Notifications, and how many | No. For their own locked screen the owner's answer of the lock page holds |
| Networks | Known networks are the computer's (R, spec 04). Whether one person's VPN carries the other's traffic is asked already (Q401) |

**What a program of one person can read about the other's** is the base system's to list, and to check on an image with
two people signed in, before several people are offered. [OS]

## 11. Signing another person out

- **It is needed** when a desktop hangs, when somebody has left for a week, and when memory is short. So its room is in
  what is kept free (section 9). Without it only a restart helps, which an administrator can do already (D422).
- **It ends the person's programs.** What an app has not saved is lost. The question names the person and nothing else.
- **Where it is asked for:** at the greeter, or in the administrator's own desktop. Never on the other's locked screen,
  where the administrator's password would go through that person's programs. Its look is not designed.
- **The service ends the session as it ends any** (D404). The person finds a line about it at their next sign-in. [OS]

## 12. Ways that were rejected

| Way | Why not |
| --- | --- |
| Tom types his password on Mei's locked screen | Her compositor would hold his password, and would need the right to sign others in |
| The greeter takes every password | It has not the person's own layout, language and screen reader. It would spare one change |
| The greeter is what is seen whenever the screen is locked | A change of session at every lock and unlock, no wallpaper of one's own, and the approved moves would have to cross two compositors |
| The greeter runs all the time | Memory for a rare press. If its start is too slow, it starts at the first touch of a locked screen |

## 13. The pieces, in order

Each lands alone, after steps 5, 8 and 10 of the lock page (the lock program, the greeter, the account cards). How long
that takes is not known. The check has to be seen failing first.

| # | Whose | What | The check | Where |
| --- | --- | --- | --- | --- |
| 1 | Ours | `LockedHint`, by section 3's table | Two sessions on a virtual card: the hint comes only after a shown frame; a screen added while locking delays it; a killed compositor leaves none | Hosted |
| 2 | Ours | A desktop behind costs nothing: `suspended`, one word a second, the desktop's own program told, "nobody is there" at once | Ten test apps behind: no picture, one timer of ours a second (the apps' answers wake it too), none once all have stopped asking; a program with one thread goes on | Hosted |
| 3 | [OS] | A terminal for each session. The greeter comes when the one in front ends for good. The right to change sessions is closed to everybody else, and the terminal's file is not the person's (T1980) | Two people signed in; a change of session by another program is refused; with Mei's desktop open the greeter is refused; Mei signs out and it comes; Tom's killed for good behind her changes nothing on the screen | Image |
| 4 | [OS] | One place that changes who is in front, and the greeter over somebody else's locked session: the numbers, the three words, the way back, the order at a sleep, "not enough memory" | Two picks at once: the second is told "One moment…"; the service killed, and a sleep, at each step: a screen that takes a password is in front after; Tom's compositor stopped: Mei is back within 4 s; one that sets up its screens for 8 s is not sent back | Image |
| 5 | Ours | The compositor's half of 4: asks after a press, learns the three words, takes no key on a screen that nobody picked. The covers' way to another person. The lock key, as section 3 has it | Against a stand-in for the service: no press, no request; a late "right" opens nothing; "open" counts once, behind, and not after "lock" or a sleep; with no lock program somebody else signs in; a full-screen window is gone after the lock key, with each layout, with a service and without | Hosted |
| 6 | Ours | The lock program's half: the others' pictures, the change of color, a new picture before a change, the words | Pictures against the approved ones; with the clock an hour further on while it was behind, its first picture has the right time | Hosted |
| 7 | [OS] | Devices follow the front, the camera and the microphone only once opened. The sound of the one behind stops (D265) | An app with camera, microphone and sound open, and one that opens them behind: each is without them; with the locked screen in front still | Image, then a laptop |
| 8 | Both | Memory: the order of section 7, the other's one line, the room that is kept free | Two people, memory filled from behind, then from in front: no name of an app in the other's dialog, each comes back with their password, and an administrator signs the other out | Image |
| 9 | Both | The change on real screens: two arrangements, own wallpapers, a crash behind | The lab's capture over 200 changes: no console, no black, nothing of a desktop; times, limits and memory measured | Real machines |
| 10 | Both | An administrator signs another person out (D265). "Time is up" | Whoever may not do it is refused, in words; the person finds the line; no way asks for it on the other's locked screen | Image |

- **A rule: in an image for people the others' pictures stay switched off until 7 and 8 are in.** The test images have
  them from 6 on, and 9 can start then.
- **5 lands before 4,** so that the compositor knows the words when the service first says them. The permission file
  goes when both are on `main`.
- **3, 4 and 5 are read by both outside readers before they land,** together if they are ready together.

### Sentences of the lock page that change

The last three when "open" is on `main` on both sides. The others are changed (T2315).

| Section | Today | Then |
| --- | --- | --- |
| 1 | "What changes is a page of its own (T1939), not written yet" | "What changes is in [several-people.md](several-people.md)" |
| 3, At a sign-in | "A session gets one of a small fixed set from 8 on" | "A session gets the first free one from 8 on." |
| 3, What starts it | "It ends by itself after each sign-in" | The same, with "and once a locked screen has come to the front" |
| 3, At a sign-out | "**The session's own unit brings the greeter to the front** when it ends for good" | "The session's own unit asks the account service for the greeter when it ends for good and was in front" |
| 4, The program that draws | "'Submit' and, in the greeter, 'this person is chosen' count only after a press" | Without "in the greeter" |
| 4, The cover | "the padlock stands alone, with no field, until there has been somebody to ask" | "one person is shown at a time (several-people.md)" |
| 5, last lines | "An app in full screen can draw an imitation of the lock screen: section 13, question 5." | The same, with "and several-people.md, section 3" |
| 7, Sleep, step 1 | "The compositor holds a 'delay' lock on sleep all the time." | "The compositor in front holds a 'delay' lock on sleep." |
| 8, Ctrl+Alt+F1 to F12 | "Refused. They lead to text consoles." | "Refused, in the product also while it is open." |
| 8 | "Its rule for them waits for the owner (T878)." | "With others signed in the sign-in screen asks for an administrator (D422)." |
| 9 | "On a locked screen only the person it belongs to is shown." | "On a locked screen everyone is shown, as at the sign-in screen." |
| 9 | "There is one desktop session at a time today" | "One desktop session is in front, others can be behind." |
| 12, step 13 | "with a page of its own before it is built (T1939)" | "in the ten pieces of several-people.md" |
| 1; 12, step 1b | "Only the first one of a session may open by itself, once, because the sign-in has just happened."; "the permission of the first start" | "It opens once at the account service's word, because the sign-in has just happened."; "the word 'open'" |
| 3, At a sign-in, 4 | "The helper brings the session to the front by its id." | "The account service says 'open' to it and brings it to the front.", with the limits of section 3 here |
| 4, Every event; After a crash | "So a session that starts behind the sign-in screen does not lose its permission to open by it."; "**The first start of a session may open, once.**", with the two points after it | Go. "**A session opens once at the word 'open'**", as section 3 here has it |

## 14. Questions for the owner, answered

Both as picked, on 2026-12-28 ([D265](../../../../decisions/D265-the-sound-of-a-desktop-behind-stops.md)): "it stops, and an administrator".

**1. When somebody else comes to the front, does the sound of the desktop behind stop?**

| | For | Against |
| --- | --- | --- |
| **It stops** (the pick). Music is paused where it was, and goes on when you press Play again. Other sounds are silent | Whoever sits there has the speakers to themselves. A call behind would otherwise be heard by whoever sits there. It is what one writer describes of a Mac | Your alarm does not ring while somebody else is in front. If its app sends a notification, that waits for you (R, T1781). A call behind goes silent on both sides |
| **It goes on** | Music for the room goes on, and one can go on listening to a call | The person in front cannot stop it. It costs a sound server for the whole computer, which we do not have: a sound card's output can be open for one program at a time (M, on the test PC), so the person in front would have none |
| **Each person chooses for their own** | Both are possible | The same cost, and the person in front has no say in it |

**2. Who may sign out somebody else, whose desktop is behind?**

| | For | Against |
| --- | --- | --- |
| **An administrator, with their password** (the pick) | They can end everybody's desktop already, by a restart (D422). It has to work when memory is short: room for it is kept free (section 9) | What the other had not saved is lost. The others have to ask an administrator |
| **Nobody** | Nobody's work is ever ended from outside | Only a restart helps then, and that ends everybody's |
| **Anybody who has an account here** | Never stuck | A child can end a parent's work |

## Sources

- Apple, [Fast User Switching](https://developer.apple.com/library/archive/documentation/MacOSX/Conceptual/BPMultipleUsers/Concepts/FastUserSwitching.html) and [User Switch Notifications](https://developer.apple.com/library/archive/documentation/MacOSX/Conceptual/BPMultipleUsers/Concepts/UserSwitchNotifications.html), an archive. [Switch quickly between users](https://support.apple.com/guide/mac-help/switch-quickly-between-users-mchlp2439/mac) says nothing on sound, limits or signing others out.
- [Fast user switching: how it works and when to use it](https://eclecticlight.co/2023/03/22/fast-user-switching-how-it-works-and-when-to-use-it), a writer's article of 2023, not Apple's.
- [The login service's interface](https://www.freedesktop.org/software/systemd/man/latest/org.freedesktop.login1.html); [the sound server's manager and Bluetooth](https://pipewire.pages.freedesktop.org/wireplumber/daemon/configuration/bluetooth.html).
- [The window protocol](https://wayland.app/protocols/xdg-shell), the state `suspended`, since version 6.
- The kernel's [memory figures of graphics drivers](https://docs.kernel.org/gpu/drm-usage-stats.html) and [list of devices](https://docs.kernel.org/admin-guide/devices.html), for the terminals.
- Ours: specs 04, 20, 26, 31, 32, 34 and 41; D111, D112, D155, D173, D190, D197, D236, D241, D252, D404, D422, D430,
  D437.
