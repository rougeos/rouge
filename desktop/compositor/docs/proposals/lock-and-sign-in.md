# The lock screen and the sign-in screen

Design for task T1276. Nothing here is built. The look is settled and not open:
[kit/design/lock-screen.md](../../../../kit/design/lock-screen.md), section 4, "D, as the owner settled it". This page
says what stands behind it.

Claims are marked **(R)** read in our source or specs, **(M)** measured, where is said, **(D)** read in public
documentation (Sources), **(E)** an estimate or a judgment. What has no mark is proposed here. **[OS]** marks what the
base system's side builds or has told us, agreed with its coordinator on 2026-12-24.

## 1. In short

- **Locked is a state of the compositor.** The program that draws the lock screen cannot unlock it, and the screen is
  as locked without it: a plain color, dots for the password, and the password still works.
- **The compositor takes the password itself,** in memory that it zeroes. The drawing program is told how many dots to
  draw, never what was typed. JavaScript never has the text.
- **One program draws both screens.** Before a sign-in it runs under a compositor of its own, as a system user that can
  do nothing else; in a session it runs under the person's compositor.
- **A compositor that starts again after a crash starts locked,** unless a note says that the screen was open.
- **The next picture is ready before the last one goes,** at a sign-in and at a sign-out, so no black and no text
  console is seen in between.
- **The account service gets one new request,** "is this my password?", which opens nothing. It counts wrong ones and
  says how long to wait. [OS]
- **The first version has one person signed in to the desktop at a time.** Section 9 says what that costs.
- **Five questions are the owner's** (section 13).

Words used below: the **cover** is what the compositor draws by itself while locked. The **lock program** is the
program that draws the approved look. The **greeter** is the session before anyone has signed in.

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
does. The base system cannot tell it from the desktop's own programs, and it may read the memory of any of them that
does not forbid it (R, `os/peer/src/lib.rs`, measured there). It is decided that nothing but the system's own runs
outside a sandbox (D413), and that is not enforced yet.

## 3. The sign-in screen

**The choice: a session of its own,** option A of spec 34 section 6.

- **Who and where.** A system user, `rouge-greeter`, with no folder of a person's and no rights but one: to ask the
  helper below. `rouge-greeter.service` gives it a session of class `greeter` on terminal 1. [OS]
- **What runs in it.** The same compositor binary with `--greeter`: it starts locked and has no way to open; starts the
  lock program and nothing else; has no socket for other programs, no X11, no launcher and no control socket.
- **The helper.** A small root program behind a socket that only `rouge-greeter` can open, one process a request. It
  signs the person in, starts their session, and passes back the state of each. It also passes on the list of accounts,
  less what the screen has no use for (who is an administrator). [OS]
- **It speaks to the account service directly, not through PAM's `auth`.** Our PAM service calls a program that can only
  answer yes or no (R, `/etc/pam.d/rouge-signin`), so a full disk, a damaged folder and a wrong password would look the
  same. The session itself is still opened through PAM, as today.

**What starts it** [OS]: systemd, once the account service answers; a sign-out; a session that ends in any other way, a
crash past its limit included. After a crash of its own it is back at once, with no limit on how often. It ends by
itself after each sign-in, and does not start at a restart or a shutdown.

**What was rejected**

| Way | Why not |
| --- | --- |
| The person's compositor draws the sign-in screen and stays (B) | A process cannot become another user, so the compositor would have to be root |
| A ready-made sign-in daemon (C) | One more root program that the greeter can reach, and it starts sessions in its own way instead of ours |
| No compositor: the lock program on a bare screen | A second way to drive the screen, the keyboard and the pointer, for one program |

**Cost:** a second compositor and a second lock program in memory while two sessions overlap, a few seconds each time.
The size is not known (section 10). The greeter keeps no compiled drawing programs on the disk either; on the laptop they
are worth 0.3 s to the desktop's program (M, T1046). Step 8 measures it here before that is changed. [OS]

### The handover, without a black screen

A screen goes dark when the program that shows a picture closes the graphics card before another has taken over (E, tried
in step 0). Today the switch to terminal 8 comes before the compositor starts (R, `ExecStartPre` in
`rouge-session@.service`), so there is a text console first.

**At a sign-in**

1. The password is accepted. The greeter goes on drawing "Checking…" and its background.
2. The person's session starts on terminal 8 **behind** it. Our compositor can start on a terminal that is not in front
   and waits with its first frame (R, `src/udev.rs`). Whether it gets all the way to "ready" there has not been tried.
3. That compositor starts its own lock program, which is given the moment the greeter's background began. The
   background is a function of the time alone (R, `kit/docs/scenes.md`), so it can continue where the other one is. A
   program counts that time from its own first scene today (R): taking the moment from outside is new.
4. When its lock program has drawn, the compositor says that it is ready, and root switches to terminal 8. [OS]
5. The first frame there is the same picture. The approved move into the desktop then plays, **in one compositor, the
   same move as at any unlock.**
6. The compositor says that this frame was shown, and the greeter ends. With no word it ends 2 s after it lost the
   screen. [OS]

So a session begins locked, and the sign-in itself opens it. If the lock program has drawn nothing after 2 s, step 4
happens without it and the desktop comes with a plain fade.

**Not proven:** that the two pictures match. They need the same resolution and scale. A person who has chosen others
sees one change of mode there. If it cannot be made to match, the fallback is a fade over the plain color.

**Rejected:** handing the last frame over as a still picture. The background would stop for as long as the session
takes to come up, and what is in front of it moves apart from it in the approved look, so one picture is not enough.

### After a sign-out

The other way round: the person's compositor covers everything, the greeter starts behind it, and the screen goes to it
when it is ready. Only then do the session's programs end. [OS]

- **The sign-out waits for the greeter, 2 s at most.** Without that the programs often end sooner than a greeter starts,
  and the screen is dark for a second or two (E). The next person can type no later for it. There is no wait at a
  restart, a shutdown or a forced sign-out, nor for a greeter that has already failed. [OS]
- **"Ready" means two things,** for the greeter and for the person's compositor. In front: the first frame was shown.
  Behind another session, where nothing can be shown: the lock program has drawn. So each compositor also writes a line
  in the log at its first shown frame every time it comes to the front.
- Accounts have a state for this moment, `closing` (D404), so the screen can be used while the folder is still being
  closed. A sign-out that is refused or fails before the switch takes the cover away again.

## 4. The lock

### The state

| State | On the screen | Keys and pointer |
| --- | --- | --- |
| Open | The desktop | As today |
| Locking | The approved move, 1.2 s; a fade with reduced motion; the cover at once for sleep or with no lock program | **To the lock from the first moment** |
| Locked | The lock program's surface over the cover | To the lock |
| Opening | The approved move, 1 s | To the desktop from the first moment |

- **The cover is always under the lock program's surface.** The desktop is not drawn at all while locked, so a surface
  with a hole in it, or none, shows the cover and nothing else.
- **The desktop is never seen later than 1.2 s after the order,** whatever the lock program does: the end of Locking is
  the compositor's own clock.
- **On entering,** in this order: the note is removed (below); every client loses the keyboard and the pointer; menus,
  drags and pointer locks end; tokens and presses are forgotten; last pictures of closed windows are dropped; the feed
  says that no window is focused.
- **"Locked" is said** (to the login service, and to whoever waits for sleep) only once every lit screen has shown a
  frame without the desktop. A screen that is plugged in while locked begins with the cover.

### The program that draws

`kit/apps/lock`, a program of its own, not a part of the desktop's one program: an error there would take the lock with
it. That is decided (spec 02, D236).

- It is a piece of the shell, declared by a file that only root can write, with a new line `lock = yes`. One piece can
  have it. The compositor starts it, as every piece (R, `src/pieces.rs`).
- It has one line to the compositor. **It is told:** the state, the number of characters, Caps Lock, the wait that is
  left, the screen it is on. **It can say:** submit, clear, "a menu of mine has the keyboard", and in the greeter which
  person is chosen. It has no word for "unlock".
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

**The cover** is a plain color, a padlock and a rounded field with dots, all drawn by the compositor. It has no text,
because the compositor has no text drawing (R: its frames' titles come from a program of the shell's). A person at the
cover types the password and presses Return, as always.

**Typing goes on through all of it.** A lock program that dies in the middle of a password comes back to the right number
of dots.

### After a crash of the compositor

systemd starts it again in the same session (R, spec 34), and it must not come up open.

- A note, `rouge-compositor.open`, in the person's runtime folder says "open". The session's leader writes it once,
  after the sign-in. The compositor removes it before it locks and writes it again after an unlock.
- **No note, or one that cannot be read: it starts locked.**
- After three crashes in a minute the session ends (R) and the greeter comes back.

A program of the person's outside a sandbox could write the note and then crash the compositor. It has the person's
files already; what it would gain is to open the screen for somebody standing there. Closing that takes D413.

### Why not the standard lock protocol

`ext-session-lock-v1` also keeps the session locked when its program dies (D). But in it **the program checks the
password and decides when to unlock** (D). We offer it to nobody: no app has a reason to lock the screen, and a second
lock program would be a second place to steal a password from. Its rule on when "locked" may be said is taken over.

## 5. The password's way

**The choice: the compositor collects it.** It sees every key first in any case, and it must be able to take a password
without the lock program (section 4). So there is one way, not two.

**What was rejected:** the framework's own password field. It hands the text to JavaScript at every change (R,
`onChangeText`), and a JavaScript string cannot be zeroed. Keeping the text in the framework's Rust part would mend that,
but not the case where the program is dead.

| Step | Who holds it | For how long | What removes it |
| --- | --- | --- | --- |
| 1. The key press | the kernel's input queue, libinput, the keyboard's state in Smithay | until read; the last key's state until the next key | Nothing zeroes these. Each holds single keys, not the text |
| 2. The buffer | the compositor: one fixed block of 1 KiB, locked in memory, made once | until Return, Escape, 60 s without a key, or sleep | Zeroed at each of them |
| 3. The request | the compositor's connection thread, one block of the same kind | until it is written | Zeroed after the write |
| 4. The socket | the kernel | until the other side reads | Freed, not zeroed. Only root can read it |
| 5. At a sign-in only: the helper | one block, one process a request | until passed on | Zeroed, then the process ends |
| 6. The account service | its request's buffer | until the check has ended, about 1 s | Zeroed (R). The JSON reader's small copy is not (R, spec 26): only a password with an escaped character passes through it |

- **The compositor becomes a process that holds a secret:** no core dumps, and other processes of the person may not read
  its memory (`PR_SET_DUMPABLE` 0 (D), as the account service does (R)), from its start on. Cost: a crash of the
  compositor leaves a stack trace only if it writes one itself.
- **The memory is only in memory:** swap is compressed memory, never the disk (R, `os/docs/sealing.md`). Hibernation,
  when it comes, writes memory to an encrypted image (spec 22); the buffer is zeroed before it.
- **Editing is small:** add at the end, Backspace, clear. There is no caret to move and no selection, and nothing can be
  pasted or copied. The drawn field shows a caret after the last dot.
- **Dead keys and compose** must work in it. Smithay's keyboard code has nothing for them (R, at our pin), so the
  compositor uses xkbcommon's compose tables. Whether the image has the tables is not known.
- **The same text as at the account's creation:** a letter with an accent can be written in two ways. The compositor sends
  what was typed, and the service brings it into one form wherever it takes a password. It does not yet (R). [OS]
- **No input method and no on-screen keyboard** types into it in the first version. The second would be drawn by the lock
  program, which would then know the keys pressed on it: an exception to write down when it is built.

**Never written, and how it is held**

| Place | Held by |
| --- | --- |
| The log | No key, symbol or length is logged, at any log level, in any build |
| Crash reports | No core dump; a panic's message never has the buffer in it |
| The inspect interface, the control socket | Each is on only in a program that is started with it (R). In the test image the control socket is; it tells nothing of the password and gives no picture of the desktop while locked. The lock program's own could tell a number of dots |
| An app's saved state, the clipboard | The lock program saves nothing; the field takes and gives nothing |
| The accessibility tree | The field's name, "Password for Mei Tanaka", and nothing of what is typed, dots included (R, T984) |
| A picture of the screen | None can be taken while locked (section 8). The dots are all there would be |

**What this does not hold against.** A lock program that somebody has changed could say that a menu of its own has the
keyboard, and read the password there. It is part of the signed image, so that means changing the image. An app in full
screen can draw an imitation of the lock screen: section 13, question 5.

## 6. Checking it: the new request [OS]

- **A second socket,** `/run/rouge-accounts/check`. Any program of a person outside a sandbox can open it; a sandboxed
  app cannot.
- **One request, with the password and nothing else.** The account is the caller's own, by the user ID that the kernel
  gives. Nobody can ask about somebody else.
- **It opens, mounts and repairs nothing,** and writes only its count of wrong ones.
- **One check of an account at a time.** A second one is told "busy", so that one person's program cannot hold up
  everybody who wants to sign in.

| Answer | The screen |
| --- | --- |
| Right | Opens |
| Wrong, with the seconds until the next try | "Incorrect password", then a countdown if there is a wait |
| Too early, with the seconds left. Nothing was checked | The countdown |
| Busy: the computer is checking others | Tries again by itself for 10 s, then says so |
| Not available: the image does not match, a damaged slot, no memory. The same if no answer comes in 15 s | Says that the password cannot be checked now, and keeps power |

- **The recovery key works too,** as at a sign-in (R): it is typed in the same field.
- **It costs a second,** on purpose: 1.03 s on the test PC (M, spec 26), and one check at a time on the whole computer
  (T1178, not on `main` yet). Every unlock says "Checking…" for that long. A quicker check would need a second, cheaper
  proof of the password in memory, and would make guessing cheap too. If it feels slow, its cost is to be reopened.

**What another program of the same person can do with it.** It is a way to guess the password; today a program that is
not root has none. It has the person's files already. The password would give it more: the account after a sign-out, and
other places where the person uses the same one. So:

- **The service counts wrong ones,** per account. The count is written before the answer is given, so cutting the power
  saves no try, and it outlives a restart. After N in a row it refuses to check for a while, M at the longest: the
  numbers are question 2. With 15 minutes for M that is 96 tries a day.
- **Such a program can make the person wait** by guessing wrongly, never longer than M. Signing in has a count of its
  own, so restarting and signing in still works.
- **A right password sets the count to zero,** so each unlock gives it N free tries more: about 100 a day at 20 unlocks
  and five tries (E).
- **Rejected:** letting only the compositor ask. The service cannot tell it from another program of the person's (R,
  `os/peer`). Handing it an open connection at its start would do that: a later hardening.

## 7. When it locks

| When | How | Decided? |
| --- | --- | --- |
| The person's order: the menu, a key | The approved move | The key is not chosen: Super+L is my proposal |
| Sleep, whatever caused it | Before the machine sleeps, with no move | Yes (spec 22) |
| The lid is closed | It means sleep (D135), so the same | Yes. With a monitor connected it is held (several-screens.md, question 3): my pick there is that it goes on unlocked, as the person sits before the monitor |
| Another program asks through the login service | "Lock" locks. **"Unlock" is ignored,** and said in the log. Nothing of ours uses it [OS] | |
| By itself after a time | Not in the first version | **Not decided: question 1** |

**Sleep, step by step** (D for the login service's part):

1. The compositor holds a "delay" lock on sleep all the time. The service says that sleep is coming and waits for it, 5 s
   at most: the default, which our image keeps [OS].
2. On that word the state is Locked at once: keys and pointer are gone from the apps, the next frame is the cover, with
   the lock program's surface over it if it has one ready.
3. When every lit screen **has shown** that frame, the compositor waits up to 1 s for the lock program's own first frame,
   then stops drawing and releases the lock.
4. After waking, the first frame is the locked one. A new delay lock is taken.

- **The one gap:** if the graphics card or the compositor stands still for 5 s, the machine sleeps with whatever was
  shown last, and that may be the desktop at waking. The compositor cannot close that by itself. Step 6's check looks
  for it over many cycles.
- systemd freezes the session during sleep, on every image today [OS]. For Nvidia's driver that is to be turned off
  (spec 22); step 3's "stops drawing" is what holds there.

## 8. While locked

| | |
| --- | --- |
| **Volume, brightness, keyboard light, media keys** | Work. The desktop's program goes on receiving them and acting, as today. The lock program is told of them too and draws the pill, since nothing of the desktop's program is seen. With the lock program dead they work without a pill |
| **Music** | Plays on. No title, no picture, no buttons on the screen |
| **Battery, network** | Shown. The network menu shows networks and joins known ones. A new network's password is a second secret in the lock program: not in the first version |
| **Notifications** | Collected, silent, not shown: question 4 |
| **Screen reader, larger text, contrast** | The person's own settings hold. In the greeter the shortcut and the button of spec 04 (H6). The image has no screen reader or voice yet (R, spec 04), so that part waits for them |
| **Keyboard layout** | The menu in the look. The compositor has one layout, from its start, and no way to change it (R): it needs that first |
| **The way back to the desktop** (D84) | Does nothing. There is no app to come back from, and it never opens the lock |
| **Sleep, restart, shut down** | From the menu, without a password, as in the approved look: whoever stands there can hold the power button. The leave service names others who are signed in and asks first (R, its branch). Its rule for them waits for the owner (T878). **Sign Out is not offered:** anyone walking by could throw away open work |
| **Memory is full** (D197) | Apps are paused and the person must choose; the names of apps are the session's. A check also needs 512 MB (R). So apps are paused while there is still room for one check, and the choice comes after unlocking. With too little room the service says so without checking or counting, and the lock offers a restart [OS] |

**What does not work while locked**

| | |
| --- | --- |
| Pictures and recordings of the screen | Refused, and running ones get the cover. No protocol for them exists today (R); the rule is for the one that comes. The test tool's own pictures too |
| Windows that open, the portal's dialogs among them | Open under the lock, without the keyboard. They are there after the unlock |
| The launcher, the desktop's shortcuts | Kept from everybody |
| Tokens from before the lock | Not good again, also after it (R, activation.md) |
| A shell surface that asks for the keyboard | Does not get it, unless it is the lock program's |
| Ctrl+Alt+F1 to F12 | Refused. They lead to text consoles. Nobody can sign in there in the product; in the test images root is signed in already [OS] |
| "How long has nobody touched it" | Goes on for the pieces that dim lights. No app is told it (R) |
| Keeping the screen on (D241) | An app's window is not seen, so its wish does not hold |

## 9. Several people

**The first version has one desktop session at a time** (R, spec 34). What that means:

- **On a locked screen only the person it belongs to is shown.** The approved look shows everyone: the others come back
  with step 13. Until then a second person needs the first one's sign-out, or a restart: question 3.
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
| No account at all | The first setup, not this screen (T497) |

**Before a sign-in nothing of a person's folder can be read,** since it is encrypted. So the greeter shows the gold and
not a person's own wallpaper. Pictures, languages and keyboard layouts are to come from the account cards (D111); the
service has only names today (R), and gets who signed in last with step 8. The cards have no date [OS]. Until then:
initials, a color made from the name, and the image's layout.

The list changes by itself while it is shown: the helper keeps one request open and hears of each change. [OS]

## 10. How fast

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

Each lands alone and leaves the image working. The last column is the check that has to be seen failing first. Steps 2, 4
and 8 are read by both outside readers before they land.

| # | What | Fails without it |
| --- | --- | --- |
| 0 | **A trial, nothing lands:** our compositor gets ready behind another session, then comes to the front. On every driver we have, Nvidia's among them | It decides whether section 3's handover stands |
| 1 | **The state and the cover,** opened by the test tool only. The note, and starting locked | Headless: a red window, then lock: no red pixel in any frame, no key at the client, an old token refused. Killed while locked, it comes back locked |
| 2 | **[OS]** T1178, then `check` on its own socket (T1305) | Right, wrong, busy; from a sandbox; for a closed folder; nothing is mounted |
| 3 | **The password in the compositor.** The lock works now, plain: the menu's line and the key appear | A marker typed as the password is in no log and no dump, and another process of the person cannot read it. Dead keys work |
| 4 | **[OS]** The count and the waits (T1307). After question 2, and before any real person uses any of this | Too early, a restart in between, a power cut right after a wrong one |
| 5 | **The lock program,** from the prototype, with real data | Killed, stopped or missing in the middle of a password: the cover, the dots go on, the unlock works. Pictures against the approved ones |
| 6 | **Sleep** | A machine asked to sleep while the lock program hangs sleeps locked. After waking no frame has anything of the desktop, over 200 cycles |
| 7 | **What works while locked:** the keys and their pill, battery, network, the power menu (needs the leave service) | One line in the check for each row of section 8. Memory full: needs the guard that pauses apps (T1308) [OS] |
| 8 | **[OS]** The greeter's user, unit and helper; the switch after readiness; the sign-out that waits for it; what `list` keeps (T1306, after step 0). **Ours:** `--greeter` | The test image starts to a screen that takes a password, and a desktop comes. The greeter killed ten times is back. Another user cannot open the helper's socket. The lab's capture shows no console between two sessions |
| 9 | **The moves** of the approved look over the real desktop, the sign-in's among them | Pictures at fixed moments; the times of frames on both machines |
| 10 | **[OS]** The account cards. **Ours:** pictures, languages, layouts | The second person's layout holds once they are chosen |
| 11 | What the owner says to questions 1 and 4 | |
| 12 | **[OS]** The product image, with the desktop's own release | |
| 13 | Later, with a page of its own: several people signed in, a terminal for each, the others on the locked screen | |

Until step 8 the test image signs in as it does today.

## 13. Questions for the owner

1. **Should the screen lock by itself when nobody has touched the computer for a while?** Nothing about it was decided.
   - (a) Yes, after 10 minutes, when the screen goes dark; each person can change the time or turn it off.
   - (b) No, only when you ask, or when the computer sleeps.
   - (c) Only on a laptop that runs on its battery.
   - **My pick:** (a). An app that keeps the screen on, for a film say, also keeps it from locking.
2. **How long should one wait after wrong passwords?** Today there is no wait at all.
   - (a) Five tries without a wait, then 30 seconds, 1, 5 and 15 minutes, and never more than 15 minutes.
   - (b) As on a Mac: from the fourth try 1 minute, up to 8 hours.
   - (c) 30 seconds after every fifth try, always the same.
   - **My pick:** (a). A child at the keyboard locks you out for a quarter of an hour at most, and somebody who guesses
     gets about a hundred tries a day.
3. **May a second person sign in while the first one's screen is locked?** It is the largest piece of work here.
   - (a) Not in the first version. The first person signs out, or the computer is restarted, which closes their apps.
   - (b) It is part of the first version, which then comes later.
   - **My pick:** (a), with (b) as the next thing after it.
4. **What may a locked screen show of what goes on in the session?** The volume and play keys work in any case.
   - (a) Nothing: no notifications, no title of the music.
   - (b) How many notifications wait and from which apps, without their text.
   - (c) Everything, and each person can turn it off.
   - **My pick:** (a) at first, then (b) as a choice in Settings.
5. **How do you know that the lock screen is the real one?** An app in full screen can draw a copy and ask for your
   password.
   - (a) One key that no app can take: on a copy it brings back the desktop, on the real lock screen it does nothing. It
     would be the key that always leads back to the desktop, which is not chosen yet (Q99).
   - (b) A small picture that you choose and that only the real screen can show.
   - (c) Nothing for now.
   - **My pick:** (a). It needs no new key, only that people are told.

## Sources

- [ext-session-lock-v1](https://wayland.app/protocols/ext-session-lock-v1), the protocol's text.
- [The login service's interface](https://www.freedesktop.org/software/systemd/man/latest/org.freedesktop.login1.html),
  [its settings](https://www.freedesktop.org/software/systemd/man/latest/logind.conf.html) and
  [inhibitor locks](https://systemd.io/INHIBITOR_LOCKS/).
- [prctl, PR_SET_DUMPABLE](https://man7.org/linux/man-pages/man2/PR_SET_DUMPABLE.2const.html).
- Ours: specs 04, 21, 22, 26 and 34; D84, D111, D135, D173, D197, D236, D241, D404, D413.
