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
- **To go back it is the same.** Tom's screen is locked, Mei presses her picture and types her password. Her windows are
  where they were.
- **There is no other way** from one person to another, and it always takes the password of the one who comes. No
  desktop comes to the front by itself.
- **Mei's downloads, builds, backups and agents go on behind.** Her camera and her microphone stop. Whether her music
  stops is question 1.
- **Neither learns what the other has open.** Tom sees that Mei is signed in, and nothing of what she does.
- **Restarting the computer while Mei is signed in asks for an administrator,** as decided (D422).
- **An app of Mei's could draw a false locked screen.** Tom makes sure with one key, Control-Command-Q, before he types.
- **There is no fixed number of people.** When memory is too short for one more desktop, the screen says so before Tom
  types anything.

**Two questions are the owner's** (section 14): the sound of a desktop behind, and who may sign another person out.

## 2. Marks and words

Claims are marked **(R)** read in our source or specs, **(M)** measured, where is said, **(D)** read in public
documentation (Sources), **(E)** an estimate or a judgment. What has no mark is proposed here. **[OS]** marks what the
base system's side builds or finds out, agreed with its coordinator on 2026-12-27.
**In front** is the one session that has the screen. The others are **behind**. The **cover**, the **lock program** and
the **greeter** are the lock page's words: what the compositor draws by itself while locked, the program that draws the
approved look, and the session before anyone has signed in. The **service** is the account service.

## 3. The change from one person to another

### The rule

**A password is typed only into the chosen person's own locked screen, or into the greeter if they have no session.**

| Who is picked | What comes to the front |
| --- | --- |
| Somebody who is signed in | Their own locked screen: their compositor, their lock program |
| Somebody who is not | The greeter, with that person chosen. From there it is section 3 of the lock page |

- **A pick opens nothing.** It changes which locked screen is in front. A session opens at the word "right" on its own
  check, and by its first start's permission, as today (R, `src/lock.rs`).
- **The one behind learns that it was picked from the service,** never from the compositor in front. The two have no
  connection with each other.
- **The person has their own keyboard layout, language and screen reader** while they type. No password passes
  through another person's programs, as long as the locked screen is a real one ("A copy of the locked screen", below).
- **Every locked screen shows the same row of pictures,** Tom's too, with the chosen one marked. So a wrong pick is one
  press away from where one was.
- **While nobody is at the computer** the last person's own locked screen stays in front. The greeter is there only when
  the session in front has ended, or to sign somebody in.

### Picture by picture

| | On the screen. Mei is in front, locked; Tom is signed in, behind | What happens | Limit | Past it |
| --- | --- | --- | --- | --- |
| 1 | Mei's locked screen. Tom's picture is pressed | Mei's lock program says "this person is chosen". Her compositor takes it only after a press that it saw, empties the field, ends a check, and asks the service | 1 s | "Cannot change now", on Mei's screen |
| 2 | Her background turns into Tom's color in 0.6 s, with his name and picture. No field yet | The service tells Tom's compositor to get ready. His lock program draws a new picture: its last one may be hours old, clock and all | 2 s | His cover comes instead |
| 3 | The same picture | The service brings Tom's session to the front. Its first frame is shown, and his compositor says so (`shown N`, T1934) | 3 s | Mei's session is brought back, and says "Tom's desktop does not answer" |
| 4 | Tom's locked screen, with the field. A wallpaper of his own comes now, by the approved change of 0.6 s | Keys count from the first frame on. Mei's compositor has given up the screen and is locked, whatever it was before | | |
| 5 | **Right:** the approved move into his desktop | His compositor opens | | |
| | **Wrong:** "Incorrect password", and he stays here | His count goes up, nobody else's. While he has to wait, others can still be picked | | |

If Tom is not signed in, two steps differ:

- **Step 2:** the service first looks whether there is room for one more desktop (section 9). Then the greeter starts
  behind, with Tom chosen. Mei's lock program goes on drawing his color and says nothing for the first 1.5 s, then
  "One moment…". A greeter that is not ready after 10 s is "Cannot change now".
- **Steps 3 to 5:** the greeter comes to the front with the field. At the right password Tom's session starts behind it
  and takes over, by the lock page's table. Mei's session is not touched.

From the greeter, somebody who is signed in is reached by the same steps 2 and 3, and the greeter ends after that
session's first frame. **Going back is the same table with the names changed.** Escape only empties the field.

### Why no other picture can come in between

- **The last picture of the one is a locked one,** and the first of the other too. A locked compositor does not draw the
  desktop at all (R), so there is no frame that could have something of it.
- **The old picture stays until the new one's first frame** (M, step 0 of the lock page, on three cards). That came 6 to
  24 ms after the order on a hosted runner, and 42 ms after it in a virtual machine (M, T1306).
- **The picture handed over is one that both can draw:** the gold in the chosen person's color, at the same moment of
  the scene's own time. A person's own wallpaper is in their folder, and only their own side may show it.
- **Two arrangements of screens may differ.** Then the change of mode can be seen, for how long is not known (piece 9).
- **Keys pressed during the change are dropped,** never kept by the side that leaves. No field shows until they count.

### When a desktop behind has failed

| Case | What Tom finds at step 1 |
| --- | --- |
| His compositor crashed and is back | His locked screen, as always. His windows went with the crash (R, the lock page) |
| It crashed past its limit, or its start failed | He is no longer "Signed in". The greeter comes, and he signs in again |
| It hangs | Step 3's limit: back to Mei, with words. The watch on its unit ends it after 5 minutes, and it starts again, locked. That watch holds only while a compositor says that nobody is there (R, spec 34), so one behind says it at once |
| It dies at the very change | For a moment his empty terminal (M, the trial of the lock page). The service watches his unit too, so Mei's session is back at once and not after 3 s. Terminals from 8 on have no text login. [OS] |
| His folder is still being closed | "Signing out…", as in the lock page (D404) |

- **When the session in front ends,** by a sign-out or a crash past its limit, the greeter comes, with the others shown
  as "Signed in". Never another person's locked screen by itself. Today the greeter stays away while any person's
  session runs (R, `rouge-screen`): it has to come when the others are behind. [OS]
- **The end of a session behind brings nothing to the front,** as today.

### Who asks, and who is believed

- **The compositor in front asks the service,** on the connection that it has for its password checks. The service
  answers there only the leader of a login session that our sign-in opened (R, `os/accounts/src/check.rs`). So the
  request itself says that this session is locked, by the one program that knows. The service looks itself whether it is
  the one in front. [OS] The greeter asks on its own socket, as for a sign-in.
- **Our compositor learns two things** on that connection: the request to choose, and the service's word to get ready.
  Today it closes the connection when the service speaks unasked (R, `src/check.rs`).

### "Locked", said to the login service

The login service keeps a hint for each session, `LockedHint` (D). Our compositor does not set it today (R).

| | The hint |
| --- | --- |
| **Set** | Once every lit screen has shown a frame with the cover or the lock program alone (R, `Lock::is_said` knows this). Behind, or with no screen lit, at once |
| **Taken back** | When the check says "right", before the first frame with anything of the desktop. Also by the permission of a first start. By nothing else |
| **A screen is plugged in while locked** | It stays. The new screen's first frame is the cover, in the commit that lights it |
| **A screen is plugged in while locking** | It is counted too, and the hint waits for its frame |
| **The compositor dies** | Its login session ends, and the hint with it. The new session has none until its own first locked frame was shown. Until then it counts as not locked |

**The hint is for whoever wants to know. A change rests on the compositor's own word.** Any program of the same person
can set the hint (R, the login service's public source, at our version). So the service goes by the request above; and
where nobody asks for a change, it orders the lock and waits for "locked" on the same connection. Each order has a
number that comes back in its answer, so a late "locked" counts for nothing else. [OS] And whatever is believed, **a
compositor that leaves the front locks itself** (R).

### A copy of the locked screen

A full-screen app of Mei's can draw a locked screen with Tom's name and a field. The lock page names this as a limit
(sections 5 and 13). With several people it weighs more: Tom sits down before somebody else's programs.

- **What helps is a key that the compositor hears before any app.** One exists: Control-Command-Q, which locks. No app
  gets it, and none can ask for it (R, `src/state.rs`). On a copy the real locked screen comes. On a real one, and at
  the greeter, nothing happens. So after the press it is real in either case.
- **One case is missing.** While the password cannot be checked the key is refused (R, `lock_order`), and a copy would
  stay. Then the key has to lead to the desktop, out of any full screen (piece 5).
- **The owner's answer was the key that always leads back to the desktop** (the lock page, question 5; D84). It ends a
  copy as well. It is not chosen yet (Q99) and not built (T107). Until then the key that locks does it.
- **What a person has to know:** where somebody else was at the computer, press Control-Command-Q before the password.
  It is told where an account is added and at a first sign-in. A locked screen cannot tell it: a copy would not.
- **What stays a limit:** nobody can be made to press it, and who does not can be deceived. A secret picture of Tom's
  would not help, as anybody can pick him and see it.

### No second way

- **Ctrl+Alt+F1 to F12 are refused in the product, locked or not.** With several people they would lead from one to
  another without the table above. In the test images they stay.
- **Only the service may bring a session to the front.** The login service's own rule lets any program of a person at
  the computer do it without a password (R, its public rules file). It is closed for people, with piece 4. [OS]

## 4. What belongs to whoever is in front

The login service moves the permission of a device from one person to the other when the session in front changes (R,
spec 04). A permission is asked when a device is opened (E), so **what is open already may go on.** What does is found
out on an image with two people signed in, before piece 3 is built, for every row marked [OS].

| | Whose | What takes it from the one behind | What an app behind sees |
| --- | --- | --- | --- |
| The screens | In front | The login service pauses the card (D, R) | "Not being shown" (section 6) |
| Drawing with the card | Everybody | Nothing. An agent's desktop needs it | It goes on. [OS]: that a program started behind can still open the card for drawing |
| Keyboard, pointer, touch | In front | The login service mutes them (D) | It lost them when the screen locked |
| Arrangement and scale of the screens | Each person's own | Each compositor sets its own when it comes to the front | No change. A monitor pulled out meanwhile is noticed at the return |
| Brightness, keyboard light | The computer's | Nothing. They stay as they are | |
| Camera, microphone | In front | The person's own sound server, which lets go of every device. A sandboxed app has no device of its own, and gets all from that server (D190, T1740) [OS] | The same as when a camera is unplugged |
| Speakers | In front (question 1) | The same [OS] | Its sound goes nowhere. A player that can be told is paused |
| Bluetooth headphones | In front | The sound server's manager gives them up when its session is not in front (D). [OS]: seen on an image | As the speakers |
| Bluetooth keyboards and mice, printers, Wi-Fi | The computer's | Nothing | Nothing |
| A USB stick | Whoever opened it. A new one goes to whoever is in front | Nothing yet [OS] | It keeps its files open |
| A security key | In front | [OS] | [OS] |
| A fingerprint reader | Not used by the lock screens yet | | When it is, a finger counts only for the person whose locked screen is in front |

**The devices come back when a session is opened, not when its locked screen comes** [OS]. Else Tom's apps would have
the camera before he has typed anything, with Mei standing there. A session that locks and stays in front keeps what it
was using, so a call goes on. Who tells the sound server, the service or the compositor of that session, is settled with
piece 7.

## 5. What a desktop behind may go on doing

| | Behind | On a Mac, from Apple's public pages, which are old and say little |
| --- | --- | --- |
| Music, a film | **Question 1** | Apple's guide leaves it to each app to stop its sound (D). A writer on Macs says that none is heard (D, 2023) |
| A call | The hard case, below | Not known |
| Downloads, sync | Go on | "Processes in a switched-out login session continue running as before" (D) |
| A build in a dev environment | Goes on | The same sentence |
| An agent at work, on its hidden desktop too | Goes on: "As long as the user is logged in, they can act" (D437) | Nothing like it |
| Updates of apps | Go on | Not known |
| Notifications | Collected, silent, there at the return | Not known |
| A new window, or a dialog that asks something | Opens under the lock, and waits | Apps "do not receive input from the keyboard and mouse" (D) |
| Keeping the screen on | Has no effect: the window is not seen (R, D241) | Not known |

**A call that goes on while somebody else sits there.** Mei is in a call, and Tom picks himself.

- Her camera and her microphone stop at the change: they would show and record Tom, who has agreed to nothing.
- The call stays connected. The others in it see and hear nothing of her, as when a camera is unplugged. What they say
  is sound of a desktop behind: question 1. If it went on, Tom would hear Mei's call.
- Nobody is warned, as Tom is told nothing of a call. Back at her desktop, both devices return.

**The person in front should not feel what goes on behind.** The people behind get a smaller share of the processor and
the disk. How much smaller is measured before it is ruled. [OS]

## 6. What a desktop behind costs

**The compositor knows from the login service,** which pauses its card. It is the event that locks it today (R, `Away`).
From then on:

| | Today | To be |
| --- | --- | --- |
| Pictures for the screen | None (R, `render_udev` returns at once) | The same |
| An agent's hidden desktop | Not built (T1927) | Drawn, and only that |
| Apps that wait for the word to draw the next picture | None is sent (R) | Once a second, all in one wake-up, as for a covered window |
| Apps are told that they are not shown | No (R) | Yes, `suspended` of the public window protocol, which names a locked screen as a case (D) |
| The desktop's own program: the bar's clock, the dock | Not told | Told by the compositor's feed. It draws nothing and goes on collecting notifications |
| The request for a fast processor clock | Given back 0.3 s after the last picture (R, `src/speed.rs`) | The same. Not asked for by a hidden desktop's pictures |
| "Nobody is there" | Said after the usual wait | Said as it leaves the front |
| The lock program | Not built (step 5 of the lock page) | Draws nothing until step 2 of a change |
| The watch on a hung compositor | One wake-up a minute (R, spec 34) | The same |

**Why once a second and not never:** some programs do everything in one thread, and stand still while they wait for the
word to draw. Their download would stand still too. An app that listens to `suspended` does not ask, and costs nothing.

**What it holds in memory,** before any app: about 0.5 GB (E). That is 276 MB for the desktop's parts as one program (M,
D236), about 134 MB for the lock program (M, the lock page) and the compositor. Ending the lock program behind, and
starting it again at step 2, would save its part for each person. The first version does not: it would be missing just
when memory is full.

**What the card's memory holds is not known.** One picture of a 2560 by 1600 screen is 16 MB (R), and a compositor and
its apps keep several. Nothing is freed at the change until a figure shows that it matters.

| To measure | How | Where |
| --- | --- | --- |
| Pictures and wake-ups of a compositor behind, with ten apps of which some draw all the time | Its own counters, and the kernel's count of switches, over a minute | Hosted machine |
| Memory of one, two and three desktops at rest | The sum for each person's slice | Image, then the test PC |
| Memory of the card, for each program | The kernel's per-program figures (`drm-resident-`, `drm-shared-`; D) | Test PC and laptop |
| Power with one desktop, and with a second at rest behind | The laptop's battery, over half an hour each | Laptop |
| From the press on a picture to a field that takes keys. Goals (E): 1 s for somebody who is signed in, 2 s for somebody who is not | The two compositors' logs, on one clock | Image, then real machines |

## 7. When memory runs out

It answers C12 of [spec 32](../../../../specs/32-guarantees-base-system.md) for the desktop's side. The guard is one
service for the whole computer (R). Pausing itself is not switched on yet (R, T1308, T1622).

1. **Apps of the people behind are paused first,** the largest first, and an agent at work last: it is what they left
   running on purpose. Nobody is asked, and nobody is told.
2. **Then those in front,** and the person in front gets the dialog of D197. It lists their own apps. Everything of the
   others is one line, "Another person on this computer", with a size (R, spec 32). It cannot be ended from there.
3. **Nothing is ended without an answer** (D173), behind either.

- **What the other finds:** at their return their apps go on by themselves as far as there is room, the one last used
  first. If there is not enough, they get the same dialog, now about theirs.
- **A locked screen offers no app to end and names none** (R, spec 32).
- **A person who comes back is never refused for memory** beyond the rule for one password check (the lock page, section
  8). Only a new desktop can be.

## 8. The computer as a whole

| | What happens |
| --- | --- |
| **Restart, shut down** | From the menu or a locked screen, with somebody else signed in: "Mei is signed in", and an administrator's password (D422). Unsaved work of the others is lost, as decided there. On a locked screen it leads to the greeter, which asks: an administrator's password is not to go through another person's programs either |
| **Sign out** | Ends one's own session only. The greeter comes, and the others are "Signed in" |
| **Sleep, a closed lid** | Everybody's programs stop. The people behind are locked already, and their compositors hold nothing up. At waking the one who was in front is there, locked |
| **Falling asleep by itself** | Counted by who is in front: the ones behind say "nobody is there" all the time. An agent at work behind keeps the computer awake as one in front does (D430) |
| **An update that waits for a restart** | Anybody signed in can install it (D112). The restart follows the first row |
| **A full disk** | The free space is divided between the people signed in, and again at each sign-in and sign-out (R, D155). So Mei's free space shrinks as Tom signs in, and a folder of his that is full does not fill hers. With no room for a new one it is the lock page's row, "There is not enough room to open this account" |
| **Backups** | Go on every hour for everybody signed in, behind too (R, spec 20). A backup's trouble is told to its own person |
| **Time is up** (spec 41) | The child's desktop locks, and their own locked screen says why. Others can be picked there. Their own password opens nothing until there is time again: a new answer of the service, `until`, with the time or without [OS]. So no change of session is needed. It waits for the owner's answer on T1899 |

## 9. How many at once: no number of ours

| What limits it | How many |
| --- | --- |
| Terminals | Linux has 63 (D). From 8 on, that is 56 desktops |
| The service's connections for password checks | 32, one for each session (R, `THREADS`) |
| Memory | The real limit: about 0.5 GB for a desktop (E), its apps, and 512 MB free for one password check (R) |

- **It is refused before the password,** at the press on the picture: "There is not enough memory to open another
  desktop." Under it: "Someone who is signed in can close apps or sign out." It names nobody and no app.
- **It comes from a reading of memory at that moment,** never from counting people: is there room for one check and one
  more desktop, with something to spare? The figure comes from section 6's second row. [OS]
- **A third person on a computer with 8 GB:** three desktops alone are about 1.5 GB (E), so the apps decide. Beside
  small ones the third gets in; beside large ones they read the words above. Where the line is, is not known.
- **If memory runs out after that answer,** the sign-in fails in words as any other, and nobody's desktop is touched.

## 10. What one person can learn of the other

| | Seen by the other |
| --- | --- |
| Name, picture, color | Yes: the approved look, D111 |
| **That somebody is signed in,** or signing out | Yes, by anybody who stands there, at the greeter too. So one learns that Mei has a desktop open, and by looking again when she comes and goes. Not since when, nor when she was last there. It is so on purpose: it says whose work a restart would end (D422) |
| Their own wallpaper | Once that person is picked, if they are signed in |
| That something behind uses much memory | One line with a size, only when memory runs out |
| Their wait after wrong passwords | Only once that person is picked |
| Number or names of apps, windows, files; the title of the music, that music plays | No |
| Notifications, and how many | No, on another person's locked screen. On their own, the owner's answer of the lock page holds |
| Networks | Known networks are the computer's and everybody sees them (R, spec 04) |
| A VPN | Whether one person's carries the other's traffic is asked already (Q401) |
| That an agent works, or keeps the computer awake | "Another person on this computer", where the reason is shown (R, spec 32) |

**What a program of one person can read about the other's** is the base system's to list, and to check on an image with
two people signed in, before several people are offered. [OS]

## 11. Signing another person out: the facts for question 2

- **An administrator can end everybody's desktop already,** by a restart (D422). Nobody else can, except with the power
  button.
- **It is needed** when memory is short, when a desktop hangs, and when somebody has left for a week.
- **It ends the person's programs.** Those that keep their state come back at the next sign-in; what an app has not
  saved is lost. The question names the person and says nothing of what they have open.
- **Where it is asked for:** at the greeter, or in the administrator's own desktop. Never on the other's locked screen,
  where the administrator's password would go through that person's programs. Its look is not designed.
- **The service ends the session as it ends any** (D404). The person finds a line about it at their next sign-in. [OS]

## 12. Ways that were rejected

| Way | Why not |
| --- | --- |
| Tom types his password on Mei's locked screen | Her compositor would hold his password, and would need the right to sign others in |
| The greeter takes every password, and tells the session to open | A second thing that can open a lock. It could be done with a permission like the first start's, and would spare one change. It would also need the greeter in memory for each unlock by another |
| The greeter is what is seen whenever the screen is locked | Two changes of session at every lock, no wallpaper of one's own, and the approved move between the desktop and the lock would have to cross two compositors |
| The greeter runs all the time | A compositor and a lock program in memory for a rare press. If its start is too slow, it starts at the first touch of a locked screen instead |

## 13. The pieces, in order

Each lands alone, after steps 5, 8 and 10 of the lock page (the lock program, the greeter, the account cards). How long
all of it takes is not known. The check is the one that has to be seen failing first.

| # | Whose | What | The check | Where |
| --- | --- | --- | --- | --- |
| 1 | Ours | `LockedHint`, by section 3's table | Two sessions on a virtual card: the hint comes only after a shown frame; a screen added while locking delays it; a killed compositor leaves none | Hosted |
| 2 | Ours | A desktop behind costs nothing: `suspended`, one word a second, the desktop's own program told, "nobody is there" at once | Ten test apps behind: no picture, at most one wake-up a second, none once all have stopped asking; a program with one thread goes on | Hosted |
| 3 | [OS] | A terminal for each session. The greeter may come over somebody else's locked session, and when the one in front ends | Two people signed in; with Mei's desktop open the greeter is refused; Mei signs out and it comes; Tom's killed for good behind her changes nothing on the screen | Image |
| 4 | [OS] | The request to choose, the way back after 3 s, "not enough memory". Only the service changes sessions | From any other program refused, a change of session too; Tom's compositor stopped: Mei is back within 4 s; no room: the words come and no password was asked | Image |
| 5 | Ours | The compositor's half of 4: asks after a press, gets ready and locks at the service's word. The lock key leads to the desktop when nothing can be checked | Against a stand-in for the service: no press, no request; a change while a check runs ends it, and its late "right" opens nothing; a full-screen window is gone from the screen after the lock key, with a service and without | Hosted |
| 6 | Ours | The lock program's half: the others' pictures, the change of color, a new picture before a change, the words | Pictures against the approved ones; with the clock an hour further on while it was behind, its first picture has the right time | Hosted |
| 7 | [OS] | Devices follow the front, the camera and the microphone only once opened. The sound as question 1 is answered | An app with camera, microphone and sound open, and one that opens them behind: each is without them; with the locked screen in front still | Image, then a laptop |
| 8 | Both | Memory: the order of section 7, the other's one line | Two people, memory filled from behind, then from in front; no name of an app in the other's dialog | Image |
| 9 | Both | The change on real screens: two arrangements, own wallpapers, a crash behind | The lab's capture over 200 changes: no console, no black, nothing of a desktop; the times and the memory of section 6 | Real machines |
| 10 | Both | Signing another person out, as question 2 is answered. "Time is up" | Whoever may not do it is refused, in words; the person finds the line; no way asks for it on the other's locked screen | Image |

- **With 3 to 6 done two people can use the computer.** With 7 they can do it in private: the first version needs it. 8
  waits for pausing to be switched on, and 9 can start as soon as 6 is there.
- **3, 4 and 5 are read by both outside readers before they land,** together if they are ready together.
- **Not to be known without an image:** every [OS] of section 4. **Not without a real machine:** the card's memory, the
  time to the field, and what is seen when two arrangements differ.
- **The desktop asks of the base system** pieces 3, 4 and 7, the order in 8, and the room for one more desktop. **It
  gives** the hint, "choose" and "locked" on the check's connection, and the measured memory of one desktop.

### Sentences of the lock page that change, once this page is agreed

| Section | Today | Then |
| --- | --- | --- |
| 1 | "What changes is a page of its own (T1939), not written yet; section 9 says what is known." | "What changes is in [several-people.md](several-people.md)." |
| 3, At a sign-in | "A session gets one of a small fixed set from 8 on, so a second person can sign in while the first is still being signed out." | "A session gets the first free one from 8 on." |
| 3, What starts it | "a sign-out; a session that ends in any other way, a crash past its limit included" | The same, with "if that session was in front" |
| 3, What starts it | "It ends by itself after each sign-in" | "It ends by itself after each sign-in, and once it has brought a locked screen to the front" |
| 4, The program that draws | "'Submit' and, in the greeter, 'this person is chosen' count only after a press" | "'Submit' and 'this person is chosen' count only after a press" |
| 5, last lines | "An app in full screen can draw an imitation of the lock screen: section 13, question 5." | The same, with "and several-people.md, section 3" |
| 8, Ctrl+Alt+F1 to F12 | "Refused. They lead to text consoles." | "Refused, and in the product also while the screen is open." |
| 8 | "Its rule for them waits for the owner (T878)." | "With others signed in it leads to the sign-in screen, which asks for an administrator (D422)." |
| 9 | "On a locked screen only the person it belongs to is shown." | "On a locked screen everyone is shown, as at the sign-in screen." |
| 9 | "There is one desktop session at a time today" | "One desktop session is in front, and others can be behind it." |
| 12, step 13 | "with a page of its own before it is built (T1939)" | "in the ten pieces of several-people.md" |

## 14. Questions for the owner

**1. When somebody else comes to the front, does the sound of the desktop behind stop?**

| | For | Against |
| --- | --- | --- |
| **It stops** (the pick). Music is paused where it was, and goes on when you press Play again. Other sounds are silent | Whoever sits there has the speakers to themselves, and does not hear whose music it is. It is what one writer describes of a Mac | An alarm that you have set does not ring while somebody else is in front. If its app sends a notification, that waits in your column when you are back (R, T1781). A call behind goes silent on both sides |
| **It goes on** | Music for the room goes on, and one can go on listening to a call | The person in front cannot stop it, and hears the voices of a call that is not theirs. It costs a sound server for the whole computer, which we do not have: a sound card's output can be open for one program at a time (M, on the test PC), so without it the person in front would have no sound at all |
| **Each person chooses for their own** | Both are possible | The same cost, as it is no setting to add later, and the person in front has no say in it |

**2. Who may sign out somebody else, whose desktop is behind?**

| | For | Against |
| --- | --- | --- |
| **An administrator, with their password** (the pick) | They can do more than that already, by a restart. It frees memory without closing everybody's apps, and "not enough memory" can offer it: "An administrator can sign someone out." | What the other had not saved is lost. In a home with one administrator, the others have to ask |
| **Nobody** | Nobody's work is ever ended from outside | When memory is short or a desktop hangs, only a restart helps, and that ends everybody's |
| **Anybody who has an account here** | Never stuck | A child can end a parent's work |

## Sources

- Apple, [Fast User Switching](https://developer.apple.com/library/archive/documentation/MacOSX/Conceptual/BPMultipleUsers/Concepts/FastUserSwitching.html) and [User Switch Notifications](https://developer.apple.com/library/archive/documentation/MacOSX/Conceptual/BPMultipleUsers/Concepts/UserSwitchNotifications.html), an archive. [Switch quickly between users](https://support.apple.com/guide/mac-help/switch-quickly-between-users-mchlp2439/mac) says nothing on sound, limits or signing others out.
- [Fast user switching: how it works and when to use it](https://eclecticlight.co/2023/03/22/fast-user-switching-how-it-works-and-when-to-use-it), a writer's article of 2023, not Apple's.
- [The login service's interface](https://www.freedesktop.org/software/systemd/man/latest/org.freedesktop.login1.html); [the sound server's manager and Bluetooth](https://pipewire.pages.freedesktop.org/wireplumber/daemon/configuration/bluetooth.html).
- [The window protocol](https://wayland.app/protocols/xdg-shell), the state `suspended`, since version 6.
- The kernel's [memory figures of graphics drivers](https://docs.kernel.org/gpu/drm-usage-stats.html) and [list of devices](https://docs.kernel.org/admin-guide/devices.html), for the terminals.
- Ours: specs 04, 20, 26, 31, 32, 34 and 41; D111, D112, D155, D173, D197, D236, D241, D252, D404, D422, D430, D437.
